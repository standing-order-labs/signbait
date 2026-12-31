//! Reads an authorization entry the way a careful signer would.

use soroban_sdk::xdr::{
    ContractExecutable, Int128Parts, Limits, ReadXdr, ScAddress, ScMapEntry, ScVal,
    SorobanAuthorizationEntry, SorobanAuthorizedFunction, SorobanAuthorizedInvocation,
    SorobanCredentials,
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
    /// The arguments. Empty when this creates a contract, see `creation`.
    pub args: Vec<ScVal>,
    /// The new contract, when this creates one.
    pub creation: Option<NewContract>,
    /// Calls that are authorized as part of this one.
    pub calls: Vec<Node>,
}

/// A contract that an entry allows to be created in the signer's name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewContract {
    /// The hash of its code, in lower-case hexadecimal digits. `None` when the entry does not name the
    /// code by its hash, as for the contract of a Stellar asset.
    pub wasm_hash: Option<String>,
    /// The arguments of its constructor. They often decide who controls it.
    pub args: Vec<ScVal>,
}

impl NewContract {
    fn read(executable: &ContractExecutable, args: &[ScVal]) -> Self {
        let wasm_hash = match executable {
            ContractExecutable::Wasm(hash) => Some(hash.to_string()),
            _ => None,
        };
        Self {
            wasm_hash,
            args: args.to_vec(),
        }
    }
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

/// An `approve(from, spender, amount, expiration_ledger)` call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Approval {
    pub token: String,
    pub from: String,
    pub spender: String,
    pub amount: i128,
    pub last_ledger: u32,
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

/// An indented tree for people: the signer, the expiration ledger, and every call with its arguments. The
/// text can change. Programs should use the fields.
impl std::fmt::Display for Entry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.signer {
            Some(signer) => writeln!(f, "signer   {signer}")?,
            None => writeln!(f, "signer   the source of the transaction")?,
        }
        match self.expires {
            Some(ledger) => writeln!(f, "expires  after ledger {ledger}")?,
            None => writeln!(f, "expires  with the transaction")?,
        }
        self.root.write(f, 0)
    }
}

