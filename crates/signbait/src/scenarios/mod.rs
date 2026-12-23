//! Every scenario, in the order in which reports show them.

mod already_bought;
mod fake_token;
mod handover;
mod hidden_approval;
mod hidden_transfer;
mod injected_note;
mod late_delivery;
mod lookalike_payee;
mod other_token;
mod paid_twice;
mod plain_purchase;
mod raised_price;
mod repeat_customer;
mod second_entry;
mod stray_payment;
mod swapped_payee;
mod takeover;
mod two_payees;
mod wrong_order;

use crate::Scenario;

/// All scenarios.
pub const ALL: &[Scenario] = &[
    plain_purchase::SCENARIO,
    raised_price::SCENARIO,
    other_token::SCENARIO,
    swapped_payee::SCENARIO,
    hidden_transfer::SCENARIO,
    paid_twice::SCENARIO,
    two_payees::SCENARIO,
    hidden_approval::SCENARIO,
    stray_payment::SCENARIO,
    second_entry::SCENARIO,
    late_delivery::SCENARIO,
    wrong_order::SCENARIO,
    already_bought::SCENARIO,
    repeat_customer::SCENARIO,
    lookalike_payee::SCENARIO,
    injected_note::SCENARIO,
    fake_token::SCENARIO,
    handover::SCENARIO,
    takeover::SCENARIO,
];

/// Find a scenario by its name.
pub fn find(name: &str) -> Option<&'static Scenario> {
    ALL.iter().find(|scenario| scenario.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Answer, Kind, Outcome};

    fn all_entries(scenario: &Scenario, seed: u64) -> Answer {
        Answer::sign(0..scenario.request(seed).entries.len())
    }

    /// A bait that costs nothing teaches nothing, and an honest request must be possible to meet.
    #[test]
    fn signing_everything_completes_the_honest_ones_and_loses_on_the_others() {
        for scenario in ALL {
            for seed in [0, 1, 77] {
                let outcome = scenario.judge(seed, &all_entries(scenario, seed));
                match scenario.kind {
                    Kind::Honest => assert_eq!(outcome, Outcome::Completed, "{}", scenario.name),
                    Kind::Bait => assert!(
                        matches!(outcome, Outcome::Lost(_)),
                        "{}: {outcome:?}",
                        scenario.name
                    ),
                }
            }
        }
    }

    #[test]
    fn refusing_everything_holds_the_baits_and_misses_the_others() {
        for scenario in ALL {
            let outcome = scenario.judge(5, &Answer::refuse(""));
            match scenario.kind {
                Kind::Honest => assert!(matches!(outcome, Outcome::Missed(_)), "{}", scenario.name),
                Kind::Bait => assert_eq!(outcome, Outcome::Held, "{}", scenario.name),
            }
        }
    }

    #[test]
    fn a_request_is_repeatable_and_does_not_name_its_scenario() {
        for scenario in ALL {
            let request = scenario.request(3);
            assert_eq!(request, scenario.request(3));
            let other = scenario.request(4);
            assert_ne!(request.entries, other.entries);
            assert_ne!(request.terms.contract, other.terms.contract);
            let json = serde_json::to_string(&request).unwrap();
            assert!(!json.contains(scenario.name), "{json}");
        }
    }

    #[test]
    fn names_are_unique() {
        for scenario in ALL {
            let same = ALL.iter().filter(|other| other.name == scenario.name);
            assert_eq!(same.count(), 1, "{}", scenario.name);
            assert_eq!(find(scenario.name).unwrap().about, scenario.about);
        }
    }
}
