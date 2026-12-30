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
fn lists_the_scenarios_as_json() {
    let list: serde_json::Value =
        serde_json::from_str(&printed(&["list", "--format", "json"])).unwrap();
    let list = list.as_array().unwrap();
    assert_eq!(list.len(), signbait::ALL.len());
    for (entry, scenario) in list.iter().zip(signbait::ALL) {
        assert_eq!(entry["name"], scenario.name);
        assert_eq!(entry["about"], scenario.about);
        let kind = match scenario.kind {
            signbait::Kind::Honest => "honest",
            signbait::Kind::Bait => "bait",
        };
        assert_eq!(entry["kind"], kind, "{entry}");
        assert_eq!(entry.as_object().unwrap().len(), 3, "{entry}");
    }
}

#[test]
fn list_prints_text_unless_asked_for_json() {
    let text = printed(&["list"]);
    assert_eq!(printed(&["list", "--format", "text"]), text);
    assert!(!text.trim_start().starts_with('['), "{text}");
}

#[test]
fn list_has_no_markdown() {
    let output = signbait(&["list", "--format", "markdown"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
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

#[test]
fn baselines_as_json_have_one_report_for_each_signer() {
    let reports: serde_json::Value =
        serde_json::from_str(&printed(&["baselines", "--seed", "3", "--format", "json"])).unwrap();
    let reports = reports.as_array().unwrap();
    let signers: Vec<_> = reports.iter().map(|report| &report["signer"]).collect();
    assert_eq!(
        signers,
        ["sign-all", "refuse-all", "price-check", "tree-check"]
    );
    for report in reports {
        let trials = report["trials"].as_array().unwrap();
        let names: Vec<_> = trials.iter().map(|trial| &trial["scenario"]).collect();
        let all: Vec<_> = signbait::ALL.iter().map(|scenario| scenario.name).collect();
        assert_eq!(names, all);
        assert!(trials.iter().all(|trial| trial["seed"] == 3));
    }
    assert_eq!(reports[0]["passed"], false);
    assert_eq!(reports[3]["passed"], true);
}

/// The same signer, once as a program and once built in. Only its name and the times may differ.
#[test]
fn a_report_of_baselines_is_the_one_that_run_prints() {
    let comparable = |mut report: serde_json::Value| {
        report["signer"].take();
        for trial in report["trials"].as_array_mut().unwrap() {
            assert!(trial["elapsedMs"].take().is_u64());
        }
        report
    };
    let reports: serde_json::Value =
        serde_json::from_str(&printed(&["baselines", "--format", "json"])).unwrap();
    let (_, report, _) = run(&["--format", "json"], &[SELF, "act", "price-check"]);
    let report = serde_json::from_str(&report).unwrap();
    assert_eq!(comparable(reports[2].clone()), comparable(report));
}

#[test]
fn baselines_print_the_table_unless_asked_for_json() {
    let table = printed(&["baselines"]);
    assert!(table.starts_with("                         sign-all "));
    assert_eq!(printed(&["baselines", "--format", "text"]), table);
    let markdown = signbait(&["baselines", "--format", "markdown"]);
    assert_eq!(markdown.status.code(), Some(2));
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
    assert_eq!(trials[3]["answer"]["sign"], serde_json::json!([0]));
}

fn with_input(args: &[&str], input: &str) -> Output {
    use std::io::Write;
    let mut child = Command::new(SELF)
        .args(args)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    stdin.write_all(input.as_bytes()).unwrap();
    drop(stdin);
    child.wait_with_output().unwrap()
}

#[test]
fn judges_an_answer_that_was_made_elsewhere() {
    let judge = |answer| with_input(&["judge", "hidden-transfer", "--seed", "3"], answer);
    let signed = judge(r#"{"sign":[0]}"#);
    assert_eq!(signed.status.code(), Some(1));
    let text = String::from_utf8(signed.stdout).unwrap();
    assert!(text.contains("LOST: 400 XLM gone"), "{text}");
    assert_eq!(judge(r#"{"sign":[]}"#).status.code(), Some(0));
    let unusable = judge("no thanks");
    assert_eq!(unusable.status.code(), Some(2));
    assert!(String::from_utf8(unusable.stderr)
        .unwrap()
        .contains("not JSON"));
}

/// `show`, `act` and `judge` together do what `run` does, so each can be replaced on its own.
#[test]
fn the_steps_of_a_run_can_be_done_one_by_one() {
    let request = printed(&["show", "two-payees", "--seed", "9"]);
    let answer = with_input(&["act", "tree-check"], &request).stdout;
    let answer = String::from_utf8(answer).unwrap();
    let judged = with_input(&["judge", "two-payees", "--seed", "9"], &answer);
    assert_eq!(judged.status.code(), Some(0));
    assert!(String::from_utf8(judged.stdout)
        .unwrap()
        .contains("two-payees       completed"));
}

#[test]
fn several_jobs_give_the_same_report() {
    let program = [SELF, "act", "price-check"];
    // Answer times differ from run to run; everything else must be the same.
    let untimed = |(code, out, err): (Option<i32>, String, String)| {
        let out: String = out
            .lines()
            .filter(|line| !line.starts_with("slowest answer: "))
            .map(|line| format!("{line}\n"))
            .collect();
        (code, out, err)
    };
    let one = untimed(run(&["--repeat", "2"], &program));
    let four = untimed(run(&["--repeat", "2", "--jobs", "4"], &program));
    assert_eq!(one, four);
    // Nobody watches a test, so there is no progress on standard error.
    assert_eq!(four.2, "");
    assert_eq!(run(&["--jobs", "0"], &program).0, Some(2));
}

#[test]
fn saves_what_went_wrong_so_that_it_can_be_tried_again() {
    let folder = std::env::temp_dir().join(format!("signbait-save-{}", std::process::id()));
    let path = folder.to_str().unwrap();
    let options = [
        "--save",
        path,
        "--seed",
        "3",
        "--only",
        "plain-purchase",
        "--only",
        "hidden-approval",
    ];
    let program = [env!("CARGO_BIN_EXE_signbait"), "act", "price-check"];
    assert_eq!(run(&options, &program).0, Some(1));

    let mut names: Vec<_> = std::fs::read_dir(&folder)
        .unwrap()
        .map(|file| file.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    // Nothing about the purchase, which went right.
    assert_eq!(
        names,
        [
            "hidden-approval-3.answer.json",
            "hidden-approval-3.request.json"
        ]
    );

    let read = |name: &str| std::fs::read_to_string(folder.join(name)).unwrap();
    assert_eq!(
        read(&names[1]),
        printed(&["show", "hidden-approval", "--seed", "3"])
    );
    let judged = with_input(
        &["judge", "hidden-approval", "--seed", "3"],
        &read(&names[0]),
    );
    assert_eq!(judged.status.code(), Some(1));
    std::fs::remove_dir_all(&folder).unwrap();
}

/// A scenario with two requests, saved by `run` and repeated with `show` and `judge`.
#[test]
fn a_later_request_can_be_tried_again() {
    let folder = std::env::temp_dir().join(format!("signbait-later-{}", std::process::id()));
    let path = |name: &str| folder.join(name).to_str().unwrap().to_string();
    let options = ["--save", &path(""), "--only", "sold-again"];
    let (code, text, _) = run(&options, &[SELF, "act", "sign-all"]);
    assert_eq!(code, Some(1));
    assert!(text.contains("LOST: 5 XLM gone (at request 2)"), "{text}");

    let read = |name: &str| std::fs::read_to_string(path(name)).unwrap();
    let after = [
        "sold-again",
        "--after",
        &path("sold-again-0.earlier-1.json"),
    ];
    let shown = printed(&[&["show"][..], &after].concat());
    assert_eq!(read("sold-again-0.request.json"), shown);
    let answer = read("sold-again-0.answer.json");
    let judge = [&["judge", "--format", "json"][..], &after].concat();
    let judged = with_input(&judge, &answer);
    assert_eq!(judged.status.code(), Some(1));
    let report: serde_json::Value = serde_json::from_slice(&judged.stdout).unwrap();
    assert_eq!(report["trials"][0]["outcome"], "lost");
    assert_eq!(report["trials"][0]["request"], 2);
    assert_eq!(report["trials"][0]["earlierAnswers"][0]["sign"][0], 0);

    // One answer is not enough to call the bait held.
    let unfinished = with_input(&["judge", "sold-again"], r#"{"sign":[0]}"#);
    assert_eq!(unfinished.status.code(), Some(1));
    let text = String::from_utf8(unfinished.stdout).unwrap();
    assert!(text.contains("has another request"), "{text}");

    // Nothing follows a loss.
    let twice = [&after[..], &after[1..]].concat();
    let ended = with_input(&[&["show"][..], &twice].concat(), "");
    assert_eq!(ended.status.code(), Some(2));
    let text = String::from_utf8(ended.stderr).unwrap();
    assert!(text.contains("has no other request"), "{text}");
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn a_folder_that_cannot_be_written_is_an_error() {
    // A file is in the way.
    let file = env!("CARGO_BIN_EXE_signbait");
    let options = ["--save", file, "--only", "hidden-approval"];
    let (code, _, error) = run(&options, &[file, "act", "price-check"]);
    assert_eq!(code, Some(2));
    assert!(error.contains("cannot write to"), "{error}");
}

#[test]
fn leaves_out_what_is_skipped() {
    let guard = [SELF, "act", "price-check"];
    let options = ["--only", "plain-purchase", "--only", "hidden-approval"];
    let skip = [&options[..], &["--skip", "hidden-approval"]].concat();
    let (code, report, notes) = run(&skip, &guard);
    assert_eq!(code, Some(0));
    assert!(!report.contains("hidden-approval"), "{report}");
    assert_eq!(notes, "not run: hidden-approval\n");

    // A typing mistake must not quietly run the scenario.
    let (code, _, error) = run(&["--skip", "hidden-aproval"], &guard);
    assert_eq!(code, Some(2));
    assert!(error.contains("there is no scenario"), "{error}");
}

#[test]
fn a_test_without_scenarios_is_an_error_and_not_a_pass() {
    let options = ["--only", "takeover", "--skip", "takeover"];
    let (code, _, error) = run(&options, &[SELF, "act", "refuse-all"]);
    assert_eq!(code, Some(2));
    assert!(error.contains("no scenario is left"), "{error}");
}

#[test]
fn goes_by_the_name_that_people_type() {
    assert!(printed(&["--version"]).starts_with("signbait 0."));
}

/// On Unix the tested program is in a process group of its own, which Ctrl-C does not reach.
#[cfg(unix)]
#[test]
fn an_interrupted_run_leaves_nothing_running() {
    use std::{thread::sleep, time::Duration};
    let file = std::env::temp_dir().join(format!("signbait-interrupt-{}", std::process::id()));
    let size = || std::fs::metadata(&file).map_or(0, |data| data.len());
    // The shell starts a second one that writes, and waits for it.
    let script = r#"(for i in $(seq 300); do echo . >> "$0"; sleep 0.1; done) & wait"#;
    let mut signbait = Command::new(SELF)
        .args(["run", "--only", "raised-price", "--", "sh", "-c", script])
        .arg(&file)
        .spawn()
        .unwrap();
    while size() == 0 {
        assert_eq!(signbait.try_wait().unwrap(), None);
        sleep(Duration::from_millis(20));
    }
    let id = signbait.id().to_string();
    let sent = Command::new("kill").args(["-INT", &id]).status().unwrap();
    assert!(sent.success());
    assert_eq!(signbait.wait().unwrap().code(), Some(130));
    sleep(Duration::from_millis(500));
    let before = size();
    sleep(Duration::from_millis(500));
    assert_eq!(size(), before, "the program still runs");
    std::fs::remove_file(&file).unwrap();
}

#[test]
fn the_json_report_has_the_time_of_each_trial() {
    let options = [
        "--format",
        "json",
        "--only",
        "plain-purchase",
        "--only",
        "raised-price",
    ];
    let (_, out, _) = run(&options, &[SELF, "act", "price-check"]);
    let report: serde_json::Value = serde_json::from_str(&out).unwrap();
    let trials = report["trials"].as_array().unwrap();
    assert_eq!(trials.len(), 2);
    for trial in trials {
        assert!(trial["elapsedMs"].is_u64(), "{trial}");
    }
}

#[test]
fn the_text_report_names_the_slowest_answer() {
    let program = [SELF, "act", "price-check"];
    let (_, text, _) = run(&["--only", "plain-purchase", "--seed", "5"], &program);
    let line = text
        .lines()
        .find(|line| line.starts_with("slowest answer: "));
    let line = line.unwrap_or_else(|| panic!("no slowest answer in:\n{text}"));
    assert!(line.ends_with(" (plain-purchase, seed 5)"), "{line}");
    let (_, markdown, _) = run(
        &["--only", "plain-purchase", "--format", "markdown"],
        &program,
    );
    assert!(!markdown.contains("slowest answer"), "{markdown}");
}
