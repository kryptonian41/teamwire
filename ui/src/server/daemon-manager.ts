// Embedded by the CLI. Its per-home flock covers this entire invocation and,
// through the inherited descriptor, a launched server's startup.
import { closeSync, constants, existsSync, lstatSync, mkdirSync, openSync, unlinkSync } from "node:fs";
import { connect } from "node:net";
import { join, resolve } from "node:path";

// A private, relative Unix socket works even when the absolute home path
// exceeds sockaddr_un's length limit. No PID file or signal-by-PID is needed.
const socketPath = "./control.sock";
function request(op: "?" | "!"): Promise<string | null> {
  return new Promise((done, reject) => {
    const client = connect(socketPath);
    let reply = "";
    client.setTimeout(3000, () => client.destroy(new Error("dashboard did not respond")));
    client.on("connect", () => client.write(op));
    client.on("data", chunk => { reply += chunk; });
    client.on("end", () => {
      if (!/^http:\/\/127\.0\.0\.1:\d+\/auth\?token=[a-zA-Z0-9_-]+$/.test(reply)) reject(new Error("invalid dashboard response"));
      else done(reply);
    });
    client.on("error", err => {
      if (("code" in err && (err.code === "ENOENT" || err.code === "ECONNREFUSED"))) done(null);
      else reject(err);
    });
  });
}

/** The port of a running dashboard's login URL, kept by restart. */
export function portOf(url: string): string {
  // `new URL(url).port` is "" for port 80, the scheme's default.
  return /^http:\/\/127\.0\.0\.1:(\d+)\//.exec(url)?.[1] ?? "";
}

let stopRequested = false;
let stopped = false;

// stop takes no ui directory: it must work after the checkout has moved.
async function manage([action, home, bin, ui, port]: string[]) {
  if (!home || !bin || !["start", "stop", "restart"].includes(action ?? "")) throw new Error("invalid dashboard command");
  if (action !== "stop" && !ui) throw new Error("invalid dashboard command");
  const dir = join(home, "ui-daemon");
  const entry = resolve(ui ?? "", "src/server/managed.ts");
  mkdirSync(dir, { recursive: true, mode: 0o700 });
  const info = lstatSync(dir);
  if (!info.isDirectory() || info.uid !== process.getuid?.() || (info.mode & 0o077)) {
    throw new Error(`expected a private directory (mode 0700) at ${dir}`);
  }
  process.chdir(dir);
  const current = await request("?");
  if (action === "start" && current) return current;
  if (action !== "stop" && !existsSync(entry)) throw new Error(`dashboard missing at ${entry}; set TEAMWIRE_UI_DIR to the checkout's ui directory`);
  if (current) {
    // From here on the old dashboard may be gone, so a failure is partial.
    stopRequested = true;
    await request("!");
    stopped = true;
  }
  if (action === "stop") return current ? "Dashboard stopped." : "Dashboard is not running.";

  // A killed server can leave a socket inode, but never unlink another kind of file.
  const stale = lstatSync(socketPath, { throwIfNoEntry: false });
  if (stale && !stale.isSocket()) throw new Error(`not a dashboard socket: ${join(dir, socketPath)}`);
  if (stale) unlinkSync(socketPath);
  const nextPort = port ?? (current && portOf(current));
  const log = join(dir, "server.log");
  const fd = openSync(log, constants.O_WRONLY | constants.O_CREAT | constants.O_TRUNC | constants.O_NOFOLLOW, 0o600);
  // The CLI's per-home lock, inherited from it. The server holds it as fd 3
  // until it is ready, so a stop that waits for the lock always finds a
  // server this start launched, even if the CLI or this controller dies.
  const lock = Number(process.env.TEAMWIRE_LOCK_FD);
  const { TEAMWIRE_LOCK_FD: _, ...env } = process.env;
  let child;
  try {
    child = Bun.spawn([process.execPath, "--no-env-file", "--no-install", entry, "--teamwire", bin, "--home", home,
      ...(nextPort ? ["--port", nextPort] : [])],
      Number.isInteger(lock) && lock > 2
        ? { detached: true, stdio: ["ignore", "ignore", fd, lock], env: { ...env, TEAMWIRE_LOCK_FD: "3" } }
        : { detached: true, stdin: "ignore", stdout: "ignore", stderr: fd, env });
  } finally { closeSync(fd); }
  try {
    const deadline = performance.now() + 20000;
    while (performance.now() < deadline) {
      if (child.exitCode !== null || child.signalCode !== null) throw new Error(`dashboard failed to start; see ${log}`);
      const url = await request("?");
      if (url) { child.unref(); return url; }
      await Bun.sleep(50);
    }
    throw new Error(`dashboard did not become ready; see ${log}`);
  } catch (err) {
    child.kill("SIGKILL");
    await child.exited;
    throw err;
  }
}

// Exit 1 means nothing changed: no stop was sent, and any server this run
// launched was killed and reaped. Exit 2 means the old dashboard may be gone.
if (import.meta.main) {
  try { console.log(await manage(Bun.argv.slice(1))); }
  catch (err) {
    const message = err instanceof Error ? err.message : String(err);
    const after = stopped ? "; the old dashboard was stopped" : stopRequested ? "; the old dashboard may have stopped" : "";
    console.error(message + after);
    process.exitCode = stopRequested ? 2 : 1;
  }
}
