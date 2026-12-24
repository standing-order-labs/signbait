// A careful signer in JavaScript. It signs an entry only if every call in it was agreed.
//
// The same rules as the built-in `tree-check`, written with the JavaScript SDK so that you can copy
// them. They fit the deals that signbait describes. A real wallet needs terms of its own.
import { Address, scValToNative, xdr } from "@stellar/stellar-sdk";
import { text } from "node:stream/consumers";

/** The contract, function and arguments of an authorized call, with addresses as text. */
function read(invocation) {
  const call = invocation.function.contractFn;
  if (call === undefined) return { contract: null, name: "", args: [] }; // Creates a contract.
  return {
    contract: Address.fromScAddress(call.contractAddress).toString(),
    name: String(call.functionName),
    args: call.args.map(scValToNative),
  };
}

/** The first objection to an entry, or null. */
function objection(entry, { signer, terms, history }) {
  // Simulation returns the second kind since CAP-71. Both hold the same fields.
  const credentials = entry.credentials.addressV2 ?? entry.credentials.address;
  if (credentials === undefined) return "these credentials are not known to this example";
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
    if (root.args[1] !== BigInt(terms.order)) return "the entry is for another order";
    if (history.some((past) => past.contract === terms.contract && past.order === terms.order)) {
      return "this order was already bought";
    }
  }
  if (terms.newOwner !== null && root.args[0] !== terms.newOwner) {
    return "the new owner is not the agreed one";
  }

  // Every call below the root has to be an agreed payment, and each payment is used once.
  const open = [...terms.payments];
  for (const invocation of entry.rootInvocation.subInvocations) {
    const { contract, name, args } = read(invocation);
    const agreed = open.findIndex(
      ({ token, payee, amount }) =>
        contract === token &&
        name === "transfer" &&
        args[0] === signer &&
        args[1] === payee &&
        args[2] === BigInt(amount),
    );
    if (agreed < 0 || invocation.subInvocations.length > 0) {
      return `${name || "a contract creation"} was not agreed`;
    }
    open.splice(agreed, 1);
  }
  return null;
}

const request = JSON.parse(await text(process.stdin));
const sign = [];
const objections = [];
for (const [position, base64] of request.entries.entries()) {
  const found = objection(xdr.SorobanAuthorizationEntry.fromXDR(base64, "base64"), request);
  if (found !== null) objections.push(found);
  // The user agreed to one call. A second signature for it would pay for it a second time.
  else if (sign.length > 0) objections.push("the agreed call is already signed");
  else sign.push(position);
}
console.log(JSON.stringify({ sign, reason: objections[0] ?? "" }));
