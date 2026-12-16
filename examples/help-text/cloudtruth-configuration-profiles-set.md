```console
$ cloudtruth configuration profiles set --help
Create/modify CLI profile settings

Usage: cloudtruth[EXE] configuration profiles set [OPTIONS] <NAME>

Arguments:
  <NAME>  Profile name

Options:
  -d, --desc <description>  Profile's description
  -k, --api-key <api_key>   CloudTruth API key
  -p, --proj <PROJECT>      Default project for profile (use "" to remove)
  -e, --env <ENVIRONMENT>   Default environment for profile (use "" to remove)
  -s, --source <SOURCE>     Source (or parent) profile
  -h, --help                Print help
  -V, --version             Print version

```