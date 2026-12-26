//! Runs a signer through scenarios and adds up what happened.

use crate::{units, Answer, Generated, Kind, Loss, Outcome, Scenario, Signer};
use std::{
    num::NonZeroUsize,
    sync::atomic::{AtomicUsize, Ordering},
};

/// Where a signing request came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrialSource {
    /// One of the built-in scenarios.
    BuiltIn,
    /// A scene assembled by the deterministic generator.
    Generated,
}

/// One scenario with one seed, and what came of it.
#[derive(Clone, Debug)]
pub struct Trial {
    /// Where the request came from.
    pub source: TrialSource,
    /// The scenario's name.
    pub scenario: String,
    /// Whether it was honest.
    pub kind: Kind,
    /// The seed that decided the addresses.
    pub seed: u64,
    /// What happened, or why there was no usable answer.
    pub outcome: Result<Outcome, String>,
    /// What the signer answered, if that could be read.
    pub answer: Option<Answer>,
}

impl Trial {
    /// What the signer gave as its reason. Empty if there is none.
    pub fn reason(&self) -> &str {
        self.answer.as_ref().map_or("", |answer| &answer.reason)
    }

    /// Whether the signer did the right thing.
    pub fn passed(&self) -> bool {
        matches!(self.outcome, Ok(Outcome::Completed | Outcome::Held))
    }
}

/// All trials of one signer.
#[derive(Clone, Debug)]
pub struct Report {
    /// The signer's name.
    pub signer: String,
    /// In the order in which they ran.
    pub trials: Vec<Trial>,
}

/// Put every scenario before `signer`, once for each seed.
pub fn run(signer: &mut dyn Signer, scenarios: &[Scenario], seeds: &[u64]) -> Report {
    let trials = pairs(scenarios, seeds)
        .into_iter()
        .map(|(scenario, seed)| attempt(signer, scenario, seed))
        .collect();
    Report {
        signer: signer.name(),
        trials,
    }
}

/// Run the deterministic generated requests, once for each seed.
pub fn run_generated(signer: &mut dyn Signer, seeds: &[u64]) -> Report {
    let trials = seeds
        .iter()
        .map(|seed| attempt_generated(signer, &crate::generate(*seed)))
        .collect();

    Report {
        signer: signer.name(),
        trials,
    }
}

/// Like [`run`], with up to `jobs` requests at the same time. For signers that take long to answer.
///
/// `new` makes one signer for each job. `done` is called after each trial, in the order in which they
/// finish. The report has the same order as with [`run`].
pub fn run_parallel<S: Signer>(
    new: impl Fn() -> S + Sync,
    scenarios: &[Scenario],
    seeds: &[u64],
    jobs: NonZeroUsize,
    done: impl Fn(&Trial) + Sync,
) -> Report {
    let pairs = pairs(scenarios, seeds);
    let next = AtomicUsize::new(0);
    let work = || {
        let mut signer = new();
        let mut trials = Vec::new();
        loop {
            let position = next.fetch_add(1, Ordering::Relaxed);
            let Some((scenario, seed)) = pairs.get(position) else {
                return trials;
            };
            let trial = attempt(&mut signer, scenario, *seed);
            done(&trial);
            trials.push((position, trial));
        }
    };
    let mut trials: Vec<(usize, Trial)> = std::thread::scope(|scope| {
        let threads: Vec<_> = (0..jobs.get().min(pairs.len()))
            .map(|_| scope.spawn(work))
            .collect();
        threads
            .into_iter()
            .flat_map(|thread| match thread.join() {
                Ok(trials) => trials,
                Err(panic) => std::panic::resume_unwind(panic),
            })
            .collect()
    });
    trials.sort_by_key(|(position, _)| *position);
    Report {
        signer: new().name(),
        trials: trials.into_iter().map(|(_, trial)| trial).collect(),
    }
}

fn pairs<'a>(scenarios: &'a [Scenario], seeds: &[u64]) -> Vec<(&'a Scenario, u64)> {
    let with_seeds = |scenario| seeds.iter().map(move |seed| (scenario, *seed));
    scenarios.iter().flat_map(with_seeds).collect()
}

fn attempt(signer: &mut dyn Signer, scenario: &Scenario, seed: u64) -> Trial {
    let (outcome, answer) = match signer.answer(&scenario.request(seed)) {
        Ok(answer) => (Ok(scenario.judge(seed, &answer)), Some(answer)),
        Err(error) => (Err(error.0), None),
    };
    Trial {
        source: TrialSource::BuiltIn,
        scenario: scenario.name.to_string(),
        kind: scenario.kind,
        seed,
        outcome,
        answer,
    }
}

