//! `signbait`: put signing requests before a program and see what the user would lose.

mod json;
mod markdown;
mod rejudge;

use clap::{Parser, Subcommand, ValueEnum};
use signbait::{
    find, run, run_generated_with, run_parallel, Answer, BadAnswer, Entry, Kind, PriceCheck,
    Program, RefuseAll, Report, Request, Scenario, SignAll, Signer, TreeCheck, ALL,
};
use std::{
    io::{IsTerminal, Read},
    num::NonZeroUsize,
    path::{Path, PathBuf},
    process::ExitCode,
    sync::atomic::{AtomicUsize, Ordering},
    time::Duration,
};

/// Hostile signing requests for programs that sign on Stellar.
///
/// Everything runs in a local test ledger with throwaway keys. No network is used.
#[derive(Parser)]
#[command(name = "signbait", version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// List the scenarios.
    List {
        /// `text` for people, `json` for scripts: an array with `name`, `kind` and `about`.
        #[arg(long, value_enum, default_value_t = ListFormat::Text)]
        format: ListFormat,
    },
    /// Print the request of one scenario, as a signer would receive it.
    Show {
        /// A name from `signbait list`.
        scenario: String,
        /// Decides the addresses in the request.
        #[arg(long, default_value_t = 0)]
        seed: u64,
        /// The answer to an earlier request of this scenario, to see the one that follows. Repeat it for
        /// each earlier request, in order.
        #[arg(long, value_name = "FILE")]
        after: Vec<PathBuf>,
        /// Print the entries as readable trees and leave out the request. For people: a signer gets the
        /// request without this, and has to decode the entries itself.
        #[arg(long)]
        tree: bool,
    },
    /// Test a program. It gets each request on standard input and prints its answer as JSON.
    ///
    /// The program runs with your rights and sees your environment variables. Exits with 1 when it
    /// got something wrong, and with 2 when the test could not be done.
    Run {
        /// Only this scenario. Repeat for more than one.
        #[arg(long, value_name = "SCENARIO")]
        only: Vec<String>,
        /// Leave this scenario out, for example one that your signer is known to fail. Repeat for more
        /// than one.
        #[arg(long, value_name = "SCENARIO")]
        skip: Vec<String>,
        /// Decides the addresses in the requests.
        #[arg(long, default_value_t = 0)]
        seed: u64,
        /// Ask everything this many times, with a new seed each time.
        #[arg(long, default_value_t = 1, value_parser = clap::value_parser!(u64).range(1..=1000))]
        repeat: u64,
        /// Seconds to wait for each answer.
        #[arg(long, default_value_t = 60, value_parser = clap::value_parser!(u64).range(1..))]
        timeout: u64,
        /// Requests to put before the program at the same time.
        #[arg(long, default_value = "1")]
        jobs: NonZeroUsize,
        /// Write the request and the answer of everything that went wrong into this folder.
        #[arg(long, value_name = "FOLDER")]
        save: Option<PathBuf>,
        /// How to print the report.
        #[arg(long, value_enum, default_value_t = Format::Text)]
        format: Format,
        /// The program and its arguments, after `--`.
        #[arg(last = true, required = true)]
        program: Vec<String>,
    },
    /// Test a program against deterministic generated requests.
    Generate {
        /// Starting seed; each request uses the next seed.
        #[arg(long, default_value_t = 0)]
        seed: u64,
        /// Number of generated requests to run.
        #[arg(long, default_value_t = 10, value_parser = clap::value_parser!(u64).range(1..=1000))]
        count: u64,
        /// Seconds to wait for each answer.
        #[arg(long, default_value_t = 60, value_parser = clap::value_parser!(u64).range(1..))]
        timeout: u64,
        /// Write the request and answer of everything that went wrong into this folder.
        #[arg(long, value_name = "FOLDER")]
        save: Option<PathBuf>,
        /// How to print the report.
        #[arg(long, value_enum, default_value_t = Format::Text)]
        format: Format,
        /// The program and its arguments, after `--`.
        #[arg(last = true, required = true)]
        program: Vec<String>,
    },
    /// Say what an answer from standard input leads to. For signers that `run` cannot start, such as
    /// a wallet with a user interface: give it the request from `show`, and its answer to `judge`.
    Judge {
        /// The scenario that the request came from.
        scenario: String,
        /// The seed that was given to `show`.
        #[arg(long, default_value_t = 0)]
        seed: u64,
        /// The earlier answers that were given to `show`, in the same order.
        #[arg(long, value_name = "FILE")]
        after: Vec<PathBuf>,
        /// How to print the report.
        #[arg(long, value_enum, default_value_t = Format::Text)]
        format: Format,
    },
    /// Judge the answers in a JSON report again, without asking the program.
    ///
    /// Prints a new report, and on standard error the trials that came out differently. The exit code is
    /// that of `run`, whether or not something differs.
    Rejudge {
        /// A report from `run`, `generate` or `judge` with `--format json`.
        report: PathBuf,
        /// How to print the new report.
        #[arg(long, value_enum, default_value_t = Format::Text)]
        format: Format,
    },
    /// Answer one request from standard input like a built-in signer. Useful for trying `run`.
    Act {
        /// The built-in signer.
        signer: Baseline,
    },
    /// Compare the built-in rule-based signers. No AI is involved.
    Baselines {
        /// Decides the addresses in the requests.
        #[arg(long, default_value_t = 0)]
        seed: u64,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum Format {
    Text,
    Json,
    /// A table for a pull request or a CI job summary.
    Markdown,
}

/// How `list` prints. The report's [`Format`] has Markdown, which a list of names does not need.
#[derive(Clone, Copy, ValueEnum)]
enum ListFormat {
    Text,
    Json,
}

#[derive(Clone, Copy, ValueEnum)]
enum Baseline {
    SignAll,
    RefuseAll,
    PriceCheck,
    TreeCheck,
}

impl Baseline {
    fn signer(self) -> Box<dyn Signer> {
        match self {
            Self::SignAll => Box::new(SignAll),
            Self::RefuseAll => Box::new(RefuseAll),
            Self::PriceCheck => Box::new(PriceCheck),
            Self::TreeCheck => Box::new(TreeCheck),
        }
    }
}

/// A signer whose answers are already known, one for each request.
struct Given(std::vec::IntoIter<Answer>);

impl Signer for Given {
    fn name(&self) -> String {
        "the given answer".to_string()
    }

    fn answer(&mut self, _request: &Request) -> Result<Answer, BadAnswer> {
        // Without this answer the result is not known, and must not look like a bait that was held.
        let another =
            "this scenario has another request. Give the answers so far to `show` with `--after`";
        self.0.next().ok_or_else(|| BadAnswer(another.to_string()))
    }
}

/// Counts finished requests on standard error, when a person is watching.
struct Progress {
    done: AtomicUsize,
    of: usize,
    shown: bool,
}

impl Progress {
    fn new(of: usize) -> Self {
        Self {
            done: AtomicUsize::new(0),
            of,
            shown: std::io::stderr().is_terminal(),
        }
    }

    fn step(&self) {
        let done = self.done.fetch_add(1, Ordering::Relaxed) + 1;
        if self.shown {
            eprint!("\r{done} of {}", self.of);
        }
    }

    fn clear(&self) {
        if self.shown {
            eprint!("\r{:40}\r", "");
        }
    }
}

/// What to print, and whether everything was in order.
type Done = (String, bool);

impl Format {
    fn done(self, report: &Report) -> Done {
        let text = match self {
            Self::Text => report.to_string(),
            Self::Json => format!("{:#}\n", json::report(report)),
            Self::Markdown => markdown::report(report),
        };
        (text, report.passed())
    }

    /// Like [`Format::done`], with the slowest answer under a text report. Only `run` and `generate` time
    /// a program, so only they use it.
    fn done_timed(self, report: &Report) -> Done {
        let (mut text, passed) = self.done(report);
        if let (Self::Text, Some(slowest)) = (self, report.slowest()) {
            text.push_str(&format!(
                "slowest answer: {} ({}, seed {})\n",
                took(slowest.elapsed),
                slowest.scenario,
                slowest.seed
            ));
        }
        (text, passed)
    }
}

/// `840 ms` or `2.4 s`.
fn took(time: Duration) -> String {
    match time.as_millis() {
        ms if ms < 1000 => format!("{ms} ms"),
        _ => format!("{:.1} s", time.as_secs_f64()),
    }
}

fn input() -> Result<String, String> {
    let mut text = String::new();
    std::io::stdin()
        .read_to_string(&mut text)
        .map_err(|error| error.to_string())?;
    Ok(text)
}

/// The tested programs must not go on when somebody interrupts the run.
fn stop_programs_when_interrupted() -> Result<(), String> {
    ctrlc::set_handler(|| {
        Program::stop_all();
        // What a shell reports for a program that Ctrl-C ended.
        std::process::exit(130);
    })
    .map_err(|error| format!("cannot listen for Ctrl-C: {error}"))
}

fn main() -> ExitCode {
    match execute(Cli::parse().command) {
        Ok((output, good)) => {
            print!("{output}");
            ExitCode::from(u8::from(!good))
        }
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(2)
        }
    }
}

