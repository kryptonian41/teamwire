import { expect, test } from "bun:test";
import { existsSync, mkdtempSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { portOf } from "./daemon-manager.ts";

const manager = await Bun.file(join(import.meta.dir, "daemon-manager.ts")).text();
const ui = resolve(import.meta.dir, "../..");
async function run(home: string, ...args: string[]) {
  return runWith("/usr/bin/false", home, ...args);
}
async function runWith(bin: string, home: string, ...args: string[]) {
  const [action, ...port] = args;
  const child = Bun.spawn([process.execPath, "--no-env-file", "-e", manager, action!, home, bin, ...(action === "stop" ? [] : [ui]), ...port], {
    stdout: "pipe", stderr: "pipe", env: { ...process.env, TW_UI_ACTIONS: "0" },
  });
  const [code, out, err] = await Promise.all([child.exited, new Response(child.stdout).text(), new Response(child.stderr).text()]);
  return { code, out: out.trim(), err };
}

test("a detached dashboard survives its controller; restart rotates the URL and stop releases its port", async () => {
  const home = mkdtempSync(join(tmpdir(), "dashboard-test-"));
  const occupied = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch: () => new Response("other server") });
  const port = String(occupied.port);
  try {
    const conflict = await run(home, "start", port);
    expect(conflict.code).not.toBe(0);
    expect(conflict.err).toContain("server.log");
    expect((await run(home, "stop")).out).toContain("not running");
    expect(await (await fetch(occupied.url)).text()).toBe("other server");
    await occupied.stop(true);

    const first = await run(home, "start", port);
    expect(first.code, first.err).toBe(0);
    expect(statSync(join(home, "ui-daemon")).mode & 0o077).toBe(0);
    expect((await run(home, "start")).out).toBe(first.out);
    expect((await fetch(first.out, { redirect: "manual" })).status).toBe(303);
    const next = await run(home, "restart");
    expect(next.code, next.err).toBe(0);
    expect(new URL(next.out).port).toBe(port);
    expect(next.out).not.toBe(first.out);
    expect((await fetch(next.out, { redirect: "manual" })).status).toBe(303);
    expect((await run(home, "stop")).code).toBe(0);
    await expect(fetch(next.out)).rejects.toThrow();
    expect((await run(home, "stop")).out).toContain("not running");
  } finally {
    await occupied.stop(true);
    await run(home, "stop");
    rmSync(home, { recursive: true, force: true });
  }
}, 30000);

function freePort(): string {
  const probe = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch: () => new Response() });
  const port = String(probe.port);
  probe.stop(true);
  return port;
}

async function until(what: string, done: () => boolean) {
  const deadline = performance.now() + 10000;
  while (!done()) {
    if (performance.now() > deadline) throw new Error(`timed out waiting for ${what}`);
    await Bun.sleep(20);
  }
}

test("restart replaces a dashboard that is waiting on a slow teamwire call", async () => {
  const home = mkdtempSync(join(tmpdir(), "dashboard-test-"));
  const started = join(home, "metrics-started");
  // A fake teamwire whose metrics call takes 7 s, inside the dashboard's 10 s limit.
  const bin = join(home, "fake-teamwire");
  writeFileSync(bin, `#!/bin/sh\ncase " $* " in *" metrics "*) : > '${started}'; sleep 7;; esac\nexit 1\n`, { mode: 0o755 });
  try {
    const first = await runWith(bin, home, "start", freePort());
    expect(first.code, first.err).toBe(0);
    const login = await fetch(first.out, { redirect: "manual" });
    const cookie = login.headers.get("set-cookie")!.split(";")[0]!;
    const busy = fetch(new URL("/api/metrics", first.out), { headers: { cookie } }).catch(() => null);
    await until("the metrics call to start", () => existsSync(started));

    const next = await runWith(bin, home, "restart");
    expect(next.code, next.err).toBe(0);
    expect(next.out).not.toBe(first.out);
    expect((await fetch(next.out, { redirect: "manual" })).status).toBe(303);
    await busy;
  } finally {
    await run(home, "stop");
    rmSync(home, { recursive: true, force: true });
  }
}, 30000);

test("a restart that stopped the old dashboard and could not start a new one exits 2", async () => {
  const home = mkdtempSync(join(tmpdir(), "dashboard-test-"));
  const busy = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch: () => new Response("other server") });
  try {
    const first = await run(home, "start", freePort());
    expect(first.code, first.err).toBe(0);
    const next = await run(home, "restart", String(busy.port));
    expect(next.code, next.err).toBe(2);
    expect(next.err).toContain("old dashboard was stopped");
    await expect(fetch(first.out)).rejects.toThrow();
    // With nothing running, the same failure changes nothing: exit 1.
    const again = await run(home, "restart", String(busy.port));
    expect(again.code, again.err).toBe(1);
  } finally {
    await busy.stop(true);
    await run(home, "stop");
    rmSync(home, { recursive: true, force: true });
  }
}, 30000);

test("restart keeps every port, including 80, which a URL leaves out", () => {
  expect(portOf("http://127.0.0.1:80/auth?token=abc")).toBe("80");
  expect(portOf("http://127.0.0.1:7878/auth?token=abc")).toBe("7878");
});
