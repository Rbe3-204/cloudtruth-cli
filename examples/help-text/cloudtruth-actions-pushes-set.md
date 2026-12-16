```console
$ cloudtruth actions pushes set --help
Create/modify CloudTruth integration push

Usage: cloudtruth[EXE] actions pushes set [OPTIONS] <push-name>

Arguments:
  <push-name>  Push name

Options:
  -i, --integration <name>           Integration name (required for create)
  -r, --rename <new-name>            New push name
  -d, --desc <description>           Description for the push
      --resource <resource>          Resource string (required for create, [default: '/{{ environment} }/{{ project }}/{{ parameter }}'])
      --project <project>...         Project name(s) to be added
      --no-project <project>...      Project name(s) to be removed
      --tag <environment:tag>...     Tag name(s) to be added
      --no-tag <environment:tag>...  Tag name(s) to be subtracted
      --dry-run                      Dry-run the push without changing any data
      --no-dry-run                   Create the push without being a dry-run
      --no-force                     Make sure CloudTruth is the destination owner  [alias: --check-owner]
      --force                        Allow the push even if CloudTruth is not the destination owner [alias: --no-check-owner]
      --local                        Push only parameters defined in the selected project(s)
      --no-local                     Push all parameters (default)
      --coerce-params                Include non-secret CloudTruth parameters, even in a secret store destination
      --no-coerce-params             Do not include non-secret CloudTruth parameters in a secret store destination
      --include-parameters           Include non-secret CloudTruth parameters in the values being pushed
      --no-include-parameters        Do not include non-secret CloudTruth parameters in the values being pushed
      --include-secrets              Include secret CloudTruth parameters in the values being pushed
      --no-include-secrets           Do not include secret CloudTruth parameters in the values being pushed
      --include-templates            Include templates in the values being pushed.
      --no-include-templates         Do not include templates in the values being pushed.
      --region <region>              Region where push tasks run (create only) [default: us-east-1]
      --service <service>            Service for the push to use (create only) [default: ssm] [possible values: ssm, secretsmanager]
  -h, --help                         Print help
  -V, --version                      Print version

```