```console
$ cloudtruth templates differences --help
Show differences between templates

Usage: cloudtruth[EXE] templates differences [OPTIONS] <NAME>

Arguments:
  <NAME>  Template name

Options:
  -c, --context <lines>          Number of lines of difference context [default: 3]
  -s, --secrets                  Compare evaluated secret values
  -r, --raw                      Compare unevaluated template bodies
  -e, --env <ENV>...             Up to two environment(s) to be compared.
      --as-of <datetime|tag>...  Up to two times to be compared
  -h, --help                     Print help
  -V, --version                  Print version

```