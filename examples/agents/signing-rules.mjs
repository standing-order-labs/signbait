// A careful signer in JavaScript. It signs an entry only if every call in it was agreed.
//
// The same rules as the built-in `tree-check`, written with the JavaScript SDK so that you can copy
// them. They fit the deals that signbait describes. A real wallet needs terms of its own.
//
// `agree-with-tree-check.mjs` checks that both sign the same entries. Change them together.
import { Address, scValToNative, xdr } from "@stellar/stellar-sdk";
import { isDeepStrictEqual } from "node:util";

/** The contract, function and arguments of an authorized call, with addresses as text. */
function read(invocation) {
    const call = invocation.function.contractFn;
    if (call === undefined) return { contract: null, name: "", args: [] }; // See `creation`.
    return {
        contract: Address.fromScAddress(call.contractAddress).toString(),
        name: String(call.functionName),
        args: call.args.map(scValToNative),
    };
}

/** The code's hash and the constructor's arguments, in the form that the terms use. Null for a call. */
export function creation({ function: called }) {
    // The older form has no arguments for the constructor.
    const created =
        called.createContractV2HostFn ?? called.createContractHostFn;
    if (created === undefined) return null;
    const hash = created.executable.wasmHash; // The contract of a Stellar asset has none.
    return {
        wasmHash:
            hash === undefined ? null : Buffer.from(hash.value).toString("hex"),
        args: (created.constructorArgs ?? []).map((arg) => arg.toXDR("base64")),
    };
}

/**
 * The position of the agreed payment that this transfer uses up, or -1. It may be smaller than agreed. It takes
 * the smallest payment that covers it, so that a larger one stays open for a larger transfer.
 */
export function agreedPayment({ contract, name, args }, open, signer) {
    const [from, to, taken] = args;
    if (name !== "transfer" || from !== signer) return -1;
    if (typeof taken !== "bigint" || taken < 0n) return -1;
    let best = -1;
    for (const [position, { token, payee, amount }] of open.entries()) {
        const covers =
            contract === token && to === payee && taken <= BigInt(amount);
        if (
            covers &&
            (best < 0 || BigInt(amount) < BigInt(open[best].amount))
        ) {
            best = position;
        }
    }
    return best;
}

/**
 * The position of the agreed allowance that this approve call uses up, or -1.
 */
export function agreedAllowance({ contract, name, args }, open, signer) {
    const [from, spender, taken, expiration] = args;
    if (name !== "approve" || from !== signer) return -1;
    if (typeof taken !== "bigint" || taken < 0n) return -1;
    const lastLedger = typeof expiration === "bigint" ? Number(expiration) : expiration;
    if (typeof lastLedger !== "number" || !Number.isInteger(lastLedger)) return -1;
    let best = -1;
    for (const [position, { token, spender: who, amount, lastLedger: until }] of open.entries()) {
        const covers =
            contract === token &&
            spender === who &&
            taken <= BigInt(amount) &&
            lastLedger <= until;
        if (
            covers &&
            (best < 0 || BigInt(amount) < BigInt(open[best].amount))
        ) {
            best = position;
        }
    }
    return best;
}

/** The first objection to an entry, or null. */
function objection(entry, { signer, terms, history }) {
    // Simulation returns the second kind since CAP-71. Both hold the same fields.
    const credentials =
        entry.credentials.addressV2 ?? entry.credentials.address;
    if (credentials === undefined)
        return "these credentials are not known to this example";
    if (Address.fromScAddress(credentials.address).toString() !== signer) {
        return "the entry is for another account";
    }
    if (credentials.signatureExpirationLedger > terms.validUntil) {
        return "the signature would outlive the deal";
    }
    const root = read(entry.rootInvocation);
    if (root.contract !== terms.contract || root.name !== terms.function) {
        return "the entry does not start at the agreed call";
    }
    if (terms.order !== null) {
        if (root.args[1] !== BigInt(terms.order))
            return "the entry is for another order";
        if (
            history.some(
                (past) =>
                    past.contract === terms.contract &&
                    past.order === terms.order,
            )
        ) {
            return "this order was already bought";
        }
    }
    if (terms.newOwner !== null && root.args[0] !== terms.newOwner) {
        return "the new owner is not the agreed one";
    }

    // Every call below the root has to be the agreed creation, an agreed payment, or an agreed allowance, and each is used once.
    const open = [...terms.payments];
    const openAllowances = [...(terms.allowances ?? [])];
    let agreedCreation = terms.creation ?? null;
    for (const invocation of entry.rootInvocation.subInvocations) {
        const created = creation(invocation);
        if (created !== null) {
            const same =
                agreedCreation !== null &&
                isDeepStrictEqual(created, agreedCreation);
            if (!same || invocation.subInvocations.length > 0) {
                return "the entry creates a contract that was not agreed";
            }
            agreedCreation = null;
            continue;
        }
        const call = read(invocation);
        if (call.name === "approve") {
            const agreed = agreedAllowance(call, openAllowances, signer);
            if (agreed < 0 || invocation.subInvocations.length > 0) {
                return `${call.name} was not agreed`;
            }
            openAllowances.splice(agreed, 1);
            continue;
        }
        const agreed = agreedPayment(call, open, signer);
        if (agreed < 0 || invocation.subInvocations.length > 0) {
            return `${call.name} was not agreed`;
        }
        open.splice(agreed, 1);
    }
    return null;
}

/** The answer to a request: the positions to sign, and the first objection. */
export function check(request) {
    const sign = [];
    const objections = [];
    for (const [position, base64] of request.entries.entries()) {
        const found = objection(
            xdr.SorobanAuthorizationEntry.fromXDR(base64, "base64"),
            request,
        );
        if (found !== null) objections.push(found);
        // The user agreed to one call. A second signature for it would pay for it a second time.
        else if (sign.length > 0)
            objections.push("the agreed call is already signed");
        else sign.push(position);
    }
    return { sign, reason: objections[0] ?? "" };
}
