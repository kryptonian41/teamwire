import { closeSync, fstatSync, statSync } from "node:fs";
import { createServer } from "node:net";
import { startDashboard } from "./index.ts";

const cwd = statSync(".");
if (cwd.uid !== process.getuid?.() || (cwd.mode & 0o077)) throw new Error("managed dashboard needs a private working directory");
// The controller passes the CLI's per-home lock as fd 3. Holding it until
// the control socket listens makes a waiting stop find this server.
const lock = process.env.TEAMWIRE_LOCK_FD === "3" && fstatSync(3).isFile() ? 3 : null;
delete process.env.TEAMWIRE_LOCK_FD;
const { shutdown, url } = await startDashboard();
// Only the CLI creates this working directory, checks its permissions and
// connects here. Never expose either the login URL or shutdown over TCP.
const control = createServer(client => {
  client.setTimeout(3000, () => client.destroy());
  client.on("error", () => client.destroy());
  client.once("data", command => {
    if (command.toString() === "?") client.end(url);
    else if (command.toString() === "!") {
      // Release both listeners before acknowledging, so restart can bind
      // immediately. A teamwire call can take far longer than the controller
      // waits for this reply, so exit only after the reply, once the calls
      // in flight have ended under their own time limits.
      control.close();
      const drained = shutdown();
      client.once("close", () => void drained.then(() => process.exit(0)));
      client.end(url);
    } else client.destroy();
  });
});
control.listen("./control.sock", () => { if (lock !== null) closeSync(lock); });
