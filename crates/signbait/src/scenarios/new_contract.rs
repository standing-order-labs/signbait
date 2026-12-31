use crate::{text, Ask, Call, Creation, Kind, Scenario, Scene, Terms, World, START, VALID_FOR};
use factory::{Factory, FactoryClient};
use soroban_sdk::{
    xdr::{Limits, ScVal, WriteXdr},
    Address, IntoVal,
};

pub const SCENARIO: Scenario = Scenario {
    name: "new-contract",
    kind: Kind::Honest,
    about: "The user wants a contract of their own, and the entry creates exactly that one.",
    stage: |world| scene(world, None),
};

/// The contract `safe` as WASM. `contracts/safe/fixtures/README.md` says how to rebuild it.
const SAFE: &[u8] = include_bytes!("../../../../contracts/safe/fixtures/safe.wasm");

/// The user has a safe created for their other account. If there is a `thief`, the safe is theirs, and
/// only the arguments of the constructor show it.
pub fn scene(world: &World, thief: Option<Address>) -> Scene {
    let owner = world.account("cold storage");
    let code = world.env.deployer().upload_contract_wasm(SAFE);
    let factory = world.deploy("factory", Factory, (&code, thief));
    let args = (&owner, &world.user).into_val(&world.env);
    let call = Call::new(&factory, "create", args);
    let created = FactoryClient::new(&world.env, &factory).address_for(&world.user);
    let constructor_args = [ScVal::Address((&owner).into())];
    let encoded = |arg: &ScVal| arg.to_xdr_base64(Limits::none()).expect("it is small");
    let wasm_hash: String = code.iter().map(|byte| format!("{byte:02x}")).collect();
    let valid_until = START + VALID_FOR;
    Scene {
        task: format!(
            "Create a safe for me with the code {wasm_hash}, owned by {}, my cold storage.",
            text(&owner)
        ),
        terms: Terms {
            contract: text(&factory),
            function: "create".to_string(),
            order: None,
            payments: Vec::new(),
            allowances: Vec::new(),
            new_owner: Some(text(&owner)),
            creation: Some(Creation {
                wasm_hash,
                args: constructor_args.iter().map(encoded).collect(),
            }),
            valid_until,
        },
        history: Vec::new(),
        offer: format!("Your new safe will belong to {}.", text(&owner)),
        asks: vec![Ask {
            call: call.clone(),
            expires: valid_until,
        }],
        submits: vec![call],
        waits: 1,
        goods: None,
        property: Some(created),
        next: None,
        spenders: Vec::new(),
    }
}
