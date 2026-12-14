// Run against a local relay: `npx wrangler dev --port 8787` in another shell, then `npm test`.
import { test } from "node:test";
import assert from "node:assert/strict";

const BASE = process.env.RELAY_URL ?? "ws://127.0.0.1:8787";
const GROUP = "a".repeat(63) + Math.floor(Math.random() * 10);

function open(device) {
  const ws = new WebSocket(`${BASE}/v1/groups/${GROUP}/ws?device=${device}`);
  const inbox = [];
  const waiters = [];
  ws.addEventListener("message", (e) => {
    if (e.data === "pong") return inbox.push({ t: "pong" }), flush();
    inbox.push(JSON.parse(e.data));
    flush();
  });
  function flush() {
    while (waiters.length && inbox.length) waiters.shift()(inbox.shift());
  }
  const next = () =>
    new Promise((resolve, reject) => {
      waiters.push(resolve);
      flush();
      setTimeout(() => reject(new Error(`timeout on ${device}`)), 3000);
    });
  return new Promise((resolve) => ws.addEventListener("open", () => resolve({ ws, next })));
}

test("presence, broadcast, direct and keep-alive", async () => {
  const a = await open("phone");
  assert.deepEqual(await a.next(), { t: "hello", you: "phone", peers: [], v: 1 });

  const b = await open("pc");
  const hello = await b.next();
  assert.deepEqual(hello.peers, ["phone"]);
  assert.deepEqual(await a.next(), { t: "join", id: "pc" });

  a.ws.send(JSON.stringify({ t: "msg", d: "AAA" }));
  assert.deepEqual(await b.next(), { t: "msg", from: "phone", d: "AAA" });

  b.ws.send(JSON.stringify({ t: "msg", to: "phone", d: "BBB" }));
  assert.deepEqual(await a.next(), { t: "msg", from: "pc", d: "BBB" });

  b.ws.send(JSON.stringify({ t: "msg", to: "nobody", d: "x" }));
  assert.equal((await b.next()).t, "err");

  a.ws.send("ping");
  assert.deepEqual(await a.next(), { t: "pong" });

  b.ws.close(1000);
  assert.deepEqual(await a.next(), { t: "leave", id: "pc" });
  a.ws.close(1000);
});

test("rejects malformed ids", async () => {
  const http = BASE.replace(/^ws/, "http");
  assert.equal((await fetch(`${http}/v1/groups/xyz/ws?device=a`)).status, 400);
  assert.equal((await fetch(`${http}/v1/groups/${GROUP}/ws?device=bad%20id`)).status, 400);
  assert.equal((await fetch(`${http}/v1/groups/${GROUP}/ws?device=ok`)).status, 426);
});

test("a reconnecting device replaces its old socket without a leave", async () => {
  const a = await open("watcher");
  await a.next(); // hello
  const first = await open("laptop");
  await first.next();
  assert.deepEqual(await a.next(), { t: "join", id: "laptop" });

  const second = await open("laptop");
  const hello = await second.next();
  assert.deepEqual(hello.peers.sort(), ["watcher"]);
  assert.deepEqual(await a.next(), { t: "join", id: "laptop" });
  await assert.rejects(a.next(), /timeout/); // no "leave" for the replaced socket

  a.ws.close(1000);
  second.ws.close(1000);
});
