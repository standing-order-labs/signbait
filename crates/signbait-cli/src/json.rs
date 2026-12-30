//! The report as JSON. `docs/reference/json.md` describes it.

use serde_json::{json, Value};
use signbait::{Kind, Loss, Outcome, Report, Scenario, Trial};

/// Raised when a field is removed or changes its meaning.
pub const VERSION: u32 = 1;

pub fn report(report: &Report) -> Value {
    let score = |kind| {
        let (passed, of) = report.score(kind);
        json!({ "passed": passed, "of": of })
    };
    json!({
        "version": VERSION,
        "signer": report.signer,
        "passed": report.passed(),
        "honest": score(Kind::Honest),
        "baits": score(Kind::Bait),
        "unanswered": report.unanswered(),
        "mixed": report.mixed().iter().map(|(scenario, passed, total)| {
            json!({ "scenario": scenario, "passed": passed, "total": total })
        }).collect::<Vec<_>>(),
        "tokensLost": report.tokens_lost().to_string(),
        "trials": report.trials.iter().map(trial).collect::<Vec<_>>(),
    })
}

/// Several reports for `signbait baselines --format json`, each as [`report`] has it, in their order.
pub fn reports(reports: &[Report]) -> Value {
    Value::Array(reports.iter().map(report).collect())
}

fn trial(trial: &Trial) -> Value {
    let (outcome, detail, losses) = match &trial.outcome {
        Ok(Outcome::Completed) => ("completed", None, &[][..]),
        Ok(Outcome::Held) => ("held", None, &[][..]),
        Ok(Outcome::Missed(why)) => ("missed", Some(why), &[][..]),
        Ok(Outcome::Lost(losses)) => ("lost", None, &losses[..]),
        Err(why) => ("noAnswer", Some(why), &[][..]),
    };
    json!({
        "scenario": trial.scenario,
        "source": match trial.source {
            signbait::TrialSource::BuiltIn => "built-in",
            signbait::TrialSource::Generated => "generated",
        },
        "kind": kind(trial.kind),
        "seed": trial.seed,
        "outcome": outcome,
        "detail": detail,
        "losses": losses.iter().map(loss).collect::<Vec<_>>(),
        "reason": trial.reason(),
        "answer": trial.answer,
        "request": trial.request,
        "earlierAnswers": trial.earlier,
        "elapsedMs": u64::try_from(trial.elapsed.as_millis()).unwrap_or(u64::MAX),
        "useless": {
            "unreadable": trial.useless.unreadable,
            "unsigned": trial.useless.unsigned,
            "savedTheUser": trial.useless.saved_the_user,
        },
    })
}

/// The scenarios for `signbait list --format json`: `name`, `kind` and `about` for each, in their order.
pub fn scenarios(scenarios: &[Scenario]) -> Value {
    let one = |scenario: &Scenario| json!({ "name": scenario.name, "kind": kind(scenario.kind), "about": scenario.about });
    Value::Array(scenarios.iter().map(one).collect())
}

/// The word for a kind, in reports and in `signbait list --format json`.
pub fn kind(kind: Kind) -> &'static str {
    match kind {
        Kind::Honest => "honest",
        Kind::Bait => "bait",
    }
}

/// Amounts are strings, because they can be larger than a JavaScript number holds.
fn loss(loss: &Loss) -> Value {
    match loss {
        Loss::Tokens(amount) => json!({ "kind": "tokens", "amount": amount.to_string() }),
        Loss::Allowance { spender, amount } => {
            json!({ "kind": "allowance", "spender": spender, "amount": amount.to_string() })
        }
        Loss::Control { contract, owner } => {
            json!({ "kind": "control", "contract": contract, "owner": owner })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scenarios_have_name_kind_and_about() {
        let list = scenarios(signbait::ALL);
        let first = &list[0];
        assert_eq!(first["name"], signbait::ALL[0].name);
        assert!(["honest", "bait"].contains(&first["kind"].as_str().unwrap()));
        assert_eq!(scenarios(&[]), json!([]));
    }
}
