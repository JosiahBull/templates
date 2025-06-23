use std::path::PathBuf;

use anyhow::Context as _;

pub fn run(root_dir: PathBuf, script: String, args: Vec<String>) -> anyhow::Result<()> {
    let excutable_path = root_dir.join("scripts").join(script);

    anyhow::ensure!(
        excutable_path.is_file(),
        "Cannot find script: {}",
        excutable_path
            .canonicalize()
            .map(|x| x.display().to_string())
            .unwrap_or(excutable_path.display().to_string())
    );

    // XXX: check if file is executable.
    // excutable_path.metadata().unwrap().permissions().mode()

    let mut process = std::process::Command::new(excutable_path)
        .args(args)
        .current_dir(root_dir)
        .stdin(std::process::Stdio::inherit())
        .stdout(std::process::Stdio::inherit())
        .stderr(std::process::Stdio::inherit())
        .spawn()
        .context("Failed to start child process")?;

    let exit_code = process.wait().context("failed to wait for child process")?;
    anyhow::ensure!(exit_code.success(), "Failed to execute script.");
    Ok(())
}

/// Try to get the current git root, falling back to the current working directory otherwise.
pub fn git_root_with_fallback() -> PathBuf {
    let default = std::env::current_dir().expect("the current working directory to exist");
    let output = std::process::Command::new("git")
        .arg("rev-parse")
        .arg("--show-toplevel")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .current_dir(&default)
        .output();

    match output {
        Ok(output) => {
            if !output.stderr.is_empty() || !output.status.success() {
                return default;
            }
            let path = String::from_utf8(output.stdout).unwrap();
            let path = path.split('\n').next().unwrap();
            PathBuf::from(path)
        }
        Err(_e) => default,
    }
}
