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
use minilate::Context;
use minilate::MinilateInterface;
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

    // For some variables we support overrides from other sources.
    if variable_name == "email" {
        if let Some(email) = get_git_email()? {
            validator(&email)?;
            return Ok(Some(email));
        }
    }
    if variable_name == "name" {
        if let Some(name) = get_git_name()? {
            validator(&name)?;
            return Ok(Some(name));
        }
    }
    if variable_name == "year" {
        let year = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|_| anyhow::anyhow!("Failed to get current time"))?
            .as_secs()
            / 31_536_000
            + 1970; // Roughly seconds in a year + 1970
        let year = year.to_string();
        validator(&year)?;
        return Ok(Some(year));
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

/// Try to load in the email property from git config.
fn get_git_email() -> anyhow::Result<Option<String>> {
    let output = std::process::Command::new("git")
        .arg("config")
        .arg("--get")
        .arg("user.email")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .output()
        .context("Failed to run git config command")?;

    if !output.stderr.is_empty() || !output.status.success() {
        return Ok(None);
    }

    let email = String::from_utf8(output.stdout)
        .context("Failed to parse git user email")?
        .trim()
        .to_string();

    Ok(Some(email))
}

/// Try to load in the name property from git config.
fn get_git_name() -> anyhow::Result<Option<String>> {
    let output = std::process::Command::new("git")
        .arg("config")
        .arg("--get")
        .arg("user.name")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .output()
        .context("Failed to run git config command")?;

    if !output.stderr.is_empty() || !output.status.success() {
        return Ok(None);
    }

    let name = String::from_utf8(output.stdout)
        .context("Failed to parse git user name")?
        .trim()
        .to_string();

    Ok(Some(name))
}

// Command Functions

fn new(target_dir: PathBuf, template_slugs: Vec<String>) -> anyhow::Result<()> {
    // If target directory exists and is non-empty fast-fail.
    if target_dir.exists() {
        if !target_dir.is_dir() {
            anyhow::bail!(
                "Target directory `{}` already exists and is not a directory.",
                target_dir.display()
            );
        }

        if target_dir
            .read_dir()
            .map(|x| x.count())
            .context("Failed to read target directory")?
            > 0
        {
            anyhow::bail!(
                "Target directory `{}` already exists and is not empty.",
                target_dir.display()
            );
        }
    }

    let mut engine = minilate::MinilateEngine::new();
    let mut other_files_to_render = Vec::new();
    let mut to_render = Vec::new();

    // Build up the full list of templates
    for slug in template_slugs {
        for file in TemplateFiles::files_for_slug(&slug) {
            let path = file
                .path()
                .to_path_buf()
                .iter()
                .skip(1)
                .collect::<PathBuf>();
            if path
                .extension()
                .and_then(OsStr::to_str)
                .map(|x| x == "tmpl")
                .unwrap_or(false)
            {
                let template = file
                    .contents_utf8()
                    .expect("file contents not utf-8, checked statically.");
                let file_name: String = path
                    .file_name()
                    .and_then(OsStr::to_str)
                    .expect("file name to be valid utf-8, checked statically.")
                    .to_owned();
                to_render.push(file_name.clone());
                engine
                    .add_template(file_name, template)
                    .expect("template is valid and non-duplicate - checked statically.")
            } else {
                other_files_to_render.push(file);
            }
        }
    }

    // Gather all required context...
    let mut context = Context::new();
    for template_name in to_render.iter() {
        loop {
            let missing_entries = engine.context(template_name, &context);
            if missing_entries.is_empty() {
                break;
            }
            missing_entries.into_iter().for_each(|(key, _type)| {
                let value = request_context_variable(&key, |_| Ok(()))
                    .expect("Failed to request context variable");
                if let Some(data) = value {
                    context.insert(key, _type.with_data(data));
                }
            });
        }
    }

    // Render everything to the target!
    std::fs::create_dir_all(&target_dir).context("Failed to create target directory")?;

    // Start with template files...
    for template_name in to_render {
        // Get the relative path of the input file.
        // TODO(@JO): fix this.
        let relative_path = PathBuf::from(&template_name);

        // Render the template
        let rendered_output = engine
            .render(template_name, Some(&context))
            .context("Failed to render template")?;

        // Write the rendered output to the target directory
        let target_path = target_dir.join(relative_path);
        std::fs::create_dir_all(target_path.parent().unwrap())
            .context("Failed to create target directory for template")?;
        std::fs::write(&target_path, rendered_output)
            .context("Failed to write rendered template to target directory")?;
    }

    // Everything else...
    for file in other_files_to_render {
        let relative_path = file
            .path()
            .to_path_buf()
            .iter()
            .skip(1)
            .collect::<PathBuf>();
        let target_path = target_dir.join(relative_path);
        std::fs::create_dir_all(target_path.parent().unwrap())
            .context("Failed to create target directory for non-template file")?;
        std::fs::write(&target_path, file.contents())
            .context("Failed to write non-template file to target directory")?;
    }

    Ok(())
}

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

    match args.command {
        cli::Action::New(cli::SubCommandNew {
            output,
            components,
            name,
        }) => {
            new(output, components)?;
        }
        cli::Action::Update(sub_command_update) => unimplemented!(),
        cli::Action::Run(cli::SubCommandRun { script, args }) => {
            let cwd = git_root_with_fallback();
            run(cwd, script, args)?;
        }
    }

    Ok(())
}
