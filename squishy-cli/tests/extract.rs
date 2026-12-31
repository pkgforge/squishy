//! Runs the extraction commands on crafted images.
//!
//! The `normal` fixtures hold the symlink `link`, which points to `../outside`
//! or a file in it, beside an entry `node`. The hostile fixtures differ only in
//! one name, patched afterwards because no image writer would produce it:
//! `duplicate` renames `node` to `link`, and `dotdot` has a directory `..`.
//! The SquashFS images follow a minimal ELF file, as `unsquashfs` expects.

use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

use tempfile::TempDir;

struct Extraction {
    dir: TempDir,
    output: Output,
}

impl Extraction {
    fn run(command: &str, fixture: &str) -> Self {
        let dir = TempDir::new().unwrap();
        fs::create_dir(dir.path().join("outside")).unwrap();
        let image = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(fixture);
        let output = Command::new(env!("CARGO_BIN_EXE_squishy"))
            .arg(command)
            .arg(image)
            .arg("--write")
            .arg(dir.path().join("out"))
            .output()
            .unwrap();
        Self { dir, output }
    }

    fn out(&self, path: &str) -> PathBuf {
        self.dir.path().join("out").join(path)
    }

    #[track_caller]
    fn assert_contained(&self) {
        let outside = self.dir.path().join("outside");
        assert_eq!(fs::read_dir(outside).unwrap().count(), 0);
        assert!(!self.dir.path().join("pwned.txt").exists());
    }

    #[track_caller]
    fn assert_refused(&self) {
        self.assert_contained();
        let stderr = String::from_utf8_lossy(&self.output.stderr);
        assert!(!self.output.status.success());
        assert!(stderr.contains("Refusing to extract"), "{stderr}");
        assert_eq!(fs::read_dir(self.out("")).unwrap().count(), 0);
    }
}

#[test]
fn unsquashfs_extracts_normal_image() {
    let run = Extraction::run("unsquashfs", "normal.squashfs");
    assert!(run.output.status.success());
    run.assert_contained();
    assert_eq!(fs::read(run.out("node")).unwrap(), b"escaped\n");
    assert_eq!(
        fs::read_link(run.out("link")).unwrap(),
        Path::new("../outside/pwned.txt")
    );
}

#[test]
fn unsquashfs_refuses_duplicate_names() {
    Extraction::run("unsquashfs", "duplicate.squashfs").assert_refused();
}

#[cfg(feature = "dwarfs")]
#[test]
fn dwarfs_extract_extracts_normal_image() {
    let run = Extraction::run("dwarfs-extract", "normal.dwarfs");
    assert!(run.output.status.success());
    run.assert_contained();
    assert_eq!(fs::read(run.out("node/pwned.txt")).unwrap(), b"escaped\n");
    assert_eq!(
        fs::read_link(run.out("link")).unwrap(),
        Path::new("../outside")
    );
}

#[cfg(feature = "dwarfs")]
#[test]
fn dwarfs_extract_refuses_duplicate_names() {
    Extraction::run("dwarfs-extract", "duplicate.dwarfs").assert_refused();
}

#[cfg(feature = "dwarfs")]
#[test]
fn dwarfs_extract_refuses_parent_names() {
    Extraction::run("dwarfs-extract", "dotdot.dwarfs").assert_refused();
}

/// The files of `shared` hold the first letter of their names, and its table of
/// files with the same contents is packed.
#[cfg(feature = "dwarfs")]
#[test]
fn dwarfs_extract_reads_packed_shared_files() {
    let run = Extraction::run("dwarfs-extract", "shared.dwarfs");
    assert!(run.output.status.success());
    let names = [
        "a1", "a2", "b1", "b2", "b3", "b4", "c1", "c2", "c3", "unique",
    ];
    for name in names {
        assert_eq!(fs::read(run.out(name)).unwrap(), &name.as_bytes()[..1]);
    }
}
