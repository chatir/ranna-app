// Local web test: serve dist/, fetch page + every referenced asset.
import { createServer } from "node:http";
import { readFile, stat } from "node:fs/promises";
import { extname, join } from "node:path";
const root = new URL("../dist/", import.meta.url).pathname;
const types = { ".html": "text/html", ".js": "text/javascript", ".mp3": "audio/mpeg",
  ".webp": "image/webp", ".json": "application/json", ".png": "image/png" };
const srv = createServer(async (req, res) => {
  try {
    let p = decodeURIComponent(req.url.split("?")[0]); if (p === "/") p = "/index.html";
    const f = join(root, p); await stat(f);
    res.writeHead(200, { "content-type": types[extname(f)] || "application/octet-stream" });
    res.end(await readFile(f));
  } catch { res.writeHead(404); res.end("not found"); }
});
await new Promise(r => srv.listen(0, r));
const base = `http://127.0.0.1:${srv.address().port}`;
const html = await (await fetch(base + "/")).text();
const refs = [...new Set([...html.matchAll(/(?:src|href)="(assets\/[^"]+|ranna-bridge\.js)"/g)].map(m => m[1]))];
let fail = 0;
for (const ref of refs) {
  const r = await fetch(base + "/" + ref);
  console.log(r.status, ref); if (!r.ok) fail++;
}
const bridge = await (await fetch(base + "/ranna-bridge.js")).text();
console.log("title RANNA:", /RANNA/.test(html), "| bridge injected:", html.includes("ranna-bridge.js"),
  "| bridge guards browser:", bridge.includes("__TAURI__"));
srv.close();
if (fail || !html.includes("ranna-bridge.js")) { console.error("FAIL", fail); process.exit(1); }
console.log("WEB TEST PASS —", refs.length, "assets");
