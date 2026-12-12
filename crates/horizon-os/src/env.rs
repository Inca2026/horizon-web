//! The process's folders and arguments. The browser has neither a working
//! directory nor an executable: the virtual filesystem's root stands in for
//! both, and the page hands the arguments to `horizon_start`.

#[cfg(not(horizon_browser))]
pub use std::env::{args, current_dir, current_exe, set_current_dir, temp_dir};
#[cfg(not(horizon_browser))]
pub use std::path::absolute;

/// The arguments the page started the game with, after a program name as
/// std's `args` has.
#[cfg(horizon_browser)]
pub fn args() -> std::vec::IntoIter<String> {
    let mut args = vec!["horizon-client".to_string()];
    args.extend(crate::web::args());
    args.into_iter()
}

/// The game's folder: the virtual filesystem's root.
#[cfg(horizon_browser)]
pub fn current_dir() -> std::io::Result<std::path::PathBuf> {
    Ok(std::path::PathBuf::from("/"))
}

/// A program file in the root, so its parent is the game's folder.
#[cfg(horizon_browser)]
pub fn current_exe() -> std::io::Result<std::path::PathBuf> {
    Ok(std::path::PathBuf::from("/horizon-client"))
}

/// Scratch files: a folder of the virtual filesystem.
#[cfg(horizon_browser)]
pub fn temp_dir() -> std::path::PathBuf {
    std::path::PathBuf::from("/tmp")
}

/// `std::path::absolute`, which the browser does not have: a relative path
/// is under the virtual filesystem's root.
#[cfg(horizon_browser)]
pub fn absolute(path: impl AsRef<std::path::Path>) -> std::io::Result<std::path::PathBuf> {
    Ok(std::path::Path::new("/").join(path))
}

/// `std::env::set_current_dir`: the browser's working directory is always the virtual
/// filesystem's root, so that is the one folder it can be set to.
#[cfg(horizon_browser)]
pub fn set_current_dir(path: impl AsRef<std::path::Path>) -> std::io::Result<()> {
    let path = absolute(path)?;
    if path.components().eq(std::path::Path::new("/").components()) {
        Ok(())
    } else {
        Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "the browser's game folder is the root of its files",
        ))
    }
}