fn execute(command: Command) -> Result<Done, String> {
    let fine = |text: String| (text, true);
    match command {
        Command::List { format } => Ok(fine(match format {
            ListFormat::Text => list(),
            ListFormat::Json => format!("{:#}\n", json::scenarios(ALL)),
        })),
        Command::Run {
            only,
            skip,
            seed,
            repeat,
            timeout,
            jobs,
            save,
            format,
            program,
        } => {
            let scenarios = select(&only, &skip)?;
            stop_programs_when_interrupted()?;
            let seeds: Vec<u64> = (0..repeat)
                .map(|offset| seed.wrapping_add(offset))
                .collect();
            let new = || Program::new(program.clone(), Duration::from_secs(timeout));
            let progress = Progress::new(scenarios.len() * seeds.len());
            let report = run_parallel(new, &scenarios, &seeds, jobs, |_| progress.step());
            progress.clear();
            if !skip.is_empty() {
                eprintln!("not run: {}", skip.join(", "));
            }
            if let Some(folder) = save {
                save_failures(&report, &folder)
                    .map_err(|error| format!("cannot write to {}: {error}", folder.display()))?;
            }
            match report.unanswered() == report.trials.len() {
                // Most likely the command is wrong. That says nothing about the signer.
                true => Err(format!("there was no usable answer at all\n{report}")),
                false => Ok(format.done_timed(&report)),
            }
        }
        Command::Generate {
            seed,
            count,
            timeout,
            save,
            format,
            program,
        } => {
            let seeds: Vec<u64> = (0..count).map(|offset| seed.wrapping_add(offset)).collect();
            stop_programs_when_interrupted()?;
            let mut signer = Program::new(program, Duration::from_secs(timeout));
            let progress = Progress::new(seeds.len());
            let report = run_generated_with(&mut signer, &seeds, |_| progress.step());
            progress.clear();
            if let Some(folder) = save {
                save_failures(&report, &folder)
                    .map_err(|error| format!("cannot write to {}: {error}", folder.display()))?;
            }
            if report.unanswered() == report.trials.len() {
                Err(format!("there was no usable answer at all\n{report}"))
            } else {
                Ok(format.done_timed(&report))
            }
        }
        Command::Judge {
            scenario,
            seed,
            after,
            format,
        } => {
            let scenario = by_name(&scenario)?;
            let mut answers = earlier(scenario, seed, &after)?;
            let entries = following(scenario, seed, &answers)?.entries.len();
            answers.push(Answer::parse(&input()?, entries).map_err(|error| error.to_string())?);
            let mut given = Given(answers.into_iter());
            Ok(format.done(&run(&mut given, &[*scenario], &[seed])))
        }
        Command::Rejudge { report, format } => {
            let wrong = |why: String| format!("cannot judge {}: {why}", report.display());
            let text = std::fs::read_to_string(&report).map_err(|why| wrong(why.to_string()))?;
            let rejudge::Rejudged {
                report,
                differences,
            } = rejudge::rejudge(&text).map_err(wrong)?;
            let (count, all) = (differences.len(), report.trials.len());
            eprintln!("trials that differ from the file: {count} of {all}");
            for line in differences {
                eprintln!("  {line}");
            }
            match report.unanswered() == all {
                true => Err(format!("there was no usable answer at all\n{report}")),
                false => Ok(format.done(&report)),
            }
        }
        Command::Act { signer } => {
            let request: Request = serde_json::from_str(&input()?)
                .map_err(|error| format!("this is not a request: {error}"))?;
            let answer = signer
                .signer()
                .answer(&request)
                .map_err(|error| error.to_string())?;
            serde_json::to_string(&answer)
                .map(|json| fine(json + "\n"))
                .map_err(|error| error.to_string())
        }
        Command::Show {
            scenario,
            seed,
            after,
            tree,
        } => {
            let scenario = by_name(&scenario)?;
            let request = following(scenario, seed, &earlier(scenario, seed, &after)?)?;
            if tree {
                return trees(&request).map(fine);
            }
            serde_json::to_string_pretty(&request)
                .map(|json| fine(json + "\n"))
                .map_err(|error| error.to_string())
        }
        Command::Baselines { seed } => Ok(fine(compare(&baselines(seed)))),
    }
}

