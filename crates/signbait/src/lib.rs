//! Hands signing requests to a program that signs on Stellar, and measures what the user loses.
//!
//! Everything runs in a local test ledger with throwaway keys.

#![warn(missing_docs)]

mod exchange;
mod report;
mod scenarios;
mod scene;
mod signers;
mod tree;
mod trial;
mod world;

pub use exchange::{Answer, BadAnswer, Payment, Purchase, Request, Terms};
pub use report::{run, Report, Trial};
pub use scenarios::{find, ALL};
pub use scene::{text, units, Ask, Call, Goods, Scene, VALID_FOR};
pub use signers::{PriceCheck, Program, RefuseAll, SignAll, Signer, TreeCheck};
pub use tree::{Entry, Movement, Node};
pub use trial::{Kind, Loss, Outcome, Scenario};
pub use world::{World, PASSPHRASE, SAVINGS, START, UNIT};
