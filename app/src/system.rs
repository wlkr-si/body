use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};

pub use std::os::unix::net::UnixStream as Line;

pub fn private_folder(path: &Path) -> bool {
    std::fs::DirBuilder::new().recursive(true).mode(0o700).create(path).is_ok()
}

pub fn command(window: &Path) -> Option<PathBuf> {
    let folder = window.parent()?;
    Some(if cfg!(target_os = "macos") { folder.parent()?.join("Helpers/body") } else { folder.join("body") })
}

pub fn figure(lit: usize) -> String {
    if cfg!(target_os = "linux") { format!("si.wlkr.body-{lit}-symbolic") } else { String::new() }
}
