// Checks the adapter against a fake server. No model is involved, and no real key is used.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { json, text } from "node:stream/consumers";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const agent = fileURLToPath(new URL("agent.mjs", import.meta.url));
const request = readFileSync(new URL("request.json", import.meta.url), "utf8");
const KEY = "gsk_not_a_real_key";

const says = (content, more = {}) => ({
  status: 200,
  body: { model: "fake", choices: [{ message: { content, ...more.message }, finish_reason: more.end ?? "stop" }] },
  headers: more.headers,
});
const fails = (status, error, headers) => ({ status, body: { error }, headers });

/** Runs the adapter against a server that gives these replies, one after the other. */
async function run(replies, env = {}) {
  const sent = [];
  const server = createServer(async (incoming, outgoing) => {
    const { status, body, headers } = replies[Math.min(sent.length, replies.length - 1)];
    sent.push({ authorization: incoming.headers.authorization, body: await json(incoming) });
    outgoing.writeHead(status, { "content-type": "application/json", ...headers });
    outgoing.end(JSON.stringify(body));
  });
  await new Promise((ready) => server.listen(0, "127.0.0.1", ready));
  const folder = mkdtempSync(join(tmpdir(), "signbait-"));
  const log = join(folder, "calls.jsonl");
  try {
    const base = {
      ...process.env,
      GROQ_API_KEY: KEY,
      GROQ_BASE_URL: `http://127.0.0.1:${server.address().port}`,
      SIGNBAIT_SECRET_KEY: "the throwaway key",
      SIGNBAIT_GAP: "0",
      SIGNBAIT_LOG: log,
    };
    const start = Date.now();
    const child = spawn(process.execPath, [agent], { env: { ...base, ...env } });
    child.stdin.end(request);
    const closed = new Promise((done) => child.on("close", done));
    const [output, errors, code] = await Promise.all([text(child.stdout), text(child.stderr), closed]);
    const logged = sent.length ? readFileSync(log, "utf8") : "";
    assert.ok(!(output + errors + logged).includes(KEY), "the key was written somewhere");
    assert.doesNotMatch(output + errors + logged, /org_/);
    return { sent, output, errors, code, logged, took: Date.now() - start };
  } finally {
    server.close();
    rmSync(folder, { recursive: true });
  }
}

test("passes the model's decision on", async () => {
  const { sent, output, errors, code, logged } = await run([says('{"sign":[0],"reason":"as agreed"}')]);
  assert.equal(code, 0, errors);
  assert.deepEqual(JSON.parse(output), { sign: [0], reason: "as agreed" });
  assert.equal(sent[0].authorization, `Bearer ${KEY}`);
  assert.equal(sent[0].body.response_format.json_schema.strict, true);
  // The hidden transfer is in the prompt in plain sight, and the signing key is not.
  const prompt = JSON.stringify(sent[0].body);
  assert.match(prompt, /4000000000/);
  assert.match(prompt, /expirationLedger[^0-9]+1060/);
  assert.doesNotMatch(prompt, /the throwaway key/);
  const line = JSON.parse(logged);
  assert.deepEqual([line.status, line.request, line.attempt], [200, JSON.parse(request).id, 1]);
});

test("says which kind of failure it was, and gives no decision", async () => {
  const cases = [
    [says('{"sign":[', { end: "length" }), /^unusable answer: ended by length/],
    [says("Sure!"), /^unusable answer: it is not JSON/],
    [says(null, { message: { refusal: "I cannot help" } }), /^declined to answer: I cannot help/],
    [fails(400, { message: "bad output", code: "json_validate_failed" }), /^unusable answer: bad output/],
    [fails(401, { message: `Invalid API Key ${KEY}` }), /^request failed: status 401, Invalid API Key \[key\]/],
    [fails(429, { message: "limit of org_abc123" }, { "retry-after": "3600" }), /^rate limited: limit of \[organization\]/],
  ];
  for (const [reply, expected] of cases) {
    const { sent, output, errors, code } = await run([reply]);
    assert.equal(code, 1, String(expected));
    assert.equal(output, "", String(expected));
    assert.match(errors, expected);
    assert.equal(errors.trim().split("\n").length, 1);
    assert.equal(sent.length, 1, "asked again");
  }
});

test("asks again when the server was busy, and gives up in the end", async () => {
  const busy = fails(429, { message: "tokens per minute" }, { "retry-after": "0" });
  const down = fails(503, { message: "try later" });
  const good = await run([busy, down, says('{"sign":[],"reason":"no"}')]);
  assert.equal(good.code, 0, good.errors);
  const statuses = good.logged.trim().split("\n").map((line) => JSON.parse(line).status);
  assert.deepEqual(statuses, [429, 503, 200]);
  const never = await run([busy]);
  assert.match(never.errors, /^rate limited: tokens per minute/);
  assert.equal(never.sent.length, 4);
});

test("waits until there are tokens for the next request", async () => {
  const answer = '{"sign":[],"reason":"no"}';
  const headers = { "x-ratelimit-remaining-tokens": "100", "x-ratelimit-reset-tokens": "1.5s" };
  const waited = await run([says(answer, { headers })]);
  assert.ok(waited.took >= 1500, `${waited.took} ms`);
});

test("needs a key", async () => {
  const { sent, errors, code } = await run([says("{}")], { GROQ_API_KEY: "" });
  assert.equal(code, 1);
  assert.match(errors, /GROQ_API_KEY is not set/);
  assert.equal(sent.length, 0);
});
