use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

fn folder_path(path: &Path) -> io::Result<PathBuf> {
    let path = std::path::absolute(path)?;
    if !path.metadata()?.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::NotADirectory,
            "Expected a directory",
        ));
    }
    Ok(path)
}

#[cfg(target_os = "windows")]
fn folder_command() -> io::Result<Command> {
    let root = std::env::var_os("SystemRoot")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "SystemRoot unavailable"))?;
    Ok(Command::new(root.join("explorer.exe")))
}

#[cfg(target_os = "linux")]
fn folder_command() -> io::Result<Command> {
    Ok(Command::new("xdg-open"))
}

#[cfg(target_os = "macos")]
fn folder_command() -> io::Result<Command> {
    Ok(Command::new("/usr/bin/open"))
}

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
fn folder_command() -> io::Result<Command> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "Native folder opening is unsupported on this target",
    ))
}

pub fn open_folder(path: impl AsRef<Path>) -> io::Result<()> {
    let path = folder_path(path.as_ref())?;
    let mut child = folder_command()?.arg(path).spawn()?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_and_absolutizes_existing_directory() {
        let path = folder_path(Path::new(".")).unwrap();
        assert!(path.is_absolute());
        assert!(path.is_dir());
    }

    #[test]
    fn rejects_regular_file() {
        let path = std::env::current_exe().unwrap();
        assert_eq!(
            folder_path(&path).unwrap_err().kind(),
            io::ErrorKind::NotADirectory
        );
    }

    #[test]
    fn rejects_missing_directory() {
        let child = std::env::current_exe().unwrap().join("missing");
        assert!(folder_path(&child).is_err());
    }
}
