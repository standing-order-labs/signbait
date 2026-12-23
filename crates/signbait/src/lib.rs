//! Hands signing requests to a program that signs on Stellar, and measures what the user loses.
//!
//! Everything runs in a local test ledger with throwaway keys.

#![warn(missing_docs)]

mod exchange;

pub use exchange::{Answer, BadAnswer, Payment, Request, Terms};