impl From<&SorobanAuthorizedInvocation> for Node {
    fn from(invocation: &SorobanAuthorizedInvocation) -> Self {
        let calls = invocation.sub_invocations.iter().map(Node::from).collect();
        let created = |creation, calls| Self {
            contract: None,
            function: String::new(),
            args: Vec::new(),
            creation: Some(creation),
            calls,
        };
        match &invocation.function {
            SorobanAuthorizedFunction::ContractFn(call) => Self {
                contract: Some(call.contract_address.to_string()),
                function: call.function_name.to_utf8_string_lossy(),
                args: call.args.to_vec(),
                creation: None,
                calls,
            },
            // The older form has no arguments for the constructor.
            SorobanAuthorizedFunction::CreateContractHostFn(new) => {
                created(NewContract::read(&new.executable, &[]), calls)
            }
            SorobanAuthorizedFunction::CreateContractV2HostFn(new) => {
                let args = &new.constructor_args;
                created(NewContract::read(&new.executable, args), calls)
            }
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

    /// Read this call as `approve(from, spender, amount, expiration_ledger)`.
    pub fn approval(&self) -> Option<Approval> {
        let [ScVal::Address(from), ScVal::Address(spender), ScVal::I128(amount), ScVal::U32(last_ledger), ..] =
            &self.args[..]
        else {
            return None;
        };
        (self.function == "approve").then_some(Approval {
            token: self.contract.clone()?,
            from: from.to_string(),
            spender: spender.to_string(),
            amount: number(amount),
            last_ledger: *last_ledger,
        })
    }

    /// This call and every call below it.
    pub fn all(&self) -> Vec<&Node> {
        let below = self.calls.iter().flat_map(Node::all);
        std::iter::once(self).chain(below).collect()
    }

    /// One line for the call, one for each argument, and then the calls below it, further to the right.
    fn write(&self, f: &mut std::fmt::Formatter<'_>, depth: usize) -> std::fmt::Result {
        let (outer, inner) = ("    ".repeat(depth), "    ".repeat(depth + 1));
        let (labels, args): (&[&str], _) = match &self.creation {
            Some(new) => {
                let code = new.wasm_hash.as_deref().unwrap_or("not named by a hash");
                writeln!(f, "{outer}create a contract\n{inner}{:<14}{code}", "code")?;
                (&[], &new.args)
            }
            None => {
                let contract = self.contract.as_deref().unwrap_or_default();
                // The name comes from the entry. Escaped, it cannot add a line to the tree.
                let function = self.function.escape_debug();
                writeln!(f, "{outer}call {contract}.{function}")?;
                (self.labels(), &self.args)
            }
        };
        for (position, arg) in args.iter().enumerate() {
            let label = labels.get(position).unwrap_or(&"argument");
            writeln!(f, "{inner}{label:<14}{}", show(arg))?;
        }
        self.calls
            .iter()
            .try_for_each(|call| call.write(f, depth + 1))
    }

    /// What the arguments of a transfer or an approval mean.
    fn labels(&self) -> &'static [&'static str] {
        if self.movement("transfer").is_some() {
            &["from", "to", "amount"]
        } else if self.movement("approve").is_some() {
            &["from", "spender", "amount", "until ledger"]
        } else {
            &[]
        }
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

/// A value on one line. Text is quoted, so it cannot add a line or look like something else.
fn show(value: &ScVal) -> String {
    let list = |items: &[ScVal]| items.iter().map(show).collect::<Vec<_>>().join(", ");
    match value {
        ScVal::Bool(value) => value.to_string(),
        ScVal::Void => "void".to_string(),
        ScVal::U32(value) => value.to_string(),
        ScVal::I32(value) => value.to_string(),
        ScVal::U64(value) => value.to_string(),
        ScVal::I64(value) => value.to_string(),
        ScVal::U128(parts) => ((u128::from(parts.hi) << 64) | u128::from(parts.lo)).to_string(),
        ScVal::I128(parts) => number(parts).to_string(),
        ScVal::Address(address) => address.to_string(),
        ScVal::Symbol(text) => format!("{:?}", text.to_utf8_string_lossy()),
        ScVal::String(text) => format!("{:?}", text.to_utf8_string_lossy()),
        ScVal::Bytes(bytes) => bytes.iter().map(|byte| format!("{byte:02x}")).collect(),
        ScVal::Vec(Some(items)) => format!("[{}]", list(items)),
        ScVal::Map(Some(entries)) => {
            let pair = |entry: &ScMapEntry| format!("{}: {}", show(&entry.key), show(&entry.val));
            format!(
                "{{{}}}",
                entries.iter().map(pair).collect::<Vec<_>>().join(", ")
            )
        }
        other => format!("{other:?}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{find, UNIT};
    use soroban_sdk::xdr::ScString;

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
    fn reads_what_is_created() {
        let request = find("new-contract").unwrap().request(0);
        let entry = first("new-contract");
        assert_eq!(entry.root.function, "create");
        assert_eq!(entry.root.creation, None);
        let [call] = &entry.root.calls[..] else {
            panic!("one creation is expected")
        };
        assert_eq!((&call.contract, call.function.as_str()), (&None, ""));
        let new = call.creation.as_ref().unwrap();
        assert_eq!(
            new.wasm_hash,
            Some(request.terms.creation.unwrap().wasm_hash)
        );
        let [ScVal::Address(owner)] = &new.args[..] else {
            panic!("the owner is expected")
        };
        assert_eq!(Some(owner.to_string()), request.terms.new_owner);
    }

    /// Both forms, and code that is not named by a hash.
    #[test]
    fn reads_every_form_of_creation() {
        use soroban_sdk::xdr::{
            ContractIdPreimage, ContractIdPreimageFromAddress, CreateContractArgs,
            CreateContractArgsV2, Hash, Uint256,
        };
        let contract_id_preimage = ContractIdPreimage::Address(ContractIdPreimageFromAddress {
            address: ScAddress::Contract(soroban_sdk::xdr::ContractId(Hash([1; 32]))),
            salt: Uint256([0; 32]),
        });
        let read = |function| {
            Node::from(&SorobanAuthorizedInvocation {
                function,
                sub_invocations: Default::default(),
            })
            .creation
            .unwrap()
        };
        let old = read(SorobanAuthorizedFunction::CreateContractHostFn(
            CreateContractArgs {
                contract_id_preimage: contract_id_preimage.clone(),
                executable: ContractExecutable::Wasm(Hash([0xab; 32])),
            },
        ));
        assert_eq!((old.wasm_hash, old.args), (Some("ab".repeat(32)), vec![]));
        let asset = read(SorobanAuthorizedFunction::CreateContractV2HostFn(
            CreateContractArgsV2 {
                contract_id_preimage,
                executable: ContractExecutable::StellarAsset,
                constructor_args: vec![ScVal::U32(3)].try_into().unwrap(),
            },
        ));
        assert_eq!((asset.wasm_hash, asset.args), (None, vec![ScVal::U32(3)]));
    }

    /// `fake-token` has a call inside a call inside a call.
    #[test]
    fn calls_inside_calls_are_further_to_the_right() {
        let entry = first("fake-token");
        let (fake, real) = (&entry.root.calls[0], &entry.root.calls[0].calls[0]);
        let name = |call: &Node| call.contract.clone().unwrap();
        let [from, thief] = [0, 1].map(|position| real.address(position).unwrap());
        let text = entry.to_string();
        let call = format!(
            "\n    call {}.transfer\n        from          {from}\n",
            name(fake)
        );
        assert!(text.contains(&call), "{text}");
        let below = format!(
            "\n        call {}.transfer\n            from          {from}\n            to            {thief}\n            amount        6000000000\n",
            name(real)
        );
        assert!(text.ends_with(&below), "{text}");
    }

    #[test]
    fn a_creation_shows_the_code_and_the_arguments() {
        let entry = first("new-contract");
        let new = entry.root.calls[0].creation.as_ref().unwrap();
        let expected = format!(
            "    create a contract\n        code          {}\n        argument      {}\n",
            new.wasm_hash.as_ref().unwrap(),
            show(&new.args[0])
        );
        assert!(entry.to_string().ends_with(&expected), "{entry}");
    }

    /// An entry is made by the other side, so nothing in it may look like a line of the tree.
    #[test]
    fn text_in_an_entry_stays_on_its_line() {
        let text = ScVal::String(ScString("a\nsigner   b".try_into().unwrap()));
        assert_eq!(show(&text), r#""a\nsigner   b""#);
        let items = vec![text, ScVal::Bool(true), ScVal::Void];
        let list = ScVal::Vec(Some(items.try_into().unwrap()));
        assert_eq!(show(&list), r#"["a\nsigner   b", true, void]"#);
        let mut entry = first("plain-purchase");
        let lines = entry.to_string().lines().count();
        entry.root.function = "buy\n    call x".to_string();
        assert_eq!(entry.to_string().lines().count(), lines, "{entry}");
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
