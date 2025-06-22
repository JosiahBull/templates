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

// #[cfg(test)]
// mod tests {
//     use super::*;
//     use clap::Parser;

//     #[test]
//     fn test_new_subcommand() {
//         let args = Args::try_parse_from([
//             "my-cli",
//             "new",
//             "my-project",
//             "-o",
//             "/tmp/my-project",
//             "-c",
//             "test-template",
//         ])
//         .unwrap();

//         match args.command {
//             Action::New(new_cmd) => {
//                 assert_eq!(new_cmd.name, "my-project");
//                 assert_eq!(new_cmd.output, PathBuf::from("/tmp/my-project"));
//                 assert_eq!(new_cmd.components, vec!["test-template"]);
//             }
//             _ => panic!("Expected New subcommand"),
//         }
//     }

//     #[test]
//     fn test_new_subcommand_default_output() {
//         let args =
//             Args::try_parse_from(["my-cli", "new", "my-project", "-c", "test-template"]).unwrap();

//         match args.command {
//             Action::New(new_cmd) => {
//                 assert_eq!(new_cmd.name, "my-project");
//                 assert_eq!(new_cmd.output, std::env::current_dir().unwrap());
//                 assert_eq!(new_cmd.components, vec!["test-template"]);
//             }
//             _ => panic!("Expected New subcommand"),
//         }
//     }

//     #[test]
//     fn test_new_subcommand_invalid_component() {
//         let result =
//             Args::try_parse_from(["my-cli", "new", "my-project", "-c", "invalid-component"]);
//         assert!(result.is_err());
//     }

//     #[test]
//     fn test_update_subcommand() {
//         let args = Args::try_parse_from([
//             "my-cli",
//             "update",
//             "-c",
//             "component1",
//             "component2",
//             "--force",
//             "--remove",
//         ])
//         .unwrap();

//         match args.command {
//             Action::Update(update_cmd) => {
//                 assert!(update_cmd.force);
//                 assert!(update_cmd.remove);
//                 assert_eq!(update_cmd.components, vec!["component1", "component2"]);
//             }
//             _ => panic!("Expected Update subcommand"),
//         }
//     }

//     #[test]
//     fn test_run_subcommand() {
//         let args = Args::try_parse_from(["my-cli", "run", "my-script", "arg1", "arg2"]).unwrap();

//         match args.command {
//             Action::Run(run_cmd) => {
//                 assert_eq!(run_cmd.script, "my-script");
//                 assert_eq!(run_cmd.args, vec!["arg1", "arg2"]);
//             }
//             _ => panic!("Expected Run subcommand"),
//         }
//     }

//     #[test]
//     fn test_run_subcommand_no_args() {
//         let args = Args::try_parse_from(["my-cli", "run", "my-script"]).unwrap();

//         match args.command {
//             Action::Run(run_cmd) => {
//                 assert_eq!(run_cmd.script, "my-script");
//                 assert!(run_cmd.args.is_empty());
//             }
//             _ => panic!("Expected Run subcommand"),
//         }
//     }
// }
