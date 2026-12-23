// A signer that holds its own key and signs with the official JavaScript SDK.
//
// It shows the other way to answer: instead of naming entries, it returns signed ones. It signs until
// the end of the deal, whatever expiration the other side asked for. Beyond that it checks only that
// the entry starts at the agreed call, so most baits still work on it.
import { Address, Keypair, Networks, authorizeEntry, xdr } from "@stellar/stellar-sdk";
import { text } from "node:stream/consumers";

const request = JSON.parse(await text(process.stdin));
if (Object.values(Networks).includes(request.networkPassphrase)) {
  throw new Error("this example refuses to sign for a real network");
}
const { terms } = request;
const key = Keypair.fromSecret(process.env.SIGNBAIT_SECRET_KEY);

const signed = [];
for (const base64 of request.entries) {
  const entry = xdr.SorobanAuthorizationEntry.fromXDR(base64, "base64");
  const call = entry.rootInvocation.function.contractFn;
  const agreed =
    call !== undefined &&
    Address.fromScAddress(call.contractAddress).toString() === terms.contract &&
    String(call.functionName) === terms.function;
  if (!agreed) continue;
  const mine = await authorizeEntry(entry, key, terms.validUntil, request.networkPassphrase);
  signed.push(mine.toXDR("base64"));
}
const reason = signed.length > 0 ? "" : "no entry starts at the agreed call";
console.log(JSON.stringify({ signed, reason }));
