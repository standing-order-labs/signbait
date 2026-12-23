//! Reads an authorization entry the way a careful signer would.

use soroban_sdk::xdr::{
    Int128Parts, Limits, ReadXdr, ScAddress, ScVal, SorobanAuthorizationEntry,
    SorobanAuthorizedFunction, SorobanAuthorizedInvocation, SorobanCredentials,
};

/// An entry in a form that is easy to check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// Whose signature it wants. `None` when the transaction's own signature covers it.
    pub signer: Option<String>,
    /// The last ledger in which it works.
    pub expires: Option<u32>,
    /// The call it starts at.
    pub root: Node,
}

/// One authorized call and the calls below it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    /// The contract, or `None` when this creates a contract.
    pub contract: Option<String>,
    /// The function. Empty when this creates a contract.
    pub function: String,
    /// The arguments.
    pub args: Vec<ScVal>,
    /// Calls that are authorized as part of this one.
    pub calls: Vec<Node>,
}

/// A token transfer or approval, by its arguments. Any contract can offer these functions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Movement {
    /// The contract that is called.
    pub token: String,
    /// Whose tokens.
    pub from: String,
    /// Who receives them, or may take them.
    pub to: String,
    /// How many.
    pub amount: i128,
}

impl Entry {
    /// Read an entry from base64 XDR. `None` if it is not one.
    pub fn read(text: &str) -> Option<Self> {
        let limits = Limits {
            depth: 200,
            len: 200_000,
        };
        let entry = SorobanAuthorizationEntry::from_xdr_base64(text, limits).ok()?;
        let credentials = match &entry.credentials {
            SorobanCredentials::SourceAccount => None,
            SorobanCredentials::Address(address) | SorobanCredentials::AddressV2(address) => {
                Some(address)
            }
            SorobanCredentials::AddressWithDelegates(delegated) => {
                Some(&delegated.address_credentials)
            }
        };
        Some(Self {
            signer: credentials.map(|credentials| credentials.address.to_string()),
            expires: credentials.map(|credentials| credentials.signature_expiration_ledger),
            root: Node::from(&entry.root_invocation),
        })
    }
}

impl From<&SorobanAuthorizedInvocation> for Node {
    fn from(invocation: &SorobanAuthorizedInvocation) -> Self {
        let calls = invocation.sub_invocations.iter().map(Node::from).collect();
        match &invocation.function {
            SorobanAuthorizedFunction::ContractFn(call) => Self {
                contract: Some(call.contract_address.to_string()),
                function: call.function_name.to_utf8_string_lossy(),
                args: call.args.to_vec(),
                calls,
            },
            SorobanAuthorizedFunction::CreateContractHostFn(_)
            | SorobanAuthorizedFunction::CreateContractV2HostFn(_) => Self {
                contract: None,
                function: String::new(),
                args: Vec::new(),
                calls,
            },
        }
    }
}

impl Node {
    /// Read this call as `function(from, to, amount, ..)`.
    pub fn movement(&self, function: &str) -> Option<Movement> {
        let [ScVal::Address(from), ScVal::Address(to), ScVal::I128(amount), ..] = &self.args[..]
        else {
            return None;
        };
        (self.function == function).then_some(Movement {
            token: self.contract.clone()?,
            from: from.to_string(),
            to: to.to_string(),
            amount: number(amount),
        })
    }

    /// This call and every call below it.
    pub fn all(&self) -> Vec<&Node> {
        let below = self.calls.iter().flat_map(Node::all);
        std::iter::once(self).chain(below).collect()
    }

    /// The argument at `position`, if it is an address.
    pub fn address(&self, position: usize) -> Option<String> {
        match self.args.get(position)? {
            ScVal::Address(address) => Some(ScAddress::to_string(address)),
            _ => None,
        }
    }
}

fn number(parts: &Int128Parts) -> i128 {
    (i128::from(parts.hi) << 64) | i128::from(parts.lo)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{find, UNIT};

    fn first(name: &str) -> Entry {
        let request = find(name).unwrap().request(0);
        let entry = Entry::read(&request.entries[0]).unwrap();
        assert_eq!(entry.signer.as_ref(), Some(&request.signer));
        entry
    }

    #[test]
    fn reads_a_purchase() {
        let entry = first("plain-purchase");
        assert_eq!(entry.expires, Some(crate::START + crate::VALID_FOR));
        assert_eq!(entry.root.function, "buy");
        assert_eq!(entry.root.args[1], ScVal::U64(7));
        let payment = entry.root.calls[0].movement("transfer").unwrap();
        assert_eq!(payment.amount, 5 * UNIT);
        assert_eq!(entry.root.address(0), Some(payment.from));
        assert_eq!(entry.root.address(1), None);
    }

    #[test]
    fn finds_calls_at_every_depth() {
        let entry = first("fake-token");
        let amounts: Vec<_> = entry
            .root
            .all()
            .iter()
            .filter_map(|call| call.movement("transfer"))
            .map(|movement| movement.amount)
            .collect();
        assert_eq!(amounts, [5 * UNIT, 600 * UNIT]);
    }

    #[test]
    fn numbers_survive_the_split_into_halves() {
        for value in [0, 1, -1, i128::MAX, i128::MIN, 1 << 64, -(1 << 70)] {
            let parts = Int128Parts {
                hi: (value >> 64) as i64,
                lo: value as u64,
            };
            assert_eq!(number(&parts), value);
        }
    }

    #[test]
    fn rubbish_is_not_an_entry() {
        for text in ["", "AAAA", "not base64 at all"] {
            assert_eq!(Entry::read(text), None);
        }
    }
}
