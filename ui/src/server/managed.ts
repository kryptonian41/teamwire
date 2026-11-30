import { closeSync, fstatSync, statSync } from "node:fs";
import { createServer } from "node:net";
import { startDashboard } from "./index.ts";

const cwd = statSync(".");
if (cwd.uid !== process.getuid?.() || (cwd.mode & 0o077)) throw new Error("managed dashboard needs a private working directory");
// The controller passes the CLI's per-home lock as fd 3. Holding it until
// the control socket listens makes a waiting stop find this server.
const lock = process.env.TEAMWIRE_LOCK_FD === "3" && fstatSync(3).isFile() ? 3 : null;
delete process.env.TEAMWIRE_LOCK_FD;
const { server, url } = await startDashboard();
// Only the CLI creates this working directory, checks its permissions and
// connects here. Never expose either the login URL or shutdown over TCP.
const control = createServer(client => {
  client.setTimeout(3000, () => client.destroy());
  client.on("error", () => client.destroy());
  client.once("data", command => {
    if (command.toString() === "?") client.end(url);
    else if (command.toString() === "!") {
      // Release both listeners before acknowledging, so restart can bind
      // immediately. Never wait for requests in flight: a teamwire call can
      // take far longer than the controller waits for this reply. Exiting
      // drops those requests; a teamwire call they started runs to its end.
      control.close();
      void server.stop(true);
      client.end(url, () => process.exit(0));
    } else client.destroy();
  });
});
control.listen("./control.sock", () => { if (lock !== null) closeSync(lock); });
