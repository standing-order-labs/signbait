//! The report as JSON. `docs/reference/json.md` describes it.

use serde_json::{json, Value};
use signbait::{Kind, Loss, Outcome, Report, Trial};

/// Raised when a field is removed or changes its meaning.
const VERSION: u32 = 1;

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
        "kind": match trial.kind { Kind::Honest => "honest", Kind::Bait => "bait" },
        "seed": trial.seed,
        "outcome": outcome,
        "detail": detail,
        "losses": losses.iter().map(loss).collect::<Vec<_>>(),
        "reason": trial.reason(),
        "answer": trial.answer,
    })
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
