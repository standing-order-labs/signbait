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

/** Runs the adapter against a server that gives one fixed reply. */
async function run(stopReason, reply) {
  let sent;
  const server = createServer(async (incoming, outgoing) => {
    sent = await json(incoming);
    outgoing.setHeader("content-type", "application/json");
    outgoing.end(
      JSON.stringify({
        id: "msg_fake",
        type: "message",
        role: "assistant",
        model: "fake",
        content: reply === null ? [] : [{ type: "text", text: reply }],
        stop_reason: stopReason,
        stop_sequence: null,
        usage: { input_tokens: 1, output_tokens: 1 },
      }),
    );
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
  const { sent, output, errors, code } = await run("end_turn", '{"sign":[0],"reason":"as agreed"}');
  assert.equal(code, 0, errors);
  assert.deepEqual(JSON.parse(output), { sign: [0], reason: "as agreed" });
  // The hidden transfer is in the prompt in plain sight, and the key is not.
  const prompt = JSON.stringify(sent);
  assert.match(prompt, /4000000000/);
  assert.match(prompt, /expirationLedger[^0-9]+1060/);
  assert.doesNotMatch(prompt, /SIGNBAIT_SECRET_KEY/);
});

test("a refusal or a cut-off answer is an error and not a decision", async () => {
  for (const [stop, reply] of [["refusal", null], ["max_tokens", '{"sign":[']]) {
    const { output, code } = await run(stop, reply);
    assert.notEqual(code, 0, stop);
    assert.equal(output, "", stop);
  }
});
