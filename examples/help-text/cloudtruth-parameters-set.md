```console
$ cloudtruth parameters set --help
Set a value in the selected project/environment for an existing parameter or creates a new one if needed

Usage: cloudtruth[EXE] parameters set [OPTIONS] <KEY>

Arguments:
  <KEY>  Name of parameter to set

Options:
  -d, --desc <description>   Parameter description
  -f, --fqn <FQN>            Fully Qualified Name (FQN) reference for external parameter.
  -i, --input <input-file>   Read the static value from the local input file
  -j, --jmes <jmes-path>     JMES path within FQN for external parameter
  -p, --prompt               Set the static value using unecho'd terminal
  -r, --rename <new-name>    New parameter name
      --secret <secret>      Flags whether this is a secret parameter [possible values: true, false]
  -e, --evaluate <evaluate>  Flags whether this value gets evaluated [possible values: true, false]
  -t, --type <param-type>    The parameter type. Fundamental types are: boolean, string, integer
      --max <MAX>            Set parameter rule maximum value
      --no-max               Remove the parameter rule maximum value
      --min <MIN>            Set parameter rule minimum value
      --no-min               Remove the parameter rule minimum value
      --max-len <MAX-LEN>    Set parameter rule maximum length value
      --no-max-len           Remove the parameter rule maximum length value
      --min-len <MIN-LEN>    Set parameter rule minimum length value
      --no-min-len           Remove the parameter rule minimum length value
      --regex <REGEX>        Set parameter rule regex value
      --no-regex             Remove the parameter rule regex value
      --create-child         Create a parameter in the child project
      --generate             Generate a new value
  -v, --value <value>        Static parameter value
  -h, --help                 Print help
  -V, --version              Print version

```