```console
$ cloudtruth  --help
A command-line interface to the CloudTruth configuration management service.

Usage: cloudtruth[EXE] [OPTIONS] <COMMAND>

Commands:
  audit-logs       Display audit logs [aliases: audit, aud, au, log, logs]
  completions      Generate shell completions for this application
  configuration    Configuration options for this application [aliases: config, conf, con, co, c]
  environments     Work with CloudTruth environments [aliases: environment, envs, env, e]
  login            Sets up a CloudTruth configuration profile api_key
  logout           Removes a CloudTruth configuration profile api_key
  integrations     Work with CloudTruth integrations [aliases: integration, integrate, integ, int, in]
  parameters       Work with CloudTruth parameters [aliases: parameter, params, param, par, pa, p]
  templates        Work with CloudTruth templates [aliases: template, temp, te, t]
  run              Run a shell with the parameters in place [aliases: ru, r]
  projects         Work with CloudTruth projects [aliases: project, proj]
  actions          Manage CloudTruth actions [aliases: action, act, ac]
  users            Work with CloudTruth users [aliases: user, us, u]
  groups           Manage CloudTruth user groups  [aliases: group, grp, gr, g]
  schema           View CloudTruth OpenAPI schema
  versions         Manage CloudTruth CLI versions [aliases: version, vers, ver, ve, v]
  import           Perform imports into the CloudTruth environment [aliases: imp, im]
  parameter-types  Manage parameter types in the CloudTruth environment [aliases: parameter-type, param-types, param-type, types, type, ty]
  generate         Generate items using CloudTruth service [aliases: gen, ge]
  backup           Manage backups of CloudTruth data [aliases: back, ba]
  help             Print this message or the help of the given subcommand(s)

Options:
  -k, --api-key <api_key>  CloudTruth API key
  -e, --env <env>          The CloudTruth environment to work with
      --profile <profile>  The configuration profile from the application configuration file to use
      --project <project>  The CloudTruth project to work with
  -h, --help               Print help
  -V, --version            Print version

```