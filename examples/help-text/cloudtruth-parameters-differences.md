```console
$ cloudtruth parameters differences --help
Show differences between properties from two environments

Usage: cloudtruth[EXE] parameters differences [OPTIONS]

Options:
  -e, --env <ENV>...              Up to two environment(s) to be compared.
  -p, --property <properties>...  List of the properties to compare. [default: value] [possible values: value, type, environment, fqn, jmes-path, raw, rule-count, secret, created-at, modified-at]
      --as-of <datetime|tag>...   Up to two times to be compared
  -f, --format <format>           Display difference format [default: table] [possible values: table, csv, json, yaml]
  -s, --secrets                   Show secret values
  -i, --immediate_parameters      Show only immediate parameters (no inherited parameters)
  -h, --help                      Print help
  -V, --version                   Print version

```