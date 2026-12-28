// Binary assets (mp3/webp/png/ico) are stored in git as .b64 text because
// the upload route is UTF-8 only. CI runs this before building to restore
// the real binaries in place. Locally (binaries already present) it is a no-op.
import { readdirSync, readFileSync, writeFileSync, unlinkSync, statSync } from "node:fs";
import { join } from "node:path";

let restored = 0;
function walk(dir) {
  for (const name of readdirSync(dir)) {
    const p = join(dir, name);
    if (statSync(p).isDirectory()) walk(p);
    else if (name.endsWith(".b64")) {
      const target = p.slice(0, -4);
      writeFileSync(target, Buffer.from(readFileSync(p, "utf8").replace(/\s/g, ""), "base64"));
      unlinkSync(p);
      restored++;
    }
  }
}
for (const root of ["dist", "src-tauri/icons"]) {
  try { walk(root); } catch { /* absent root: nothing to restore */ }
}
console.log(`decode-assets: restored ${restored} binary file(s)`);
