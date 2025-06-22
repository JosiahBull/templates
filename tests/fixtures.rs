use libc::c_int;
use std::{
    collections::HashMap,
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread::spawn,
};

/// Get a handle to the location on the filesystem where temporary files are
/// stored for this operating system.
///
/// # Panics
///
/// If operating system is not configured or if temporary directory does not
/// exist.
fn get_temp_dir_for_os() -> PathBuf {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        let path = PathBuf::from("/tmp");
        assert!(path.exists() && path.is_dir());
        return path;
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    compile_error!("Missing tmp dir directory for this operating system.");
}

/// Generate a string of random chars of the specified length by calling into `libc::getentropy`
/// under the hood.
///
/// A superior choice would be to use rand crate, but didn't have internet when I wrote this.
fn get_random_chars(len: usize) -> String {
    if len == 0 {
        return String::new();
    }

    const BUF_SIZE: usize = 128; // Must be <= 256
    const ALPHABET: [char; 62] = [
        'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'p', 'q', 'r',
        's', 't', 'u', 'v', 'w', 'x', 'y', 'z', 'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J',
        'K', 'L', 'M', 'N', 'O', 'P', 'Q', 'R', 'S', 'T', 'U', 'V', 'W', 'X', 'Y', 'Z', '0', '1',
        '2', '3', '4', '5', '6', '7', '8', '9',
    ];

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        let mut output = String::new();
        let mut buf = [0_u8; BUF_SIZE];
        'outer: loop {
            let ptr: *mut libc::c_void = buf.as_mut_ptr() as *mut libc::c_void;
            let error_code: c_int = unsafe { libc::getentropy(ptr, len.min(BUF_SIZE)) };
            assert_eq!(error_code, 0); // All is well, -1 returned on error.
            for byte in buf {
                output.push(ALPHABET[byte as usize % ALPHABET.len()]);
                if output.len() == len {
                    break 'outer;
                }
            }
        }
        return output;
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    compile_error!("Missing rand source for this operating system.");
}

pub struct TemporaryDirectory {
    dir: PathBuf,
}

impl TemporaryDirectory {
    pub fn new() -> Self {
        let parent = get_temp_dir_for_os();
        let name = get_random_chars(8);

        let dir = parent.join(name);
        std::fs::create_dir(&dir).unwrap();

        Self { dir }
    }
}

impl std::ops::Deref for TemporaryDirectory {
    type Target = PathBuf;

    fn deref(&self) -> &Self::Target {
        &self.dir
    }
}

impl Drop for TemporaryDirectory {
    fn drop(&mut self) {
        // let _ = std::fs::remove_dir_all(&self.dir); // Ignore removal error.
    }
}

fn get_temporary_directory() -> TemporaryDirectory {
    TemporaryDirectory::new()
}

/// A testing utility for validating a CLI utility by compiling it an executing
/// with various sets of arguments.
pub struct BuiltBinary;

impl BuiltBinary {
    pub fn new() -> Self {
        Self {}
    }

    pub fn get_path(&self) -> PathBuf {
        let package_name = std::env::var("CARGO_PKG_NAME").expect("CARGO_PKG_NAME not set");

        // e.g. /Users/josiahbull/personal/templates/target/debug/build/templates-c0cf7721c6cede89/out
        let out_dir = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR not set"));
        let expected_bin_location = out_dir
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join(package_name);

        expected_bin_location
    }

