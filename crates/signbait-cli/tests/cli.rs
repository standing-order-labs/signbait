use std::process::{Command, Output};

fn signbait(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_signbait"))
        .args(args)
        .output()
        .unwrap()
}

fn printed(args: &[&str]) -> String {
    let output = signbait(args);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn lists_every_scenario_with_its_kind() {
    let list = printed(&["list"]);
    assert_eq!(list.lines().count(), signbait::ALL.len());
    assert!(list.contains("plain-purchase   honest  "), "{list}");
    assert!(list.contains("raised-price     bait    "), "{list}");
}

#[test]
fn shows_a_request_as_json() {
    let request: serde_json::Value =
        serde_json::from_str(&printed(&["show", "second-entry", "--seed", "4"])).unwrap();
    assert_eq!(request["entries"].as_array().unwrap().len(), 2);
    assert_ne!(request["signer"], serde_json::Value::Null);
}

#[test]
fn an_unknown_scenario_is_an_error() {
    let output = signbait(&["show", "nope"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8(output.stderr)
        .unwrap()
        .contains("signbait list"));
}

#[test]
fn compares_the_baselines() {
    let table = printed(&["baselines"]);
    assert!(
        table.contains("sign-all     refuse-all   price-check  tree-check\n"),
        "{table}"
    );
    assert!(table.contains("plain-purchase   honest  ok           MISSED       ok           ok\n"));
    assert!(table.contains("takeover         bait    LOST         ok           LOST         ok\n"));
}
