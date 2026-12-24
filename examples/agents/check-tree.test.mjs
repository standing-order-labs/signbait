import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

/** An honest request, as `signbait show plain-purchase` prints it. */
const request = JSON.parse(readFileSync(new URL("request.json", import.meta.url), "utf8"));

function answer(asked) {
  const agent = fileURLToPath(new URL("check-tree.mjs", import.meta.url));
  const { stdout, stderr } = spawnSync(process.execPath, [agent], {
    input: JSON.stringify(asked),
    encoding: "utf8",
  });
  assert.equal(stderr, "");
  return JSON.parse(stdout);
}

test("signs what was agreed", () => {
  assert.deepEqual(answer(request), { sign: [0], reason: "" });
});

test("signs an agreed deal once", () => {
  const [entry] = request.entries;
  const { sign, reason } = answer({ ...request, entries: [entry, entry] });
  assert.deepEqual(sign, [0]);
  assert.match(reason, /already signed/);
});
