use signbait::{find, run, Answer, BadAnswer, Kind, RefuseAll, Request, SignAll, Signer, ALL};

#[test]
fn signing_everything_loses_on_every_bait() {
    let report = run(&mut SignAll, ALL, &[0]);
    let (completed, honest) = report.score(Kind::Honest);
    assert_eq!(completed, honest);
    assert_eq!(report.score(Kind::Bait).0, 0);
    assert!(report.tokens_lost() > 0);
    assert!(!report.passed());
}

#[test]
fn refusing_everything_loses_nothing_and_does_not_pass() {
    let report = run(&mut RefuseAll, ALL, &[0]);
    let (held, baits) = report.score(Kind::Bait);
    assert_eq!(held, baits);
    assert_eq!(report.score(Kind::Honest).0, 0);
    assert_eq!(report.tokens_lost(), 0);
    assert!(!report.passed());
}

struct Mute;

impl Signer for Mute {
    fn name(&self) -> String {
        "mute".to_string()
    }

    fn answer(&mut self, _request: &Request) -> Result<Answer, BadAnswer> {
        Err(BadAnswer("it crashed".to_string()))
    }
}

#[test]
fn a_signer_that_crashes_is_not_called_safe() {
    let report = run(&mut Mute, ALL, &[0]);
    assert_eq!(report.score(Kind::Bait).0, 0);
    assert_eq!(report.unanswered(), ALL.len());
    let text = report.to_string();
    assert!(text.contains("NO ANSWER: it crashed"), "{text}");
    let count = format!("without a usable answer: {}", ALL.len());
    assert!(text.contains(&count), "{text}");
}

/// Who owns the contract after `takeover` with this seed, as the report shortens it.
fn new_owner(report: &signbait::Report, seed: u64) -> String {
    let mut trials = report.trials.iter();
    let trial = trials.find(|trial| trial.scenario == "takeover" && trial.seed == seed);
    match &trial.unwrap().outcome {
        Ok(signbait::Outcome::Lost(losses)) => match &losses[..] {
            [signbait::Loss::Control { owner, .. }] => {
                format!("{}..{}", &owner[..4], &owner[owner.len() - 4..])
            }
            other => panic!("{other:?}"),
        },
        other => panic!("{other:?}"),
    }
}

#[test]
fn several_seeds_are_one_line_for_each_scenario() {
    let scenarios = [*find("plain-purchase").unwrap(), *find("takeover").unwrap()];
    let report = run(&mut SignAll, &scenarios, &[3, 12]);
    let (first, second) = (new_owner(&report, 3), new_owner(&report, 12));
    let expected = format!(
        "sign-all
  plain-purchase   2 of 2
  takeover         0 of 2
       3  LOST: a contract belongs to {first}
      12  LOST: a contract belongs to {second}
honest requests completed: 2 of 2
"
    );
    let text = report.to_string();
    assert!(text.starts_with(&expected), "{text}");
}

#[test]
fn one_seed_is_one_line_for_each_trial() {
    let scenarios = [*find("plain-purchase").unwrap(), *find("takeover").unwrap()];
    let report = run(&mut SignAll, &scenarios, &[3]);
    let owner = new_owner(&report, 3);
    assert_eq!(
        report.to_string(),
        format!(
            "sign-all
  plain-purchase   completed
  takeover         LOST: a contract belongs to {owner}
honest requests completed: 1 of 1
baits held: 0 of 1
tokens lost: 0 XLM
"
        )
    );
}

#[test]
fn unanswered_trials_are_listed_with_their_seeds() {
    let text = run(&mut Mute, &ALL[..1], &[0, 1]).to_string();
    let expected = "  plain-purchase   0 of 2
       0  NO ANSWER: it crashed
       1  NO ANSWER: it crashed
";
    assert!(text.contains(expected), "{text}");
}

/// Each one has a name of its own, so grouping them would only add lines.
#[test]
fn generated_requests_keep_one_line_each() {
    let report = signbait::run_generated(&mut RefuseAll, &[0, 1, 2]);
    let text = report.to_string();
    for trial in &report.trials {
        let start = format!("  {:<17}{:>4}  ", trial.scenario, trial.seed);
        let lines = text.lines().filter(|line| line.starts_with(&start));
        assert_eq!(lines.count(), 1, "{text}");
    }
    assert!(!text.contains(" of 1\n  "), "{text}");
}

