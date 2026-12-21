// Bandingkan fungsi ID Rust dengan badan WAT asli.
// node scripts/verify-ids-wat.mjs <WAT>
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const wasm = await WebAssembly.instantiate(
  readFileSync("target/wasm32-unknown-unknown/release/regrowtopia_rust.wasm"),
);
const rust = wasm.instance.exports;
const wat = readFileSync(process.argv[2], "utf8");
// Badan fungsi di WAT asli sudah memuat kurung tutup `func`; buang satu
// sebelum digabung ke modul rujukan.
const body = (id) => {
  const match = new RegExp(`^  \\(func \\(;${id};\\) \\(type \\d+\\)([\\s\\S]*?)(?=^  \\S)`, "m").exec(wat);
  assert.ok(match, `fungsi WAT ${id} tidak ditemukan`);
  return match[1].replace(/\s+$/, "").replace(/\)$/, "");
};

const ids = [1996, 1371, 5438, 5445, 5447, 5448, 1025, 1673, 2570, 2081, 3059];
const reference = `(module
  ${ids.map((id) => `(func $f${id} (export "f${id}")${body(id).replace(/\s+$/, "")})`).join("\n")}
)`;
const temp = mkdtempSync(join(tmpdir(), "regrowtopia-ids-"));
let original;
try {
  const path = join(temp, "ids.wasm");
  execFileSync("wat2wasm", ["-", "-o", path], { input: reference });
  ({ instance: { exports: original } } = await WebAssembly.instantiate(readFileSync(path)));
} finally {
  rmSync(temp, { recursive: true });
}

// Rentang uji menyapu seluruh domain yang dijangkau tabel.
const ranges = (from, to) => Array.from({ length: to - from + 1 }, (_, i) => from + i);
const members = {
  1996: [[...ranges(8800, 9000), ...ranges(10000, 10100), ...ranges(11000, 11300),
    ...ranges(12800, 13300), 2216, 6298, 6966, 7100, -1, 0, i32min(), i32max()]],
  1371: [[...ranges(7000, 7300), ...ranges(8400, 8600), ...ranges(11800, 11830), 0, -1]],
  5438: [[...ranges(1900, 2300), ...ranges(3600, 3700), 0, -1]],
  5445: [[...ranges(2970, 2980)]],
  5447: [[...ranges(3400, 3710)]],
  5448: [[...ranges(2040, 2070), ...ranges(3780, 3800)]],
  1025: [[...ranges(1490, 1500), ...ranges(1700, 1800), ...ranges(2500, 2600), 3230, 0, -1]],
  1673: [[...ranges(-2, 300)]],
  2570: [[...ranges(0, 100), ...ranges(1890, 1910), ...ranges(1990, 2010), ...ranges(2090, 2110),
    ...ranges(2390, 2410), 2147481747, 2147481748, i32max(), -4, -100, -1900, -2000, -2004]],
  3059: [[...ranges(30, 150), ...ranges(250, 290), ...ranges(499995, 500040),
    ...ranges(500010, 500025), 0, -1, i32min(), i32max()]],
};
const names = {
  1996: "geom_is_special_tile_id_1996", 1371: "geom_is_special_tile_id_1371",
  5438: "geom_is_special_tile_id_5438", 5445: "geom_is_id_2974",
  5447: "geom_is_id_3442_or_3696", 5448: "geom_is_id_2048_range_or_3788",
  1025: "geom_is_id_1025", 1673: "geom_is_excluded_id_1673", 2570: "geom_is_leap_year_2570",
};
function i32min() { return -2147483648; }
function i32max() { return 2147483647; }

let cases = 0;
for (const id of Object.keys(names)) {
  const fn = rust[names[id]];
  assert.equal(typeof fn, "function", `ekspor ${names[id]} tidak ditemukan`);
  for (const args of members[id]) {
    for (const a of args) {
      const want = original[`f${id}`](a) !== 0;
      assert.equal(fn(a) !== 0, want, `${id}(${a})`);
      cases++;
    }
  }
}

// 2081 menerima dua argumen: base dan bit.
{
  const fn = rust.geom_mask_item_index_2081;
  for (const base of [0, 100, -5, 7972, i32min(), i32max()]) {
    for (const bit of [...ranges(-2, 40), 0x0fff, 0x1000, 0x2000, 0x4000, 0x8000, 0xe000,
      0x3000, 0xf000, 0xffff, i32min(), i32max()]) {
      assert.equal(fn(base, bit) | 0, original.f2081(base, bit), `2081(${base},${bit})`);
      cases++;
    }
  }
}

// 3059 menyapu seluruh ID yang muncul di tabel dan sekitarnya.
{
  const fn = rust.geom_canonical_item_id_3059;
  for (const a of members[3059][0]) {
    assert.equal(fn(a) | 0, original.f3059(a), `3059(${a})`);
    cases++;
  }
}

console.log(`OK: ${cases} kasus ID identik dengan WAT 1996/1371/5438/5445/5447/5448/1025/1673/2570/2081/3059.`);
