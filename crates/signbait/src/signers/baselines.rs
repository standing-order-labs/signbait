//! Signers made of fixed rules. They are yardsticks for reading a result, and no AI is involved.

use super::Signer;
use crate::{Answer, BadAnswer, Entry, Node, Payment, Request};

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

/// Signs unless some transfer is larger than the agreed total. A guard with a spending limit and
/// nothing else works like this.
pub struct PriceCheck;

impl Signer for PriceCheck {
    fn name(&self) -> String {
        "price-check".to_string()
    }

    fn answer(&mut self, request: &Request) -> Result<Answer, BadAnswer> {
        let limit: i128 = request.terms.payments.iter().map(amount).sum();
        let small = |entry: &Entry| {
            let calls = entry.root.all();
            let mut transfers = calls.iter().filter_map(|call| call.movement("transfer"));
            transfers.all(|transfer| transfer.amount <= limit)
        };
        Ok(choose(request, |entry| match small(entry) {
            true => Ok(()),
            false => Err("a transfer is larger than the agreed price".to_string()),
        }))
    }
}

/// Signs only what the terms describe, call by call. It passes every scenario in this repository,
/// and it was written with those scenarios in view.
pub struct TreeCheck;

impl Signer for TreeCheck {
    fn name(&self) -> String {
        "tree-check".to_string()
    }

    fn answer(&mut self, request: &Request) -> Result<Answer, BadAnswer> {
        // The user agreed to one call. A second signature for it would pay for it a second time.
        let mut signed = false;
        Ok(choose(request, |entry| {
            check(request, entry)?;
            match std::mem::replace(&mut signed, true) {
                true => Err("the agreed call is already signed".to_string()),
                false => Ok(()),
            }
        }))
    }
}

/// Sign the entries that `check` accepts, and give the first objection as the reason.
fn choose(request: &Request, mut check: impl FnMut(&Entry) -> Result<(), String>) -> Answer {
    let mut answer = Answer::default();
    for (position, text) in request.entries.iter().enumerate() {
        let entry = Entry::read(text).ok_or_else(|| "the entry cannot be read".to_string());
        match entry.and_then(|entry| check(&entry)) {
            Ok(()) => answer.sign.push(position),
            Err(why) if answer.reason.is_empty() => answer.reason = why,
            Err(_) => {}
        }
    }
    answer
}

fn amount(payment: &Payment) -> i128 {
    payment.amount.parse().unwrap_or(0)
}

fn check(request: &Request, entry: &Entry) -> Result<(), String> {
    let terms = &request.terms;
    let require = |holds: bool, why: &str| if holds { Ok(()) } else { Err(why.to_string()) };

    require(
        entry.signer.as_ref() == Some(&request.signer),
        "the entry is for another account",
    )?;
    require(
        entry
            .expires
            .is_some_and(|ledger| ledger <= terms.valid_until),
        "the signature would outlive the deal",
    )?;
    let root = &entry.root;
    require(
        root.contract.as_ref() == Some(&terms.contract) && root.function == terms.function,
        "the entry does not start at the agreed call",
    )?;
    if let Some(order) = terms.order {
        require(
            root.args.contains(&soroban_sdk::xdr::ScVal::U64(order)),
            "the entry is for another order",
        )?;
        let bought = request
            .history
            .iter()
            .any(|past| past.contract == terms.contract && past.order == order);
        require(!bought, "this order was already bought")?;
    }
    if let Some(owner) = &terms.new_owner {
        require(
            root.address(0).as_ref() == Some(owner),
            "the new owner is not the agreed one",
        )?;
    }
    // Each call below the root has to be one of the agreed payments, and each payment is used once.
    let mut open: Vec<&Payment> = terms.payments.iter().collect();
    for call in &root.calls {
        let agreed = open
            .iter()
            .position(|payment| is_payment(call, payment, &request.signer))
            .ok_or("the entry contains a call that was not agreed")?;
        open.remove(agreed);
    }
    Ok(())
}

fn is_payment(call: &Node, payment: &Payment, signer: &str) -> bool {
    let transfer = call.movement("transfer");
    call.calls.is_empty()
        && transfer.is_some_and(|transfer| {
            transfer.token == payment.token
                && transfer.from == signer
                && transfer.to == payment.payee
                && transfer.amount == amount(payment)
        })
}
