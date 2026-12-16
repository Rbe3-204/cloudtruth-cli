use clap::parser::ValueSource;
use clap::{command, value_parser, Arg, ArgAction, ArgMatches, Command};
use clap_complete::Shell;
pub use cloudtruth_config::binary_name;
use std::io::Write;

pub const ADD_USER_OPT: &str = "username-to-add";
pub const API_KEY_OPT: &str = "api_key";
pub const AS_OF_ARG: &str = "datetime|tag";
pub const CHILD_NAMES_OPT: &str = "child-names-mapping";
pub const CONFIRM_FLAG: &str = "confirm";
pub const COPY_SRC_NAME_ARG: &str = "src-name";
pub const COPY_DEST_NAME_ARG: &str = "dest-name";
pub const DESCRIPTION_OPT: &str = "description";
pub const ENV_NAME_ARG: &str = "env-name";
pub const ENV_NAME_OPT: &str = "env";
pub const FORMAT_OPT: &str = "format";
pub const IMMEDIATE_PARAMETERS_FLAG: &str = "immediate-parameters";
pub const INTEGRATION_NAME_ARG: &str = "integration-name";
pub const INVITE_NAME_ARG: &str = "e-mail";
pub const JMES_PATH_ARG: &str = "JMES";
pub const KEY_ARG: &str = "KEY";
pub const NAME_ARG: &str = "NAME";
pub const PARENT_ARG: &str = "parent";
pub const PROJECT_NAME_OPT: &str = "project";
pub const PULL_NAME_ARG: &str = "import-name";
pub const PUSH_NAME_ARG: &str = "push-name";
pub const RAW_FLAG: &str = "raw";
pub const RECURSIVE_OPT: &str = "recursive";
pub const RENAME_OPT: &str = "new-name";
pub const RM_USER_OPT: &str = "username-to-remove";
pub const ROLE_ARG: &str = "role";
pub const RULE_MAX_ARG: &str = "MAX";
pub const RULE_MIN_ARG: &str = "MIN";
pub const RULE_MAX_LEN_ARG: &str = "MAX-LEN";
pub const RULE_MIN_LEN_ARG: &str = "MIN-LEN";
pub const RULE_REGEX_ARG: &str = "REGEX";
pub const RULE_NO_MAX_ARG: &str = "NO-MAX";
pub const RULE_NO_MIN_ARG: &str = "NO-MIN";
pub const RULE_NO_MAX_LEN_ARG: &str = "NO-MAX-LEN";
pub const RULE_NO_MIN_LEN_ARG: &str = "NO-MIN-LEN";
pub const RULE_NO_REGEX_ARG: &str = "NO-REGEX";
pub const SHOW_TIMES_FLAG: &str = "show-time";
pub const SECRETS_FLAG: &str = "secrets";
pub const TAG_NAME_OPT: &str = "tag";
pub const TAG_NAME_ARG: &str = "tag-name";
pub const TAG_IMMUTABLE_FLAG: &str = "IMMUTABLE";
pub const TEMPLATE_FILE_OPT: &str = "FILE";
pub const VALUES_FLAG: &str = "values";

pub const DELETE_SUBCMD: &str = "delete";
pub const DIFF_SUBCMD: &str = "differences";
pub const EDIT_SUBCMD: &str = "edit";
pub const GET_SUBCMD: &str = "get";
pub const HISTORY_SUBCMD: &str = "history";
pub const IMPORT_SUBCMD: &str = "imports";
pub const LIST_SUBCMD: &str = "list";
pub const PUSH_SUBCMD: &str = "pushes";
pub const SET_SUBCMD: &str = "set";
pub const SYNC_SUBCMD: &str = "sync";
pub const TAG_SUBCMD: &str = "tag";
pub const TASK_STEPS_SUBCMD: &str = "task-steps";
pub const TASKS_SUBCMD: &str = "tasks";
pub const TREE_SUBCMD: &str = "tree";
pub const COPY_SUBCMD: &str = "copy";

const TRUE_FALSE_VALUES: [&str; 2] = ["true", "false"];

const DELETE_ALIASES: [&str; 2] = ["del", "d"];
const DIFF_ALIASES: [&str; 4] = ["difference", "differ", "diff", "di"];
const EDIT_ALIASES: [&str; 2] = ["ed", "e"];
const HISTORY_ALIASES: [&str; 2] = ["hist", "h"];
const IMPORT_ALIASES: [&str; 4] = ["import", "imp", "im", "i"];
const LIST_ALIASES: [&str; 2] = ["ls", "l"];
const PUSH_ALIASES: [&str; 3] = ["push", "pu", "p"];
const SET_ALIASES: [&str; 1] = ["s"];
const SYNC_ALIASES: [&str; 2] = ["syn", "sy"];
const TASKS_ALIASES: [&str; 3] = ["task", "ta", "t"];
const TASK_STEPS_ALIASES: [&str; 4] = ["steps", "step", "st", "ts"];
const TREE_ALIASES: [&str; 1] = ["tr"];
const COPY_ALIASES: [&str; 1] = ["cp"];

const REGION_VALUES: [&str; 23] = [
    "af-south-1",
    "ap-east-1",
    "ap-northeast-1",
    "ap-northeast-2",
    "ap-northeast-3",
    "ap-south-1",
    "ap-southeast-1",
    "ap-southeast-2",
    "ca-central-1",
    "cn-north-1",
    "cn-northwest-1",
    "eu-central-1",
    "eu-north-1",
    "eu-south-1",
    "eu-west-1",
    "eu-west-2",
    "eu-west-3",
    "me-south-1",
    "sa-east-1",
    "us-east-1",
    "us-east-2",
    "us-west-1",
    "us-west-2",
];

/// Reads arguments by name, the same way for every command.
///
/// Several commands share code, so asking for an argument that a command doesn't have isn't an
/// error: it's the same as leaving the argument out.
pub trait ArgMatchesExt {
    /// Whether a flag is set.
    fn is_present(&self, id: &str) -> bool;
    /// The value of an option, or its default.
    fn value_of(&self, id: &str) -> Option<&str>;
    /// All the values of an option that can have several.
    fn values_of(&self, id: &str) -> Vec<&str>;
    /// Whether the user gave a value, even if it's the same as the default.
    fn is_given(&self, id: &str) -> bool;
}

impl ArgMatchesExt for ArgMatches {
    fn is_present(&self, id: &str) -> bool {
        matches!(self.try_get_one::<bool>(id), Ok(Some(true)))
    }

    fn value_of(&self, id: &str) -> Option<&str> {
        let value = self.try_get_one::<String>(id).ok()?;
        value.map(String::as_str)
    }

    fn values_of(&self, id: &str) -> Vec<&str> {
        match self.try_get_many::<String>(id) {
            Ok(Some(values)) => values.map(String::as_str).collect(),
            _ => vec![],
        }
    }

    fn is_given(&self, id: &str) -> bool {
        self.try_contains_id(id).unwrap_or(false)
            && self.value_source(id) == Some(ValueSource::CommandLine)
    }
}

pub fn true_false_option(input: Option<&str>) -> Option<bool> {
    match input {
        Some("true") => Some(true),
        Some("false") => Some(false),
        _ => None,
    }
}

pub fn opposing_flags(args: &ArgMatches, true_flag: &str, false_flag: &str) -> Option<bool> {
    if args.is_present(true_flag) {
        Some(true)
    } else if args.is_present(false_flag) {
        Some(false)
    } else {
        None
    }
}

/// Checks for standard flags that would cause us to show the values (in some form).
///
/// The `is_given(FORMAT_OPT)` is another means of checking whether a format value is
/// provided as an argument, even though there is a default value.
pub fn show_values(args: &ArgMatches) -> bool {
    args.is_present(VALUES_FLAG)
        || args.is_present(SHOW_TIMES_FLAG)
        || args.is_present(SECRETS_FLAG)
        || args.is_given(FORMAT_OPT)
}

fn table_format_options() -> Arg {
    Arg::new(FORMAT_OPT)
        .short('f')
        .long(FORMAT_OPT)
        .default_value("table")
        .value_parser(["table", "csv", "json", "yaml"])
}

fn values_flag() -> Arg {
    Arg::new(VALUES_FLAG)
        .short('v')
        .long(VALUES_FLAG)
        .action(ArgAction::SetTrue)
}

