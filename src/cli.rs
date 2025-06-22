use std::path::PathBuf;

use clap::{
    builder::{EnumValueParser, PossibleValuesParser, ValueParser},
    Arg, Parser,
};
use clap_derive::Subcommand;

use crate::templates::TemplateFiles;

#[derive(Debug, Parser)]
#[command(version, about)]
pub struct Args {
    // #[command(flatten)]
    #[command(subcommand)]
    pub command: Action,
}

#[derive(Debug, Subcommand)]
pub enum Action {
    New(SubCommandNew),
    Update(SubCommandUpdate),
    Run(SubCommandRun),
}

#[derive(Debug, Parser)]
pub struct SubCommandNew {
    /// The name of the project.
    pub name: String,

    /// The target directory for the new project
    #[arg(long, short, default_value = std::env::current_dir().unwrap().to_string_lossy().to_string())]
    pub output: PathBuf,

    /// Select which templates you'd like to combine for the output directory.
    #[arg(short, long, num_args = 1.., value_parser = PossibleValuesParser::new(TemplateFiles::get_all_slugs()))]
    pub components: Vec<String>,
    // /// Named Flags are pairs of indicators for the components.
    // extra_flags: Vec<String>,
}

#[derive(Debug, Parser)]
pub struct SubCommandUpdate {
    /// Invert the component selection and interactively remove compoents instead.
    #[arg(short, long, default_value_t = false)]
    pub remove: bool,
    /// Forcibly perform an action even if it may overwrite existing files.
    #[arg(long, default_value_t = false)]
    pub force: bool,
    /// Select which templates you'd like to combine to an output.
    #[arg(short, long, num_args = 1..)]
    pub components: Vec<String>,
}

#[derive(Debug, Parser)]
pub struct SubCommandRun {
    #[arg(num_args = 1)]
    pub script: String,

    #[arg(num_args = 0..)]
    pub args: Vec<String>,
}
