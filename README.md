# Project

A small templating & scripting manager to make creating & maintaining packages easier.

Features:
<!-- TODO @(JO): add exact binary measurement sizes here. -->
- Tiny binary size - fully offline capable (no reading from git, etc).
- Minamalist templating system, designed to be ultrafast and durable.
- Composable and overwritable templates with automatic upgrades.

## Usage
```sh
project --help

# Starting a new project
project new --components rust mit docker workspace --name NewProject

# Updating a project with new components.
# Grab the latest version of files
project update
# Add new component
project update --components gpl # maybe with a --force when overrides happen...?
# Remove an existing component
project update --remove --components gpl

# Scripts in a project.
project run list # show available scripts, equivalent to project run --help or project run help
project run lint 
project run build
```

## Adding a New Template

1. Create a new directory in `/templates` name

### Variables & Templating

The builtin templating system supports the following syntax:



Builtin:
- All slugs are available, via `slug_<name>`, e.g. if you want to enable a feature in your template
whenever it's being used as part of a Rust application, use `slug_rust`.
- `year` - defaults to current year.
- `git_username` - defaults to the username currently configured on the git client, if available.
- `git_email` - defaults to the email currently configured on the git client, if available.


## Contribution
