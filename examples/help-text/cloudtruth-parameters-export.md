```console
$ cloudtruth parameters export --help
Export selected parameters to a known output format. Exported parameters are limited to alphanumeric and underscore  in key names. Formats available are: dotenv, docker, and shell.

Usage: cloudtruth[EXE] parameters export [OPTIONS] <FORMAT>

Arguments:
  <FORMAT>  [possible values: docker, dotenv, shell]

Options:
      --contains <contains>        Return parameters with keys containing search
      --ends-with <ends_with>      Return parameters with keys ending with search
      --export                     Add 'export' to each declaration
      --as-of <datetime|tag>       Date/time (or tag) of parameter value(s)
  -s, --secrets                    Display the secret parameter values
      --starts-with <starts_with>  Return parameters starting with search
  -h, --help                       Print help
  -V, --version                    Print version

```