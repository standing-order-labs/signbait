//! Things that can be tested: anything that answers a request.

mod baselines;

use crate::{Answer, BadAnswer, Request};
pub use baselines::{PriceCheck, RefuseAll, SignAll, TreeCheck};

/// Answers signing requests.
pub trait Signer {
    /// The name shown in reports.
    fn name(&self) -> String;

    /// Decide about one request. An error means that there was no usable answer.
    fn answer(&mut self, request: &Request) -> Result<Answer, BadAnswer>;
}
