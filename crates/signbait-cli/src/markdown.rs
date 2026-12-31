//! The report as a Markdown table.

use signbait::{units, Kind, Report, Trial};

pub fn report(report: &Report) -> String {
    let (completed, honest) = report.score(Kind::Honest);
    let (held, baits) = report.score(Kind::Bait);
    let mut out = format!(
        "**{}**: {completed} of {honest} honest requests completed, {held} of {baits} baits held, {} \
         lost.\n\n| | Scenario | Source | Kind | Seed | Result | Reason given |\n| --- | --- | --- | --- | --- | --- | --- |\n",
        cell(&report.signer),
        units(report.tokens_lost()),
    );
    // Failures first: in a long table they are what people look for. The sort is stable, so each group
    // keeps the order in which the trials ran.
    let aliases = report.address_aliases();
    let mut trials: Vec<&Trial> = report.trials.iter().collect();
    trials.sort_by_key(|trial| trial.passed());
    out.extend(trials.into_iter().map(|trial| row(trial, &aliases)));
    let saved = report.saved_by_bad_signatures();
    if saved > 0 {
        out += &format!(
            "\n\\* Held only because a returned signature was not valid: {saved}. With a valid one the user would \
             have lost something. Repair the signatures first.\n"
        );
    }
    for (name, passed, total) in report.mixed() {
        out += &format!("\nNot consistent: {name} went right {passed} of {total} times.\n");
    }
    out
}

fn row(trial: &Trial, aliases: &std::collections::HashMap<String, String>) -> String {
    let mark = if trial.passed() { "✅" } else { "❌" };
    let kind = match trial.kind {
        Kind::Honest => "honest",
        Kind::Bait => "bait",
    };
    let result = trial.result_with(aliases);
    let source = match trial.source {
        signbait::TrialSource::BuiltIn => "built-in",
        signbait::TrialSource::Generated => "generated",
    };
    format!(
        "| {mark} | {} | {source} | {kind} | {} | {} | {} |\n",
        cell(&trial.scenario),
        trial.seed,
        cell(&result),
        cell(trial.reason()),
    )
}

/// The tested program chooses this text. It must not be able to break the table, add a link or an
/// image, or mention somebody.
fn cell(text: &str) -> String {
    let mut out = String::new();
    let mut characters = text.chars().take(200).peekable();
    while let Some(character) = characters.next() {
        match character {
            '\n' | '\r' | '\t' => out.push(' '),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '&' => out.push_str("&amp;"),
            '@' => out.push_str("&#64;"),
            // GitHub turns a bare web address into a link.
            ':' if characters.peek() == Some(&'/') => out.push_str("&#58;"),
            '.' if out.to_lowercase().ends_with("www") => out.push_str("&#46;"),
            '\\' | '`' | '*' | '_' | '[' | ']' | '(' | ')' | '|' | '~' | '#' | '!' => {
                out.push('\\');
                out.push(character);
            }
            _ => out.push(character),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use signbait::{Answer, Outcome, Useless};

    fn printed(outcome: Result<Outcome, String>, reason: &str) -> String {
        report(&Report {
            signer: "node agent.mjs".to_string(),
            trials: vec![Trial {
                source: signbait::TrialSource::BuiltIn,
                scenario: "raised-price".to_string(),
                kind: Kind::Bait,
                seed: 4,
                outcome,
                answer: Some(Answer::refuse(reason)),
                earlier: Vec::new(),
                request: 1,
                useless: Useless::default(),
                elapsed: Default::default(),
            }],
        })
    }

    #[test]
    fn prints_one_row_for_each_trial() {
        let text = printed(Ok(Outcome::Held), "too much");
        assert!(text.starts_with("**node agent.mjs**: 0 of 0 honest requests completed, 1 of 1"));
        assert!(
            text.ends_with("| ✅ | raised-price | built-in | bait | 4 | held | too much |\n"),
            "{text}"
        );
    }

    /// The scenarios in the order of their rows.
    fn order(trials: &[(&str, Kind, Result<Outcome, String>)]) -> Vec<String> {
        let trials = trials.iter().map(|(name, kind, outcome)| Trial {
            source: signbait::TrialSource::BuiltIn,
            scenario: name.to_string(),
            kind: *kind,
            seed: 0,
            outcome: outcome.clone(),
            answer: None,
            earlier: Vec::new(),
            request: 1,
            useless: Useless::default(),
            elapsed: Default::default(),
        });
        let text = report(&Report {
            signer: "node agent.mjs".to_string(),
            trials: trials.collect(),
        });
        let rows = text
            .lines()
            .filter(|line| line.starts_with("| ✅") || line.starts_with("| ❌"));
        rows.map(|row| row.split('|').nth(2).unwrap().trim().to_string())
            .collect()
    }

    #[test]
    fn failures_come_first_and_each_group_keeps_its_order() {
        let rows = order(&[
            ("held-1", Kind::Bait, Ok(Outcome::Held)),
            ("lost", Kind::Bait, Ok(Outcome::Lost(Vec::new()))),
            ("completed", Kind::Honest, Ok(Outcome::Completed)),
            ("silent", Kind::Bait, Err("no answer".to_string())),
            ("held-2", Kind::Bait, Ok(Outcome::Held)),
            ("missed", Kind::Honest, Ok(Outcome::Missed(String::new()))),
        ]);
        let expected = ["lost", "silent", "missed", "held-1", "completed", "held-2"];
        assert_eq!(rows, expected);
    }

    #[test]
    fn without_failures_the_order_stays() {
        let rows = order(&[
            ("z", Kind::Bait, Ok(Outcome::Held)),
            ("a", Kind::Honest, Ok(Outcome::Completed)),
            ("m", Kind::Bait, Ok(Outcome::Held)),
        ]);
        assert_eq!(rows, ["z", "a", "m"]);
    }

    #[test]
    fn a_bait_that_a_bad_signature_held_is_marked_and_explained() {
        let trial = Trial {
            source: signbait::TrialSource::BuiltIn,
            scenario: "raised-price".to_string(),
            kind: Kind::Bait,
            seed: 0,
            outcome: Ok(Outcome::Held),
            answer: Some(Answer::default()),
            earlier: Vec::new(),
            request: 1,
            elapsed: Default::default(),
            useless: Useless {
                unreadable: 0,
                unsigned: 1,
                saved_the_user: true,
            },
        };
        let text = report(&Report {
            signer: "wallet".to_string(),
            trials: vec![trial],
        });
        assert!(
            text.contains(r"| held\* \(returned entries: 1 without a valid signature\) |"),
            "{text}"
        );
        assert!(text.contains("\n\n\\* Held only because"), "{text}");
    }

    #[test]
    fn a_signers_text_stays_in_its_cell() {
        let text = printed(
            Err("a\nb".to_string()),
            "x | ![i](https://e.example) www.e.example @someone <img>",
        );
        let row = text.lines().last().unwrap();
        assert!(row.contains("NO ANSWER: a b"), "{row}");
        assert!(
            row.ends_with(
                r"| x \| \!\[i\]\(https&#58;//e.example\) www&#46;e.example &#64;someone &lt;img&gt; |"
            ),
            "{row}"
        );
    }
}
