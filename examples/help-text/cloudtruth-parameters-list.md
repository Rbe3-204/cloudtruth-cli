```console
$ cloudtruth parameters list --help
List CloudTruth parameters

Usage: cloudtruth[EXE] parameters list [OPTIONS]

Options:
      --external              Display the external values and FQN/JMES path.
      --rules                 Display the parameter rules.
      --evaluated             Display the evaluated values
      --parents               Display the parameters defined in a parent project
      --children              Display the parameters defined in a child project
  -v, --values                Display parameter information/values
      --as-of <datetime|tag>  Date/time (or tag) of parameter value(s)
      --show-times            Show create and modified times.
  -f, --format <format>       Format for parameter values data [default: table] [possible values: table, csv, json, yaml]
  -s, --secrets               Display the secret parameter values
  -i, --immediate_parameters  Show only immediate parameters (no inherited parameters)
  -h, --help                  Print help
  -V, --version               Print version

```