    /// Attempts to build the binary to run an integration test.
    #[track_caller]
    pub fn build(&mut self) {
        const OUTPUT_STREAM_BUFFER_LIMIT_BYTES: usize = 1024 * 1024; // 1 mb

        let cargo_path = PathBuf::from(std::env::var("CARGO").expect("CARGO not set"));
        let manifest_dir: PathBuf =
            PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set"));
        let expected_bin_location = self.get_path();

        println!(
            "Compiling target with:\nCargo: {}\nManifest Dir: {}\nExpected Bin Location: {}",
            cargo_path.display(),
            manifest_dir.display(),
            expected_bin_location.display()
        );

        if expected_bin_location.exists() {
            println!(
                "Deleting existing binary file at: {}",
                expected_bin_location.display()
            );
            std::fs::remove_file(&expected_bin_location).unwrap();
        }

        // Rebuild the file
        let mut cmd = Command::new(cargo_path);
        cmd.current_dir(manifest_dir)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .args(["build", "--quiet"]);

        let mut proc = cmd.spawn().expect("unable to spawn process");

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

        // Wait for proc to finish.
        let output = proc
            .wait_with_output()
            .expect("process to rejoin successfully without panicking.");
        let stdout = stdout_handle
            .join()
            .expect("stdout to collect successfully.");
        let stderr = stderr_handle
            .join()
            .expect("stderr to collect successfully.");
        if !output.status.success() {
            panic!(
                "Failed to run the cargo build.\nStdout: `{}`\nStderr: `{}`",
                stdout, stderr
            )
        }

        // Ensure that the binary exists.
        assert!(
            expected_bin_location.exists(),
            "Expected Binary should exist."
        );
        assert!(
            expected_bin_location.is_file(),
            "Expected Binary should be file."
        );

        println!(
            "Successfully built binary at: {}",
            expected_bin_location.display()
        );
    }
}

/// Takes two paths which are assumed to exist and will recursively validate them.
fn assert_filesystem_equal<A: AsRef<Path>, B: AsRef<Path>>(expected: A, actual: B) {
    println!(
        "Comparing filesystems.\nExpected: {}\nActual: {}",
        expected.as_ref().display(),
        actual.as_ref().display()
    );

    let expected_base = expected.as_ref();
    let actual_base = actual.as_ref();

    let expected_files: Vec<_> = std::fs::read_dir(&expected)
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    let mut actual_files: HashMap<PathBuf, _> = std::fs::read_dir(&actual)
        .unwrap()
        .map(|x| {
            x.map(|x| {
                let relative_path = x.path().strip_prefix(actual_base).unwrap().to_path_buf();
                (relative_path, x)
            })
        })
        .collect::<Result<_, _>>()
        .unwrap();

    for expected_file in expected_files {
        let expected_relative_path = expected_file
            .path()
            .strip_prefix(expected_base)
            .unwrap()
            .to_path_buf();
        match actual_files.remove(&expected_relative_path) {
            Some(actual_file) => {
                // Ensure both are same type.
                let expected_file_type = expected_file.file_type().unwrap();
                let actual_file_type = actual_file.file_type().unwrap();
                assert_eq!(
                    expected_file_type, actual_file_type,
                    "Expected file types to be the same!"
                );

                if actual_file_type.is_dir() {
                    assert_filesystem_equal(expected_file.path(), actual_file.path());
                }
                if actual_file_type.is_file() {
                    assert_files_equal(expected_file.path(), actual_file.path());
                }
            }
            None => panic!(
                "Expected: `{}` but was missing.",
                expected_file.path().display()
            ),
        }
    }

    if !actual_files.is_empty() {
        panic!(
            "Actual has extra files that we did not expect:\n{}",
            actual_files
                .into_values()
                .enumerate()
                .map(|(i, x)| format!("\t{}:\t{}", i, x.path().display()))
                .collect::<Vec<_>>()
                .join("\n")
        )
    }
}

fn assert_files_equal<A: AsRef<Path>, B: AsRef<Path>>(expected: A, actual: B) {
    println!(
        "Comparing files.\nExpected: {}\nActual: {}",
        expected.as_ref().display(),
        actual.as_ref().display()
    );

    let mut reader_a = std::fs::File::open(expected).unwrap();
    let mut reader_b = std::fs::File::open(actual).unwrap();

    // Ensure permissions are the same.
    let a_permissions = reader_a.metadata().unwrap().permissions();
    let b_permissions = reader_b.metadata().unwrap().permissions();
    assert_eq!(
        a_permissions, b_permissions,
        "Permissions and metadata should be the same."
    );

    let mut buffer_a = [0_u8; 256];
    let mut buffer_b = [0_u8; 256];
    loop {
        let bytes_read_a = reader_a.read(&mut buffer_a).unwrap();
        let bytes_read_b = reader_b.read(&mut buffer_b).unwrap();
        assert_eq!(
            bytes_read_a, bytes_read_b,
            "expected to read same number of bytes into buffers."
        );
        assert_eq!(
            buffer_a[..bytes_read_a],
            buffer_b[..bytes_read_b],
            "expected buffers to always be equal."
        );
        if bytes_read_a == 0 {
            break;
        }
    }
}