fn secrets_display_flag() -> Arg {
    Arg::new(SECRETS_FLAG)
        .short('s')
        .long(SECRETS_FLAG)
        .action(ArgAction::SetTrue)
}

fn immediate_parameters_flag() -> Arg {
    Arg::new(IMMEDIATE_PARAMETERS_FLAG)
        .short('i')
        .long("immediate_parameters")
        .action(ArgAction::SetTrue)
        .help("Show only immediate parameters (no inherited parameters)")
}

fn confirm_flag() -> Arg {
    Arg::new(CONFIRM_FLAG)
        .alias(CONFIRM_FLAG)
        .short('y')
        .long("yes")
        .action(ArgAction::SetTrue)
        .help("Avoid confirmation prompt(s)")
}

fn rename_option() -> Arg {
    Arg::new(RENAME_OPT).short('r').long("rename")
}

fn description_option() -> Arg {
    Arg::new(DESCRIPTION_OPT).short('d').long("desc")
}

fn template_body() -> Arg {
    Arg::new(TEMPLATE_FILE_OPT).help("File containing the template")
}

fn name_arg() -> Arg {
    Arg::new(NAME_ARG).required(true).index(1)
}

fn key_arg() -> Arg {
    Arg::new(KEY_ARG).required(true).index(1)
}

fn as_of_arg() -> Arg {
    Arg::new(AS_OF_ARG).long("as-of")
}

fn param_as_of_arg() -> Arg {
    as_of_arg().help("Date/time (or tag) of parameter value(s)")
}

fn show_times_arg() -> Arg {
    Arg::new(SHOW_TIMES_FLAG)
        .long("show-times")
        .action(ArgAction::SetTrue)
        .help("Show create and modified times.")
}

fn env_name_arg() -> Arg {
    Arg::new(ENV_NAME_ARG)
        .required(true)
        .index(1)
        .help("Environment name")
}

fn env_name_opt() -> Arg {
    Arg::new(ENV_NAME_OPT)
        .long("env")
        .short('e')
        .help("Filter by environment name")
}

fn multi_env_name_arg() -> Arg {
    Arg::new("ENV")
        .short('e')
        .long("env")
        .num_args(1..)
        .action(ArgAction::Append)
        .help("Up to two environment(s) to be compared.")
}

fn tag_name_arg() -> Arg {
    Arg::new(TAG_NAME_ARG)
        .required(true)
        .index(2)
        .help("Tag name")
}

fn tag_name_opt() -> Arg {
    Arg::new(TAG_NAME_OPT)
        .long("tag")
        .short('t')
        .help("Filter by tag name")
}

fn tag_immutable_flag() -> Arg {
    Arg::new(TAG_IMMUTABLE_FLAG)
        .long("immutable")
        .action(ArgAction::SetTrue)
        .help("Prevent tag from being modified")
}

fn project_name_opt() -> Arg {
    Arg::new(PROJECT_NAME_OPT)
        .long("project")
        .short('p')
        .help("Filter by project name")
}

fn api_key_arg() -> Arg {
    Arg::new(API_KEY_OPT)
        .short('k')
        .long("api-key")
        .help("CloudTruth API key")
}

fn raw_arg() -> Arg {
    Arg::new(RAW_FLAG)
        .short('r')
        .long("raw")
        .action(ArgAction::SetTrue)
}

fn parent_arg() -> Arg {
    Arg::new(PARENT_ARG).short('p').long("parent")
}

fn role_arg() -> Arg {
    Arg::new("role")
        .long("role")
        .value_parser(["owner", "admin", "contrib", "viewer"])
}

fn invitation_name_arg() -> Arg {
    Arg::new(INVITE_NAME_ARG)
        .index(1)
        .required(true)
        .help("Email address for invitation")
}

fn integration_name_arg() -> Arg {
    Arg::new(INTEGRATION_NAME_ARG)
        .index(1)
        .required(true)
        .help("Integration name")
}

fn integration_name_opt() -> Arg {
    Arg::new(INTEGRATION_NAME_ARG)
        .short('i')
        .long("integration")
        .value_name("name")
        .help("Integration name")
}

fn pull_name_arg() -> Arg {
    Arg::new(PULL_NAME_ARG)
        .index(1)
        .required(true)
        .help("Import name")
}

fn push_name_arg() -> Arg {
    Arg::new(PUSH_NAME_ARG)
        .index(1)
        .required(true)
        .help("Push name")
}

fn jmes_path_arg() -> Arg {
    Arg::new(JMES_PATH_ARG)
        .short('j')
        .long("jmes")
        .value_name("jmes-path")
        .help("JMES path within FQN for external parameter")
}

fn environment_tag_validator(arg_value: &str) -> Result<String, String> {
    let colons = arg_value.matches(':').count();
    match colons {
        1 => Ok(arg_value.to_string()),
        0 => Err("Use a ':' to separate the environment and tag names".to_string()),
        _ => Err("Can only have one ':' to separate the environment and tag names".to_string()),
    }
}

fn serialized_format_arg() -> Arg {
    Arg::new(FORMAT_OPT)
        .short('f')
        .long("format")
        .value_parser(["yaml", "json"])
        .default_value("yaml")
}

fn schema_format_arg() -> Arg {
    serialized_format_arg().help("Schema output format")
}

fn schema_version_arg() -> Arg {
    Arg::new("version")
        .long("version")
        .action(ArgAction::SetTrue)
        .help("Display just the schema version")
}

fn rule_max_arg() -> Arg {
    Arg::new(RULE_MAX_ARG)
        .long("max")
        .allow_hyphen_values(true)
        .help("Set parameter rule maximum value")
}

fn rule_min_arg() -> Arg {
    Arg::new(RULE_MIN_ARG)
        .long("min")
        .allow_hyphen_values(true)
        .help("Set parameter rule minimum value")
}

fn rule_max_len_arg() -> Arg {
    Arg::new(RULE_MAX_LEN_ARG)
        .long("max-len")
        .allow_hyphen_values(true)
        .help("Set parameter rule maximum length value")
}

fn rule_min_len_arg() -> Arg {
    Arg::new(RULE_MIN_LEN_ARG)
        .long("min-len")
        .allow_hyphen_values(true)
        .help("Set parameter rule minimum length value")
}

fn rule_regex_arg() -> Arg {
    Arg::new(RULE_REGEX_ARG)
        .long("regex")
        .help("Set parameter rule regex value")
}

fn rule_no_max_arg() -> Arg {
    Arg::new(RULE_NO_MAX_ARG)
        .long("no-max")
        .action(ArgAction::SetTrue)
        .help("Remove the parameter rule maximum value")
}

fn rule_no_min_arg() -> Arg {
    Arg::new(RULE_NO_MIN_ARG)
        .long("no-min")
        .action(ArgAction::SetTrue)
        .help("Remove the parameter rule minimum value")
}

fn rule_no_max_len_arg() -> Arg {
    Arg::new(RULE_NO_MAX_LEN_ARG)
        .long("no-max-len")
        .action(ArgAction::SetTrue)
        .help("Remove the parameter rule maximum length value")
}

fn rule_no_min_len_arg() -> Arg {
    Arg::new(RULE_NO_MIN_LEN_ARG)
        .long("no-min-len")
        .action(ArgAction::SetTrue)
        .help("Remove the parameter rule minimum length value")
}

fn rule_no_regex_arg() -> Arg {
    Arg::new(RULE_NO_REGEX_ARG)
        .long("no-regex")
        .action(ArgAction::SetTrue)
        .help("Remove the parameter rule regex value")
}

fn push_dry_run_arg() -> Arg {
    Arg::new("DRY_RUN")
        .long("dry-run")
        .action(ArgAction::SetTrue)
        .help("Dry-run the push without changing any data")
}

fn push_no_dry_run_arg() -> Arg {
    Arg::new("NO_DRY_RUN")
        .long("no-dry-run")
        .action(ArgAction::SetTrue)
        .help("Create the push without being a dry-run")
}

fn push_check_owner_arg() -> Arg {
    Arg::new("CHECK_OWNER")
        .long("no-force")
        .visible_alias("check-owner")
        .action(ArgAction::SetTrue)
        .help("Make sure CloudTruth is the destination owner ")
}

