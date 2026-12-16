```console
$ cloudtruth actions pushes sync --help
Manually initiate action on existing push

Usage: cloudtruth[EXE] actions pushes sync [OPTIONS] <push-name>

Arguments:
  <push-name>  Push name

Options:
  -i, --integration <name>     Integration name
      --dry-run                Dry-run the push without changing any data
      --no-dry-run             Create the push without being a dry-run
      --no-force               Make sure CloudTruth is the destination owner  [alias: --check-owner]
      --force                  Allow the push even if CloudTruth is not the destination owner [alias: --no-check-owner]
      --coerce-params          Include non-secret CloudTruth parameters, even in a secret store destination
      --no-coerce-params       Do not include non-secret CloudTruth parameters in a secret store destination
      --include-parameters     Include non-secret CloudTruth parameters in the values being pushed
      --no-include-parameters  Do not include non-secret CloudTruth parameters in the values being pushed
      --include-secrets        Include secret CloudTruth parameters in the values being pushed
      --no-include-secrets     Do not include secret CloudTruth parameters in the values being pushed
      --include-templates      Include templates in the values being pushed.
      --no-include-templates   Do not include templates in the values being pushed.
  -h, --help                   Print help
  -V, --version                Print version

```