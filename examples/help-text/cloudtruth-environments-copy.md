```console
$ cloudtruth environments copy --help
Copy an environment and its children to new environment(s)

Usage: cloudtruth[EXE] environments copy [OPTIONS] <src-name> <dest-name>

Arguments:
  <src-name>   Source environment name for copy
  <dest-name>  Destination environment name for copy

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