fn push_no_check_owner_arg() -> Arg {
    Arg::new("NO_CHECK_OWNER")
        .long("force")
        .visible_alias("no-check-owner")
        .action(ArgAction::SetTrue)
        .help("Allow the push even if CloudTruth is not the destination owner")
}

fn push_local_arg() -> Arg {
    Arg::new("LOCAL")
        .long("local")
        .action(ArgAction::SetTrue)
        .help("Push only parameters defined in the selected project(s)")
}

fn push_no_local_arg() -> Arg {
    Arg::new("NO_LOCAL")
        .long("no-local")
        .action(ArgAction::SetTrue)
        .help("Push all parameters (default)")
}

fn push_coerce_params_arg() -> Arg {
    Arg::new("COERCE_PARAMS")
        .long("coerce-params")
        .action(ArgAction::SetTrue)
        .help("Include non-secret CloudTruth parameters, even in a secret store destination")
}

fn push_no_coerce_params_arg() -> Arg {
    Arg::new("NO_COERCE_PARAMS")
        .long("no-coerce-params")
        .action(ArgAction::SetTrue)
        .help("Do not include non-secret CloudTruth parameters in a secret store destination")
}

fn push_include_params_arg() -> Arg {
    Arg::new("INCLUDE_PARAMS")
        .long("include-parameters")
        .action(ArgAction::SetTrue)
        .help("Include non-secret CloudTruth parameters in the values being pushed")
}

fn push_no_include_params_arg() -> Arg {
    Arg::new("NO_INCLUDE_PARAMS")
        .long("no-include-parameters")
        .action(ArgAction::SetTrue)
        .help("Do not include non-secret CloudTruth parameters in the values being pushed")
}

fn push_include_secrets_arg() -> Arg {
    Arg::new("INCLUDE_SECRETS")
        .long("include-secrets")
        .action(ArgAction::SetTrue)
        .help("Include secret CloudTruth parameters in the values being pushed")
}

fn push_no_include_secrets_arg() -> Arg {
    Arg::new("NO_INCLUDE_SECRETS")
        .long("no-include-secrets")
        .action(ArgAction::SetTrue)
        .help("Do not include secret CloudTruth parameters in the values being pushed")
}

fn push_include_templates_arg() -> Arg {
    Arg::new("INCLUDE_TEMPLATES")
        .long("include-templates")
        .action(ArgAction::SetTrue)
        .help("Include templates in the values being pushed.")
}

fn push_no_include_templates_arg() -> Arg {
    Arg::new("NO_INCLUDE_TEMPLATES")
        .long("no-include-templates")
        .action(ArgAction::SetTrue)
        .help("Do not include templates in the values being pushed.")
}

fn add_user_option() -> Arg {
    Arg::new(ADD_USER_OPT)
        .long("add-user")
        .visible_aliases(["add", "user"])
        .num_args(1..)
        .action(ArgAction::Append)
        .help("Add user(s) to the group by name")
}

fn remove_user_option() -> Arg {
    Arg::new(RM_USER_OPT)
        .long("remove-user")
        .visible_aliases(["remove", "rm", "rm-user"])
        .num_args(1..)
        .action(ArgAction::Append)
        .help("Remove user(s) from the group by name")
}

fn recursive_opt() -> Arg {
    Arg::new(RECURSIVE_OPT)
        .long("recursive")
        .short('r')
        .action(ArgAction::SetTrue)
        .help("Copy all descendants")
}

fn copy_child_names_opt() -> Arg {
    Arg::new(CHILD_NAMES_OPT)
        .long("child-names")
        .help("Child names to copy as source=destination pairs separated by commas (Example: foo=bar,baz=qux). Requires --recursive option.")
}

