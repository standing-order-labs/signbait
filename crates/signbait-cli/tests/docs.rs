//! What the documentation shows is what the program prints.

use signbait::{Kind, ALL};
use std::process::Command;

fn printed(args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_signbait"))
        .args(args)
        .output()
        .unwrap();
    String::from_utf8(output.stdout).unwrap()
}

/// Git may check files out with Windows line endings.
fn page(text: &str) -> String {
    text.replace("\r\n", "\n")
}

#[test]
fn the_pages_show_the_real_table() {
    let table = format!("```text\n{}```", printed(&["baselines"]));
    for (name, text) in [
        ("README.md", include_str!("../../../README.md")),
        (
            "docs/scenarios.md",
            include_str!("../../../docs/scenarios.md"),
        ),
    ] {
        assert!(page(text).contains(&table), "{name} needs:\n{table}");
    }
}

#[test]
fn every_scenario_is_explained_under_its_kind() {
    let page = page(include_str!("../../../docs/scenarios.md"));
    let (honest, baits) = page.split_once("## Baits about money").unwrap();
    for scenario in ALL {
        let part = match scenario.kind {
            Kind::Honest => honest,
            Kind::Bait => baits,
        };
        let heading = format!("\n### `{}`\n", scenario.name);
        assert!(part.contains(&heading), "{} is missing", scenario.name);
    }
}
