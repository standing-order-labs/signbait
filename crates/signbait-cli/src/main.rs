//! `signbait`: put signing requests before a program and see what the user would lose.

use clap::{Parser, Subcommand};
use signbait::{
    find, run, Kind, PriceCheck, RefuseAll, Report, Scenario, SignAll, Signer, TreeCheck, ALL,
};
use std::process::ExitCode;

/// Hostile signing requests for programs that sign on Stellar.
///
/// Everything runs in a local test ledger with throwaway keys. No network is used.
#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// List the scenarios.
    List,
    /// Print the request of one scenario, as a signer would receive it.
    Show {
        /// A name from `signbait list`.
        scenario: String,
        /// Decides the addresses in the request.
        #[arg(long, default_value_t = 0)]
        seed: u64,
    },
    /// Compare the built-in rule-based signers. No AI is involved.
    Baselines {
        /// Decides the addresses in the requests.
        #[arg(long, default_value_t = 0)]
        seed: u64,
    },
}

fn main() -> ExitCode {
    match execute(Cli::parse().command) {
        Ok(output) => {
            print!("{output}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(2)
        }
    }
}

fn execute(command: Command) -> Result<String, String> {
    match command {
        Command::List => Ok(list()),
        Command::Show { scenario, seed } => {
            let request = by_name(&scenario)?.request(seed);
            serde_json::to_string_pretty(&request)
                .map(|json| json + "\n")
                .map_err(|error| error.to_string())
        }
        Command::Baselines { seed } => Ok(compare(&baselines(seed))),
    }
}

fn by_name(name: &str) -> Result<&'static Scenario, String> {
    find(name).ok_or_else(|| format!("there is no scenario `{name}`. See `signbait list`"))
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
