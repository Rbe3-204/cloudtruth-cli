```console
$ cloudtruth projects copy --help
Copy a project and its children to new project(s)

Usage: cloudtruth[EXE] projects copy [OPTIONS] <src-name> <dest-name>

Arguments:
  <src-name>   Source project name to copy
  <dest-name>  Destination project name

Options:
  -d, --desc <description>
          
      --child-names <child-names-mapping>
          Child names to copy as source=destination pairs separated by commas (Example: foo=bar,baz=qux). Requires --recursive option.
  -r, --recursive
          Copy all descendants
  -h, --help
          Print help
  -V, --version
          Print version

```