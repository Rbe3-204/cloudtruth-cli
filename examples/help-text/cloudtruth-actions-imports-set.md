```console
$ cloudtruth actions imports set --help
Create/modify CloudTruth integration import

Usage: cloudtruth[EXE] actions imports set [OPTIONS] <import-name>

Arguments:
  <import-name>  Import name

Options:
  -i, --integration <name>   Integration name (required on create)
  -r, --rename <new-name>    New import name
  -d, --desc <description>   Description for the import
      --dry-run              Check that the import will work without doing it.
      --resource <resource>  Resource string (required for create, [default: '/{{ environment} }/{{ project }}/{{ parameter }}'])
      --region <region>      Region where import tasks run (create only) [default: us-east-1]
      --service <service>    Service for the import to use (create only) [default: ssm] [possible values: ssm, secretsmanager]
  -h, --help                 Print help
  -V, --version              Print version

```