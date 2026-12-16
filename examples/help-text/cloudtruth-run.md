```console
$ cloudtruth run --help
Run a shell with the parameters in place

Usage: cloudtruth[EXE] run [OPTIONS] [-- <arguments>...]

Arguments:
  [arguments]...  Treat the rest of the arguments as the command

Options:
  -i, --inherit <inheritance>  Handle the relationship between local and CloudTruth environments [default: overlay] [possible values: none, underlay, overlay, exclusive]
  -s, --set <set>...           Set the variables in this run, even possibly overriding the CloudTruth environment
  -r, --remove <remove>...     Remove the variables from the CloudTruth environment for this run
  -c, --command <command>      Run this command
  -p, --permissive             Allow CloudTruth application variables through
      --strict                 Fail when any parameters are unset
      --as-of <datetime|tag>   Date/time (or tag) of parameter value(s)
  -h, --help                   Print help
  -V, --version                Print version

```