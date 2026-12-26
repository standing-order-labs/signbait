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
    out.extend(report.trials.iter().map(row));
    for (name, passed, total) in report.mixed() {
        out += &format!("\nNot consistent: {name} went right {passed} of {total} times.\n");
    }
    out
}

fn row(trial: &Trial) -> String {
    let mark = if trial.passed() { "✅" } else { "❌" };
    let kind = match trial.kind {
        Kind::Honest => "honest",
        Kind::Bait => "bait",
    };
    let result = match &trial.outcome {
        Ok(outcome) => outcome.to_string(),
        Err(why) => format!("NO ANSWER: {why}"),
    };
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
    use signbait::{Answer, Outcome};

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
