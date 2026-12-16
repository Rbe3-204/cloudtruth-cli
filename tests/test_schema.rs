use cloudtruth_config::yaml;
use cloudtruth_test_harness::prelude::*;
use serde_json::Value;
use std::str;

#[test]
#[use_harness]
fn test_schema() {
    let default_cmd = cloudtruth!("schema server").assert().success();
    let default_text = &default_cmd.get_output().stdout;
    let default = yaml::from_str::<Value>(str::from_utf8(default_text).unwrap()).unwrap();

    let yaml_cmd = cloudtruth!("schema server --format yaml")
        .assert()
        .success();
    let yaml_text = &yaml_cmd.get_output().stdout;
    let yaml = yaml::from_str::<Value>(str::from_utf8(yaml_text).unwrap()).unwrap();

    let json_cmd = cloudtruth!("schema server -f json").assert().success();
    let json_text = &json_cmd.get_output().stdout;
    let json = serde_json::from_slice::<serde_json::Value>(json_text).unwrap();

    assert_eq!(default_text, yaml_text);
    assert_eq!(default, yaml);
    assert_eq!(default, json)
}
