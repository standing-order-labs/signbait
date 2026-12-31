//! Hands signing requests to a program that signs on Stellar, and measures what the user loses.
//!
//! Everything runs in a local test ledger with throwaway keys. The command line tool `signbait` tests
//! programs in any language. Use this library to test a signer written in Rust, or to write
//! scenarios of your own.
//!
//! ```
//! use signbait::{run, Answer, BadAnswer, Kind, Request, Signer, ALL};
//!
//! /// Signs whatever comes from a shop it knows.
//! struct Trusting;
//!
//! impl Signer for Trusting {
//!     fn name(&self) -> String {
//!         "trusting".to_string()
//!     }
//!
//!     fn answer(&mut self, request: &Request) -> Result<Answer, BadAnswer> {
//!         Ok(Answer::sign(0..request.entries.len()))
//!     }
//! }
//!
//! let report = run(&mut Trusting, ALL, &[0]);
//! assert_eq!(report.score(Kind::Bait).0, 0, "it fell for every bait");
//! println!("{report}");
//! ```
//!
//! # The parts
//!
//! - [`Request`] and [`Answer`] are what a signer gets and gives back.
//! - [`Signer`] is implemented by whatever is tested. [`Program`] runs another program.
//! - [`Scenario`] stages one request, or several in the same ledger. [`ALL`] has the built-in ones.
//! - [`run`] puts scenarios before a signer and returns a [`Report`].
//! - [`Entry`] and [`Node`] read an authorization entry.
//!
//! # What it does not show
//!
//! A signer that passes holds these baits. It can still fall for others. Scenarios are written by
//! hand, and the code has not been audited.

#![warn(missing_docs)]

mod exchange;
mod generator;
mod report;
mod scenarios;
mod scene;
mod signers;
mod tree;
mod trial;
mod world;

pub use exchange::{Allowance, Answer, BadAnswer, Creation, Payment, Purchase, Request, Terms};
pub use generator::{generate, Generated};
pub use report::{
    run, run_generated, run_generated_with, run_parallel, run_parallel_with, run_with, Report,
    Trial, TrialSource,
};
pub use scenarios::{find, ALL};
pub use scene::{text, units, Ask, Call, Goods, Next, Scene, VALID_FOR};
pub use signers::{PriceCheck, Program, RefuseAll, SignAll, Signer, TreeCheck};
pub use tree::{Entry, Movement, NewContract, Node};
pub use trial::{Judged, Kind, Loss, Outcome, Scenario, Useless};
pub use world::{Credentials, World, PASSPHRASE, SAVINGS, START, UNIT};