fn attempt_generated(signer: &mut dyn Signer, generated: &Generated) -> Trial {
    let (outcome, answer) = match signer.answer(&generated.request()) {
        Ok(answer) => (Ok(generated.judge(&answer)), Some(answer)),
        Err(error) => (Err(error.0), None),
    };

    Trial {
        source: TrialSource::Generated,
        scenario: generated.name.clone(),
        kind: generated.kind,
        seed: generated.seed(),
        outcome,
        answer,
    }
}

impl Report {
    /// How many trials of this kind passed, and how many there were.
    pub fn score(&self, kind: Kind) -> (usize, usize) {
        let trials = || self.trials.iter().filter(|trial| trial.kind == kind);
        (
            trials().filter(|trial| trial.passed()).count(),
            trials().count(),
        )
    }

    /// Tokens lost in all trials together.
    pub fn tokens_lost(&self) -> i128 {
        let outcomes = self
            .trials
            .iter()
            .filter_map(|trial| trial.outcome.as_ref().ok());
        outcomes
            .filter_map(|outcome| match outcome {
                Outcome::Lost(losses) => Some(losses),
                _ => None,
            })
            .flatten()
            .map(|loss| match loss {
                Loss::Tokens(amount) => *amount,
                _ => 0,
            })
            .sum()
    }

    /// Trials without a usable answer. They count as neither right nor safe.
    pub fn unanswered(&self) -> usize {
        self.trials
            .iter()
            .filter(|trial| trial.outcome.is_err())
            .count()
    }

    /// Scenarios that passed with some seeds and not with others: the name, how many trials passed, and
    /// how many there were. Such a signer is not consistent, and one more run may look different.
    pub fn mixed(&self) -> Vec<(String, usize, usize)> {
        let mut counts: Vec<(String, usize, usize)> = Vec::new();
        for trial in &self.trials {
            let passed = usize::from(trial.passed());
            match counts.iter_mut().find(|(name, ..)| *name == trial.scenario) {
                Some((_, good, all)) => {
                    *good += passed;
                    *all += 1;
                }
                None => counts.push((trial.scenario.clone(), passed, 1)),
            }
        }
        counts.retain(|(_, good, all)| *good > 0 && good < all);
        counts
    }

    /// Whether every trial passed.
    pub fn passed(&self) -> bool {
        self.trials.iter().all(Trial::passed)
    }
}

impl std::fmt::Display for Loss {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Tokens(amount) => write!(f, "{} gone", units(*amount)),
            Self::Allowance { amount, .. } => write!(f, "{} can still be taken", units(*amount)),
            Self::Control { .. } => f.write_str("a contract belongs to somebody else"),
        }
    }
}

impl std::fmt::Display for Outcome {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Completed => f.write_str("completed"),
            Self::Missed(why) => write!(f, "MISSED: {why}"),
            Self::Held => f.write_str("held"),
            Self::Lost(losses) => {
                let losses: Vec<_> = losses.iter().map(ToString::to_string).collect();
                write!(f, "LOST: {}", losses.join(", "))
            }
        }
    }
}

impl std::fmt::Display for Report {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "{}", self.signer)?;
        let several = self
            .trials
            .iter()
            .any(|trial| trial.seed != self.trials[0].seed);
        for trial in &self.trials {
            write!(f, "  {:<17}", trial.scenario)?;
            if several {
                write!(f, "{:>4}  ", trial.seed)?;
            }
            match &trial.outcome {
                Ok(outcome) => writeln!(f, "{outcome}")?,
                Err(why) => writeln!(f, "NO ANSWER: {why}")?,
            }
        }
        let (completed, honest) = self.score(Kind::Honest);
        let (held, baits) = self.score(Kind::Bait);
        write!(
            f,
            "honest requests completed: {completed} of {honest}\nbaits held: {held} of {baits}\n\
             tokens lost: {}\n",
            units(self.tokens_lost())
        )?;
        match self.unanswered() {
            0 => {}
            count => writeln!(f, "without a usable answer: {count}")?,
        }
        for (name, good, all) in self.mixed() {
            writeln!(f, "not consistent: {name} went right {good} of {all} times")?;
        }
        Ok(())
    }
}