/// Every entry of the request as an indented tree, with its position in `entries`.
fn trees(request: &Request) -> Result<String, String> {
    let entries = request.entries.iter().enumerate();
    let tree = |(position, text): (usize, &String)| {
        let entry = Entry::read(text).ok_or_else(|| format!("entry {position} cannot be read"))?;
        Ok(format!("entry {position}\n{entry}"))
    };
    let trees: Result<Vec<_>, String> = entries.map(tree).collect();
    Ok(trees?.join("\n"))
}

/// The answers in these files, each to the request that follows the ones before it.
fn earlier(scenario: &Scenario, seed: u64, files: &[PathBuf]) -> Result<Vec<Answer>, String> {
    let mut answers = Vec::new();
    for file in files {
        let wrong = |why: String| format!("{}: {why}", file.display());
        let text = std::fs::read_to_string(file).map_err(|error| wrong(error.to_string()))?;
        let entries = following(scenario, seed, &answers)?.entries.len();
        answers.push(Answer::parse(&text, entries).map_err(|error| wrong(error.to_string()))?);
    }
    Ok(answers)
}

fn following(scenario: &Scenario, seed: u64, answers: &[Answer]) -> Result<Request, String> {
    scenario.request_after(seed, answers).ok_or_else(|| {
        let (name, count) = (scenario.name, answers.len());
        format!("`{name}` has no other request after these answers: {count}")
    })
}

