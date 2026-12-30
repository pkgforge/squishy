//! Shared extraction policy of the `unsquashfs` and `dwarfs-extract` commands.

use std::{
    fs::{self, Permissions},
    io,
    os::unix::fs::{symlink, PermissionsExt},
    path::{Path, PathBuf},
};

use squishy::extract::{check_paths, create_dir, prepare_path};

/// An output directory that keeps whatever it already contains.
///
/// Every method returns `None` when something already exists at the entry's
/// path. Symlinks must be created after all files and directories.
pub struct Output<'a> {
    dir: &'a Path,
    created: Vec<(PathBuf, u32)>,
}

impl<'a> Output<'a> {
    /// Checks all entry paths of an image before anything is written.
    pub fn new<'p>(dir: &'a Path, paths: impl IntoIterator<Item = &'p Path>) -> io::Result<Self> {
        check_paths(paths)?;
        Ok(Self {
            dir,
            created: Vec::new(),
        })
    }

    /// Returns the path to write the entry to.
    pub fn vacant(&self, path: &Path) -> io::Result<Option<PathBuf>> {
        let output = prepare_path(self.dir, path)?;
        match fs::symlink_metadata(&output) {
            Ok(_) => Ok(None),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Some(output)),
            Err(e) => Err(e),
        }
    }

    /// Creates a directory. Its mode is applied by [`Output::finish`].
    pub fn create_dir(&mut self, path: &Path, mode: u32) -> io::Result<Option<PathBuf>> {
        let Some(output) = self.vacant(path)? else {
            return Ok(None);
        };
        create_dir(&output)?;
        self.created.push((output.clone(), mode));
        Ok(Some(output))
    }

    /// Creates a symlink, turning an absolute target into a relative one.
    pub fn symlink(&self, path: &Path, target: &Path) -> io::Result<Option<PathBuf>> {
        let Some(output) = self.vacant(path)? else {
            return Ok(None);
        };
        symlink(target.strip_prefix("/").unwrap_or(target), &output)?;
        Ok(Some(output))
    }

    /// Applies directory modes, which could otherwise block their contents.
    pub fn finish(self) -> io::Result<()> {
        for (path, mode) in self.created.into_iter().rev() {
            fs::set_permissions(path, Permissions::from_mode(mode))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn rejects_hostile_images_up_front() {
        let dir = TempDir::new().unwrap();
        for paths in [["/a", "/a"], ["/..", "/../pwned"]] {
            assert!(Output::new(dir.path(), paths.iter().map(Path::new)).is_err());
        }
    }

    #[test]
    fn keeps_existing_entries() {
        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join("file"), "original").unwrap();
        symlink("missing", dir.path().join("dangling")).unwrap();

        let mut output = Output::new(dir.path(), []).unwrap();
        assert_eq!(output.vacant(Path::new("/file")).unwrap(), None);
        assert_eq!(output.vacant(Path::new("/dangling")).unwrap(), None);
        assert_eq!(output.create_dir(Path::new("/file"), 0o755).unwrap(), None);
        assert_eq!(
            output.symlink(Path::new("/file"), Path::new("x")).unwrap(),
            None
        );
    }

    #[test]
    fn applies_directory_modes_last() {
        let dir = TempDir::new().unwrap();
        let mut output = Output::new(dir.path(), []).unwrap();
        let path = output.create_dir(Path::new("/ro"), 0o555).unwrap().unwrap();
        let link = output
            .symlink(Path::new("/ro/link"), Path::new("/target"))
            .unwrap()
            .unwrap();
        output.finish().unwrap();

        assert_eq!(fs::read_link(link).unwrap(), Path::new("target"));
        assert_eq!(
            fs::metadata(path).unwrap().permissions().mode() & 0o777,
            0o555
        );
    }
}
