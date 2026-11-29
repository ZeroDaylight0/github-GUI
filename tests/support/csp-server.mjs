// @ts-nocheck: a plain Node script for the tests, outside the app's type checking.
// Serves the production build with the Content Security Policy from tauri.conf.json, the
// way the desktop app applies it: hashes of inline scripts are added to script-src.
import { createServer } from "node:http";
import { readFileSync, existsSync, statSync } from "node:fs";
import { createHash } from "node:crypto";
import { extname, join, normalize } from "node:path";

const port = Number(process.argv[2] ?? 4174);
const root = new URL("../../build/", import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, "$1");
const conf = JSON.parse(readFileSync(new URL("../../src-tauri/tauri.conf.json", import.meta.url), "utf8"));
const policy = { ...conf.app.security.csp };

const types = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".png": "image/png", ".svg": "image/svg+xml", ".woff2": "font/woff2", ".json": "application/json" };

function header(html) {
  const hashes = [...html.matchAll(/<script>([\s\S]*?)<\/script>/g)].map((m) => `'sha256-${createHash("sha256").update(m[1]).digest("base64")}'`);
  const p = { ...policy, "script-src": [policy["script-src"], ...hashes].join(" ") };
  return Object.entries(p).map(([k, v]) => `${k} ${v}`).join("; ");
}

createServer((req, res) => {
  const url = decodeURIComponent((req.url ?? "/").split("?")[0]);
  let file = normalize(join(root, url));
  if (!file.startsWith(normalize(root)) || !existsSync(file) || statSync(file).isDirectory()) file = join(root, "index.html");
  const body = readFileSync(file);
  const headers = { "Content-Type": types[extname(file)] ?? "application/octet-stream" };
  if (file.endsWith(".html")) headers["Content-Security-Policy"] = header(body.toString("utf8"));
  res.writeHead(200, headers);
  res.end(body);
}).listen(port, "127.0.0.1", () => console.log(`CSP server on http://127.0.0.1:${port}`));