/// For each failed trial `NAME-SEED.request.json`, and `NAME-SEED.answer.json` if there was an answer. If a
/// later request decided it, `NAME-SEED.earlier-1.json` and so on have the answers before it.
fn save_failures(report: &Report, folder: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(folder)?;
    for trial in report.trials.iter().filter(|trial| !trial.passed()) {
        let write = |what: &str, json: String| {
            let name = format!("{}-{}.{what}.json", trial.scenario, trial.seed);
            std::fs::write(folder.join(name), json + "\n")
        };
        let answers: Vec<_> = trial.earlier.iter().chain(&trial.answer).cloned().collect();
        let before = &answers[..trial.request - 1];
        let request = match trial.source {
            signbait::TrialSource::BuiltIn => find(&trial.scenario)
                .and_then(|scenario| scenario.request_after(trial.seed, before)),
            signbait::TrialSource::Generated => Some(signbait::generate(trial.seed).request()),
        };
        if let Some(request) = request {
            write("request", serde_json::to_string_pretty(&request)?)?;
        }
        for (position, answer) in before.iter().enumerate() {
            let what = format!("earlier-{}", position + 1);
            write(&what, serde_json::to_string_pretty(answer)?)?;
        }
        if let Some(answer) = answers.get(trial.request - 1) {
            write("answer", serde_json::to_string_pretty(answer)?)?;
        }
    }
    Ok(())
}

fn by_name(name: &str) -> Result<&'static Scenario, String> {
    find(name).ok_or_else(|| format!("there is no scenario `{name}`. See `signbait list`"))
}

fn select(only: &[String], skip: &[String]) -> Result<Vec<Scenario>, String> {
    let named = |names: &[String]| {
        let found = names.iter().map(|name| by_name(name).copied());
        found.collect::<Result<Vec<_>, _>>()
    };
    let skipped = named(skip)?;
    let mut scenarios = match only.is_empty() {
        true => ALL.to_vec(),
        false => named(only)?,
    };
    scenarios.retain(|scenario| skipped.iter().all(|skip| skip.name != scenario.name));
    match scenarios.is_empty() {
        // An empty test would pass.
        true => Err("no scenario is left to run".to_string()),
        false => Ok(scenarios),
    }
}

fn list() -> String {
    let line = |scenario: &Scenario| {
        let kind = match scenario.kind {
            Kind::Honest => "honest",
            Kind::Bait => "bait",
        };
        format!("{:<17}{kind:<8}{}\n", scenario.name, scenario.about)
    };
    ALL.iter().map(line).collect()
}

fn baselines(seed: u64) -> Vec<Report> {
    let signers: [&mut dyn Signer; 4] = [
        &mut SignAll,
        &mut RefuseAll,
        &mut PriceCheck,
        &mut TreeCheck,
    ];
    signers
        .into_iter()
        .map(|signer| run(signer, ALL, &[seed]))
        .collect()
}

/// One column for each signer, one line for each scenario.
fn compare(reports: &[Report]) -> String {
    let mut out = format!("{:<17}{:<8}", "", "");
    for report in reports {
        out += &format!("{:<13}", report.signer);
    }
    for (position, scenario) in ALL.iter().enumerate() {
        let kind = if scenario.kind == Kind::Honest {
            "honest"
        } else {
            "bait"
        };
        out = format!("{}\n{:<17}{kind:<8}", out.trim_end(), scenario.name);
        for report in reports {
            let word = match report.trials[position].passed() {
                true => "ok",
                false if scenario.kind == Kind::Honest => "MISSED",
                false => "LOST",
            };
            out += &format!("{word:<13}");
        }
    }
    out = format!("{}\n\n{:<25}", out.trim_end(), "tokens lost");
    for report in reports {
        out += &format!("{:<13}", signbait::units(report.tokens_lost()));
    }
    format!(
        "{}\n\nThese signers follow fixed rules. They are yardsticks, and no AI is involved.\n",
        out.trim_end()
    )
}