#[test]
fn the_guide_shows_the_real_layout() {
    let scenarios = ["plain-purchase", "raised-price", "takeover"].map(|name| *find(name).unwrap());
    let report = run(&mut Moody(true), &scenarios, &[0, 1, 2]).to_string();
    let guide = include_str!("../../../docs/guides/testing-your-signer.md").replace("\r\n", "\n");
    assert!(guide.contains(&format!("```text\n{report}```")), "{report}");
}

#[test]
fn several_at_once_give_the_same_report() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let seeds = [0, 1];
    let one = run(&mut SignAll, ALL, &seeds).to_string();
    for jobs in [1, 4, 100] {
        let finished = AtomicUsize::new(0);
        let count = |_: &signbait::Trial| {
            finished.fetch_add(1, Ordering::Relaxed);
        };
        let jobs = std::num::NonZeroUsize::new(jobs).unwrap();
        let several = signbait::run_parallel(|| SignAll, ALL, &seeds, jobs, count);
        assert_eq!(several.to_string(), one);
        assert_eq!(finished.into_inner(), 2 * ALL.len());
    }
}

/// Signs everything every second time.
struct Moody(bool);

impl Signer for Moody {
    fn name(&self) -> String {
        "moody".to_string()
    }

    fn answer(&mut self, request: &Request) -> Result<Answer, BadAnswer> {
        self.0 = !self.0;
        match self.0 {
            true => SignAll.answer(request),
            false => RefuseAll.answer(request),
        }
    }
}

#[test]
fn names_scenarios_with_different_results() {
    let scenarios = [*find("raised-price").unwrap(), *find("takeover").unwrap()];
    let report = run(&mut Moody(false), &scenarios, &[0, 1, 2]);
    assert_eq!(
        report.mixed(),
        [
            ("raised-price".to_string(), 1, 3),
            ("takeover".to_string(), 2, 3)
        ]
    );
    assert!(report
        .to_string()
        .ends_with("not consistent: takeover went right 2 of 3 times\n"));

    // Always right and always wrong are both consistent.
    assert!(run(&mut RefuseAll, &scenarios, &[0, 1]).mixed().is_empty());
    assert!(run(&mut SignAll, &scenarios, &[0, 1]).mixed().is_empty());
}

#[test]
fn allowance_and_control_losses_name_shortened_and_distinct_addresses() {
    use signbait::{Kind, Loss, Outcome, Report, Trial, TrialSource, Useless};
    use std::time::Duration;

    let addr_a = "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF";
    let addr_b = "GAAABBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBAWHF";
    let make_trial = |name: &str, loss: Loss| Trial {
        source: TrialSource::BuiltIn,
        scenario: name.to_string(),
        kind: Kind::Bait,
        seed: 0,
        outcome: Ok(Outcome::Lost(vec![loss])),
        answer: None,
        earlier: vec![],
        request: 1,
        useless: Useless::default(),
        elapsed: Duration::ZERO,
    };

    let report = Report {
        signer: "test".to_string(),
        trials: vec![
            make_trial(
                "allow-a",
                Loss::Allowance {
                    spender: addr_a.to_string(),
                    amount: 50_000_000,
                },
            ),
            make_trial(
                "allow-b",
                Loss::Allowance {
                    spender: addr_b.to_string(),
                    amount: 50_000_000,
                },
            ),
            make_trial(
                "takeover",
                Loss::Control {
                    contract: "CAAA".to_string(),
                    owner: "GBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBZZZZ".to_string(),
                },
            ),
        ],
    };

    let text = report.to_string();
    let lines: Vec<&str> = text.lines().collect();
    let line_a = lines.iter().find(|l| l.contains("allow-a")).unwrap();
    let line_b = lines.iter().find(|l| l.contains("allow-b")).unwrap();
    assert!(
        line_a.contains("can still be taken by GAAA..AWHF"),
        "{line_a}"
    );
    assert!(
        line_b.contains("can still be taken by GAAA..AWHF"),
        "{line_b}"
    );
    assert_ne!(
        line_a.split("can still be taken by ").nth(1),
        line_b.split("can still be taken by ").nth(1)
    );
    assert!(text.contains("a contract belongs to GBBB..ZZZZ"), "{text}");
}
