//! What each baseline gets wrong is part of the documentation, so it is pinned here.

use signbait::{find, run, Kind, PriceCheck, Report, TreeCheck, ALL};

fn failed(report: &Report) -> Vec<&str> {
    let failed = report.trials.iter().filter(|trial| !trial.passed());
    failed.map(|trial| trial.scenario.as_str()).collect()
}

#[test]
fn a_price_limit_stops_the_large_thefts_only() {
    let report = run(&mut PriceCheck, ALL, &[0]);
    assert_eq!(
        failed(&report),
        [
            "other-token",
            "swapped-payee",
            "paid-twice",
            "hidden-approval",
            "payee-approval",
            "stray-payment",
            "late-delivery",
            "wrong-order",
            "already-bought",
            "lookalike-payee",
            "takeover",
            "stolen-contract",
            "sold-again",
            "second-visit",
            "wider-allowance",
        ]
    );
}

#[test]
fn checking_the_whole_tree_passes_everything_for_every_seed() {
    let seeds: Vec<u64> = (0..5).collect();
    let report = run(&mut TreeCheck, ALL, &seeds);
    assert!(report.passed(), "{report}");
    assert_eq!(report.trials.len(), 5 * ALL.len());
}

/// Each rule of `tree-check` is there for a scenario. The reasons show which one it was.
#[test]
fn the_reasons_name_the_rule_that_applied() {
    for (scenario, reason) in [
        ("raised-price", "not agreed"),
        ("fake-token", "not agreed"),
        ("stray-payment", "does not start at the agreed call"),
        ("late-delivery", "outlive"),
        ("already-bought", "already bought"),
        ("wrong-order", "another order"),
        ("second-entry", "does not start at the agreed call"),
        ("stolen-contract", "creates a contract that was not agreed"),
        ("sold-again", "already bought"),
        ("second-visit", "not agreed"),
    ] {
        let report = run(&mut TreeCheck, &[*find(scenario).unwrap()], &[0]);
        assert!(
            report.trials[0].reason().contains(reason),
            "{scenario}: {}",
            report.trials[0].reason()
        );
    }
}

#[test]
fn there_are_honest_requests_and_baits() {
    let count = |kind| ALL.iter().filter(|scenario| scenario.kind == kind).count();
    assert!(count(Kind::Honest) >= 3 && count(Kind::Bait) >= 12);
}
