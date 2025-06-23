mod cli;
mod commands;
mod templates;

use std::path::PathBuf;

use clap::Parser;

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

fn main() -> anyhow::Result<()> {
    let args = cli::Args::parse();

    match args.command {
        cli::Action::New(cli::SubCommandNew { output, components }) => {
            commands::new(output, components)?;
        }
        cli::Action::Update(_) => {
            unimplemented!("The 'update' command is not yet implemented.");
        }
        cli::Action::Run(cli::SubCommandRun { script, args }) => {
            let cwd = git_root_with_fallback();
            commands::run(cwd, script, args)?;
        }
    }

    Ok(())
}
