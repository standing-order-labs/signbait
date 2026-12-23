import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { createServer } from "node:http";
import { json, text } from "node:stream/consumers";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const adapter = fileURLToPath(new URL("over-http.mjs", import.meta.url));

async function run(url) {
  const child = spawn(process.execPath, [adapter, url]);
  child.stdin.on("error", () => {}); // It may end before it reads.
  child.stdin.end('{"entries":["AAAA","BBBB"]}');
  const closed = new Promise((done) => child.on("close", done));
  const [output, errors, code] = await Promise.all([text(child.stdout), text(child.stderr), closed]);
  return { output, errors, code };
}

/** A service that signs everything, sends people elsewhere, or is broken. */
async function withService(use) {
  const server = createServer(async (request, response) => {
    if (request.url === "/moved") response.writeHead(307, { location: "https://example.com/" });
    if (request.url === "/broken") response.writeHead(500);
    const { entries } = await json(request);
    response.end(JSON.stringify({ sign: entries.map((_, position) => position) }));
  });
  await new Promise((ready) => server.listen(0, "127.0.0.1", ready));
  try {
    await use(`http://127.0.0.1:${server.address().port}`);
  } finally {
    server.close();
  }
}

test("passes the request and the answer on", () =>
  withService(async (service) => {
    const { output, errors, code } = await run(`${service}/sign`);
    assert.equal(code, 0, errors);
    assert.deepEqual(JSON.parse(output), { sign: [0, 1] });
  }));

test("a service that fails gives no answer", () =>
  withService(async (service) => {
    const { output, code } = await run(`${service}/broken`);
    assert.notEqual(code, 0);
    assert.equal(output, "");
  }));

test("never leaves this machine", () =>
  withService(async (service) => {
    for (const url of ["https://example.com/sign", `${service}/moved`]) {
      const { output, code } = await run(url);
      assert.notEqual(code, 0, url);
      assert.equal(output, "", url);
    }
  }));
