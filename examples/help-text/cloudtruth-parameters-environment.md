```console
$ cloudtruth parameters environment --help
Shows the environments with parameter overrides

Usage: cloudtruth[EXE] parameters environment [OPTIONS] <KEY>

Arguments:
  <KEY>  Name of parameter to show environment values

Options:
  -a, --all                   Show even unset environments.
      --as-of <datetime|tag>  Date/time (or tag) of parameter value(s)
      --show-times            Show create and modified times.
  -f, --format <format>       Format for parameter values [default: table] [possible values: table, csv, json, yaml]
  -s, --secrets               Display secret values in environments
  -h, --help                  Print help
  -V, --version               Print version

```