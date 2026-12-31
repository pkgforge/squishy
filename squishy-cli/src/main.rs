use std::{
    fs,
    path::{Path, PathBuf},
};

use clap::Parser;
use cli::Args;
use output::Output;
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};
use squishy::{
    appimage::{get_offset, AppImage},
    error::SquishyError,
    EntryKind, SquashFS, SquashFSEntry,
};

mod cli;
mod output;

macro_rules! log {
    ($quiet:expr, $($arg:tt)*) => {
        if !$quiet {
            println!($($arg)*);
        }
    };
}

macro_rules! elog {
    ($quiet:expr, $($arg:tt)*) => {
        if !$quiet {
            eprintln!($($arg)*);
        }
    };
}

fn main() {
    let args = Args::parse();

    match args.command {
        cli::Commands::AppImage {
            offset,
            filter,
            file,
            icon,
            desktop,
            appstream,
            write,
            original_name,
            copy_permissions: _,
        } => {
            if file.exists() {
                let mut appimage = match AppImage::new(filter.as_deref(), &file, offset) {
                    Ok(appimage) => appimage,
                    Err(e) => {
                        elog!(args.quiet, "{}", e);
                        std::process::exit(-1);
                    }
                };

                let write_path = if let Some(write) = write {
                    if let Some(path) = write {
                        Some(path)
                    } else {
                        Some(std::env::current_dir().unwrap())
                    }
                } else {
                    None
                };

                let output_name = if original_name {
                    None
                } else {
                    file.file_name()
                };

                if desktop {
                    if let Some(desktop) = appimage.find_desktop() {
                        if let Some(ref write_path) = write_path {
                            let file_name = get_output_filename(&desktop.path, output_name);
                            fs::create_dir_all(write_path).unwrap();
                            let output_path = write_path.join(file_name);
                            match appimage.write_entry(&desktop, &output_path) {
                                Ok(_) => log!(
                                    args.quiet,
                                    "Wrote {} to {}",
                                    desktop.path.display(),
                                    output_path.display()
                                ),
                                Err(e) => elog!(args.quiet, "Failed to write desktop: {}", e),
                            }
                        } else {
                            log!(args.quiet, "Desktop file: {}", desktop.path.display());
                        }
                    } else {
                        elog!(args.quiet, "No desktop file found.");
                    };
                }
                if icon {
                    if let Some(icon) = appimage.find_icon() {
                        if let Some(ref write_path) = write_path {
                            let file_name = get_output_filename(&icon.path, output_name);
                            fs::create_dir_all(write_path).unwrap();
                            let output_path = write_path.join(file_name);
                            match appimage.write_entry(&icon, &output_path) {
                                Ok(_) => log!(
                                    args.quiet,
                                    "Wrote {} to {}",
                                    icon.path.display(),
                                    output_path.display()
                                ),
                                Err(e) => elog!(args.quiet, "Failed to write icon: {}", e),
                            }
                        } else {
                            log!(args.quiet, "Icon: {}", icon.path.display());
                        }
                    } else {
                        elog!(args.quiet, "No icon found.");
                    };
                }
                if appstream {
                    if let Some(appstream) = appimage.find_appstream() {
                        if let Some(ref write_path) = write_path {
                            let file_name = get_output_filename(&appstream.path, output_name);
                            fs::create_dir_all(write_path).unwrap();
                            let output_path = write_path.join(file_name);
                            match appimage.write_entry(&appstream, &output_path) {
                                Ok(_) => log!(
                                    args.quiet,
                                    "Wrote {} to {}",
                                    appstream.path.display(),
                                    output_path.display()
                                ),
                                Err(e) => elog!(args.quiet, "Failed to write appstream: {}", e),
                            }
                        } else {
                            log!(args.quiet, "Appstream file: {}", appstream.path.display());
                        }
                    } else {
                        elog!(args.quiet, "No appstream file found.");
                    };
                }
            }
        }
        cli::Commands::Unsquashfs {
            offset,
            file,
            write,
        } => {
            let write_path = if let Some(write) = write {
                if let Some(path) = write {
                    fs::create_dir_all(&path).unwrap();
                    Some(path)
                } else {
                    Some(std::env::current_dir().unwrap())
                }
            } else {
                None
            };

            let offset = offset.unwrap_or_else(|| get_offset(&file).unwrap());
            let squashfs = SquashFS::from_path_with_offset(&file, offset)
                .map_err(|_| {
                    SquishyError::InvalidSquashFS(
                        "Couldn't find squashfs. Try providing valid offset.".to_owned(),
                    )
                })
                .unwrap();

            let entries: Vec<_> = squashfs.entries().collect();
            let Some(output_dir) = write_path else {
                for entry in &entries {
                    log!(args.quiet, "{}", entry.path.display());
                }
                return;
            };
            let mut output = open_output(&output_dir, entries.iter().map(|e| &e.path), args.quiet);
            let report =
                |entry: &SquashFSEntry, result: Result<Option<PathBuf>, SquishyError>| match result
                {
                    Ok(Some(path)) => log!(
                        args.quiet,
                        "Wrote {} to {}",
                        entry.path.display(),
                        path.display()
                    ),
                    Ok(None) => {}
                    Err(e) => elog!(
                        args.quiet,
                        "Failed to write {}: {}",
                        entry.path.display(),
                        e
                    ),
                };

            for entry in &entries {
                if entry.kind == EntryKind::Directory {
                    let mode = u32::from(entry.header.permissions);
                    report(
                        entry,
                        output.create_dir(&entry.path, mode).map_err(Into::into),
                    );
                }
            }
            entries.par_iter().for_each(|entry| {
                if let EntryKind::File(file) = &entry.kind {
                    let write = || {
                        let Some(path) = output.vacant(&entry.path)? else {
                            return Ok(None);
                        };
                        squashfs.write_file_with_permissions(file, &path, entry.header)?;
                        Ok(Some(path))
                    };
                    report(entry, write());
                }
            });
            for entry in &entries {
                if let EntryKind::Symlink(target) = &entry.kind {
                    report(
                        entry,
                        output.symlink(&entry.path, target).map_err(Into::into),
                    );
                }
            }
            if let Err(e) = output.finish() {
                elog!(args.quiet, "Failed to set directory permissions: {}", e);
            }
        }
        #[cfg(feature = "dwarfs")]
        cli::Commands::DwarfsExtract {
            offset,
            file,
            write,
        } => {
            use squishy::dwarfs::{DwarFS, DwarFSEntry, DwarFSEntryKind};

            let write_path = if let Some(write) = write {
                if let Some(path) = write {
                    fs::create_dir_all(&path).unwrap();
                    Some(path)
                } else {
                    Some(std::env::current_dir().unwrap())
                }
            } else {
                None
            };

            let mut dwarfs = if let Some(offset) = offset {
                DwarFS::from_path_with_offset(&file, offset)
            } else {
                DwarFS::from_path(&file)
            }
            .unwrap_or_else(|e| {
                elog!(args.quiet, "Failed to open DwarFS: {}", e);
                std::process::exit(-1);
            });

            let entries: Vec<_> = dwarfs.entries().collect();

            let Some(output_dir) = write_path else {
                for entry in &entries {
                    log!(args.quiet, "{}", entry.path.display());
                }
                return;
            };
            let mut output = open_output(&output_dir, entries.iter().map(|e| &e.path), args.quiet);
            let failed = |entry: &DwarFSEntry, e: SquishyError| {
                elog!(
                    args.quiet,
                    "Failed to write {}: {}",
                    entry.path.display(),
                    e
                );
            };

            for entry in &entries {
                if entry.kind == DwarFSEntryKind::Directory {
                    match output.create_dir(&entry.path, entry.mode) {
                        Ok(Some(path)) => log!(
                            args.quiet,
                            "Created dir {} at {}",
                            entry.path.display(),
                            path.display()
                        ),
                        Ok(None) => {}
                        Err(e) => failed(entry, e.into()),
                    }
                }
            }
            for entry in &entries {
                if entry.kind == DwarFSEntryKind::File {
                    let path = match output.vacant(&entry.path) {
                        Ok(Some(path)) => path,
                        Ok(None) => continue,
                        Err(e) => {
                            failed(entry, e.into());
                            continue;
                        }
                    };
                    match dwarfs.write_file_with_permissions(entry, &path) {
                        Ok(()) => log!(
                            args.quiet,
                            "Wrote {} to {}",
                            entry.path.display(),
                            path.display()
                        ),
                        Err(e) => failed(entry, e),
                    }
                }
            }
            for entry in &entries {
                if let DwarFSEntryKind::Symlink(target) = &entry.kind {
                    match output.symlink(&entry.path, target) {
                        Ok(Some(_)) => log!(
                            args.quiet,
                            "Linked {} -> {}",
                            entry.path.display(),
                            target.display()
                        ),
                        Ok(None) => {}
                        Err(e) => failed(entry, e.into()),
                    }
                }
            }
            if let Err(e) = output.finish() {
                elog!(args.quiet, "Failed to set directory permissions: {}", e);
            }
        }
    }
}

