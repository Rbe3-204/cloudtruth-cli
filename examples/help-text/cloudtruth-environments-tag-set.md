```console
$ cloudtruth environments tag set --help
Create/update an environment tag

Usage: cloudtruth[EXE] environments tag set [OPTIONS] <env-name> <tag-name>

Arguments:
  <env-name>  Environment name
  <tag-name>  Tag name

Options:
  -d, --desc <description>  Tag's description
      --immutable           Prevent tag from being modified
  -r, --rename <new-name>   New tag name
  -t, --time <timestamp>    Set the tag's timestamp value
  -c, --current             Update the tag's time to the current time
  -h, --help                Print help
  -V, --version             Print version

```