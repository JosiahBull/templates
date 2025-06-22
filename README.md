# Project

A small templating & scripting manager to make creating & maintaining my projects easier.

Features:
- Tiny binary size.
- Fully offline.
- Composable and overwritable templates with automatic upgrades as my standards progress.
- Easy integration with CI and renovate.

## Usage
```sh
project --help

# Starting a new project
project new --components rust mit docker workspace NewProject
                                                   ^^^^^^^^^^
                                                   Name of the project used as positional argument.
## TODO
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

This project makes use of the [minilate](https://github.com/JosiahBull/minilate)
templating engine and supports the same syntax in it's templating files.

1. Create a new directory in `/templates`, the name of the directory will be used for the slug
in the CLI tool.
2. Insert any set of files you want in the directory - when the application is invoked the structure
of the new directory will be unioned with other slugs to create the final directory structure.
3. The exception to this role is a `.template-config.toml` file in the root of the slug directory
which is used for configuration.

## Testing

Learn about my testing philosophy for this crate in [./tests/README.md](./tests/README.md).

## Contribution

All contributions are welcome and well be licensed under the MIT license unless
otherwise specified.

## Licensing

This project is licensed under the MIT license, please see [License](./LICENSE)
for more information.