/// Checks the image's entry paths and exits when extracting them is unsafe.
fn open_output<'a, 'p>(
    dir: &'a Path,
    paths: impl Iterator<Item = &'p PathBuf>,
    quiet: bool,
) -> Output<'a> {
    Output::new(dir, paths.map(PathBuf::as_path)).unwrap_or_else(|e| {
        elog!(quiet, "Refusing to extract: {}", e);
        std::process::exit(-1);
    })
}

fn get_output_filename(
    file_path: &std::path::Path,
    output_name: Option<&std::ffi::OsStr>,
) -> std::ffi::OsString {
    output_name
        .map(|output_name| {
            let name_with_extension = file_path
                .extension()
                .map(|ext| {
                    let file_str = file_path.file_name().unwrap().to_string_lossy();
                    if file_str.ends_with("appdata.xml") || file_str.ends_with("metainfo.xml") {
                        let base_name = if file_str.ends_with("appdata.xml") {
                            "appdata"
                        } else {
                            "metainfo"
                        };
                        format!(
                            "{}.{}.{}",
                            output_name.to_string_lossy(),
                            base_name,
                            ext.to_string_lossy()
                        )
                    } else {
                        format!(
                            "{}.{}",
                            output_name.to_string_lossy(),
                            ext.to_string_lossy()
                        )
                    }
                })
                .unwrap_or_else(|| file_path.file_name().unwrap().to_string_lossy().to_string());

            std::ffi::OsString::from(name_with_extension)
        })
        .unwrap_or_else(|| file_path.file_name().unwrap().to_os_string())
}
