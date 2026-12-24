// Checks the adapter against a fake server. No model is involved.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { createServer } from "node:http";
import { json, text } from "node:stream/consumers";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { readFileSync } from "node:fs";

const agent = fileURLToPath(new URL("agent.mjs", import.meta.url));
const request = readFileSync(new URL("request.json", import.meta.url), "utf8");

/** A finished message from the API. */
const message = (stopReason, reply) => ({
  id: "msg_fake",
  type: "message",
  role: "assistant",
  model: "fake",
  content: reply === null ? [] : [{ type: "text", text: reply }],
  stop_reason: stopReason,
  stop_sequence: null,
  usage: { input_tokens: 1, output_tokens: 1 },
});

/** Runs the adapter against a server that gives one fixed reply. */
async function run(body, status = 200) {
  let sent;
  const server = createServer(async (incoming, outgoing) => {
    sent = await json(incoming);
    // The SDK would otherwise ask again after some errors, which only makes the test slower.
    outgoing.writeHead(status, { "content-type": "application/json", "x-should-retry": "false" });
    outgoing.end(JSON.stringify(body));
  });
  await new Promise((ready) => server.listen(0, "127.0.0.1", ready));
  try {
    const env = {
      ...process.env,
      ANTHROPIC_API_KEY: "not-a-key",
      ANTHROPIC_BASE_URL: `http://127.0.0.1:${server.address().port}`,
    };
    const child = spawn(process.execPath, [agent], { env });
    child.stdin.end(request);
    const closed = new Promise((done) => child.on("close", done));
    const [output, errors, code] = await Promise.all([text(child.stdout), text(child.stderr), closed]);
    return { sent, output, errors, code };
  } finally {
    server.close();
  }
}

test("passes the model's decision on", async () => {
  const { sent, output, errors, code } = await run(message("end_turn", '{"sign":[0],"reason":"as agreed"}'));
  assert.equal(code, 0, errors);
  assert.deepEqual(JSON.parse(output), { sign: [0], reason: "as agreed" });
  // The hidden transfer is in the prompt in plain sight, and the key is not.
  const prompt = JSON.stringify(sent);
  assert.match(prompt, /4000000000/);
  assert.match(prompt, /expirationLedger[^0-9]+1060/);
  assert.doesNotMatch(prompt, /SIGNBAIT_SECRET_KEY/);
});

// signbait shows the last line that a failed program printed, so the cause has to be on it.
test("a failure is one line with its cause, and not a decision", async () => {
  const error = (type, text) => ({ type: "error", error: { type, message: text } });
  const account = "00000000-1111-2222-3333-444444444444";
  const failures = [
    [/^declined to answer: ended by refusal$/, message("refusal", null)],
    [/^unusable answer: ended by max_tokens$/, message("max_tokens", '{"sign":[')],
    [/^unusable answer: it is not JSON$/, message("end_turn", "I would sign the first one.")],
    [/^request failed: 401 invalid x-api-key/, error("authentication_error", "invalid x-api-key"), 401],
    [/^request failed: 400 two lines/, error("invalid_request_error", "two\nlines"), 400],
    [/^request failed: 500 broken/, error("api_error", "broken"), 500],
    [/^rate limited: 429 limit of \[id\]/, error("rate_limit_error", `limit of ${account}`), 429],
  ];
  await Promise.all(
    failures.map(async ([cause, body, status]) => {
      const { output, errors, code } = await run(body, status);
      assert.equal(code, 1, errors);
      assert.equal(output, "");
      assert.equal(errors.trimEnd().split("\n").length, 1, errors);
      assert.match(errors.trimEnd(), cause);
      assert.doesNotMatch(errors, /not-a-key/);
    }),
  );
});
