// node js/test.mjs PATH/TO/pandadown.wasm PATH/TO/native/pandadown
import { readFileSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { load } from "./pandadown.mjs";

const [wasmPath, native] = process.argv.slice(2);
const pandadown = await load(readFileSync(wasmPath));
const inputs = [
  "Hello *world*\n",
  "# Héllo {#x}\n\n- [x] done\n- [ ] not\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n$e=mc^2$ :smile:\n",
  "---\ntitle: T\n---\n\nSee[^1].\n\n[^1]: A note.\n",
  "日本語のテキスト。\n".repeat(1000),
];
let n = 0;
for (const input of inputs) {
  for (const from of ["commonmark", "commonmark_x", "gfm"]) {
    for (const to of ["html", "json", "commonmark_x"]) {
      const got = pandadown.convert(input, { from, to });
      const want = execFileSync(native, ["-f", from, "-t", to], { input }).toString();
      if (got !== want) {
        console.error(`differs: ${from} -> ${to}\n${input}\n--- wasm\n${got}\n--- native\n${want}`);
        process.exit(1);
      }
      n++;
    }
  }
}
let failed = false;
try {
  pandadown.convert("x", { from: "nope" });
} catch (e) {
  failed = /unknown format/.test(e.message);
}
if (!failed) {
  console.error("a bad format should throw");
  process.exit(1);
}
const t = performance.now();
const big = readFileSync(new URL("../README.md", import.meta.url), "utf8").repeat(200);
pandadown.convert(big, { from: "commonmark_x" });
console.log(`${n} conversions as native; ${(big.length / 1e6).toFixed(1)} MB in ${(performance.now() - t).toFixed(0)} ms`);
