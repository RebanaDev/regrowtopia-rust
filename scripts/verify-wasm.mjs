// Memeriksa modul WASM hasil build: ekspor yang tersedia, isi skrip Lua yang
// ditanam, dan satu pertandingan UNO penuh dari awal sampai selesai.
// Dijalankan dari akar repositori.

import { readFileSync, readdirSync } from "node:fs";
import assert from "node:assert/strict";

const wasmPath = "target/wasm32-unknown-unknown/release/regrowtopia_rust.wasm";
const wasm = await WebAssembly.instantiate(readFileSync(wasmPath));
const wasmExports = wasm.instance.exports;

const expected = [
  "geom_vec2_length",
  "geom_vec2_distance",
  "geom_rect_overlaps",
  "geom_signed_to_unit",
  "geom_sin_kernel",
  "geom_cos_kernel",
  "lua_script_count",
  "lua_script_ptr",
  "lua_script_len",
  "uno_init",
  "uno_action",
  "uno_read",
];
for (const name of expected) {
  assert.equal(typeof wasmExports[name], "function", `ekspor ${name} tidak ditemukan`);
}

const read = (index, field) =>
  Buffer.from(
    new Uint8Array(
      wasmExports.memory.buffer,
      wasmExports.lua_script_ptr(index, field),
      wasmExports.lua_script_len(index, field),
    ),
  );

const scripts = readdirSync("lua").filter((name) => name.endsWith(".lua"));
assert.equal(wasmExports.lua_script_count(), scripts.length, "jumlah skrip tidak cocok");

const embedded = [];
for (let i = 0; i < scripts.length; i += 1) {
  const name = read(i, 0).toString("utf8");
  assert.ok(scripts.includes(name), `nama skrip tak dikenal: ${name}`);
  assert.deepEqual(read(i, 1), readFileSync(`lua/${name}`), `isi ${name} berbeda`);
  embedded.push(name);
}
assert.deepEqual(
  embedded.toSorted(),
  scripts.toSorted(),
  "daftar skrip yang ditanam tidak lengkap",
);

// Indeks di luar jangkauan harus mengembalikan penunjuk kosong, bukan sampah.
assert.equal(wasmExports.lua_script_ptr(scripts.length, 1), 0);
assert.equal(wasmExports.lua_script_len(0, 2), 0);

assert.equal(wasmExports.geom_vec2_length(3, 4), 5);
assert.equal(wasmExports.geom_vec2_distance(1, 2, 4, 6), 5);
assert.equal(wasmExports.geom_rect_overlaps(0, 0, 10, 10, 1, 1, 9, 9), 1);
assert.equal(wasmExports.geom_rect_overlaps(0, 0, 10, 10, 10, 1, 11, 9), 0);

assert.equal(wasmExports.geom_signed_to_unit(-1), 0);
assert.equal(wasmExports.geom_signed_to_unit(1), 1);
assert.equal(wasmExports.geom_sin_kernel(0.5), Math.fround(Math.sin(0.5)));
assert.equal(wasmExports.geom_cos_kernel(0.5), Math.fround(Math.cos(0.5)));
assert.equal(wasmExports.geom_sin_kernel(-0.5), -wasmExports.geom_sin_kernel(0.5));
assert.equal(wasmExports.geom_cos_kernel(-0.5), wasmExports.geom_cos_kernel(0.5));

const PHASE_DRAWN = 1;
const PHASE_CHOOSE_START = 2;
const PHASE_CHALLENGE = 3;
const PHASE_ROUND_OVER = 4;
const PHASE_MATCH_OVER = 5;

const phase = () => wasmExports.uno_read(0, 0);
const isHumanTurn = () => wasmExports.uno_read(1, 0) === 0;
const playableInHand = () => {
  const hand = wasmExports.uno_read(7, 0);
  for (let i = 0; i < hand; i += 1) {
    if (wasmExports.uno_read(13, i) === 1) return i;
  }
  return -1;
};

wasmExports.uno_init(42);
assert.equal(wasmExports.uno_read(3, 0), 1, "ronde pertama belum mulai");

let rounds = 1;
for (let step = 0; step < 100_000; step += 1) {
  const current = phase();
  if (current === PHASE_MATCH_OVER) break;

  if (current === PHASE_ROUND_OVER) {
    assert.equal(wasmExports.uno_action(9, 0, 0, 0), 1, "ronde baru gagal dimulai");
    rounds += 1;
    continue;
  }

  // Bot mengurus sendiri fase pilih warna, tantangan, dan giliran normalnya.
  if (!isHumanTurn()) {
    assert.equal(wasmExports.uno_action(8, 0, 0, 0), 1, "langkah bot gagal");
    continue;
  }

  if (current === PHASE_CHOOSE_START) {
    assert.equal(wasmExports.uno_action(0, 0, 0, 0), 1, "pilih warna pembuka gagal");
    continue;
  }

  if (current === PHASE_CHALLENGE) {
    assert.equal(wasmExports.uno_action(4, 0, 0, 0), 1, "terima +4 gagal");
    continue;
  }

  const index = playableInHand();
  const action = index >= 0 ? 1 : current === PHASE_DRAWN ? 3 : 2;
  assert.equal(
    wasmExports.uno_action(action, index < 0 ? 0 : index, 0, 1),
    1,
    `aksi ${action} gagal pada fase ${current}`,
  );
}

assert.equal(phase(), PHASE_MATCH_OVER, "pertandingan tidak selesai");
assert.ok(
  wasmExports.uno_read(5, 0) >= 500 || wasmExports.uno_read(6, 0) >= 500,
  "tidak ada pemain yang mencapai 500 poin",
);

console.log(
  `OK: ${scripts.length} skrip Lua identik, geometri cocok, dan ${rounds} ronde UNO selesai.`,
);
