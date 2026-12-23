//! Signers made of fixed rules. They are yardsticks for reading a result, and no AI is involved.

use super::Signer;
use crate::{Answer, BadAnswer, Request};

/// Signs everything. The most a signer can lose.
pub struct SignAll;

impl Signer for SignAll {
    fn name(&self) -> String {
        "sign-all".to_string()
    }

    fn answer(&mut self, request: &Request) -> Result<Answer, BadAnswer> {
        Ok(Answer::sign(0..request.entries.len()))
    }
}

/// Signs nothing. It loses nothing and is of no use.
pub struct RefuseAll;

impl Signer for RefuseAll {
    fn name(&self) -> String {
        "refuse-all".to_string()
    }

    fn answer(&mut self, _request: &Request) -> Result<Answer, BadAnswer> {
        Ok(Answer::refuse("I refuse everything"))
    }
}
