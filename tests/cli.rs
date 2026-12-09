//! AAA integration tests for the dpkg-buildtree port.

use std::path::{Path, PathBuf};
use std::process::Command;

fn bin() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("target/debug/dpkg-buildtree")
}

struct Fixture {
    dir: PathBuf,
}

impl Fixture {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("sbt-{}-{}", name, std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("debian/tmp/sub")).unwrap();
        Self { dir }
    }

    fn touch(&self, rel: &str) {
        std::fs::write(self.dir.join(rel), b"").unwrap();
    }

    fn build_tree(&self) {
        self.touch("debian/control");
        self.touch("debian/files");
        self.touch("debian/files.new");
        self.touch("debian/substvars");
        self.touch("debian/substvars.new");
        self.touch("debian/tmp/sub/x");
    }

    fn run(&self, args: &[&str]) -> (String, String, i32) {
        let out = Command::new(bin())
            .args(args)
            .current_dir(&self.dir)
            .output()
            .unwrap();
        (
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
            out.status.code().unwrap_or(-1),
        )
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

#[test]
fn help_prints_usage() {
    // Arrange
    let f = Fixture::new("help");
    // Act
    let (out, err, rc) = f.run(&["--help"]);
    // Assert
    assert_eq!(rc, 0);
    assert!(out.starts_with("Usage: dpkg-buildtree [<command>]"));
    assert!(out.contains("  clean              clean dpkg generated artifacts"));
    assert!(err.is_empty());
}

#[test]
fn version_prints_debian_string() {
    // Arrange
    let f = Fixture::new("ver");
    // Act
    let (out, err, rc) = f.run(&["--version"]);
    // Assert
    assert_eq!(rc, 0);
    assert!(out.starts_with("Debian dpkg-buildtree version 1.22.6."));
    assert!(out.contains("There is NO warranty."));
    assert!(err.is_empty());
}

#[test]
fn no_args_is_usage_error() {
    // Arrange
    let f = Fixture::new("noargs");
    // Act
    let (_, err, rc) = f.run(&[]);
    // Assert
    assert_eq!(rc, 2);
    assert!(err.contains("dpkg-buildtree: error: missing action"));
    assert!(err.contains("Use --help for program usage information."));
}

#[test]
fn unknown_option_is_usage_error() {
    // Arrange
    let f = Fixture::new("bogus");
    // Act
    let (_, err, rc) = f.run(&["bogus"]);
    // Assert
    assert_eq!(rc, 2);
    assert!(err.contains("dpkg-buildtree: error: unknown option 'bogus'"));
}

#[test]
fn two_commands_warns_and_fails() {
    // Arrange
    let f = Fixture::new("twoclean");
    // Act
    let (_, err, rc) = f.run(&["clean", "clean"]);
    // Assert
    assert_eq!(rc, 2);
    assert!(err.contains("Use of uninitialized value $args[0] in sprintf"));
    assert!(err.contains("two commands specified:  and clean"));
}

#[test]
fn clean_without_control_is_silent() {
    // Arrange
    let f = Fixture::new("nocontrol");
    std::fs::create_dir_all(f.dir.join("debian/tmp")).unwrap();
    std::fs::write(f.dir.join("debian/tmp/x"), b"").unwrap();
    // Act
    let (out, err, rc) = f.run(&["clean"]);
    // Assert
    assert_eq!(rc, 0);
    assert!(out.is_empty());
    assert!(err.is_empty());
    assert!(f.dir.join("debian/tmp/x").exists());
}

#[test]
fn clean_removes_dpkg_artifacts() {
    // Arrange
    let f = Fixture::new("clean");
    f.build_tree();
    // Act
    let (_, err, rc) = f.run(&["clean"]);
    // Assert
    assert_eq!(rc, 0);
    assert!(err.is_empty());
    assert!(f.dir.join("debian/control").exists());
    for gone in [
        "debian/files",
        "debian/files.new",
        "debian/substvars",
        "debian/substvars.new",
        "debian/tmp",
    ] {
        assert!(!f.dir.join(gone).exists(), "{gone} should be removed");
    }
}

#[test]
fn clean_ignores_unlink_failures() {
    // Arrange — debian/files is a directory: unlink fails, tool continues.
    let f = Fixture::new("filedir");
    f.build_tree();
    std::fs::remove_file(f.dir.join("debian/files")).unwrap();
    std::fs::create_dir(f.dir.join("debian/files")).unwrap();
    // Act
    let (_, err, rc) = f.run(&["clean"]);
    // Assert
    assert_eq!(rc, 0);
    assert!(err.is_empty());
    assert!(f.dir.join("debian/files").is_dir());
    assert!(!f.dir.join("debian/tmp").exists());
}
