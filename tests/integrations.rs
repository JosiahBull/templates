//! As described in the [README.md](./tests/README.md) file.

mod fixtures;
use std::{
    io::{Read, Write},
    process::Command,
    thread::spawn,
};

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
fn test_create_project_with_just_mit_license_env_vars() {
    let mut bin = BuiltBinary::new();
    bin.build();

    let tmp_dir = TemporaryDirectory::new();
    let output = Command::new(bin.get_path())
        .current_dir(tmp_dir.as_path())
        .env_clear()
        .env("PROJECT__VARIABLE__YEAR", "2025")
        .env("PROJECT__VARIABLE__NAME", "MITOnlyProject")
        // TODO (@JO): this env parsing is wrong...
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
        "test_create_project_with_just_mit_license_env_vars",
        tmp_dir.as_path(),
    );
}

#[test]
fn test_create_project_with_just_mit_license_git_config() {
    let mut bin = BuiltBinary::new();
    bin.build();

    let tmp_dir = TemporaryDirectory::new();
    let output = Command::new(bin.get_path())
        .current_dir(tmp_dir.as_path())
        .env_clear()
        // TODO (@JO): We should create/teardown the gitconfig as a fixture.
        .env("HOME", "/Users/josiahbull")
        // TODO (@JO): these args are wrong...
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
        "test_create_project_with_just_mit_license_git_config",
        tmp_dir.as_path(),
    );
}

#[test]
fn test_create_project_with_just_mit_license_ask_response() {
    const OUTPUT_STREAM_BUFFER_LIMIT_BYTES: usize = 1024 * 1024; // 1 MB
    let mut bin = BuiltBinary::new();
    bin.build();

    let tmp_dir = TemporaryDirectory::new();
    let mut proc = Command::new(bin.get_path())
        .current_dir(tmp_dir.as_path())
        .env_clear()
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        // TODO (@JO): these args are wrong...
        .args([
            "new",
            "MITOnlyProject",
            "--components",
            "mit",
            "--output",
            tmp_dir.as_path().to_str().unwrap(),
        ])
        .spawn()
        .unwrap();

    // Grab handles to read/write the result.
    let stdout_handle = proc.stdout.take();
    let stdout_handle = spawn(move || {
        let mut stdout_complete = Vec::new();
        let mut buff = [0_u8; 256];
        if let Some(mut stream) = stdout_handle {
            loop {
                let bytes_read = stream.read(&mut buff).unwrap();
                if bytes_read == 0 {
                    break;
                }
                stdout_complete.extend_from_slice(&buff[0..bytes_read]);

                if stdout_complete.len() > OUTPUT_STREAM_BUFFER_LIMIT_BYTES {
                    panic!(
                        "Length of output stream exceeded limit of {} bytes.",
                        OUTPUT_STREAM_BUFFER_LIMIT_BYTES
                    );
                }
            }
        }
        let stdout_complete: String = String::from_utf8_lossy(&stdout_complete).into_owned();
        stdout_complete
    });
    let stderr_handle = proc.stderr.take();
    let stderr_handle = spawn(move || {
        let mut stderr_complete = Vec::new();
        let mut buff = [0_u8; 256];
        if let Some(mut stream) = stderr_handle {
            loop {
                let bytes_read = stream.read(&mut buff).unwrap();
                if bytes_read == 0 {
                    break;
                }
                stderr_complete.extend_from_slice(&buff[0..bytes_read]);

                if stderr_complete.len() > OUTPUT_STREAM_BUFFER_LIMIT_BYTES {
                    panic!(
                        "Length of output stream exceeded limit of {} bytes.",
                        OUTPUT_STREAM_BUFFER_LIMIT_BYTES
                    );
                }
            }
        }
        let stderr_complete: String = String::from_utf8_lossy(&stderr_complete).into_owned();
        stderr_complete
    });

    // Grab handle to stdin to write the response.
    let mut stdin_handle = proc.stdin.take().expect("Failed to open stdin");
    write!(stdin_handle, "Josiah Bull\n").unwrap();
    drop(stdin_handle);

    // Wait for the process to finish.
    let output = proc.wait().unwrap();
    let stdout = stdout_handle.join().unwrap();
    let stderr = stderr_handle.join().unwrap();

    assert_eq!(output.code(), Some(0), "Process exited properly.");
    assert_eq!(stderr, "");
    assert_eq!(stdout, "Please provide name: ");

    snapshot(
        "test_create_project_with_just_mit_license_ask_response",
        tmp_dir.as_path(),
    );
}
