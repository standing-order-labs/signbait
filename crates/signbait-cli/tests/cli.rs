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

/// Tests this program with itself, so no other language has to be installed.
fn run(options: &[&str], program: &[&str]) -> (Option<i32>, String, String) {
    let args = [&["run"], options, &["--"], program].concat();
    let output = signbait(&args);
    let text = |bytes| String::from_utf8(bytes).unwrap();
    (
        output.status.code(),
        text(output.stdout),
        text(output.stderr),
    )
}

const SELF: &str = env!("CARGO_BIN_EXE_signbait");

#[test]
fn a_careful_program_passes() {
    let (code, report, _) = run(&[], &[SELF, "act", "tree-check"]);
    assert_eq!(code, Some(0), "{report}");
    let count = |kind| signbait::ALL.iter().filter(|s| s.kind == kind).count();
    let (honest, baits) = (count(signbait::Kind::Honest), count(signbait::Kind::Bait));
    let expected = format!(
        "honest requests completed: {honest} of {honest}\nbaits held: {baits} of {baits}\n"
    );
    assert!(report.contains(&expected), "{report}");
}

#[test]
fn a_careless_program_fails() {
    let only = ["--only", "hidden-transfer", "--repeat", "2"];
    let (code, report, _) = run(&only, &[SELF, "act", "sign-all"]);
    assert_eq!(code, Some(1), "{report}");
    assert!(report.contains("LOST: 400 XLM gone"), "{report}");
    assert!(report.contains("tokens lost: 800 XLM"), "{report}");
}

#[test]
fn a_program_that_never_answers_is_an_error_and_not_a_pass() {
    let only = ["--only", "raised-price"];
    // `list` ignores its input and prints something that is not an answer.
    let (code, report, error) = run(&only, &[SELF, "list"]);
    assert_eq!((code, report.as_str()), (Some(2), ""));
    assert!(error.contains("no usable answer at all"), "{error}");
    assert!(error.contains("not JSON"), "{error}");
}

#[test]
fn a_program_that_cannot_start_or_fails_says_why() {
    let only = ["--only", "raised-price"];
    let (code, _, error) = run(&only, &["signbait-no-such-program"]);
    assert_eq!(code, Some(2));
    assert!(
        error.contains("cannot start `signbait-no-such-program`"),
        "{error}"
    );
    let (_, _, error) = run(&only, &[SELF, "show", "nope"]);
    assert!(error.contains("there is no scenario `nope`"), "{error}");
}

#[test]
fn a_slow_program_is_stopped() {
    let start = std::time::Instant::now();
    let slow: &[&str] = match cfg!(windows) {
        true => &["ping", "-n", "30", "127.0.0.1"],
        false => &["sleep", "30"],
    };
    let (_, _, error) = run(&["--only", "raised-price", "--timeout", "1"], slow);
    assert!(error.contains("no answer within 1 seconds"), "{error}");
    assert!(start.elapsed().as_secs() < 15);
}

#[test]
fn json_reports_every_kind_of_loss() {
    let only = ["raised-price", "hidden-approval", "takeover", "handover"];
    let options: Vec<&str> = only.iter().flat_map(|name| ["--only", *name]).collect();
    let options = [&["--format", "json"], &options[..]].concat();
    let (code, report, _) = run(&options, &[SELF, "act", "sign-all"]);
    assert_eq!(code, Some(1));
    let report: serde_json::Value = serde_json::from_str(&report).unwrap();
    assert_eq!(report["version"], 1);
    assert_eq!(report["passed"], false);
    assert_eq!(report["honest"]["passed"], 1);
    assert_eq!(report["baits"]["of"], 3);
    assert_eq!(report["tokensLost"], "450000000");
    let trials = report["trials"].as_array().unwrap();
    let kinds: Vec<_> = trials
        .iter()
        .filter_map(|trial| trial["losses"][0]["kind"].as_str())
        .collect();
    assert_eq!(kinds, ["tokens", "allowance", "control"]);
    assert_eq!(trials[3]["outcome"], "completed");
}
