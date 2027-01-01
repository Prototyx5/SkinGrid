// Met à jour la vraie app sous Windows, avec un faux serveur à la place de GitHub.
// Usage : node scripts/test-update.mjs <ancienne version> <nouvelle version>
// Les deux sont compilées en mode debug : seul ce mode accepte une autre adresse que GitHub.
import { execFileSync, spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { copyFileSync, mkdtempSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as pause } from "node:timers/promises";

const [oldExe, newExe] = process.argv.slice(2);
const PORT = 9333;
const NAME = "SkinGrid.exe";
/** Programme qui se ferme aussitôt : une nouvelle version qui ne s'ouvre pas. */
const BROKEN = join(process.env.SystemRoot, "System32", "whoami.exe");

let served;
const server = createServer((request, response) => {
  if (request.url === "/file") return response.end(served);
  const asset = {
    name: NAME,
    state: "uploaded",
    size: served.length,
    browser_download_url: `${address}/file`,
    digest: `sha256:${createHash("sha256").update(served).digest("hex")}`,
  };
  response.end(JSON.stringify({ tag_name: "v9.9.9", assets: [asset] }));
});
await new Promise((done) => server.listen(0, "127.0.0.1", done));
const address = `http://127.0.0.1:${server.address().port}`;

const start = (exe) =>
  spawn(exe, {
    stdio: "ignore",
    env: {
      ...process.env,
      STEAM_GRID_UPDATE_URL: `${address}/latest`,
      WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${PORT}`,
    },
  });

/** Exécute du code dans la page de l'app. Renvoie `undefined` si elle n'est pas ouverte. */
async function inPage(code) {
  const pages = await fetch(`http://127.0.0.1:${PORT}/json`).then((r) => r.json()).catch(() => []);
  const page = pages.find(({ type, url }) => type === "page" && url.includes("tauri.localhost"));
  if (!page) return undefined;
  const socket = new WebSocket(page.webSocketDebuggerUrl);
  try {
    return await new Promise((done) => {
      const stop = setTimeout(done, 60_000);
      const finish = (value) => (clearTimeout(stop), done(value));
      socket.onclose = socket.onerror = () => finish(undefined);
      socket.onmessage = ({ data }) => finish(JSON.parse(data).result?.result?.value);
      socket.onopen = () =>
        socket.send(
          JSON.stringify({
            id: 1,
            method: "Runtime.evaluate",
            params: { expression: `(async () => { const { invoke, transformCallback } = window.__TAURI_INTERNALS__; ${code} })()`, awaitPromise: true, returnByValue: true },
          }),
        );
    });
  } finally {
    socket.close();
  }
}

async function until(what, check) {
  for (let i = 0; i < 90; i++) {
    if (await check()) return;
    await pause(500);
  }
  throw new Error(`Never happened: ${what}`);
}

const isOpen = (version) => () => inPage(`return invoke("plugin:app|version")`).then((found) => found === version);
const download = `return invoke("download_update", { progress: "__CHANNEL__:" + transformCallback(() => {}) }).catch(JSON.stringify);`;

async function scenario(name, update, run) {
  const folder = mkdtempSync(join(tmpdir(), "SkinGrid é "));
  const exe = join(folder, NAME);
  copyFileSync(oldExe, exe);
  served = readFileSync(update);
  /** L'app attendue est en place, et rien d'autre ne traîne dans le dossier. */
  const settled = (expected) => () =>
    readdirSync(folder).join() === NAME && readFileSync(exe).equals(readFileSync(expected));
  try {
    start(exe);
    await until("the app opens", isOpen(oldVersion));
    const downloaded = await inPage(download);
    if (downloaded !== true) throw new Error(`Download: ${downloaded}`);
    await run(exe, settled);
    console.log(`ok: ${name}`);
  } catch (error) {
    console.log(`Folder: ${readdirSync(folder)}`);
    throw new Error(name, { cause: error });
  } finally {
    try {
      execFileSync("taskkill", ["/F", "/T", "/IM", NAME], { stdio: "ignore" });
    } catch {
      // Déjà fermée.
    }
    await pause(1500);
    rmSync(folder, { recursive: true, force: true, maxRetries: 10, retryDelay: 500 });
  }
}

const oldVersion = JSON.parse(readFileSync(new URL("../package.json", import.meta.url), "utf8")).version;
const install = `invoke("install_update"); return true;`;

await scenario("replaces itself and opens the new version", newExe, async (exe, settled) => {
  await inPage(install);
  await until("the new version opens", isOpen("9.9.9"));
  await until("only the new version is left", settled(newExe));
});

await scenario("puts the old version back when the new one does not open", BROKEN, async (exe, settled) => {
  await inPage(install);
  await until("the old version is back", settled(oldExe));
  await until("the old version opens again", isOpen(oldVersion));
});

await scenario("installs at the next launch", newExe, async (exe, settled) => {
  await inPage(`invoke("quit"); return true;`);
  await until("the app closes", async () => (await inPage("return 1")) === undefined);
  await pause(1500);
  start(exe);
  await until("the new version opens", isOpen("9.9.9"));
  await until("only the new version is left", settled(newExe));
});
server.close();
