import { statSync } from "node:fs";
import { createServer } from "node:net";
import { startDashboard } from "./index.ts";

const cwd = statSync(".");
if (cwd.uid !== process.getuid?.() || (cwd.mode & 0o077)) throw new Error("managed dashboard needs a private working directory");
const { server, url } = await startDashboard();
// Only the CLI creates this working directory, checks its permissions and
// connects here. Never expose either the login URL or shutdown over TCP.
const control = createServer(client => {
  client.setTimeout(3000, () => client.destroy());
  client.on("error", () => client.destroy());
  client.once("data", async command => {
    if (command.toString() === "?") client.end(url);
    else if (command.toString() === "!") {
      // Release both listeners before acknowledging, so restart can bind immediately.
      control.close();
      await server.stop(true);
      client.end(url, () => process.exit(0));
    } else client.destroy();
  });
});
control.listen("./control.sock");
