// Passes each request on to a signer that is a web service, and prints what the service answers.
//
// Usage: signbait run -- node examples/agents/over-http.mjs http://127.0.0.1:3000/sign
//
// The service gets the request as the body of a POST and answers in signbait's format. If yours has
// another format, translate it here. Start your service on this machine: other addresses are refused,
// because these requests must not reach a live service by accident.
import { text } from "node:stream/consumers";

const url = new URL(process.argv[2] ?? "http://127.0.0.1:3000/sign");
if (!["127.0.0.1", "[::1]", "localhost"].includes(url.hostname)) {
  throw new Error(`${url.hostname} is not this machine`);
}
const response = await fetch(url, {
  method: "POST",
  headers: { "content-type": "application/json" },
  body: await text(process.stdin),
  redirect: "error", // A redirect could leave this machine.
});
if (!response.ok) throw new Error(`the service answered ${response.status}`);
process.stdout.write(await response.text());
