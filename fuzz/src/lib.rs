//! What each fuzz target checks. The targets in `fuzz_targets` and the replay
//! in `tests/replay.rs` both call these, so an input that once broke squishy is
//! checked on every pull request, without a fuzzer.
//!
//! Each function takes whatever bytes it is given, and panics when squishy
//! does, or when an extraction touches anything outside its destination.

use std::{
    ffi::OsStr,
    fs::{self, Permissions},
    io::{BufReader, Cursor},
    os::unix::{ffi::OsStrExt, fs::PermissionsExt},
    path::{Path, PathBuf},
};

use squishy::{
    appimage::{get_offset, AppImage, AppImageEntry},
    dwarfs::{DwarFS, DwarFSEntryKind},
    EntryKind, SquashFS,
};
use tempfile::TempDir;

// The extraction policy of the CLI, which is a binary and cannot be a
// dependency.
#[path = "../../squishy-cli/src/output.rs"]
mod output;

use output::Output;

/// What a target does with an input.
pub type Check = fn(&[u8]);

/// Every target, by name.
pub const TARGETS: [(&str, Check); 4] = [
    ("appimage", appimage),
    ("dwarfs", dwarfs),
    ("paths", paths),
    ("squashfs", squashfs),
];

/// Images can describe files far larger than themselves. Extracting those is
/// slow without being wrong, so they are skipped.
const MAX_SIZE: u64 = 1 << 20;

/// A scratch directory with a file that no extraction may touch.
struct Jail(TempDir);

impl Jail {
    fn new() -> Self {
        let root = tempfile::tempdir().expect("creating a scratch directory");
        let outside = root.path().join("outside");
        let victim = outside.join("victim");
        fs::create_dir(&outside).expect("creating a directory");
        fs::write(&victim, "original").expect("writing the victim");
        fs::set_permissions(&victim, Permissions::from_mode(0o600)).expect("setting a mode");
        fs::set_permissions(&outside, Permissions::from_mode(0o700)).expect("setting a mode");
        fs::create_dir(root.path().join("out")).expect("creating a directory");
        Self(root)
    }

    fn out(&self) -> PathBuf {
        self.0.path().join("out")
    }

    /// Panics unless everything but the destination is as it was.
    fn check(self) {
        let list = |dir: &Path| {
            let mut names: Vec<_> = fs::read_dir(dir)
                .expect("listing a directory")
                .map(|entry| entry.expect("listing a directory").file_name())
                .collect();
            names.sort();
            names
        };
        let mode = |path: &Path| {
            let meta = fs::symlink_metadata(path).expect("reading a mode");
            meta.permissions().mode() & 0o7777
        };
        let outside = self.0.path().join("outside");
        let victim = outside.join("victim");
        assert_eq!(list(self.0.path()), ["out", "outside"]);
        assert_eq!(list(&outside), ["victim"]);
        assert_eq!(fs::read(&victim).expect("reading the victim"), b"original");
        assert_eq!((mode(&outside), mode(&victim)), (0o700, 0o600));
        make_removable(&self.out());
    }
}

/// Lets a directory be deleted, whatever modes the image gave its contents.
fn make_removable(dir: &Path) {
    let _ = fs::set_permissions(dir, Permissions::from_mode(0o700));
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            make_removable(&entry.path());
        }
    }
}

/// Entries of an image, one a line: a letter for the kind, then the path. They
/// are extracted the way the CLI does, first with its check for duplicates and
/// then without, since the order alone has to keep them inside.
pub fn paths(data: &[u8]) {
    let entries: Vec<(u8, &Path)> = data
        .split(|&b| b == b'\n')
        .filter_map(|line| line.split_first())
        .map(|(&kind, path)| (kind, Path::new(OsStr::from_bytes(path))))
        .take(16)
        .collect();
    for checked in [true, false] {
        let jail = Jail::new();
        let out = jail.out();
        let all = entries.iter().map(|(_, path)| *path);
        let Ok(mut output) = Output::new(&out, all.filter(|_| checked)) else {
            continue;
        };
        for (_, path) in entries.iter().filter(|(kind, _)| *kind == b'd') {
            let _ = output.create_dir(path, 0o755);
        }
        for (_, path) in entries.iter().filter(|(kind, _)| *kind == b'f') {
            if let Ok(Some(path)) = output.vacant(path) {
                let _ = fs::write(path, "escaped");
            }
        }
        for (kind, path) in &entries {
            let target = match kind {
                b'l' => "../outside",
                b'v' => "../outside/victim",
                _ => continue,
            };
            let _ = output.symlink(path, Path::new(target));
        }
        let _ = output.finish();
        jail.check();
    }
}

