// Bandingkan byte simpul Rust/WASM dengan WAT asli, tanpa menjalankan renderer.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

export async function verifySurfaceWat(wat, rust) {
  const body = id => {
    const match = new RegExp(`^  \\(func \\(;${id};\\) \\(type \\d+\\)([\\s\\S]*?)(?=^  \\S)`, "m").exec(wat);
    assert.ok(match, `fungsi WAT ${id} tidak ditemukan`);
    return match[1];
  };
  const table = /^  \(elem \(;0;\) \(i32.const 1\) func ([\d ]+)\)$/m.exec(wat)[1].split(" ");
  assert.equal(table[3851 - 1], "4596");
  assert.equal(table[3824 - 1], "3168");
  assert.match(body(5702), /i32.const 3851\s+local.get 8\s+i32.const 603440\s+i32.const 603456\s+local.get 55\s+call 26/);
  assert.match(body(5702), /i32.const 3824\s+i32.const 603440[\s\S]*?i32.const 603444[\s\S]*?call 141/);
  assert.match(body(3168), /call 1416\)/);

  // Muat tabel sudut dari segmen aslinya, bukan dari urutan Rust.
  const [ , start, size, segment ] = /i32.const (354545)\s+i32.const 0\s+i32.const (\d+)\s+memory.init (17)\b/.exec(wat);
  const data = new RegExp(`^  \\(data \\(;${segment};\\) "(.*)"\\)$`, "m").exec(wat)[1];
  const linked = (id, name = "") => `(func $f${id}${name && ` (export "${name}")`}${body(id).replace(/\bcall (\d+)\b/g, "call $f$1").replace(/\bglobal\.(get|set) 0\b/g, "global.$1 $stack")}`;
  const traps = { 375: [1, "i32"], 376: [1], 1280: [3], 809: [1, "i32"], 808: [3, "i32"],
    1572: [6, "f32"], 810: [1], 361: [1, "i32"], 359: [1], 391: [0], 401: [0], 684: [1, "i32"], 1732: [3, "i32"] };
  // Jalankan 4596 utuh pada rekaman tanpa tile; lookup tetangga 406
  // mengembalikan null (dunia kosong). Alokasi/cache yang tak diharapkan trap.
  const builder = `(module
    (memory (export "memory") 10 10 shared)
    (global $stack (mut i32) (i32.const 65536))
    (data (i32.const ${start}) "${data}")
    (func $f406 (param i32 i32 i32) (result i32) i32.const 0)
    ${Object.entries(traps).map(([id, [n, result]]) =>
      `(func $f${id} ${n ? `(param ${Array(n).fill("i32").join(" ")})` : ""} ${result ? `(result ${result})` : ""} unreachable)`).join("\n")}
    ${[410, 880, 2717].map(id => linked(id)).join("\n")}
    ${linked(4596, "build")}
  )`;

  // Jalankan loop emisi yang sama dengan masukan pascaklasifikasi sintetis.
  // Kantong buffer sudah cukup; jika jalur alokasi tercapai, uji harus gagal.
  const emission = /local.get 10\s+i32.const 44\s+i32.add\s+local.set 11[\s\S]*?f32.store\s+local.get 4\s+i32.const 44\s+i32.add\s+local.set 4\s+br 1 \(;@7;\)\s+end/.exec(body(4596));
  assert.ok(emission, "loop emisi WAT 4596 tidak ditemukan");
  const tail = /local.get 1\s+local.get 4\s+i32.store offset=4\s+local.get 12\s+i32.const 4\s+i32.add\s+local.tee 12\s+i32.const 24\s+i32.ne\s+br_if 0 \(;@6;\)\s+end/.exec(body(4596));
  assert.ok(tail, "akhir loop WAT 4596 tidak ditemukan");
  const reference = builder.trimEnd().slice(0, -1) + `
    (func (export "emit")
      (param i32 i32 i32 f32) ${body(4596).match(/\(local [^)]+\)/)[0]}
      local.get 0 local.set 10
      local.get 0 i32.const 12 i32.add local.set 24
      i32.const 4096 local.set 5
      local.get 5 f32.load local.set 35
      local.get 5 f32.load offset=4 local.set 33
      local.get 5 f32.load offset=8 local.set 31
      local.get 5 f32.load offset=12 local.set 32
      local.get 3 local.set 30
      local.get 2 local.set 9
      ${emission[0]} unreachable end
      ${tail[0]})
    )`;
  const temp = mkdtempSync(join(tmpdir(), "regrowtopia-surface-"));
  let original;
  try {
    const path = join(temp, "surface.wasm");
    execFileSync("wat2wasm", ["--enable-threads", "-", "-o", path], { input: reference });
    ({ instance: { exports: original } } = await WebAssembly.instantiate(readFileSync(path)));
  } finally {
    rmSync(temp, { recursive: true });
  }
  const mem = new DataView(original.memory.buffer);
  const put = (addr, values, method = "setUint32") => values.forEach((v, i) => mem[method](addr + 4*i, v, true));
  const f32 = (addr, values) => put(addr, values, "setFloat32");
  assert.ok(365240 + 24 <= Number(start) + Number(size));
  const record = 8192, vertices = 16384, layers = 32768, world = 1024, item = 12000;
  const ptr = rust.geom_surface_workspace();
  const input = new Float32Array(rust.memory.buffer, ptr, 20);
  const result = new Uint8Array(rust.memory.buffer, ptr + 80, 264);
  const originalResult = new Uint8Array(original.memory.buffer, vertices, 264);
  const get = addr => mem.getUint32(addr, true);
  const setup = (positions, mask) => {
    input.set([...positions, ...mask]);
    f32(record + 12, [...positions, ...mask]);
    put(2048, [vertices, vertices, layers]);
    put(2064, [layers, layers, layers + 48]);
    result.fill(0xa5);
    originalResult.fill(0x5a);
  };
  const same = label => assert.equal(Buffer.from(result).toString("hex"), Buffer.from(originalResult).toString("hex"), label);
  const positions = [-13.25, -0, 79.5, -2, 83.875, 51.125, -8.5, 52.25];
  const mask = [0.8125, -0, 0.3984375, 0.03, 0.40625, 0.7109375, 0.84375, 0.68];
  const screen = [173, 97.25];
  for (const kind of [2, 3, 4, 6]) {
    for (const [base, z, w, flags, offsets] of [
      [0.316, 0.125, 919, 47, [-0.01, 0, 0.03, -0.07]],
      [-0, -0, -1, 0xffffffff, [-0, 0, -0, 0]],
    ]) {
      setup(positions, mask);
      input.set(offsets, 16);
      f32(4096, [...screen, base, z]);
      f32(4096 + 64, offsets);
      put(4096 + 92, [kind]);
      original.emit(record, 2048, flags, w);
      assert.equal(get(2052), vertices + 264);
      assert.equal(rust.geom_surface_vertices(kind, ...screen, base, z, w, flags), 6);
      same(`emisi material ${kind}, flags ${flags}`);
    }
  }

  // Jalur nyata tanpa tile pada 4596, termasuk cabang sumbu cermin dan
  // berkas layer pertama. Isikan satu rekaman geometri berikut item/tekstur.
  f32(449448, screen);
  put(450388, [3072]);
  put(3072 + 1800, [6144]);
  for (const lock of [603404, 603420]) put(lock, [1]);
  put(world, [7168]);
  put(world + 1708, [record, record + 76]);
  for (const [id, itemType, kind, w, flags, observer] of [
    [5602, 0, 2, 15, 15], [1610, 0, 3, 1, 0],
    [1872, 0, 4, 0, 0, 0.1], [1872, 0, 4, 0, 0, 0.75],
    [1872, 0, 4, 0, 0, Math.fround((positions[0] + positions[4]) * 0.5 / screen[0])],
    [1, 0, 6, 0.8125, 3],
  ]) {
    setup(positions, mask);
    input.fill(0, 16);
    put(record, [0, item, 53]);
    put(item, [id, itemType]);
    put(6144 + 184, [204]);
    f32(204, [observer === undefined ? 0 : Math.fround(observer) * screen[0], 0]);
    f32(world + 12 + 20, [1, 1]);
    original.build(world, 2048, 2064, 0.8125);
    assert.equal(get(2052), vertices + 264, `ukuran keluaran WAT untuk item ${id}`);
    assert.deepEqual([get(layers), get(layers + 4), get(layers + 8), get(2068)], [53, 0, 6, layers + 12]);
    const base = Math.fround(Math.min(positions[1], positions[3]) / screen[1]);
    const z = Math.fround(Math.fround(Math.max(positions[5], positions[7]) / screen[1]) - base);
    const count = kind === 4 ? rust.geom_surface_mirror_vertices(...screen,
      Math.fround(mem.getFloat32(204, true) / screen[0]), z)
      : rust.geom_surface_vertices(kind, ...screen, base, z, w, flags);
    assert.equal(count, 6);
    same(`builder material ${kind}, pengamat ${observer}`);
  }

  for (const invalid of [[-1, 10], [10, -0], [NaN, 10], [10, NaN]]) {
    setup(positions, mask);
    f32(449448, invalid);
    original.build(world, 2048, 2064, 0.8125);
    assert.equal(get(2052), vertices);
    assert.equal(get(2068), layers);
    assert.ok(originalResult.every(b => b === 0x5a));
    assert.equal(rust.geom_surface_vertices(6, ...invalid, 0, 0, 0, 0), 0);
    assert.ok(result.every(b => b === 0xa5));
  }
  assert.equal(rust.geom_surface_vertices(11, ...screen, 0, 0, 0, 0), 0);
  assert.ok(result.every(b => b === 0xa5));
  console.log("WAT 4596: emisi material 2/3/4/6 dan geometri cermin cocok byte demi byte");
}