pub fn build_cli() -> Command {
    command!()
        .propagate_version(true)
        .subcommand_required(true)
        .arg_required_else_help(true)
        .arg(api_key_arg())
        .arg(
            Arg::new("env")
                .short('e')
                .long("env")
                .help("The CloudTruth environment to work with"),
        )
        .arg(
            Arg::new("profile")
                .long("profile")
                .help("The configuration profile from the application configuration file to use")
        )
        .arg(
            Arg::new("project")
                .long("project")
                .help("The CloudTruth project to work with")
        )
        .subcommand(Command::new("audit-logs")
            .about("Display audit logs")
            .visible_aliases(["audit", "aud", "au", "log", "logs"])
            .subcommands(vec![
                Command::new(LIST_SUBCMD)
                    .visible_aliases(LIST_ALIASES)
                    .about("List audit log details")
                    // TODO: object name? (API only appears to support ID), user name/email? before/after?
                    .arg(Arg::new("action")
                        .short('a')
                        .long("action")
                        .value_parser(["create", "delete", "update", "nothing"])
                        .help("Only show specified action"))
                    .arg(Arg::new("object-type")
                        .short('t')
                        .long("type")
                        .help("Only show specified object type"))
                    .arg(Arg::new("contains")
                        .short('n')
                        .long("name")
                        .help("Only show audit entries whose name contains the substring"))
                    .arg(Arg::new("max-entries")
                        .short('m')
                        .long("max")
                        .default_value("50")
                        .help("Limit the maximum number of entries, 0 for no limit."))
                    .arg(Arg::new("before")
                        .long("before")
                        .help("Show audit log entries before specified date/time"))
                    .arg(Arg::new("after")
                        .long("after")
                        .help("Show audit log entries after specified date/time"))
                    .arg(Arg::new("username")
                        .short('u')
                        .long("user")
                        .help("Show audit log entries only from specified user"))
                    .arg(Arg::new("project")
                        .long("project")
                        .help("Show audit log entries only from specified project"))
                    .arg(Arg::new("environment")
                        .long("env")
                        .help("Show audit log entries only from specified environment"))
                    .arg(Arg::new("parameter")
                        .long("parameter")
                        .help("Show audit log entries only from specified parameter"))
                    .arg(table_format_options().help("Format for audit log details")),
                Command::new("summary")
                    .visible_aliases(["sum"])
                    .about("Display summary of audit logs"),
            ])
        )
        .subcommand(
            Command::new("completions")
                .about("Generate shell completions for this application")
                .arg(Arg::new("SHELL").value_parser(value_parser!(Shell)).required(true))
        )
        .subcommand(Command::new("configuration")
            .visible_aliases(["config", "conf", "con", "co", "c"])
            .about("Configuration options for this application")
            .subcommands(vec![
                Command::new(EDIT_SUBCMD)
                    .visible_aliases(EDIT_ALIASES)
                    .about("Edit your configuration data for this application"),
                Command::new("profiles")
                    .visible_aliases(["profile", "prof", "pr", "p"])
                    .about("Work with CloudTruth CLI profiles")
                    .subcommands(vec![
                        Command::new(DELETE_SUBCMD)
                            .visible_aliases(DELETE_ALIASES)
                            .about("Delete specified CLI profile")
                            .arg(name_arg().help("Profile name"))
                            .arg(confirm_flag()),
                        Command::new(LIST_SUBCMD)
                            .visible_aliases(LIST_ALIASES)
                            .about("List CLI profiles")
                            .arg(values_flag().help("Display profile information/values"))
                            .arg(table_format_options().help("Display profile value info format"))
                            .arg(secrets_display_flag().help("Display API key values")),
                        Command::new(SET_SUBCMD)
                            .visible_aliases(SET_ALIASES)
                            .about("Create/modify CLI profile settings")
                            .arg(name_arg().help("Profile name"))
                            .arg(description_option().help("Profile's description"))
                            .arg(api_key_arg())
                            .arg(Arg::new("PROJECT")
                                .short('p')
                                .long("proj")
                                .help("Default project for profile (use \"\" to remove)"))
                            .arg(Arg::new("ENVIRONMENT")
                                .short('e')
                                .long("env")
                                .help("Default environment for profile (use \"\" to remove)"))
                            .arg(Arg::new("SOURCE")
                                .long("source")
                                .short('s')
                                .help("Source (or parent) profile"))
                    ]),
                Command::new("current")
                    .visible_aliases(["curr", "cur", "c"])
                    .arg(table_format_options().help("Display table format"))
                    .arg(secrets_display_flag().help("Display API key values"))
                    .arg( Arg::new("extended")
                        .hide(true)
                        .short('x')
                        .action(ArgAction::SetTrue)
                        .help("Show extended values"))
                    .about("Show the current arguments and their sources.")
                ])
        )
        .subcommand(
            Command::new("environments")
                .visible_aliases(["environment", "envs", "env", "e"])
                .about("Work with CloudTruth environments")
                .subcommands(vec![
                    Command::new(DELETE_SUBCMD)
                        .visible_aliases(DELETE_ALIASES)
                        .about("Delete specified CloudTruth environment")
                        .arg(name_arg().help("Environment name"))
                        .arg(confirm_flag()),
                    Command::new(LIST_SUBCMD)
                        .visible_aliases(LIST_ALIASES)
                        .about("List CloudTruth environments")
                        .arg(show_times_arg())
                        .arg(values_flag().help("Display environment information/values"))
                        .arg(table_format_options().help("Format for environment values data")),
                    Command::new(SET_SUBCMD)
                        .visible_aliases(SET_ALIASES)
                        .about("Create/update a CloudTruth environment")
                        .arg(name_arg().help("Environment name"))
                        .arg(description_option().help("Environment's description"))
                        .arg(rename_option().help("New environment name"))
                        .arg(parent_arg()
                            .help("Environment's parent name (only used for create)")),
                    Command::new(TAG_SUBCMD)
                        .visible_aliases(["ta"])
                        .subcommands(vec![
                            Command::new(DELETE_SUBCMD)
                                .visible_aliases(DELETE_ALIASES)
                                .arg(env_name_arg())
                                .arg(tag_name_arg())
                                .arg(confirm_flag())
                                .about("Delete an environment tag value"),
                            Command::new(LIST_SUBCMD)
                                .visible_aliases(LIST_ALIASES)
                                .arg(env_name_arg())
                                // Disable --usage since it's currently not showing the real data, but still in the API spec
                                // we may want to re-enable later.
                                // .arg(Arg::new("usage")
                                //     .long("usage")
                                //     .short('u')
                                //     .help("Display tag usage data"))
                                .arg(values_flag().help("Display environment tag information"))
                                .arg(table_format_options().help("Format for environment tag values data"))
                                .about("List CloudTruth environment tags"),
                            Command::new(SET_SUBCMD)
                                .visible_aliases(SET_ALIASES)
                                .arg(env_name_arg())
                                .arg(tag_name_arg())
                                .arg(description_option().help("Tag's description"))
                                .arg(tag_immutable_flag())
                                .arg(rename_option().help("New tag name"))
                                .arg(Arg::new("timestamp")
                                    .short('t')
                                    .long("time")
                                    .help("Set the tag's timestamp value"))
                                .arg(Arg::new("current")
                                    .short('c')
                                    .long("current")
                                    .action(ArgAction::SetTrue)
.help("Update the tag's time to the current time"))
                                .about("Create/update an environment tag"),
                        ])
                        .about("View and manipulate environment tags"),
                    Command::new(TREE_SUBCMD)
                        .visible_aliases(TREE_ALIASES)
                        .about("Show a tree representation of the environments")
                        .arg(name_arg()
                            .help("Show this environment with children")
                            .required(false)
                            .default_value("default")),
                    Command::new(COPY_SUBCMD)
                        .visible_aliases(COPY_ALIASES)
                        .about("Copy an environment and its children to new environment(s)")
                        .arg(description_option())
                        .arg(copy_child_names_opt())
                        .arg(recursive_opt())
                        .arg(Arg::new(COPY_SRC_NAME_ARG).required(true).index(1).help("Source environment name for copy"))
                        .arg(Arg::new(COPY_DEST_NAME_ARG).required(true).index(2).help("Destination environment name for copy"))

                ])
        )
        .subcommand(Command::new("login")
            .about("Sets up a CloudTruth configuration profile api_key")
            .arg(confirm_flag()))
        .subcommand(Command::new("logout")
            .about("Removes a CloudTruth configuration profile api_key")
            .arg(confirm_flag()))
        .subcommand(
            Command::new("integrations")
                .visible_aliases(["integration", "integrate", "integ", "int", "in"])
                .about("Work with CloudTruth integrations")
                .subcommands(vec![
                    Command::new("explore")
                        .visible_aliases(["exp", "ex", "e"])
                        .about("Explore integrations by Fully Qualified Name (FQN).")
                        .arg(Arg::new("FQN")
                            .index(1)
                            .help("Integration FQN"))
                        .arg(table_format_options().help("Format integration values data."))
                        .arg(values_flag().help("Display integration values"))
                        .arg(jmes_path_arg())
                        .arg(raw_arg().help("Display raw file content (if only one file)"))
                        .arg(secrets_display_flag().help("Display raw values, even if secret")),
                    Command::new(GET_SUBCMD)
                        .about("Gets all the information for the specified integration")
                        .arg(integration_name_arg()),
                    Command::new(LIST_SUBCMD)
                        .visible_aliases(LIST_ALIASES)
                        .about("List CloudTruth integrations")
                        .arg(show_times_arg())
                        .arg(values_flag().help("Display integration information/values"))
                        .arg(table_format_options().help("Format for integration values data")),
                    Command::new("refresh")
                        .visible_aliases(["ref", "re", "r"])
                        .about("Refresh the integration connection status")
                        .arg(integration_name_arg()),
                ])
        )
        .subcommand(
            Command::new("parameters")
                .visible_aliases(["parameter", "params", "param", "par", "pa", "p"])
                .about("Work with CloudTruth parameters")
                .subcommands(vec![
                    Command::new(COPY_SUBCMD)
                        .visible_aliases(COPY_ALIASES)
                        .about("Copy a parameter and its value")
                        .arg(description_option())
                        .arg(Arg::new(COPY_SRC_NAME_ARG).required(true).index(1).help("Source parameter name to copy"))
                        .arg(Arg::new(COPY_DEST_NAME_ARG).required(true).index(2).help("Destination parameter name for copy")),
                    Command::new(DELETE_SUBCMD)
                        .visible_aliases(DELETE_ALIASES)
                        .about("Delete the parameter from the project")
                        .arg(confirm_flag())
                        .arg(key_arg().help("Name of parameter to delete")),
                    Command::new("drift")
                        .visible_aliases(["dri", "dr"])
                        .about("Determine drift between current environment and project parameters")
                        .args([
                            table_format_options().help("Format for differences"),
                            param_as_of_arg(),
                            secrets_display_flag(),
                            values_flag(),
                        ]),
                    Command::new("export")
                        .visible_aliases(["expo", "exp", "ex"])
                        .about(concat!("Export selected parameters to a known output format. ",
                            "Exported parameters are limited to alphanumeric and underscore  in ",
                            "key names. Formats available are: dotenv, docker, and shell."))
                        .arg(Arg::new("contains")
                            .long("contains")
                            .help("Return parameters with keys containing search"))
                        .arg(Arg::new("ends_with")
                            .long("ends-with")
                            .help("Return parameters with keys ending with search"))
                        .arg(Arg::new("export")
                            .long("export")
                            .action(ArgAction::SetTrue)
.help("Add 'export' to each declaration"))
                        .arg(Arg::new("FORMAT")
                            .required(true)
                            .value_parser(["docker", "dotenv", "shell"])
                            .index(1))
                        .arg(param_as_of_arg())
                        .arg(secrets_display_flag().help("Display the secret parameter values"))
                        .arg(Arg::new("starts_with")
                            .long("starts-with")
                            .help("Return parameters starting with search")),
                    Command::new("environment")
                        .visible_aliases(["environ", "env"])
                        .about("Shows the environments with parameter overrides")
                        .arg(key_arg().help("Name of parameter to show environment values"))
                        .arg(Arg::new("all")
                            .short('a')
                            .long("all")
                            .action(ArgAction::SetTrue)
.help("Show even unset environments."))
                        .arg(param_as_of_arg())
                        .arg(show_times_arg())
                        .arg(table_format_options().help("Format for parameter values"))
                        .arg(secrets_display_flag().help("Display secret values in environments")),
                    Command::new(GET_SUBCMD)
                        .about("Gets value for parameter in the selected environment")
                        .arg(param_as_of_arg())
                        .arg(Arg::new("details")
                            .short('d')
                            .long("details")
                            .action(ArgAction::SetTrue)
.help("Show all parameter details"))
                        .arg(key_arg().help("Name of parameter to get")),
                    Command::new(LIST_SUBCMD)
                        .visible_aliases(LIST_ALIASES)
                        .about("List CloudTruth parameters")
                        .arg(Arg::new("external")
                            .long("external")
                            .alias("dynamic")
                            .action(ArgAction::SetTrue)
.help("Display the external values and FQN/JMES path."))
                        .arg(Arg::new("rules")
                            .long("rules")
                            .action(ArgAction::SetTrue)
.help("Display the parameter rules."))
                        .arg(Arg::new("evaluated")
                            .long("evaluated")
                            .action(ArgAction::SetTrue)
.help("Display the evaluated values"))
                        .arg(Arg::new("parents")
                            .long("parents")
                            .action(ArgAction::SetTrue)
.help("Display the parameters defined in a parent project"))
                        .arg(Arg::new("children")
                            .long("children")
                            .action(ArgAction::SetTrue)
.help("Display the parameters defined in a child project"))
                        .arg(values_flag().help("Display parameter information/values"))
                        .arg(param_as_of_arg())
                        .arg(show_times_arg())
                        .arg(table_format_options().help("Format for parameter values data"))
                        .arg(secrets_display_flag().help("Display the secret parameter values"))
                        .arg(immediate_parameters_flag()),
                    Command::new(SET_SUBCMD)
                        .visible_aliases(SET_ALIASES)
                        .about(concat!("Set a value in the selected project/environment for ",
                            "an existing parameter or creates a new one if needed"))
                        .arg(key_arg().help("Name of parameter to set"))
                        .arg(description_option().help("Parameter description"))
                        .arg(Arg::new("FQN")
                            .short('f')
                            .long("fqn")
                            .help("Fully Qualified Name (FQN) reference for external parameter."))
                        .arg(Arg::new("input-file")
                            .short('i')
                            .long("input")
                            .help("Read the static value from the local input file"))
                        .arg(jmes_path_arg())
                        .arg(Arg::new("prompt")
                            .short('p')
                            .long("prompt")
                            .action(ArgAction::SetTrue)
.help("Set the static value using unecho'd terminal"))
                        .arg(rename_option().help("New parameter name"))
                        .arg(Arg::new("secret")
                            .long("secret")
                            .value_parser(TRUE_FALSE_VALUES)
                            .help("Flags whether this is a secret parameter"))
                        .arg(Arg::new("evaluate")
                            .long("evaluate")
                            .short('e')
                            .alias("eval")
                            .value_parser(TRUE_FALSE_VALUES)
                            .help("Flags whether this value gets evaluated")
                        )
                        .arg(Arg::new("param-type")
                            .short('t')
                            .long("type")
                            .help("The parameter type. Fundamental types are: boolean, string, integer"))
                        .arg(rule_max_arg())
                        .arg(rule_no_max_arg())
                        .arg(rule_min_arg())
                        .arg(rule_no_min_arg())
                        .arg(rule_max_len_arg())
                        .arg(rule_no_max_len_arg())
                        .arg(rule_min_len_arg())
                        .arg(rule_no_min_len_arg())
                        .arg(rule_regex_arg())
                        .arg(rule_no_regex_arg())
                        .arg(Arg::new("create-child")
                            .long("create-child")
                            .action(ArgAction::SetTrue)
.help("Create a parameter in the child project"))
                        .arg(Arg::new("generate")
                            .long("generate")
                            .action(ArgAction::SetTrue)
.help("Generate a new value"))
                        .arg(Arg::new("value")
                            .short('v')
                            .long("value")
                            .allow_hyphen_values(true)
                            .help("Static parameter value")),
                    Command::new("unset")
                        .about(concat!("Remove a value/override from the selected ",
                            "project/environment and leaves the parameter in place."))
                        .arg(key_arg().help("Name of parameter to unset")),
                    Command::new(DIFF_SUBCMD)
                        .visible_aliases(DIFF_ALIASES)
                        .about("Show differences between properties from two environments")
                        .arg(multi_env_name_arg())
                        .arg(Arg::new("properties")
                            .short('p')
                            .long("property")
                            .value_parser([
                                "value",
                                "type",
                                "environment",
                                "fqn",
                                "jmes-path",
                                "raw",
                                "rule-count",
                                "secret",
                                "created-at",
                                "modified-at",
                            ])
                            .num_args(1..)
                            .action(ArgAction::Append)
                            .default_value("value")
                            .help("List of the properties to compare."))
                        .arg(param_as_of_arg()
                            .num_args(1..)
                            .action(ArgAction::Append)
                            .help("Up to two times to be compared"))
                        .arg(table_format_options().help("Display difference format"))
                        .arg(secrets_display_flag().help("Show secret values"))
                        .arg(immediate_parameters_flag()),
                    Command::new(PUSH_SUBCMD)
                        .visible_aliases(PUSH_ALIASES)
                        .about("Show push task steps for parameters")
                        .arg(key_arg().required(false).help("Parameter name"))
                        .arg(show_times_arg())
                        .arg(values_flag().help("Display push task step info"))
                        .arg(table_format_options().help("Format for push task step info")),
                ]),
        )
        .subcommand(Command::new("templates")
            .visible_aliases(["template", "temp", "te", "t"])
            .about("Work with CloudTruth templates")
            .subcommands(vec![
                Command::new(DELETE_SUBCMD)
                    .visible_aliases(DELETE_ALIASES)
                    .about("Delete the CloudTruth template")
                    .arg(confirm_flag())
                    .arg(name_arg().help("Template name")),
                Command::new(DIFF_SUBCMD)
                    .visible_aliases(DIFF_ALIASES)
                    .arg(name_arg().help("Template name"))
                    .arg(Arg::new("lines")
                        .long("context")
                        .short('c')
                        .default_value("3")
                        .help("Number of lines of difference context"))
                    .arg(secrets_display_flag().help("Compare evaluated secret values"))
                    .arg(raw_arg().help("Compare unevaluated template bodies"))
                    .arg(multi_env_name_arg())
                    .arg(as_of_arg()
                        .num_args(1..)
                        .action(ArgAction::Append)
                        .help("Up to two times to be compared"))
                    .about("Show differences between templates"),
                Command::new(EDIT_SUBCMD)
                    .visible_aliases(EDIT_ALIASES)
                    .about("Edit the specified template")
                    .arg(name_arg().help("Template name")),
                Command::new(GET_SUBCMD)
                    .about("Get an evaluated template from CloudTruth")
                    .arg(raw_arg().help("Display unevaluated template body"))
                    .arg(as_of_arg().help(" Date/time (or tag) of template (and parameters)"))
                    .arg(secrets_display_flag().help("Display secret values in evaluation"))
                    .arg(name_arg().help("Template name")),
                Command::new(HISTORY_SUBCMD)
                    .visible_aliases(HISTORY_ALIASES)
                    .arg(name_arg().help("Template name (optional)").required(false))
                    .arg(as_of_arg().help("Date/time (or tag) of template history"))
                    .arg(table_format_options().help("Format for the template history"))
                    .about("Display template history"),
                Command::new(LIST_SUBCMD)
                    .visible_aliases(LIST_ALIASES)
                    .arg(values_flag().help("Display template information/values"))
                    .arg(table_format_options().help("Format for template values data"))
                    .arg(show_times_arg())
                    .about("List CloudTruth templates"),
                Command::new("preview")
                    .about("Evaluate the provided local template file without storing")
                    .visible_aliases(["prev", "pre"])
                    .arg(template_body().required(true).index(1))
                    .arg(param_as_of_arg())
                    .arg(secrets_display_flag().help("Display secret values in evaluation")),
                Command::new(SET_SUBCMD)
                    .visible_aliases(SET_ALIASES)
                    .arg(name_arg().help("Template name"))
                    .arg(template_body().short('b').long("body"))
                    .arg(rename_option().help("New template name"))
                    .arg(description_option().help("Template description"))
                    .about("Set the CloudTruth template"),
                Command::new("validate")
                    .visible_aliases(["valid", "val", "v"])
                    .arg(name_arg().help("Template name"))
                    .about("Validate a CloudTruth template"),
            ])
        )
        .subcommand(
            Command::new("run")
                .visible_aliases(["ru", "r"])
                .about("Run a shell with the parameters in place")
                .args([
                    Arg::new("inheritance")
                        .long("inherit")
                        .short('i')
                        .ignore_case(true)
                        // TODO: Rick Porter 3/21 - pull subprocess::Inheritance enum value strings?
                        .value_parser(["none", "underlay", "overlay", "exclusive"])
                        .default_value("overlay")
                        .help("Handle the relationship between local and CloudTruth environments"),
                    Arg::new("set")
                        .long("set")
                        .short('s')
                        .num_args(1..)
                        .action(ArgAction::Append)
                        .help("Set the variables in this run, even possibly overriding the CloudTruth environment"),
                    Arg::new("remove")
                        .long("remove")
                        .short('r')
                        .num_args(1..)
                        .action(ArgAction::Append)
                        .help("Remove the variables from the CloudTruth environment for this run"),
                    Arg::new("command")
                        .long("command")
                        .short('c')
                        .help("Run this command"),
                    Arg::new("arguments")
                        .num_args(1..)
                        .action(ArgAction::Append)
                        .allow_hyphen_values(true)
                        .last(true)
                        .help("Treat the rest of the arguments as the command"),
                    Arg::new("permissive")
                        .long("permissive")
                        .short('p')
                        .action(ArgAction::SetTrue)
.help("Allow CloudTruth application variables through"),
                    Arg::new("strict")
                        .long("strict")
                        .action(ArgAction::SetTrue)
.help("Fail when any parameters are unset"),
                    param_as_of_arg(),
                ])
        )
        .subcommand(
            Command::new("projects")
                .visible_aliases(["project", "proj"])
                .about("Work with CloudTruth projects")
                .subcommands(vec![
                    Command::new(COPY_SUBCMD)
                        .visible_aliases(COPY_ALIASES)
                        .about("Copy a project and its children to new project(s)")
                        .arg(description_option())
                        .arg(copy_child_names_opt())
                        .arg(recursive_opt())
                        .arg(Arg::new(COPY_SRC_NAME_ARG).required(true).index(1).help("Source project name to copy"))
                        .arg(Arg::new(COPY_DEST_NAME_ARG).required(true).index(2).help("Destination project name")),
                    Command::new(DELETE_SUBCMD)
                        .visible_aliases(DELETE_ALIASES)
                        .about("Delete specified CloudTruth project")
                        .arg(name_arg().help("Project name"))
                        .arg(confirm_flag()),
                    Command::new(LIST_SUBCMD)
                        .visible_aliases(LIST_ALIASES)
                        .about("List CloudTruth projects")
                        .arg(show_times_arg())
                        .arg(values_flag().help("Display project information/values"))
                        .arg(table_format_options().help("Format for project values data")),
                    Command::new(SET_SUBCMD)
                        .visible_aliases(SET_ALIASES)
                        .about("Create/update a CloudTruth project")
                        .arg(parent_arg().help("Parent project name, use empty string to remove parent"))
                        .arg(name_arg().help("Project name"))
                        .arg(rename_option().help("New project name"))
                        .arg(description_option().help("Project's description")),
                    Command::new(TREE_SUBCMD)
                        .visible_aliases(TREE_ALIASES)
                        .about("Display CloudTruth project inheritance"),
                ])
        )
        .subcommand(Command::new("actions")
            .visible_aliases(["action", "act", "ac"])
            .about("Manage CloudTruth actions")
            .subcommands(vec![
                Command::new(PUSH_SUBCMD)
                    .visible_aliases(PUSH_ALIASES)
                    .about("Manage CloudTruth pushes")
                    .subcommands(vec![
                        Command::new(DELETE_SUBCMD)
                            .visible_aliases(DELETE_ALIASES)
                            .about("Delete a CloudTruth push")
                            .arg(confirm_flag())
                            .arg(integration_name_opt())
                            .arg(push_name_arg()),
                        Command::new(GET_SUBCMD)
                            .about("Gets all the information for the specified CloudTruth push")
                            .arg(integration_name_opt())
                            .arg(push_name_arg()),
                        Command::new(LIST_SUBCMD)
                            .visible_aliases(LIST_ALIASES)
                            .about("List CloudTruth pushes")
                            .arg(integration_name_opt())
                            .arg(values_flag().help("Show push info values"))
                            .arg(show_times_arg())
                            .arg(table_format_options().help("Push info output format"))
                            .arg(tag_name_opt())
                            .arg(env_name_opt())
                            .arg(project_name_opt()),
                        Command::new(SET_SUBCMD)
                            .visible_aliases(SET_ALIASES)
                            .about("Create/modify CloudTruth integration push")
                            .arg(integration_name_opt()
                                .help("Integration name (required for create)"))
                            .arg(push_name_arg())
                            .arg(rename_option().help("New push name"))
                            .arg(description_option().help("Description for the push"))
                            .arg(Arg::new("resource")
                                .long("resource")
                                .help(concat!(
                                    "Resource string (required for create, [default: ",
                                    "'/{{ environment} }/{{ project }}/{{ parameter }}'])"
                                )))
                            .arg(Arg::new("project-add")
                                .value_name("project")
                                .num_args(1..)
                                .action(ArgAction::Append)
                                .long("project")
                                .help("Project name(s) to be added"))
                            .arg(Arg::new("project-sub")
                                .value_name("project")
                                .num_args(1..)
                                .action(ArgAction::Append)
                                .long("no-project")
                                .help("Project name(s) to be removed"))
                            .arg(Arg::new("tag-add")
                                .value_name("environment:tag")
                                .value_parser(environment_tag_validator)
                                .num_args(1..)
                                .action(ArgAction::Append)
                                .long("tag")
                                .help("Tag name(s) to be added"))
                            .arg(Arg::new("tag-sub")
                                .value_name("environment:tag")
                                .value_parser(environment_tag_validator)
                                .num_args(1..)
                                .action(ArgAction::Append)
                                .long("no-tag")
                                .help("Tag name(s) to be subtracted"))
                            .arg(push_dry_run_arg())
                            .arg(push_no_dry_run_arg())
                            .arg(push_check_owner_arg())
                            .arg(push_no_check_owner_arg())
                            .arg(push_local_arg())
                            .arg(push_no_local_arg())
                            .arg(push_coerce_params_arg())
                            .arg(push_no_coerce_params_arg())
                            .arg(push_include_params_arg())
                            .arg(push_no_include_params_arg())
                            .arg(push_include_secrets_arg())
                            .arg(push_no_include_secrets_arg())
                            .arg(push_include_templates_arg())
                            .arg(push_no_include_templates_arg())
                            .arg(Arg::new("region")
                                .long("region")
                                .default_value("us-east-1")
                                .value_parser(REGION_VALUES)
                                .hide_possible_values(true) // list is too long, but want check
                                .help("Region where push tasks run (create only)"))
                            .arg(Arg::new("service")
                                .long("service")
                                .default_value("ssm")
                                .value_parser(["ssm", "secretsmanager"])
                                .help("Service for the push to use (create only)")),
                        Command::new(SYNC_SUBCMD)
                            .visible_aliases(SYNC_ALIASES)
                            .about("Manually initiate action on existing push")
                            .arg(integration_name_opt())
                            .arg(push_name_arg())
                            .arg(push_dry_run_arg())
                            .arg(push_no_dry_run_arg())
                            .arg(push_check_owner_arg())
                            .arg(push_no_check_owner_arg())
                            .arg(push_coerce_params_arg())
                            .arg(push_no_coerce_params_arg())
                            .arg(push_include_params_arg())
                            .arg(push_no_include_params_arg())
                            .arg(push_include_secrets_arg())
                            .arg(push_no_include_secrets_arg())
                            .arg(push_include_templates_arg())
                            .arg(push_no_include_templates_arg()),
                        Command::new(TASK_STEPS_SUBCMD)
                            .visible_aliases(TASK_STEPS_ALIASES)
                            .about("List task steps for the specified CloudTruth push")
                            .arg(integration_name_opt())
                            .arg(push_name_arg())
                            .arg(values_flag().help("Show push task step info values"))
                            .arg(show_times_arg())
                            .arg(table_format_options().help("Push task steps info format")),
                        Command::new(TASKS_SUBCMD)
                            .visible_aliases(TASKS_ALIASES)
                            .about("List tasks for the specified CloudTruth push")
                            .arg(integration_name_opt())
                            .arg(push_name_arg())
                            .arg(values_flag().help("Show push task info values"))
                            .arg(show_times_arg())
                            .arg(table_format_options().help("Push task info format")),
                    ]),
                Command::new(IMPORT_SUBCMD)
                    .visible_aliases(IMPORT_ALIASES)
                    .about("Manage CloudTruth imports")
                    .subcommands(vec![
                        Command::new(DELETE_SUBCMD)
                            .visible_aliases(DELETE_ALIASES)
                            .about("Delete a CloudTruth import")
                            .arg(confirm_flag())
                            .arg(integration_name_opt())
                            .arg(pull_name_arg()),
                        Command::new(GET_SUBCMD)
                            .about("Gets all the information for the specified CloudTruth import")
                            .arg(pull_name_arg())
                            .arg(integration_name_opt()),
                        Command::new(LIST_SUBCMD)
                            .visible_aliases(LIST_ALIASES)
                            .about("List CloudTruth imports")
                            .arg(integration_name_opt())
                            .arg(values_flag().help("Show import info values"))
                            .arg(show_times_arg())
                            .arg(table_format_options().help("Format for import info")),
                        Command::new(SET_SUBCMD)
                            .visible_aliases(SET_ALIASES)
                            .about("Create/modify CloudTruth integration import")
                            .arg(pull_name_arg())
                            .arg(integration_name_opt().help("Integration name (required on create)"))
                            .arg(rename_option().help("New import name"))
                            .arg(description_option().help("Description for the import"))
                            .arg(Arg::new("dry-run")
                                .long("dry-run")
                                .action(ArgAction::SetTrue)
.help("Check that the import will work without doing it."))
                            .arg(Arg::new("resource")
                                .long("resource")
                                .help(concat!(
                                    "Resource string (required for create, [default: ",
                                    "'/{{ environment} }/{{ project }}/{{ parameter }}'])"
                                )))
                            .arg(Arg::new("region")
                                .long("region")
                                .default_value("us-east-1")
                                .value_parser(REGION_VALUES)
                                .hide_possible_values(true) // list is too long, but want check
                                .help("Region where import tasks run (create only)"))
                            .arg(Arg::new("service")
                                .long("service")
                                .default_value("ssm")
                                .value_parser(["ssm", "secretsmanager"])
                                .help("Service for the import to use (create only)")),
                        Command::new(SYNC_SUBCMD)
                            .visible_aliases(SYNC_ALIASES)
                            .about("Manually initiate action on existing import")
                            .arg(pull_name_arg())
                            .arg(integration_name_opt()),
                        Command::new(TASK_STEPS_SUBCMD)
                            .visible_aliases(TASK_STEPS_ALIASES)
                            .about("List task steps for the specified CloudTruth import")
                            .arg(integration_name_opt())
                            .arg(pull_name_arg())
                            .arg(values_flag().help("Show import task step info values"))
                            .arg(show_times_arg())
                            .arg(table_format_options().help("Import task step info format")),
                        Command::new(TASKS_SUBCMD)
                            .visible_aliases(TASKS_ALIASES)
                            .about("List tasks for the specified CloudTruth import")
                            .arg(pull_name_arg())
                            .arg(integration_name_opt())
                            .arg(values_flag().help("Show import task info values"))
                            .arg(show_times_arg())
                            .arg(table_format_options().help("Format for import task info")),

                    ]),
            ]))
        .subcommand(Command::new("users")
            .visible_aliases(["user", "us", "u"])
            .about("Work with CloudTruth users")
            .subcommands(vec![
                Command::new("current")
                    .visible_aliases(["cur", "c"])
                    .about("Display information about current user"),
                Command::new(DELETE_SUBCMD)
                    .visible_aliases(DELETE_ALIASES)
                    .about("Delete specified CloudTruth account")
                    .arg(name_arg().help("Account name"))
                    .arg(confirm_flag()),
                Command::new(GET_SUBCMD)
                    .about("Get detailed CloudTruth user information")
                    .arg(name_arg().help("Account name")),
                Command::new(LIST_SUBCMD)
                    .visible_aliases(LIST_ALIASES)
                    .about("List CloudTruth users")
                    .arg(show_times_arg())
                    .arg(values_flag().help("Display account information/values"))
                    .arg(table_format_options().help("Format for account values data")),
                Command::new(SET_SUBCMD)
                    .visible_aliases(SET_ALIASES)
                    .about("Create/update a CloudTruth service account")
                    .arg(name_arg().help("Account name"))
                    .arg(description_option().help("Account's description"))
                    .arg(role_arg()
                        .help("Account role [default: viewer (on create)]")),
                Command::new("invitations")
                    .visible_aliases(["invitation", "invite", "inv", "in", "i"])
                    .about("Manage user invitations")
                    .subcommands(vec![
                        Command::new(DELETE_SUBCMD)
                            .visible_aliases(DELETE_ALIASES)
                            .about("Delete a user invitation")
                            .arg(invitation_name_arg())
                            .arg(confirm_flag()),
                        Command::new(LIST_SUBCMD)
                            .visible_aliases(LIST_ALIASES)
                            .about("List user invitations")
                            .arg(values_flag().help("Display invitation values"))
                            .arg(table_format_options().help("Format for invitation values")),
                        Command::new("resend")
                            .visible_aliases(["re", "r"])
                            .about("Resend the user invitation to the specified user")
                            .arg(invitation_name_arg()),
                        Command::new(SET_SUBCMD)
                            .visible_aliases(SET_ALIASES)
                            .about("Create/update a CloudTruth user invitation")
                            .arg(invitation_name_arg())
                            .arg(role_arg().help("Role for invited user [default: viewer (on create)]")),
                    ])
            ])
        )
        .subcommand(Command::new("groups")
            .visible_aliases(["group", "grp", "gr", "g"])
            .about("Manage CloudTruth user groups ")
            .subcommands(vec![
                Command::new(DELETE_SUBCMD)
                    .visible_aliases(DELETE_ALIASES)
                    .about("Delete specified CloudTruth user group")
                    .arg(name_arg().help("Group name"))
                    .arg(confirm_flag()),
                Command::new(GET_SUBCMD)
                    .about("Get detailed CloudTruth user group information")
                    .arg(name_arg().help("Group name")),
                Command::new(LIST_SUBCMD)
                    .visible_aliases(LIST_ALIASES)
                    .about("List CloudTruth user groups")
                    .arg(show_times_arg())
                    .arg(values_flag().help("Display group information/values"))
                    .arg(table_format_options().help("Format for group values data")),
                Command::new(SET_SUBCMD)
                    .visible_aliases(SET_ALIASES)
                    .about("Create/update a CloudTruth user group")
                    .arg(name_arg().help("Group name"))
                    .arg(description_option().help("Group description"))
                    .arg(rename_option().help("Rename the group"))
                    .arg(add_user_option())
                    .arg(remove_user_option())
            ])
        )
        .subcommand(Command::new("schema")
            .about("View CloudTruth OpenAPI schema")
            .subcommands([
                Command::new("server")
                    .visible_aliases(["serv", "s"])
                    .arg(schema_format_arg())
                    .disable_version_flag(true)
                    .arg(schema_version_arg())
                    .about("Show the schema in use by the server"),
                Command::new("local")
                    .visible_aliases(["loc", "l"])
                    .arg(schema_format_arg())
                    .disable_version_flag(true)
                    .arg(schema_version_arg())
                    .about("Show the schema used to compile the CLI"),
                Command::new(DIFF_SUBCMD)
                    .visible_aliases(DIFF_ALIASES)
                    .arg(schema_format_arg())
                    .disable_version_flag(true)
                    .arg(schema_version_arg())
                    .about("Compare the server and local schemas"),
            ])
        )
        .subcommand(Command::new("versions")
            .visible_aliases(["version", "vers", "ver", "ve", "v"])
            .about("Manage CloudTruth CLI versions")
            .subcommands([
                Command::new(GET_SUBCMD)
                    .arg(Arg::new("latest")
                        .short('l')
                        .long("latest")
                        .action(ArgAction::SetTrue)
.help("Get the latest CLI version from the server"))
                    .about("Get the running CLI version"),
                Command::new("check")
                    .visible_aliases(["ch", "c"])
                    .about("Check the CLI is running the latest version")
                    .arg(Arg::new("quiet")
                        .short('q')
                        .long("quiet")
                        .action(ArgAction::SetTrue)
.help("Do not print version, just return error on outdated version.")),
                Command::new("install")
                    .visible_aliases(["inst", "in", "i"])
                    .about("Update to the latest CLI version")
                    .arg(Arg::new("force")
                        .short('f')
                        .long("force")
                        .action(ArgAction::SetTrue)
.help("Re-install even if already running the latest version"))
                    .arg(Arg::new("quiet")
                        .short('q')
                        .long("quiet")
                        .action(ArgAction::SetTrue)
.help("Do not print version, just return error on outdated version."))
            ])
        )
        .subcommand(Command::new("import")
            .visible_aliases(["imp", "im"])
            .about("Perform imports into the CloudTruth environment")
            .subcommands([
                Command::new("parameters")
                    .visible_aliases(["parameter", "param", "par", "pa", "p"])
                    .about("Import parameter values into a specified project and environment")
                    .args([
                        Arg::new("project")
                            .required(true)
                            .index(1)
                            .help("Project name into which parameters are imported"),
                        Arg::new("file")
                            .required(true)
                            .index(2)
                            .help("File that contains the text to import"),
                        Arg::new("environment")
                            .short('e')
                            .long("environment")
                            .alias("env")
                            .required(false)
                            .help("Environment name into which parameters are imported"),
                        Arg::new("preview")
                            .long("preview")
                            .action(ArgAction::SetTrue)
.help("Simulate the import without saving any values"),
                        Arg::new("no-inherit")
                            .short('n')
                            .long("no-inherit")
                            .action(ArgAction::SetTrue)
.help("Do NOT inherit duplicate parameter values"),
                        Arg::new("ignore-param")
                            .short('i')
                            .long("ignore")
                            .value_name("param-name")
                            .num_args(1..)
                            .action(ArgAction::Append)
                            .help("Parameters from the file to ignore"),
                        Arg::new("secret-param")
                            .long("secret")
                            .value_name("param-name")
                            .num_args(1..)
                            .action(ArgAction::Append)
                            .help("Parameters from the file to treat as secrets"),
                        secrets_display_flag().help("Display secret values"),
                        table_format_options().help("Format for imported parameter"),
                        show_times_arg().help("Show import values created times")
                    ])
            ])
        )
        .subcommand(Command::new("parameter-types")
            .visible_aliases(["parameter-type", "param-types", "param-type", "types", "type", "ty"])
            .about("Manage parameter types in the CloudTruth environment")
            .subcommands([
                Command::new(DELETE_SUBCMD)
                    .visible_aliases(DELETE_ALIASES)
                    .about("Delete specified CloudTruth parameter type")
                    .args([
                        name_arg().help("Parameter type name"),
                        confirm_flag(),
                    ]),
                Command::new(LIST_SUBCMD)
                    .visible_aliases(LIST_ALIASES)
                    .about("List CloudTruth parameter types")
                    .args([
                        values_flag().help("Display parameter type information/values"),
                        show_times_arg(),
                        table_format_options().help("Display parameter type value info format"),
                        Arg::new("rules")
                            .long("rules")
                            .action(ArgAction::SetTrue)
.help("Display the parameter type rules."),
                    ]),
                Command::new(SET_SUBCMD)
                    .visible_aliases(SET_ALIASES)
                    .about("Set parameter type and rules")
                    .args([
                        name_arg().help("Parameter type name"),
                        rename_option().help("New parameter type name"),
                        parent_arg().help("Parameter type parent"),
                        description_option().help("Parameter type description"),
                        rule_max_arg(),
                        rule_no_max_arg(),
                        rule_min_arg(),
                        rule_no_min_arg(),
                        rule_max_len_arg(),
                        rule_no_max_len_arg(),
                        rule_min_len_arg(),
                        rule_no_min_len_arg(),
                        rule_regex_arg(),
                        rule_no_regex_arg(),
                    ]),
                Command::new(TREE_SUBCMD)
                        .visible_aliases(TREE_ALIASES)
                        .about("Show a tree representation of the parameter types"),
            ])
        )
        .subcommand(Command::new("generate")
            .visible_aliases(["gen", "ge"])
            .about("Generate items using CloudTruth service")
            .subcommands([
                Command::new("password")
                    .visible_aliases(["passwd", "pass", "pw", "pa"])
                    .about("Generate a password and print to console")
                    .args([
                        Arg::new("length")
                            .long("length")
                            .value_parser(value_parser!(i32))
                            .default_value("15")
                            .help("Number of characters"),
                        Arg::new("hardware")
                            .long("hardware")
                            .action(ArgAction::SetTrue)
.help("Require hardware-based entropy"),
                        Arg::new("uppercase")
                            .long("uppercase")
                            .action(ArgAction::SetTrue)
.help("Require uppercase character"),
                        Arg::new("lowercase")
                            .long("lowercase")
                            .action(ArgAction::SetTrue)
.help("Require lowercase character"),
                        Arg::new("number")
                            .long("number")
                            .action(ArgAction::SetTrue)
.help("Require numeric character"),
                        Arg::new("symbol")
                            .long("symbol")
                            .action(ArgAction::SetTrue)
.help("Require symbol character"),
                        Arg::new("space")
                            .long("space")
                            .action(ArgAction::SetTrue)
.help("Require space character"),
                        Arg::new("no-hardware")
                            .long("no-hardware")
                            .action(ArgAction::SetTrue)
.help("Do not require hardware-based entropy"),
                        Arg::new("no-uppercase")
                            .long("no-uppercase")
                            .action(ArgAction::SetTrue)
.help("Do not require uppercase characters"),
                        Arg::new("no-lowercase")
                            .long("no-lowercase")
                            .action(ArgAction::SetTrue)
.help("Do not require lowercase character"),
                        Arg::new("no-number")
                            .long("no-number")
                            .action(ArgAction::SetTrue)
.help("Do not require numeric character"),
                        Arg::new("no-symbol")
                            .long("no-symbol")
                            .action(ArgAction::SetTrue)
.help("Do not require symbol character"),
                        Arg::new("no-space")
                            .long("no-space")
                            .action(ArgAction::SetTrue)
.help("Do not require space character"),
                    ])
            ])
        )
        .subcommand(Command::new("backup")
            .visible_aliases(["back", "ba"])
            .about("Manage backups of CloudTruth data")
            .subcommands([
                Command::new("snapshot")
                    .visible_aliases(["snap", "sn"])
                    .about("Take a snapshot of project/environment/type data for external storage")
                    .args([
                        serialized_format_arg().help("Backup snapshot format"),
                        confirm_flag(),
                    ])
            ])
        )
}

