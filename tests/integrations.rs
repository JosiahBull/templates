//! As described in the [README.md](./tests/README.md) file.

mod fixtures;
use std::process::Command;

use fixtures::BuiltBinary;

use crate::fixtures::{snapshot, TemporaryDirectory};

#[test]
fn snapshot_help_message() {
    let mut bin = BuiltBinary::new();
    bin.build();

    let output = Command::new(bin.get_path()).arg("--help").output().unwrap();

    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(stderr, "");
    let stdout = String::from_utf8(output.stdout).unwrap();
    insta::assert_snapshot!(stdout);
    assert!(output.status.success(), "Process exited properly.");
}

#[test]
fn test_create_project_with_just_mit_license() {
    let mut bin = BuiltBinary::new();
    bin.build();

    let tmp_dir = TemporaryDirectory::new();
    let output = Command::new(bin.get_path())
        .current_dir(tmp_dir.as_path())
        .env_clear()
        .env("PROJECT__VARIABLE__YEAR", "2025")
        .env("PROJECT__VARIABLE__NAME", "MITOnlyProject")
        .args([
            "new",
            "MITOnlyProject",
            "--components",
            "mit",
            "--output",
            tmp_dir.as_path().to_str().unwrap(),
        ])
        .output()
        .unwrap();

    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(stderr, "");
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(stdout, "");
    assert!(output.status.success(), "Process exited properly.");

    snapshot(
        "test_create_project_with_just_mit_license",
        tmp_dir.as_path(),
    );
}
