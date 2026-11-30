import { expect, test } from "bun:test";
import { mkdtempSync, rmSync, statSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const manager = await Bun.file(join(import.meta.dir, "daemon-manager.ts")).text();
const ui = resolve(import.meta.dir, "../..");
async function run(home: string, ...args: string[]) {
  const [action, ...port] = args;
  const child = Bun.spawn([process.execPath, "--no-env-file", "-e", manager, action!, home, ui, "/usr/bin/false", ...port], {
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
