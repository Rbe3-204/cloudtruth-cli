```console
$ cloudtruth groups set --help
Create/update a CloudTruth user group

Usage: cloudtruth[EXE] groups set [OPTIONS] <NAME>

Arguments:
  <NAME>  Group name

Options:
  -d, --desc <description>
          Group description
  -r, --rename <new-name>
          Rename the group
      --add-user <username-to-add>...
          Add user(s) to the group by name [aliases: --add, --user]
      --remove-user <username-to-remove>...
          Remove user(s) from the group by name [aliases: --remove, --rm, --rm-user]
  -h, --help
          Print help
  -V, --version
          Print version

```