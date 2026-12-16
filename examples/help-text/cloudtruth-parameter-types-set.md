```console
$ cloudtruth parameter-types set --help
Set parameter type and rules

Usage: cloudtruth[EXE] parameter-types set [OPTIONS] <NAME>

Arguments:
  <NAME>  Parameter type name

Options:
  -r, --rename <new-name>   New parameter type name
  -p, --parent <parent>     Parameter type parent
  -d, --desc <description>  Parameter type description
      --max <MAX>           Set parameter rule maximum value
      --no-max              Remove the parameter rule maximum value
      --min <MIN>           Set parameter rule minimum value
      --no-min              Remove the parameter rule minimum value
      --max-len <MAX-LEN>   Set parameter rule maximum length value
      --no-max-len          Remove the parameter rule maximum length value
      --min-len <MIN-LEN>   Set parameter rule minimum length value
      --no-min-len          Remove the parameter rule minimum length value
      --regex <REGEX>       Set parameter rule regex value
      --no-regex            Remove the parameter rule regex value
  -h, --help                Print help
  -V, --version             Print version

```