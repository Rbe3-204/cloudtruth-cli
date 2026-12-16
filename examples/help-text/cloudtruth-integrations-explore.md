```console
$ cloudtruth integrations explore --help
Explore integrations by Fully Qualified Name (FQN).

Usage: cloudtruth[EXE] integrations explore [OPTIONS] [FQN]

Arguments:
  [FQN]  Integration FQN

Options:
  -f, --format <format>   Format integration values data. [default: table] [possible values: table, csv, json, yaml]
  -v, --values            Display integration values
  -j, --jmes <jmes-path>  JMES path within FQN for external parameter
  -r, --raw               Display raw file content (if only one file)
  -s, --secrets           Display raw values, even if secret
  -h, --help              Print help
  -V, --version           Print version

```