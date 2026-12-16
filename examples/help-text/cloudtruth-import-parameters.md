```console
$ cloudtruth import parameters --help
Import parameter values into a specified project and environment

Usage: cloudtruth[EXE] import parameters [OPTIONS] <project> <file>

Arguments:
  <project>  Project name into which parameters are imported
  <file>     File that contains the text to import

Options:
  -e, --environment <environment>  Environment name into which parameters are imported
      --preview                    Simulate the import without saving any values
  -n, --no-inherit                 Do NOT inherit duplicate parameter values
  -i, --ignore <param-name>...     Parameters from the file to ignore
      --secret <param-name>...     Parameters from the file to treat as secrets
  -s, --secrets                    Display secret values
  -f, --format <format>            Format for imported parameter [default: table] [possible values: table, csv, json, yaml]
      --show-times                 Show import values created times
  -h, --help                       Print help
  -V, --version                    Print version

```