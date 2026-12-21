// Hitung cakupan porting: berapa fungsi WAT asli yang sudah punya padanan Rust.
// node scripts/coverage.mjs <WAT>
import { readFileSync, readdirSync, statSync } from "node:fs";
import { join } from "node:path";
const wat = readFileSync(process.argv[2], "utf8");
const lines = wat.split("\n");

// Kumpulkan ID fungsi beserta ukuran badan (baris) dari WAT.
const sizes = new Map();
let current = null;
for (const line of lines) {
  const m = /^  \(func \(;(\d+);\)/.exec(line);
  if (m) {
    if (current) sizes.set(current.id, current.count);
    current = { id: Number(m[1]), count: 0 };
    continue;
  }
  if (current) {
    if (/^  \S/.test(line) && !/^    /.test(line)) {
      sizes.set(current.id, current.count);
      current = null;
    } else {
      current.count++;
    }
  }
}
if (current) sizes.set(current.id, current.count);

// Kumpulkan ID yang sudah diport dari komentar `WAT \`NNN\`` di src/.
const ported = new Set();
const walk = (dir) => {
  for (const name of readdirSync(dir)) {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) walk(path);
    else if (name.endsWith(".rs")) {
      const src = readFileSync(path, "utf8");
      for (const m of src.matchAll(/(?:WAT|asli) `?(\d+)`?/g)) ported.add(Number(m[1]));
    }
  }
};
walk("src");

const total = sizes.size;
const covered = [...ported].filter((id) => sizes.has(id)).length;
const missing = [...sizes.keys()].filter((id) => !ported.has(id));
const bySize = { "<=10": 0, "11-30": 0, "31-100": 0, ">100": 0 };
for (const id of missing) {
  const n = sizes.get(id);
  if (n <= 10) bySize["<=10"]++;
  else if (n <= 30) bySize["11-30"]++;
  else if (n <= 100) bySize["31-100"]++;
  else bySize[">100"]++;
}
const pct = ((covered / total) * 100).toFixed(2);
console.log(`Fungsi WAT total : ${total}`);
console.log(`Sudah diport     : ${covered} (${pct}%)`);
console.log(`Belum diport     : ${missing.length}`);
console.log(`  <=10 baris : ${bySize["<=10"]}`);
console.log(`  11-30      : ${bySize["11-30"]}`);
console.log(`  31-100     : ${bySize["31-100"]}`);
console.log(`  >100       : ${bySize[">100"]}`);
