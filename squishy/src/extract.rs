//! Path checks that keep image extraction inside its destination.
//!
//! Entry paths come from the image and cannot be trusted. An extractor should
//! call [`check_paths`] before writing anything, resolve every entry with
//! [`prepare_path`], and create symlinks only after all other entries.

use std::{
    collections::HashSet,
    fs, io,
    path::{Component, Path, PathBuf},
};

fn unsafe_path(reason: &str, path: &Path) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("{reason}: {}", path.display()),
    )
}

/// Strips the leading `/` of an entry path, rejecting paths such as `/../x`.
fn relative(path: &Path) -> io::Result<&Path> {
    let relative = path.strip_prefix("/").unwrap_or(path);
    if relative
        .components()
        .all(|c| matches!(c, Component::Normal(_)))
    {
        Ok(relative)
    } else {
        Err(unsafe_path("unsafe path in image", path))
    }
}

/// Rejects entry paths that leave the image root or occur more than once.
///
/// A duplicate can pair a symlink with a file or directory of the same name,
/// which would redirect writes to wherever the symlink points.
pub fn check_paths<'a>(paths: impl IntoIterator<Item = &'a Path>) -> io::Result<()> {
    let mut seen = HashSet::new();
    for path in paths {
        if !seen.insert(relative(path)?) {
            return Err(unsafe_path("duplicate path in image", path));
        }
    }
    Ok(())
}

/// Returns where the entry at `path` belongs below `dest`, creating its
/// missing parent directories.
///
/// Fails when a parent below `dest` is a symlink or any other non-directory.
/// The final component is not checked and may already exist.
pub fn prepare_path(dest: &Path, path: &Path) -> io::Result<PathBuf> {
    let mut output = dest.to_path_buf();
    let mut components = relative(path)?.components().peekable();
    while let Some(component) = components.next() {
        output.push(component);
        if components.peek().is_some() {
            create_dir(&output)?;
        }
    }
    Ok(output)
}

/// Creates the directory `path` unless it already exists, without accepting a
/// symlink in its place.
pub fn create_dir(path: &Path) -> io::Result<()> {
    match fs::create_dir(path) {
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
            if fs::symlink_metadata(path)?.is_dir() {
                Ok(())
            } else {
                Err(unsafe_path("refusing to replace or follow", path))
            }
        }
        result => result,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;
    use tempfile::TempDir;

    fn check(paths: &[&str]) -> io::Result<()> {
        check_paths(paths.iter().map(Path::new))
    }

    #[test]
    fn accepts_ordinary_paths() {
        check(&["/", "/usr", "/usr/bin", "/usr/bin/..data", "/a b"]).unwrap();
    }

    #[test]
    fn rejects_parent_components() {
        assert!(check(&["/.."]).is_err());
        assert!(check(&["/../pwned"]).is_err());
        assert!(check(&["/usr/../../pwned"]).is_err());
    }

    #[test]
    fn rejects_duplicates() {
        assert!(check(&["/a", "/b", "/a"]).is_err());
        assert!(check(&["/a", "/./a"]).is_err());
        assert!(check(&["/a/b", "/a//b"]).is_err());
    }

    #[test]
    fn prepare_path_creates_parents_only() {
        let dir = TempDir::new().unwrap();
        let path = prepare_path(dir.path(), Path::new("/usr/bin/tool")).unwrap();
        assert_eq!(path, dir.path().join("usr/bin/tool"));
        assert!(dir.path().join("usr/bin").is_dir());
        assert!(!path.exists());
        assert!(prepare_path(dir.path(), Path::new("/../x")).is_err());
    }

    #[test]
    fn prepare_path_refuses_symlinked_parents() {
        let dir = TempDir::new().unwrap();
        let (dest, outside) = (dir.path().join("out"), dir.path().join("outside"));
        fs::create_dir(&dest).unwrap();
        fs::create_dir(&outside).unwrap();
        symlink(&outside, dest.join("a")).unwrap();

        assert!(prepare_path(&dest, Path::new("/a/file")).is_err());
        assert!(prepare_path(&dest, Path::new("/a/sub/file")).is_err());
        assert_eq!(fs::read_dir(&outside).unwrap().count(), 0);
    }
}
