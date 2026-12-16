```console
$ cloudtruth audit-logs list --help
List audit log details

Usage: cloudtruth[EXE] audit-logs list [OPTIONS]

Options:
  -a, --action <action>        Only show specified action [possible values: create, delete, update, nothing]
  -t, --type <object-type>     Only show specified object type
  -n, --name <contains>        Only show audit entries whose name contains the substring
  -m, --max <max-entries>      Limit the maximum number of entries, 0 for no limit. [default: 50]
      --before <before>        Show audit log entries before specified date/time
      --after <after>          Show audit log entries after specified date/time
  -u, --user <username>        Show audit log entries only from specified user
      --project <project>      Show audit log entries only from specified project
      --env <environment>      Show audit log entries only from specified environment
      --parameter <parameter>  Show audit log entries only from specified parameter
  -f, --format <format>        Format for audit log details [default: table] [possible values: table, csv, json, yaml]
  -h, --help                   Print help
  -V, --version                Print version

```