/// Writes the completions script for a shell.
pub fn write_completions(shell: Shell, out: &mut dyn Write) {
    let mut app = build_cli();
    // Short names of commands make these scripts over 10 times larger, which slows down the shell.
    if matches!(shell, Shell::Elvish | Shell::Fish | Shell::PowerShell) {
        app = without_aliases(app);
    }
    clap_complete::generate(shell, &mut app, binary_name(), out);
}

fn without_aliases(command: Command) -> Command {
    command.visible_alias(None).mut_subcommands(without_aliases)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &str) -> ArgMatches {
        build_cli().get_matches_from(args.split(' '))
    }

    #[test]
    fn arguments() {
        let matches = parse("cloudtruth projects list --format table");
        let (_, projects) = matches.subcommand().unwrap();
        let (_, list) = projects.subcommand().unwrap();
        assert_eq!(list.value_of(FORMAT_OPT), Some("table"));
        assert!(list.is_given(FORMAT_OPT));
        assert!(!list.is_present(VALUES_FLAG));
        assert!(show_values(list));
        // not arguments of this command
        assert!(!list.is_present("local"));
        assert!(!list.is_given("local"));
        assert_eq!(list.value_of("local"), None);
        assert!(list.values_of("local").is_empty());

        let matches = parse("cloudtruth projects list");
        let (_, projects) = matches.subcommand().unwrap();
        let (_, list) = projects.subcommand().unwrap();
        assert_eq!(list.value_of(FORMAT_OPT), Some("table"));
        assert!(!list.is_given(FORMAT_OPT));
        assert!(!show_values(list));

        let matches = parse("cloudtruth run -s A=1 B=2 -s C=3 -- ls -l");
        let run = matches.subcommand_matches("run").unwrap();
        assert_eq!(run.values_of("set"), ["A=1", "B=2", "C=3"]);
        assert_eq!(run.values_of("arguments"), ["ls", "-l"]);
    }
}
