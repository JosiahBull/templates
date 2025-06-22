mod cli;
mod templates;

use std::collections::HashMap;
use std::ffi::OsStr;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use anyhow::Context as _;
use clap::{builder::ValueParser, Parser, ValueEnum};
use include_directory::include_directory;
use include_directory::Dir;
use templates::TemplateFiles;

// Helper functions

fn request_context_variable<F>(variable_name: &str, validator: F) -> anyhow::Result<Option<String>>
where
    F: FnOnce(&str) -> anyhow::Result<()>,
{
    // First try to read the variable from the environment:
    let key = format!("PROJECT__VARIABLE__{}", variable_name.to_uppercase());
    if let Ok(value) = std::env::var(key) {
        validator(&value)?;
        return Ok(Some(value));
    }

    // Fallback to requesting the variable manually:
    print!("Please provide {variable_name}: ");
    std::io::stdout().flush()?;
    let mut buf = String::new();
    let bytes_read = std::io::stdin()
        .read_line(&mut buf)
        .context("unable to read response from user")?;
    if bytes_read == 0 {
        return Ok(None);
    }
    validator(&buf)?;

    Ok(Some(buf))
}

/// Try to get the current git root, falling back to the current working directory otherwise.
fn git_root_with_fallback() -> PathBuf {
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

// Command Functions

// fn new(
//     root_dir: PathBuf,
//     template_slugs: Vec<String>,
//     engine: &mut templates::TemplatingEngine,
// ) -> anyhow::Result<()> {
//     // Build up the full list of templates
//     for slug in template_slugs {
//         for file in TemplateFiles::files_for_slug(&slug) {
//             let path = file
//                 .path()
//                 .to_path_buf()
//                 .iter()
//                 .skip(1)
//                 .collect::<PathBuf>();
//             let template = file.contents_utf8().expect("file contents not utf-8");

//             engine.add_template(path, template);
//         }
//     }

//     // Iteratively apply context into the engine as required.
//     let mut context = HashMap::new();
//     loop {
//         let missing_inputs = engine.get_missing_properties(&context);
//         for input in missing_inputs {
//             loop {
//                 match request_context_variable(&input, |_| Ok(()))? {
//                     Some(value) => {
//                         context.insert(input, templates::ContextValue::Text(value));
//                         break;
//                     }
//                     None => continue,
//                 }
//             }
//         }
//         break;
//     }

//     // Render it all out, bbg.
//     engine
//         .render_all_to_path(root_dir, &context)
//         .context("failed to render to output")?;

//     Ok(())
// }

fn update() {}

fn run(root_dir: PathBuf, script: String, args: Vec<String>) -> anyhow::Result<()> {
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

// Main entrypoint

fn main() -> anyhow::Result<()> {
    let args = cli::Args::parse();
    // let mut templating_engine = templates::TemplatingEngine::new();

    match args.command {
        cli::Action::New(cli::SubCommandNew {
            output,
            components,
            name,
        }) => {
            // let cwd = git_root_with_fallback();
            // new(output, components, &mut templating_engine)?;
        }
        cli::Action::Update(sub_command_update) => todo!(),
        cli::Action::Run(cli::SubCommandRun { script, args }) => {
            let cwd = git_root_with_fallback();
            run(cwd, script, args)?;
        }
    }

    Ok(())
}