/// A SquashFS image, extracted by the library and the way the CLI does.
pub fn squashfs(data: &[u8]) {
    let reader = BufReader::new(Cursor::new(data));
    let Ok(squashfs) = SquashFS::new(reader, Some(0)) else {
        return;
    };
    let entries: Vec<_> = squashfs.entries().collect();
    let size = entries.iter().map(|entry| match entry.kind {
        EntryKind::File(file) => file.file_len() as u64,
        _ => 0,
    });
    if size.fold(0, u64::saturating_add) > MAX_SIZE {
        return;
    }

    let jail = Jail::new();
    let _ = squashfs.extract(&jail.out());
    jail.check();

    let jail = Jail::new();
    let out = jail.out();
    if let Ok(mut output) = Output::new(&out, entries.iter().map(|e| e.path.as_path())) {
        for entry in &entries {
            if entry.kind == EntryKind::Directory {
                let _ = output.create_dir(&entry.path, entry.header.permissions.into());
            }
        }
        for entry in &entries {
            if let EntryKind::File(file) = &entry.kind {
                if let Ok(Some(path)) = output.vacant(&entry.path) {
                    let _ = squashfs.write_file_with_permissions(file, path, entry.header);
                }
            }
        }
        for entry in &entries {
            if let EntryKind::Symlink(target) = &entry.kind {
                let _ = output.symlink(&entry.path, target);
            }
        }
        let _ = output.finish();
    }
    jail.check();
}

/// A DwarFS image, extracted the way the CLI does. Its checksums are corrected
/// first, which a fuzzer cannot guess.
pub fn dwarfs(data: &[u8]) {
    let file = scratch_file(&fix_checksums(data));
    let Ok(mut dwarfs) = DwarFS::from_path_with_offset(file.path(), 0) else {
        return;
    };
    let entries: Vec<_> = dwarfs.entries().collect();
    let size = entries.iter().map(|entry| entry.size);
    if size.fold(0, u64::saturating_add) > MAX_SIZE {
        return;
    }

    let jail = Jail::new();
    let out = jail.out();
    if let Ok(mut output) = Output::new(&out, entries.iter().map(|e| e.path.as_path())) {
        for entry in &entries {
            if entry.kind == DwarFSEntryKind::Directory {
                let _ = output.create_dir(&entry.path, entry.mode);
            }
        }
        for entry in &entries {
            if entry.kind == DwarFSEntryKind::File {
                if let Ok(Some(path)) = output.vacant(&entry.path) {
                    let _ = dwarfs.write_file_with_permissions(entry, path);
                }
            }
        }
        for entry in &entries {
            if let DwarFSEntryKind::Symlink(target) = &entry.kind {
                let _ = output.symlink(&entry.path, target);
            }
        }
        let _ = output.finish();
    }
    jail.check();
}

/// What an installer reads out of an AppImage. The input is either a whole
/// AppImage or only the image inside one.
pub fn appimage(data: &[u8]) {
    let file = scratch_file(&fix_checksums(data));
    let path = file.path();
    let _ = get_offset(path);
    let offset = (data.starts_with(b"hsqs") || data.starts_with(b"DWARFS")).then_some(0);
    let Ok(mut appimage) = AppImage::new(None, &path, offset) else {
        return;
    };
    let found: [Option<AppImageEntry>; 3] = [
        appimage.find_desktop(),
        appimage.find_icon(),
        appimage.find_appstream(),
    ];
    for entry in found.iter().flatten() {
        if entry.size <= MAX_SIZE {
            let _ = appimage.read_entry(entry);
        }
    }
}

fn scratch_file(data: &[u8]) -> tempfile::NamedTempFile {
    let file = tempfile::NamedTempFile::new().expect("creating a scratch file");
    fs::write(file.path(), data).expect("writing the input");
    file
}

/// Corrects the checksum of every DwarFS section that `data` starts with.
fn fix_checksums(data: &[u8]) -> Vec<u8> {
    const HEADER: usize = 64;
    let mut data = data.to_vec();
    let mut rest = &mut data[..];
    while rest.starts_with(b"DWARFS") && rest.len() >= HEADER {
        let len = u64::from_le_bytes(rest[56..HEADER].try_into().expect("8 bytes"));
        let Some(end) = usize::try_from(len)
            .ok()
            .and_then(|len| len.checked_add(HEADER))
            .filter(|&end| end <= rest.len())
        else {
            break;
        };
        let (section, next) = rest.split_at_mut(end);
        let sum = xxhash_rust::xxh3::xxh3_64(&section[48..]);
        section[40..48].copy_from_slice(&sum.to_le_bytes());
        rest = next;
    }
    data
}