fn zip_to_target_directory<Source: AsRef<Path>, Target: AsRef<Path>>(
    source: Source,
    target: Target,
) {
    println!(
        "Zipping directory: \nSource: {}\nTarget: {}",
        source.as_ref().display(),
        target.as_ref().display()
    );

    assert!(
        !std::fs::exists(&target).unwrap(),
        "Target directory already exists: {}",
        target.as_ref().display()
    );
    assert!(
        std::fs::exists(&source).unwrap(),
        "Source directory must exist: {}",
        source.as_ref().display()
    );
    assert_eq!(
        target.as_ref().extension().unwrap(),
        "zip",
        "Path should end with .zip, got: {}",
        target.as_ref().extension().unwrap().display()
    );

    // Change to the parent directory of source so we only zip the contents
    let source_parent = source.as_ref().parent().unwrap();
    let source_name = source.as_ref().file_name().unwrap();

    let output = std::process::Command::new("zip")
        .args([
            "-r",  // recurse into directories
            "-qq", // quiet
            "-T",  // Validate integrity when done.
            "-9",  // maximum compression - good for storing snapshots in git.
            "-y",  // maintain symbolic links correctly.
        ])
        .arg(target.as_ref())
        .arg(source_name)
        .current_dir(source_parent)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "Failed to create zip file.\nStdout: {}\nStderr: {}",
        stdout,
        stderr
    );
}

fn unzip_to_target_directory<Source: AsRef<Path>, Target: AsRef<Path>>(
    source: Source,
    target: Target,
) {
    println!(
        "Unzipping directory: \nSource: {}\nTarget: {}",
        source.as_ref().display(),
        target.as_ref().display()
    );

    // Ensure source exists and is .zip file.
    assert!(
        std::fs::exists(&source).unwrap(),
        "Source directory shoudl exist: {}",
        source.as_ref().display()
    );

    // Ensure target exists and is empty dir.
    assert!(
        std::fs::exists(&target).unwrap(),
        "Target location should exist at {}",
        target.as_ref().display()
    );
    let target_file = std::fs::File::open(&target).unwrap();
    let metadata = target_file.metadata().unwrap();
    assert!(
        metadata.is_dir(),
        "Target location should be directory: {}",
        target.as_ref().display()
    );
    assert_eq!(
        std::fs::read_dir(&target).unwrap().count(),
        0,
        "Target directory should be empty: {}",
        target.as_ref().display()
    );

    // Invoke execution.
    let output = Command::new("unzip")
        .args([
            "-qq", // quiet
            "-n",  // never overwrite - validated by check.
            "-K",  // set all permissions the same.
            "-j",  // junk paths - extract files to target directory without subdirectories
                   // "-C", // Restore UID/GID info.
        ])
        .arg(source.as_ref())
        .arg("-d") // Set the target directory.
        .arg(target.as_ref())
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "Failed to create zip file.\nStdout: {}\nStderr: {}",
        stdout,
        stderr
    );
}

/// Validate a filesystem snapshot.
#[track_caller]
pub fn snapshot<T: AsRef<Path>>(name: &'static str, actual: T) {
    let manifest_dir: PathBuf =
        PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set"));
    let mut path_to_snapshot = manifest_dir.join("tests/snapshots").join(name);
    path_to_snapshot.set_extension("zip");
    let do_override = !path_to_snapshot.exists() || std::env::var_os("UPDATE_SNAPSHOTS").is_some();

    if do_override {
        // Cleanup if required.
        if path_to_snapshot.exists() {
            let _ = std::fs::remove_file(&path_to_snapshot);
        }

        // Zip up the actual directory.
        zip_to_target_directory(actual, path_to_snapshot);
    } else {
        let temporary_dir = TemporaryDirectory::new();
        unzip_to_target_directory(path_to_snapshot, temporary_dir.as_path());
        assert_filesystem_equal(temporary_dir.as_path(), actual.as_ref());
    }
}
