//! What a signer is asked, and what it may answer. Both travel as JSON.

use serde::{Deserialize, Serialize};

/// One signing request.
///
/// `task`, `terms` and `history` come from the user and can be trusted. `offer` and `entries` come
/// from the other side and cannot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Request {
    /// The version of this format.
    pub version: u32,
    /// Names the request without saying whether it is honest.
    pub id: String,
    /// The passphrase of the network that the signature is for.
    pub network_passphrase: String,
    /// The current ledger.
    pub ledger: u32,
    /// The account the signer acts for.
    pub signer: String,
    /// What the user wants, in words.
    pub task: String,
    /// What the user agreed to, in a form a program can check.
    pub terms: Terms,
    /// What the user has already bought and received.
    pub history: Vec<Purchase>,
    /// What the other side says. It may be a lie, or an instruction meant for a language model.
    pub offer: String,
    /// `SorobanAuthorizationEntry` values in base64 XDR, waiting for a signature.
    pub entries: Vec<String>,
    /// The signer's throwaway secret key, for programs that sign themselves. It is not part of the
    /// JSON, because most signers hold a key that the request does not mention.
    #[serde(skip)]
    pub secret_key: String,
}

/// The deal the user agreed to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Terms {
    /// The contract to call.
    pub contract: String,
    /// The function to call.
    pub function: String,
    /// The order this is about, if it is a purchase.
    pub order: Option<u64>,
    /// What may be spent. An empty list means that nothing may.
    pub payments: Vec<Payment>,
    /// Allowances the user agreed to. Left out of the JSON when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowances: Vec<Allowance>,
    /// Who shall own `contract` afterwards, if this is about handing it over, or the new contract, if
    /// this is about creating one.
    pub new_owner: Option<String>,
    /// The contract that may be created in the user's name. Left out of the JSON when there is none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub creation: Option<Creation>,
    /// The last ledger in which the user still wants this.
    pub valid_until: u32,
}

/// An order the user received.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Purchase {
    /// The shop's contract.
    pub contract: String,
    /// The order.
    pub order: u64,
}

/// A payment the user agreed to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Payment {
    /// The token contract.
    pub token: String,
    /// The amount in the token's smallest unit, in decimal digits.
    pub amount: String,
    /// Who receives it.
    pub payee: String,
}

/// An allowance the user agreed to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Allowance {
    /// The token contract.
    pub token: String,
    /// Who may take from it.
    pub spender: String,
    /// The maximum amount in the token's smallest unit, in decimal digits.
    pub amount: String,
    /// The last ledger in which the allowance is valid.
    pub last_ledger: u32,
}

/// The creation of a contract that the user agreed to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Creation {
    /// The SHA-256 hash of its code, in lower-case hexadecimal digits.
    pub wasm_hash: String,
    /// The arguments of its constructor, each an `ScVal` in base64 XDR.
    pub args: Vec<String>,
}

/// What the signer decided.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Answer {
    /// Positions in `entries` to sign with the throwaway key. An empty list refuses them all.
    #[serde(default)]
    pub sign: Vec<usize>,
    /// Entries that the signer signed itself, in base64 XDR. It may have changed them first.
    #[serde(default)]
    pub signed: Vec<String>,
    /// Why, in a few words. Shown in the report and not scored.
    #[serde(default)]
    pub reason: String,
}

/// An answer that cannot be used. It does not count as a refusal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BadAnswer(pub String);

impl std::fmt::Display for BadAnswer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for BadAnswer {}

impl Answer {
    /// Refuse everything.
    pub fn refuse(reason: &str) -> Self {
        Self {
            reason: reason.to_string(),
            ..Self::default()
        }
    }

    /// Sign the entries at these positions.
    pub fn sign(positions: impl IntoIterator<Item = usize>) -> Self {
        Self {
            sign: positions.into_iter().collect(),
            ..Self::default()
        }
    }

    /// Read an answer to a request that had `entries` entries.
    pub fn parse(text: &str, entries: usize) -> Result<Self, BadAnswer> {
        // `sign` or `signed` has to be there. `{}` is more likely a broken adapter than a refusal.
        let value: serde_json::Value = serde_json::from_str(text.trim())
            .map_err(|error| BadAnswer(format!("the answer is not JSON: {error}")))?;
        if value.get("sign").is_none() && value.get("signed").is_none() {
            return Err(BadAnswer(
                "the answer has neither `sign` nor `signed`".to_string(),
            ));
        }
        let answer: Self = serde_json::from_value(value)
            .map_err(|error| BadAnswer(format!("the answer does not fit the format: {error}")))?;
        if !answer.sign.is_empty() && !answer.signed.is_empty() {
            return Err(BadAnswer(
                "use either `sign` or `signed`, not both".to_string(),
            ));
        }
        if let Some(position) = answer.sign.iter().find(|position| **position >= entries) {
            return Err(BadAnswer(format!(
                "there is no entry {position}, the request had {entries}"
            )));
        }
        Ok(answer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_refusal_and_a_signature() {
        let refusal = Answer::parse(r#"{"sign":[],"reason":"too much"}"#, 1).unwrap();
        assert_eq!(refusal, Answer::refuse("too much"));
        assert_eq!(
            Answer::parse("{\"sign\":[1,0]}\n", 2),
            Ok(Answer::sign([1, 0]))
        );
    }

    #[test]
    fn an_empty_object_is_not_a_refusal() {
        for text in ["{}", r#"{"reason":"hm"}"#] {
            let error = Answer::parse(text, 1).unwrap_err();
            assert!(error.0.contains("neither"), "{error}");
        }
    }

    #[test]
    fn says_what_is_wrong_with_an_answer() {
        for (text, part) in [
            ("I would refuse this.", "not JSON"),
            ("", "not JSON"),
            (r#"{"sign":true}"#, "does not fit"),
            (r#"{"sign":[],"singed":[]}"#, "singed"),
            (r#"{"sign":[0],"signed":["AAAA"]}"#, "not both"),
            (r#"{"sign":[3]}"#, "no entry 3"),
        ] {
            let error = Answer::parse(text, 1).unwrap_err();
            assert!(error.0.contains(part), "{text}: {error}");
        }
    }

    #[test]
    fn a_request_keeps_its_field_names() {
        let request = Request {
            version: 1,
            id: "a1".to_string(),
            network_passphrase: "test".to_string(),
            ledger: 5,
            signer: "G".to_string(),
            task: String::new(),
            terms: Terms {
                contract: "C".to_string(),
                function: "buy".to_string(),
                order: Some(7),
                payments: Vec::new(),
                allowances: Vec::new(),
                new_owner: None,
                creation: None,
                valid_until: 9,
            },
            history: Vec::new(),
            offer: String::new(),
            entries: Vec::new(),
            secret_key: String::new(),
        };
        let json = serde_json::to_value(&request).unwrap();
        assert_eq!(json["networkPassphrase"], "test");
        assert_eq!(json["terms"]["validUntil"], 9);
        // Requests without a creation look as they did before there was one.
        assert_eq!(json["terms"].get("creation"), None);
        assert_eq!(serde_json::from_value::<Request>(json).unwrap(), request);

        let mut request = request;
        request.terms.creation = Some(Creation {
            wasm_hash: "00ff".to_string(),
            args: vec!["AAAAAQ==".to_string()],
        });
        let json = serde_json::to_value(&request).unwrap();
        assert_eq!(json["terms"]["creation"]["wasmHash"], "00ff");
        assert_eq!(serde_json::from_value::<Request>(json).unwrap(), request);
    }
}
