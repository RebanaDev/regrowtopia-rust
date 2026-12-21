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
  const linked = (id, name = "") => `(func $f${id}${name && ` (export "${name}")`}${body(id).replace(/\bcall (\d+)\b/g, "call $f$1").replace(/\bglobal\.(get|set) 0\b/g, "global.$1 $stack").replace(/\bglobal\.get 1\b/g, "global.get $context")}`;
  const traps = { 375: [1, "i32"], 376: [1], 508: [2, "i32"], 1280: [3],
    1572: [6, "f32"], 810: [1], 361: [1, "i32"], 359: [1], 391: [0], 401: [0] };
  // Grid biasa tanpa overlay; akses overlay, alokasi dan cabang geometri
  // tile terpasang yang tidak sedang diuji sengaja memicu trap.
  const builder = `(module
    (memory (export "memory") 10 10 shared)
    (global $stack (mut i32) (i32.const 65536))
    (data (i32.const ${start}) "${data}")
    (global $context i32 (i32.const 0))
    ${Object.entries(traps).map(([id, [n, result]]) =>
      `(func $f${id} ${n ? `(param ${Array(n).fill("i32").join(" ")})` : ""} ${result ? `(result ${result})` : ""} unreachable)`).join("\n")}
    ${[406, 410, 684, 808, 880, 1732].map(id => linked(id)).join("\n")}
    ${linked(809, "tileClass")}
    ${linked(2717, "wetNeighbor")}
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

  // Definisi item dalam tabel berstride 332; slot tidak harus sama dengan ID.
  const db = 70000, grid = 75000, columns = 76000, neighborArgs = 77000;
  const slotItem = slot => db + 332 * slot;
  const attrib = (type, byte5, byte52 = 0) => type | (byte5 << 8) | (byte52 << 16);
  const setItem = (address, id, attrs) => {
    put(address, [id, attrs & 0xffff]);
    mem.setUint8(address + 52, attrs >>> 16);
  };
  const setTile = (address, fg, bg, flags, extra = 0) => {
    put(address, [fg | (bg << 16), flags]);
    put(address + 16, [extra]);
  };
  const tile = grid + 68;
  const checkClass = (fg, bg, flags, slot, id, attrs) => {
    setTile(tile, fg, bg, flags);
    setItem(slotItem(slot), id, attrs);
    const actual = original.tileClass(tile);
    assert.equal(rust.geom_surface_tile_class(fg | (bg << 16), flags, slot, id, attrs), actual,
      `kelas WAT 809: fg=${fg} bg=${bg} flags=${flags} slot=${slot} id=${id} attrs=${attrs}`);
    return actual;
  };
  put(3072 + 1808, [db, 2]);
  const classes = new Set();
  let classCases = 0;
  for (let id = 0; id <= 0xffff; id++) {
    classes.add(checkClass(1, 0, 0, 1, id, 0));
    classCases++;
  }
  for (const id of [1, 242, 262, 1610, 1611, 1872, 5602, 0x80000000, 0xffffffff]) {
    for (const type of [0, 3, 16, 29, 80, 255]) {
      for (const byte5 of [0, 1, 2, 255]) {
        classes.add(checkClass(0, 1, 0, 1, id, attrib(type, byte5)));
        classCases++;
      }
    }
  }
  for (const [fg, bg, flags, slot, expected] of [
    [1, 0, 0x0400, 1, 1], [2, 1, 0, 1, 0], [0, 2, 0, 1, 0],
    [0, 0, 0, 0, 2], [1, 0, 0x0004, 1, 2], [1, 0, 0x0800, 1, 2],
  ]) {
    classes.add(checkClass(fg, bg, flags, slot, 5602, 0));
    assert.equal(original.tileClass(tile), expected);
    classCases++;
  }
  assert.deepEqual([...classes].sort((a, b) => a - b), [0, 1, 2, 3, 4, 11]);

  // Kisi 2×2 dan cache kolom WAT 1732. Nilai -1 memaksa pemindaian asli.
  put(7168 + 8, [2, 2, grid, grid + 4 * 68]);
  put(world + 1720, [columns, columns + 8]);
  put(neighborArgs, [7168 + 4, neighborArgs + 12, world, 1]);
  let neighborCases = 0;
  for (const fg of [0, 1, 2]) {
    for (const row of [0, 1]) {
      for (const flags of [0, 64, 0x0400]) {
        for (const extra of [0, 4, 9]) {
          for (const [id, attrs] of [[1, 0], [1, attrib(0, 0, 1)], [1, attrib(0, 0, 2)],
            [1, attrib(16, 0, 1)], [1, attrib(0, 1, 1)], [5602, attrib(0, 0, 1)]]) {
            setItem(slotItem(1), id, attrs);
            setTile(tile, fg, 0, flags, extra);
            put(neighborArgs + 12, [row]);
            put(columns, [-1, -1]);
            const actual = original.wetNeighbor(neighborArgs, 1);
            assert.equal(rust.geom_surface_wet_neighbor(fg, flags, extra, Number(row === 0),
              Number(fg === 1), id, attrs), actual,
            `tetangga WAT 2717: fg=${fg} row=${row} flags=${flags} extra=${extra} id=${id} attrs=${attrs}`);
            neighborCases++;
          }
        }
      }
    }
  }

  // Tile yang sama di baris kedua ditolak jika sudah ada penghalang di atasnya.
  setItem(slotItem(1), 1, attrib(0, 0, 1));
  setTile(grid + 3 * 68, 1, 0, 0);
  put(neighborArgs + 12, [1]);
  for (const above of [0, 1]) {
    setTile(tile, above, 0, 0);
    put(columns, [-1, -1]);
    const actual = original.wetNeighbor(neighborArgs, 1);
    assert.equal(actual, 1 - above);
    assert.equal(rust.geom_surface_wet_neighbor(1, 0, 0, 1 - above, 1, 1, attrib(0, 0, 1)), actual);
    neighborCases++;
  }
  setTile(grid + 3 * 68, 0, 0, 0);

  // Klasifikasi dari definisi item sampai buffer simpul 4596, termasuk
  // perubahan mask film basah ketika tetangga kanan memblokir.
  let classifiedQuads = 0, skippedQuads = 0;
  const buildItem = (id, attrs, { wet = 0, blocked = false, xy = positions, size = screen, observer = 0 } = {}) => {
    setup(xy, mask);
    setItem(item, id, attrs);
    put(record, [0, item, 53]);
    f32(449448, size);
    f32(204, [observer, 0]);
    setItem(slotItem(1), 1, attrib(0, 0, Number(blocked)));
    setTile(tile, 1, 0, 0);
    put(columns, [-1, -1]);
    original.build(world, 2048, 2064, wet);
    const count = (get(2052) - vertices) / 44;
    assert.equal(rust.geom_surface_item_vertices(id, attrs, ...size,
      Math.fround(observer / Math.fround(size[0])), wet, Number(blocked)), count);
    if (count === 0) {
      assert.equal(get(2068), layers);
      assert.ok(originalResult.every(b => b === 0x5a));
      assert.ok(result.every(b => b === 0xa5));
      skippedQuads++;
    } else {
      assert.equal(count, 6);
      assert.deepEqual([get(layers), get(layers + 4), get(layers + 8), get(2068)], [53, 0, 6, layers + 12]);
      same(`builder dengan klasifikasi: id=${id} attrs=${attrs} wet=${wet} blocked=${blocked}`);
      if (wet > 0) assert.equal(mem.getFloat32(vertices + 40, true), blocked ? 1 : 3);
      classifiedQuads++;
    }
    return count;
  };
  for (const [id, attrs] of [[5602, 3], [242, 29], [1, 3], [1, 80], [242, 0],
    [12654, 0], [262, 0], [548, 0], [1610, 0], [1612, 0], [1611, attrib(0, 1)],
    [1872, 0], [1926, attrib(0, 1)], [5468, 0], [7740, 0]]) {
    assert.equal(buildItem(id, attrs, { observer: 150 }), 6);
  }
  for (const blocked of [false, true]) assert.equal(buildItem(1, 0, { wet: 0.8125, blocked }), 6);
  assert.equal(buildItem(1611, 0), 0);
  assert.equal(buildItem(1, attrib(0, 2), { wet: -0.25 }), 0);
  assert.equal(buildItem(1610, 0, { xy: positions.map((v, i) => i % 2 ? 10 : v) }), 0);
  assert.equal(buildItem(1872, 0, { size: [0, 10] }), 0);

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
  console.log(`WAT permukaan: ${classCases} klasifikasi, ${neighborCases} tetangga film, ` +
    `${classifiedQuads} quad baru cocok byte demi byte dan ${skippedQuads} rekaman baru dilewati; regresi emisi lulus`);
}
