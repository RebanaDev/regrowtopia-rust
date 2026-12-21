// Memeriksa modul WASM hasil build: ekspor yang tersedia, isi skrip Lua yang
// ditanam, dan satu pertandingan UNO penuh dari awal sampai selesai.
// Dijalankan dari akar repositori.

import { mkdtempSync, readFileSync, readdirSync, rmSync } from "node:fs";
import { execFileSync } from "node:child_process";
import assert from "node:assert/strict";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { verifySurfaceWat } from "./verify-surface-wat.mjs";

const wasmPath = "target/wasm32-unknown-unknown/release/regrowtopia_rust.wasm";
const wasm = await WebAssembly.instantiate(readFileSync(wasmPath));
const wasmExports = wasm.instance.exports;

const colorFunctions = [
  [945, "color_hsv_to_rgb"],
  [946, "color_pack_rgba"],
  [3056, "color_blend_opaque"],
  [1031, "color_pack_rgba_scaled"],
  [3034, "color_scale_packed_alpha"],
  [454, "color_pack_palette_color"],
  [895, "color_lerp_packed_color"],
  [424, "color_blend_inverted_mask"],
];

const layoutAnchor = "geom_layout_anchor_offset";
const layoutExpand = "geom_layout_rect_i32_expand";
const layoutTranslate = "geom_layout_rect_i32_translate";
const layoutFunctions = [[775, layoutAnchor], [1832, layoutExpand], [1833, layoutTranslate]];

const rectRecordCases = [
  { id: 669, name: "geom_rect_from_record_669", srcSize: 52, slots: [4, 8, 44, 48] },
  { id: 2719, name: "geom_rect_square16_from_record", srcSize: 12, slots: [4, 8] },
  { id: 2726, name: "geom_rect_from_record_2726", srcSize: 44, slots: [28, 32, 36, 40] },
];

const quantizationFunctions = [
  [4043, "geom_quantize_x_320", 449520, 320],
  [4044, "geom_quantize_y_480", 449524, 480],
  [4046, "geom_quantize_x_768", 449520, 768],
  [4047, "geom_quantize_y_1024", 449524, 1024],
];

const pointTransformFunctions = [
  [410, "geom_point_transform_forward", [10, 9, 2, 3, 2, -4, 1, -2], [18, -16]],
  [871, "geom_point_transform_inverse", [18, -16, 2, 3, 2, -4, 1, -2], [10, 9]],
];

const tileFunctions = [
  [4736, "geom_tile_origin_pixels", 0],
  [4738, "geom_tile_center_pixels", 16],
];

const [spriteAtlasId, spriteAtlasName] = [455, "geom_sprite_atlas_uv_pixels"];
const spriteQuadName = "geom_sprite_atlas_unrotated_quad";
const snappedQuadName = "geom_sprite_atlas_unrotated_snapped_quad";
const rotatedQuadName = "geom_sprite_atlas_rotated_quad";
const angleQuadName = "geom_sprite_atlas_angle_quad";
const spriteQuadBufferName = "geom_sprite_atlas_quad_buffer";
const fastQuadName = "geom_sprite_atlas_fast_quad";
const dispatchName = "geom_sprite_atlas_dispatch";
const fastQuadBufferName = "geom_sprite_atlas_fast_buffer";
const [tileBoundsId, tileBoundsName] = [1099, "geom_tile_set_grid_bounds"];
const [tileAnchorId, tileAnchorName] = [1725, "geom_tile_render_anchor"];
const [tileAdjustId, tileAdjustName] = [3239, "geom_tile_adjust_render_anchor"];
const [tilePositionId, tilePositionName] = [2111, "geom_tile_render_position"];
const tileRenderRecordName = "geom_tile_render_position_from_record";
const tileRenderBufferName = "geom_tile_render_buffer";
const tileCatalogPositionName = "geom_tile_render_position_from_catalog";
const tileCatalogBufferName = "geom_tile_render_catalog_buffer";
const tileCatalogCapacityName = "geom_tile_render_catalog_capacity";
const tileRenderFields = [56, 60, 88, 92, 72, 76, 80, 84, 304, 308];

const expected = [
  spriteAtlasName,
  spriteQuadBufferName,
  spriteQuadName,
  snappedQuadName,
  rotatedQuadName,
  fastQuadName,
  fastQuadBufferName,
  tileBoundsName,
  tileAnchorName,
  tileAdjustName,
  tilePositionName,
  tileRenderRecordName,
  tileRenderBufferName,
  tileCatalogPositionName,
  tileCatalogBufferName,
  tileCatalogCapacityName,
  ...tileFunctions.map(([, name]) => name),
  ...pointTransformFunctions.map(([, name]) => name),
  ...quantizationFunctions.map(([, name]) => name),
  "geom_rect_record_buffer",
  ...rectRecordCases.map(({ name }) => name),
  "color_hsv_buffer",
  ...colorFunctions.map(([, name]) => name),
  ...layoutFunctions.map(([, name]) => name),
  "geom_vec2_length",
  "geom_vec2_distance",
  "geom_vec2_normalize",
  "geom_atan2f",
  "geom_acosf",
  "geom_vec2_angle_degrees",
  "geom_move_towards",
  "geom_move_towards_angle",
  "geom_lerp_random",
  "geom_item_scale",
  "geom_scale_high_res",
  "geom_flag_to_scale",
  "geom_rect_corner_delta",
  "geom_is_special_tile_id",
  "geom_is_special_tile_id_1996",
  "geom_is_special_tile_id_1371",
  "geom_is_special_tile_id_5438",
  "geom_is_id_2974",
  "geom_is_id_3442_or_3696",
  "geom_is_id_2048_range_or_3788",
  "geom_is_id_1025",
  "geom_is_excluded_id_1673",
  "geom_is_leap_year_2570",
  "geom_mask_item_index_2081",
  "geom_canonical_item_id_3059",
  "geom_identity_i32",
  "geom_second_i32",
  "geom_first_i32",
  "geom_constant_zero_i32",
  "geom_constant_one_i32",
  "geom_constant_two_i32",
  "geom_constant_three_i32",
  "geom_constant_four_i32",
  "geom_constant_127_i32",
  "geom_constant_minus_one_i32",
  "geom_constant_zero_i64",
  "geom_constant_zero_f32",
  "geom_constant_one_f32",
  "geom_constant_0_45_f32",
  "geom_constant_minus_4_46_f32",
  "geom_offset_plus_20",
  "geom_classify_f32_exponent",
  "geom_shl_i64_wat",
  "geom_classify_f64_exponent",
  "geom_is_id_set_1986",
  "geom_round_f64_half_even",
  "geom_cmp_f128",
  "geom_sin_poly_f64",
  "geom_is_special_char_1640",
  "geom_cmp_f128_f64",
  "geom_lcg_rand_range",
  "geom_is_even",
  "geom_is_power_of_two_or_zero",
  "geom_scale_index_16",
  "geom_grid_row_offset",
  "geom_grid_row_offset_2248",
  "geom_non_negative_or",
  "geom_select_small_byte",
  "geom_ascii_to_upper",
  "geom_ascii_to_lower",
  "geom_ascii_to_upper_masked",
  "geom_ascii_to_lower_masked",
  "geom_unsigned_span_min",
  "geom_swap_low_bytes",
  "geom_rotate_xor_mask",
  "geom_rect_overlaps",
  "geom_rect_translate",
  "geom_rect_translate_scalars",
  "geom_rect_translate_buffer",
  "geom_rect_from_xywh",
  "geom_rect_expand",
  "geom_rect_record_size",
  "geom_mat4_buffer",
  "geom_mat4_zero",
  "geom_mat4_translation_2d",
  "geom_mat4_multiply",
  "geom_mat4_multiply_in_place",
  "geom_mat4_project_point",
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

const translationBase = wasmExports.geom_rect_translate_buffer();
const translationMemory = new DataView(wasmExports.memory.buffer, translationBase, 32);
const setFloats = (offset, values) => {
  values.forEach((value, i) => translationMemory.setFloat32(offset + i * 4, value, true));
};
const rectAt = (offset) => [0, 4, 8, 12].map((i) => translationMemory.getFloat32(offset + i, true));

const rectBytes = new Uint8Array(wasmExports.memory.buffer, translationBase, 32);
{
  const run = (dst, u, v) => wasmExports[spriteAtlasName](translationBase + dst, 32, 16, 2, 3, 1, u, v);
  for (const [dst, u, v, bounds] of [
    [0, 0, 0, [65, 49, 95, 63]],
    [1, -1, 0, [95, 49, 65, 63]],
    [15, 0, 2, [65, 63, 95, 49]],
    [16, -1, 2, [95, 63, 65, 49]],
  ]) {
    rectBytes.fill(0xa5);
    const expected = rectBytes.slice();
    const view = new DataView(expected.buffer);
    bounds.forEach((value, i) => view.setFloat32(dst + i * 4, value, true));
    run(dst, u, v);
    assert.deepEqual(rectBytes, expected, spriteAtlasName);
  }
  const before = rectBytes.slice();
  for (const dst of [-1, 17, 32]) {
    assert.throws(() => run(dst, 0, 0), WebAssembly.RuntimeError, spriteAtlasName);
    assert.deepEqual(rectBytes, before, spriteAtlasName);
  }
  console.log(`OK: ${spriteAtlasName}, 4 kasus keluaran dan 3 trap ABI.`);
}

const fastQuadBase = wasmExports[fastQuadBufferName]();
const fastQuadBytes = new Uint8Array(wasmExports.memory.buffer, fastQuadBase, 96);
const fastDefaults = {
  position: [10, 20], scale: [2, 0.5], image: [32, 16], texture: [64, 64], anchor: 1,
  pivot: [3, 5], degrees: 0, color: 0xc8643280, batch: 0,
  textureId: 1, nameLen: 0, maxY: 480, blend: 0, flags: 0,
  gates: [0, 0], grid: [1, 1, 1, 1],
};
const runFastQuad = (dst, c) => wasmExports[fastQuadName](fastQuadBase + dst,
  ...c.position, ...c.scale, ...c.image, ...c.texture, c.anchor, ...c.pivot, c.degrees,
  c.color, c.batch, c.textureId, c.nameLen, c.maxY, c.blend, c.flags, ...c.gates, ...c.grid);
const dispatchDefaults = {
  ...fastDefaults, cellSize: null, cell: [2, 3], inset: 1, flips: [0, 0],
  explicit: 0, fallback: 0, known: 1, explicitSnap: 0, fallbackSnap: 0,
};
const runDispatch = (dst, c) => wasmExports[dispatchName](fastQuadBase + dst,
  ...c.position, ...c.scale, ...(c.cellSize ?? c.image), ...c.cell, c.inset,
  Number(!!c.flips[0]) | (Number(!!c.flips[1]) << 1), ...c.image, ...c.texture, c.anchor,
  ...c.pivot, c.degrees, c.color, c.explicit, c.fallback, c.known,
  c.textureId, c.nameLen, c.maxY, c.blend, c.flags, c.gates[0], c.explicitSnap, c.fallbackSnap, ...c.grid);
{
  const common = { cellSize: [8, 4], anchor: 0 };
  const original = fastQuadBytes.slice();
  const view = new DataView(fastQuadBytes.buffer, fastQuadBytes.byteOffset, 96);
  for (const [overrides, status, size] of [
    [{ scale: [-0, 0], anchor: -1, fallback: 2 }, 0, 0],
    [{ explicit: -1, known: 0, anchor: -1 }, 1, 80],
    [{}, 2, 80], [{ color: -1 }, 3, 80],
    [{ ...common, fallback: 2 }, 4, 80],
    [{ known: 0 }, 5, 0], [{ ...common, color: 0 }, 6, 32],
    [{ ...common, anchor: 9, fallback: 2, color: 0 }, 7, 0],
    [{ ...common, fallback: 2, color: 0 }, 0, 0],
  ]) {
    fastQuadBytes.fill(0xa5);
    assert.equal(runDispatch(1, { ...dispatchDefaults, ...overrides }), status, dispatchName);
    assert.equal(fastQuadBytes[0], 0xa5, dispatchName);
    assert.ok(fastQuadBytes.subarray(1 + size).every((n) => n === 0xa5), dispatchName);
    if (status === 6) {
      assert.deepEqual(Array.from({ length: 8 }, (_, i) => view.getFloat32(1 + i * 4, true)),
        [10, 20, 26, 22, 17, 13, 23, 15], dispatchName);
    }
  }
  const before = fastQuadBytes.slice();
  for (const dst of [-1, 17, 96]) {
    assert.throws(() => runDispatch(dst, { ...dispatchDefaults, scale: [0, 0] }), WebAssembly.RuntimeError);
  }
  assert.deepEqual(fastQuadBytes, before, dispatchName);
  fastQuadBytes.set(original);
  console.log(`OK: ${dispatchName}, seluruh kode hasil, batas defer, dan 3 trap ABI.`);
}
{
  const vertices = [[-22, 16, 0, 1], [42, 16, 0.5, 1], [42, 24, 0.5, 0.75], [-22, 24, 0, 0.75]];
  for (const [overrides, status, fixed, packed, shift] of [
    [{}, 2, [12800, 25600, 51200, 32768], 0, [0, 0]],
    [{ degrees: 90, blend: 2 }, 2, [6400, 12800, 25600, 32768], 0, [3, 5]],
    [{ color: -1 }, 1, [0, 0, 0, 0], 0, [0, 0]],
    [{ batch: 1, blend: 2 }, 1, [], 0x80643219, [0, 0]],
    [{ color: 0xc8643200 }, 0, [], 0, [0, 0]],
    [{ position: [10, -5] }, 0, [], 0, [0, 0]],
    [{ maxY: 15.99 }, 0, [], 0, [0, 0]],
    [{ textureId: 2000000000 }, 0, [], 0, [0, 0]],
    [{ batch: 1, texture: [0, 64] }, 0, [], 0, [0, 0]],
  ]) {
    for (const dst of [0, 1, 16]) {
      fastQuadBytes.fill(0xa5);
      const expected = fastQuadBytes.slice();
      const view = new DataView(expected.buffer);
      assert.equal(runFastQuad(dst, { ...fastDefaults, ...overrides }), status, fastQuadName);
      if (status) {
        vertices.forEach(([x, y, u, v], i) => {
          const start = dst + i * (overrides.batch ? 20 : 16);
          [x - shift[0], y - shift[1], u, v].forEach((n, j) => view.setFloat32(start + 4 * j, n, true));
          if (overrides.batch) view.setUint32(start + 16, packed, true);
        });
        fixed.forEach((n, i) => view.setUint32(dst + 64 + 4 * i, n, true));
      }
      assert.deepEqual(fastQuadBytes, expected, fastQuadName);
    }
  }
  const before = fastQuadBytes.slice();
  for (const dst of [-1, 17, 96]) {
    assert.throws(() => runFastQuad(dst, { ...fastDefaults, color: 0 }), WebAssembly.RuntimeError);
    assert.deepEqual(fastQuadBytes, before, fastQuadName);
  }
  console.log(`OK: ${fastQuadName}, 27 fixture ABI dan 3 trap alamat.`);
}

const spriteQuadBase = wasmExports[spriteQuadBufferName]();
const spriteQuadBytes = new Uint8Array(wasmExports.memory.buffer, spriteQuadBase, 80);
const spriteQuadArgs = [100, 60, 2, 0.5, 32, 16, 2, 3, 1, 1, 128, 64, 256, 128, 1];
const runSpriteQuad = (dst, args) => wasmExports[spriteQuadName](spriteQuadBase + dst, ...args);
const runSnappedQuad = (dst, args, grid) => wasmExports[snappedQuadName](spriteQuadBase + dst, ...args, ...grid);
const runRotatedQuad = (dst, args, rotation, snap, grid) =>
  wasmExports[rotatedQuadName](spriteQuadBase + dst, ...args, ...rotation, Number(snap), ...grid);
const runAngleQuad = (dst, args, angle, snap, grid) =>
  wasmExports[angleQuadName](spriteQuadBase + dst, ...args, ...angle, Number(snap), ...grid);
{
  const fixtures = [
    [1, spriteQuadArgs, [68, 56, 132, 64], [95 / 256, 79 / 128, 65 / 256, 65 / 128]],
    [16, [10, 20, -1, 0, 4, 6, -1, 2, 1, 2, 12, 24, 16, 32, 0],
      [10, 20, 6, 20], [-3 / 16, 15 / 32, -1 / 16, 19 / 32]],
  ];
  for (const [dst, args, [left, top, right, bottom], [u0, v0, u1, v1]] of fixtures) {
    spriteQuadBytes.fill(0xa5);
    const bytes = spriteQuadBytes.slice();
    const view = new DataView(bytes.buffer);
    [left, top, u0, v0, right, top, u1, v0, right, bottom, u1, v1, left, bottom, u0, v1]
      .forEach((value, i) => view.setFloat32(dst + i * 4, value, true));
    assert.equal(runSpriteQuad(dst, args), 1);
    assert.deepEqual(spriteQuadBytes, bytes, spriteQuadName);
  }
  const before = spriteQuadBytes.slice();
  for (const changes of [[[2, -0], [3, 0]], [[14, 9]], [[14, -1]], [[10, 0]], [[13, -1]]]) {
    const args = spriteQuadArgs.slice();
    for (const [index, value] of changes) args[index] = value;
    assert.equal(runSpriteQuad(1, args), 0);
    assert.deepEqual(spriteQuadBytes, before, spriteQuadName);
  }
  for (const dst of [-1, 17, 80]) {
    assert.throws(() => runSpriteQuad(dst, spriteQuadArgs), WebAssembly.RuntimeError, spriteQuadName);
    assert.deepEqual(spriteQuadBytes, before, spriteQuadName);
  }
  console.log(`OK: ${spriteQuadName}, ${fixtures.length} fixture quad, 5 tanpa penulisan, dan 3 trap ABI.`);
}
{
  const args = [3, -0.25, 1, 1, 3, 0.5, ...spriteQuadArgs.slice(6, 14), 0];
  const grid = [1, 2, 3, 1];
  spriteQuadBytes.fill(0xa5);
  assert.equal(runSpriteQuad(1, args), 1);
  const expected = spriteQuadBytes.slice();
  const view = new DataView(expected.buffer);
  [[6, -0], [9, -0], [9, 0.5], [6, 0.5]].forEach(([x, y], i) => {
    view.setFloat32(1 + i * 16, x, true);
    view.setFloat32(5 + i * 16, y, true);
  });
  spriteQuadBytes.fill(0xa5);
  assert.equal(runSnappedQuad(1, args, grid), 1);
  assert.deepEqual(spriteQuadBytes, expected, snappedQuadName);

  // Alamat diperiksa dahulu, juga jika masukan quad tidak menghasilkan simpul.
  const invalidInputs = [[[2, -0], [3, 0]], [[14, 9]], [[14, -1]], [[10, 0]], [[13, -1]]];
  for (const changes of invalidInputs) {
    const invalid = args.slice();
    for (const [index, value] of changes) invalid[index] = value;
    assert.equal(runSnappedQuad(1, invalid, grid), 0);
    assert.deepEqual(spriteQuadBytes, expected, snappedQuadName);
    assert.throws(() => runSnappedQuad(17, invalid, grid), WebAssembly.RuntimeError, snappedQuadName);
    assert.deepEqual(spriteQuadBytes, expected, snappedQuadName);
  }
  for (const dst of [-1, 17, 80]) {
    assert.throws(() => runSnappedQuad(dst, args, grid), WebAssembly.RuntimeError, snappedQuadName);
    assert.deepEqual(spriteQuadBytes, expected, snappedQuadName);
  }
  console.log(`OK: ${snappedQuadName}, 1 fixture quad, ${invalidInputs.length} tanpa penulisan, dan 8 trap ABI.`);
}
{
  const args = [3, -0.25, 1, 1, 3, 0.5, ...spriteQuadArgs.slice(6, 14), 0];
  const grid = [1, 2, 3, 1];
  const rotation = [1.25, 2.75, 1, 0];
  const fixtures = [
    [false, [[4.25, 4.5], [4.25, 7.5], [3.75, 7.5], [3.75, 4.5]]],
    [true, [[4, 7.5], [4, 10.5], [3.5, 10.5], [3.5, 7.5]]],
  ];
  spriteQuadBytes.fill(0xa5);
  assert.equal(runSpriteQuad(1, args), 1);
  const expected = spriteQuadBytes.slice();
  const view = new DataView(expected.buffer);
  for (const [snap, corners] of fixtures) {
    corners.forEach(([x, y], i) => {
      view.setFloat32(1 + i * 16, x, true);
      view.setFloat32(5 + i * 16, y, true);
    });
    spriteQuadBytes.fill(0xa5);
    assert.equal(runRotatedQuad(1, args, rotation, snap, grid), 1);
    assert.deepEqual(spriteQuadBytes, expected, rotatedQuadName);
  }
  const invalid = args.slice();
  invalid[14] = 9;
  assert.equal(runRotatedQuad(1, invalid, rotation, true, grid), 0);
  assert.deepEqual(spriteQuadBytes, expected, rotatedQuadName);
  for (const [dst, input] of [[-1, args], [17, args], [80, args], [17, invalid]]) {
    assert.throws(() => runRotatedQuad(dst, input, rotation, true, grid), WebAssembly.RuntimeError);
    assert.deepEqual(spriteQuadBytes, expected, rotatedQuadName);
  }
  console.log(`OK: ${rotatedQuadName}, ${fixtures.length} fixture quad, 1 tanpa penulisan, dan 4 trap ABI.`);
}
{
  const args = [0, 0, 1, 1, 4, 2, 0, 0, 0, 0, 4, 2, 4, 2, 0];
  const grid = [1, 1, 1, 1];
  spriteQuadBytes.fill(0xa5);
  assert.equal(runSpriteQuad(1, args), 1);
  const expected = spriteQuadBytes.slice();
  for (const zero of [0, -0]) {
    assert.equal(runAngleQuad(1, args, [Infinity, NaN, zero], false, grid), 1);
    assert.deepEqual(spriteQuadBytes, expected, angleQuadName);
  }
  assert.equal(runAngleQuad(1, args, [0, 0, 90], false, grid), 1);
  const view = new DataView(spriteQuadBytes.buffer, spriteQuadBytes.byteOffset, 80);
  [[0, 0], [0, 4], [-2, 4], [-2, 0]].forEach(([x, y], i) => {
    assert.ok(Math.abs(view.getFloat32(1 + i * 16, true) - x) < 1e-6, angleQuadName);
    assert.ok(Math.abs(view.getFloat32(5 + i * 16, true) - y) < 1e-6, angleQuadName);
  });
  assert.throws(() => runAngleQuad(17, args, [0, 0, 90], true, grid), WebAssembly.RuntimeError);
  console.log(`OK: ${angleQuadName}, ±0, 90 derajat, dan trap ABI.`);
}
for (const [, name, args, expected] of pointTransformFunctions) {
  for (const dst of [0, 1, 24]) {
    rectBytes.fill(0xa5);
    wasmExports[name](translationBase + dst, ...args);
    assert.deepEqual([0, 4].map((i) => translationMemory.getFloat32(dst + i, true)), expected, name);
    assert.ok(rectBytes.subarray(0, dst).every((byte) => byte === 0xa5), name);
    assert.ok(rectBytes.subarray(dst + 8).every((byte) => byte === 0xa5), name);
  }
  const before = rectBytes.slice();
  for (const dst of [-1, 25, 32]) {
    assert.throws(() => wasmExports[name](translationBase + dst, ...args), WebAssembly.RuntimeError, name);
  }
  assert.deepEqual(rectBytes, before, `${name}: invalid output changed the workspace`);
}

for (const [, name, inset] of tileFunctions) {
  rectBytes.fill(0xa5);
  const src = 1;
  const dst = rectBytes.length - 8;
  rectBytes.set([255, 0], src + 6);
  const before = rectBytes.slice();
  const run = (out, tile) => wasmExports[name](translationBase + out, translationBase + tile);
  run(dst, src);
  assert.deepEqual([0, 4].map((i) => translationMemory.getFloat32(dst + i, true)),
    [8160 + inset, inset], name);
  assert.deepEqual(rectBytes.subarray(0, dst), before.subarray(0, dst), name);

  // Simpan x dahulu: tulisannya menimpa byte indeks y sebelum dibaca.
  rectBytes.set([255, 1], 6);
  run(5, 0);
  assert.equal(translationMemory.getFloat32(5, true), 8160 + inset, name);
  assert.equal(translationMemory.getFloat32(9, true), 255 * 32 + inset, name);

  const after = rectBytes.slice();
  for (const [out, tile] of [[-1, 0], [dst + 1, 0], [0, -1], [0, dst + 1]]) {
    assert.throws(() => run(out, tile), WebAssembly.RuntimeError, name);
    assert.deepEqual(rectBytes, after, `${name}: alamat tidak valid mengubah area kerja`);
  }
}

{
  const runAnchor = (out, bounds, shift) =>
    wasmExports[tileAnchorName](translationBase + out, translationBase + bounds,
      translationBase + shift, -1, 12058, 1, 99, 99);
  rectBytes.fill(0xa5);
  setFloats(1, [-31.5, 33.25, -0.5, 47.0]);
  setFloats(21, [1.25]);
  // Keluaran menimpa sebagian masukan setelah seluruh masukan dibaca.
  const expected = rectBytes.slice();
  const view = new DataView(expected.buffer);
  view.setFloat32(3, 23.5, true);
  view.setFloat32(7, 49, true);
  runAnchor(3, 1, 21);
  assert.deepEqual(rectBytes, expected, tileAnchorName);
  for (const args of [[-1, 1, 21], [25, 1, 21], [3, -1, 21], [3, 17, 21], [3, 1, -1], [3, 1, 29]]) {
    assert.throws(() => runAnchor(...args), WebAssembly.RuntimeError, tileAnchorName);
    assert.deepEqual(rectBytes, expected, tileAnchorName);
  }
  setFloats(24, [10, 20]);
  wasmExports[tileAdjustName](translationBase + 24, 42, -1, -1, 3, -4);
  assert.deepEqual([24, 28].map((i) => translationMemory.getFloat32(i, true)), [7, 16]);
  const before = rectBytes.slice();
  for (const out of [-1, 25]) {
    assert.throws(() => wasmExports[tileAdjustName](translationBase + out, 42, 0, 1, 3, -4),
      WebAssembly.RuntimeError, tileAdjustName);
    assert.deepEqual(rectBytes, before, tileAdjustName);
  }
}

// Alamat tidak sejajar dan delta terpisah.
setFloats(1, [1, 2, 7, 8]);
setFloats(21, [3, -2]);
wasmExports.geom_rect_translate(translationBase + 1, translationBase + 21);
assert.deepEqual(rectAt(1), [4, 0, 10, 6]);

// Delta beralias dengan batas; setiap penulisan bisa mengubah pembacaan berikutnya.
setFloats(0, [1, 2, 7, 8]);
wasmExports.geom_rect_translate(translationBase, translationBase);
assert.deepEqual(rectAt(0), [2, 4, 9, 12]);
assert.throws(() => wasmExports.geom_rect_translate(translationBase + 17, translationBase), WebAssembly.RuntimeError);
assert.throws(() => wasmExports.geom_rect_translate(translationBase, translationBase + 25), WebAssembly.RuntimeError);

// Normalkan vektor (3, 4) di tempat; panjang nol membiarkan vektor apa adanya.
setFloats(0, [3, 4, 0, 0]);
wasmExports.geom_vec2_normalize(translationBase);
assert.equal(translationMemory.getFloat32(0, true), Math.fround(3 / 5));
assert.equal(translationMemory.getFloat32(4, true), Math.fround(4 / 5));
setFloats(0, [0, -0, 0, 0]);
wasmExports.geom_vec2_normalize(translationBase);
assert.deepEqual(rectAt(0), [0, -0, 0, 0]);
assert.throws(() => wasmExports.geom_vec2_normalize(translationBase + 25), WebAssembly.RuntimeError);

// Geser batas dengan skalar; `dx` ke offset 0 lalu 8, `dy` ke offset 4 lalu 12.
setFloats(0, [1, 2, 7, 8]);
wasmExports.geom_rect_translate_scalars(translationBase, 3, -2);
assert.deepEqual(rectAt(0), [4, 0, 10, 6]);
assert.throws(() => wasmExports.geom_rect_translate_scalars(translationBase + 17, 0, 0), WebAssembly.RuntimeError);

const rectCases = [
  {
    id: 764, name: "geom_rect_from_xywh", sizes: [16, 16],
    cases: [
      [16, 0, [[0, [2, -0, -5, -0]]], [2, -0, -3, -0]],
      [4, 0, [[0, [2, 3, 7, 11]]], [2, 2, 4, 6]],
    ],
  },
  {
    id: 1431, name: "geom_rect_expand", sizes: [16, 16],
    cases: [
      [0, 16, [[0, [1, 2, 7, 8]], [16, [3, -2, 5, -4]]], [-2, 4, 12, 4]],
      [4, 0, [[0, [2, 5, 11, 17, 23]]], [3, 8, 28, 51]],
    ],
  },
  {
    id: 6162, name: "geom_rect_record_size", sizes: [8, 24],
    cases: [
      [24, 0, [[0, [99, 98, 8, -2, 3, 5]]], [-5, 7]],
      [13, 1, [[1, [99, 98, 8, -2, 3, 5]]], [-5, 7]],
    ],
  },
];
for (const { name, sizes: [dstSize, srcSize], cases } of rectCases) {
  const run = (dst, src) => wasmExports[name](translationBase + dst, translationBase + src);
  for (const [dst, src, inputs, expected] of cases) {
    rectBytes.fill(0);
    inputs.forEach(([offset, values]) => setFloats(offset, values));
    run(dst, src);
    const actual = expected.map((_, i) => translationMemory.getFloat32(dst + i * 4, true));
    assert.deepEqual(actual, expected, name);
  }
  const before = rectBytes.slice();
  assert.throws(() => run(33 - dstSize, 0), WebAssembly.RuntimeError);
  assert.throws(() => run(0, 33 - srcSize), WebAssembly.RuntimeError);
  assert.throws(() => run(-1, 0), WebAssembly.RuntimeError);
  assert.deepEqual(rectBytes, before, `${name}: argumen tidak valid mengubah area kerja`);
}

const recordBase = wasmExports.geom_rect_record_buffer();
const recordBytes = new Uint8Array(wasmExports.memory.buffer, recordBase, 80);
const recordView = new DataView(recordBytes.buffer, recordBase, recordBytes.length);
const runTileBounds = (dst, x, y, grid) =>
  wasmExports[tileBoundsName](recordBase + dst, x, y, recordBase + grid);
{
  const dst = recordBytes.length - 36;
  const grid = 1;
  recordBytes.fill(0xa5);
  recordView.setInt32(grid + 4, 100, true);
  const expected = recordBytes.slice();
  const view = new DataView(expected.buffer);
  expected.set([255, 2], dst + 6);
  view.setUint16(dst + 8, 199, true);
  [-32, 64, 0, 96].forEach((value, i) => view.setFloat32(dst + 20 + 4 * i, value, true));
  runTileBounds(dst, -1, 2, grid);
  assert.deepEqual(recordBytes, expected, tileBoundsName);

  // Kedua rentang harus ditolak sebelum ada penulisan apa pun.
  for (const [d, g] of [[-1, grid], [dst + 1, grid], [dst, -1], [dst, recordBytes.length - 7]]) {
    assert.throws(() => runTileBounds(d, -1, 2, g), WebAssembly.RuntimeError, tileBoundsName);
    assert.deepEqual(recordBytes, expected, `${tileBoundsName}: alamat tidak valid mengubah area kerja`);
  }
}

const tilePositionSize = 46;
const runTilePosition = (dst, src, flags, active, dx, dy) =>
  wasmExports[tilePositionName](recordBase + dst, recordBase + src, flags, active, dx, dy);
const writeTilePosition = (src, floats, item, mode, flipped) => {
  floats.forEach((value, i) => recordView.setFloat32(src + 4 * i, value, true));
  recordView.setInt32(src + 40, item, true);
  recordBytes.set([mode, flipped], src + 44);
};
const tilePositionInputs = [8, 19, 2, -3, -31.5, 33.25, -0.5, 47, 1.25, 0.25];
{
  const src = 1;
  const dst = recordBytes.length - 8;
  for (const [mode, flags, expected] of [[0, 8, [10, 8]], [2, 0x100, [10, 16]],
    [1, 0x104, [14.5, 42]], [1, 0x108, [14.5, 34]]]) {
    recordBytes.fill(0xa5);
    writeTilePosition(src, tilePositionInputs, 42, mode, 255);
    const bytes = recordBytes.slice();
    const view = new DataView(bytes.buffer);
    expected.forEach((value, i) => view.setFloat32(dst + 4 * i, value, true));
    runTilePosition(dst, src, flags, -1, 3, -4);
    assert.deepEqual(recordBytes, bytes, tilePositionName);
  }
  const before = recordBytes.slice();
  for (const [d, s] of [[-1, src], [dst + 1, src], [dst, -1],
    [dst, recordBytes.length - tilePositionSize + 1]]) {
    assert.throws(() => runTilePosition(d, s, 8, 1, 3, -4), WebAssembly.RuntimeError, tilePositionName);
    assert.deepEqual(recordBytes, before, tilePositionName);
  }
}

const tileRenderRecordSize = 312;
const tileRenderBase = wasmExports[tileRenderBufferName]();
const tileRenderBytes = new Uint8Array(wasmExports.memory.buffer, tileRenderBase, 336);
const tileRenderView = new DataView(tileRenderBytes.buffer, tileRenderBase, tileRenderBytes.length);
const runTileRenderRecord = (dst, src, flags, metadataItem, active, dx, dy) =>
  wasmExports[tileRenderRecordName](tileRenderBase + dst, tileRenderBase + src,
    flags, metadataItem, active, dx, dy);
const writeTileRenderRecord = (src, item, mode, flip) => {
  tileRenderBytes.fill(0xa5);
  tileRenderFields.forEach((offset, i) =>
    tileRenderView.setFloat32(src + offset, tilePositionInputs[i], true));
  tileRenderView.setInt32(src + 96, item, true);
  tileRenderView.setUint8(src + 132, flip);
  tileRenderView.setUint8(src + 277, mode);
};
{
  const src = 1;
  const dst = tileRenderBytes.length - 8;
  // Kasus terarah: mode berubah dua arah, ID katalog tertimpa, dan skala dibaca ulang.
  for (const [out, mode, flags, enableAnchor, result] of [
    [dst, 1, 8, false, [14.5, 34]],
    [src + 277, 1, 0, false, [10, 16]],
    [src + 277, 0, 0, true, [14.5, 42]],
    [src + 96, 1, 0, false, [17.5, 46]],
    [src + 304, 0, 8, false, [10, -496]],
    [src + 304, 1, 8, false, [32, -1302]],
  ]) {
    writeTileRenderRecord(src, 42, mode, 255);
    if (enableAnchor) {
      tileRenderView.setUint32(src + 56, 1, true);
      tileRenderView.setUint32(src + 88, 0, true);
    }
    const bytes = tileRenderBytes.slice();
    const view = new DataView(bytes.buffer);
    result.forEach((value, i) => view.setFloat32(out + 4 * i, value, true));
    runTileRenderRecord(out, src, flags, 42, 1, 3, -4);
    assert.deepEqual(tileRenderBytes, bytes, `${tileRenderRecordName}: out=${out}, mode=${mode}`);
  }
  const before = tileRenderBytes.slice();
  for (const [out, record] of [[-1, src], [dst + 1, src], [dst, -1],
    [dst, tileRenderBytes.length - tileRenderRecordSize + 1],
    [0xffffffff - tileRenderBase, src], [dst, 0xffffffff - tileRenderBase]]) {
    assert.throws(() => runTileRenderRecord(out, record, 8, 42, 1, 3, -4),
      WebAssembly.RuntimeError, tileRenderRecordName);
    assert.deepEqual(tileRenderBytes, before, tileRenderRecordName);
  }
}

const tileCatalogStride = 332;
const tileCatalogCapacity = wasmExports[tileCatalogCapacityName]();
const tileCatalogBase = wasmExports[tileCatalogBufferName]();
const tileCatalogCount = 653;
assert.ok(tileCatalogCapacity >= tileCatalogCount);
const tileCatalogBytes = new Uint8Array(wasmExports.memory.buffer, tileCatalogBase,
  tileCatalogCount * tileCatalogStride);
const tileCatalogView = new DataView(tileCatalogBytes.buffer, tileCatalogBase, tileCatalogBytes.length);
// Entri layout dan jangkar berbagi tabel, tetapi memakai ID dan kolom berbeda.
for (const [id, flags, active, dx, dy] of [
  [0, 8, 1, -5, 7], [7, 4, 0, 80, 90], [41, 8, 2, 100, 200],
  [42, 0, 1, 3, -4], [43, 255, 1, -11, 9], [652, 8, 1, 1000, -2000],
]) {
  const entry = id * tileCatalogStride;
  tileCatalogView.setUint8(entry + 164, flags);
  tileCatalogView.setUint8(entry + 320, active);
  tileCatalogView.setInt32(entry + 324, dx, true);
  tileCatalogView.setInt32(entry + 328, dy, true);
}
const runTileCatalogPosition = (dst, src, layout, count = tileCatalogCount) =>
  wasmExports[tileCatalogPositionName](tileRenderBase + dst, tileRenderBase + src, layout, count);
{
  const src = 1;
  const dst = tileRenderBytes.length - 8;
  const catalogBefore = tileCatalogBytes.slice();
  for (const [out, item, layout, count, rewrittenItem, position] of [
    [dst, 42, 0, 653, null, [14.5, 34]],
    [dst, 43, 7, 653, null, [28.5, 55]],
    [dst, 41, 43, 653, null, [17.5, 38]],
    [dst, 652, 652, 653, null, [23.5, 38]],
    [dst, 43, 43, 43, null, [17.5, 46]],
    [dst, 0, 0, 0, null, [17.5, 46]],
    [src + 96, 42, 0, 653, 43, [28.5, 47]],
  ]) {
    writeTileRenderRecord(src, item, 1, 255);
    if (rewrittenItem !== null) {
      tileRenderView.setUint32(src + 56, rewrittenItem, true);
      tileRenderView.setUint32(src + 88, 0, true);
    }
    const bytes = tileRenderBytes.slice();
    const view = new DataView(bytes.buffer);
    position.forEach((value, i) => view.setFloat32(out + 4 * i, value, true));
    runTileCatalogPosition(out, src, layout, count);
    assert.deepEqual(tileRenderBytes, bytes, `${tileCatalogPositionName}: item=${item}, layout=${layout}`);
  }
  const before = tileRenderBytes.slice();
  for (const [out, record, count] of [[-1, src, 0], [dst + 1, src, 0],
    [dst, -1, 0], [dst, tileRenderBytes.length - tileRenderRecordSize + 1, 0],
    [dst, src, tileCatalogCapacity + 1], [dst, src, -1],
    [tileCatalogBase - tileRenderBase, src, 0], [dst, tileCatalogBase - tileRenderBase, 0]]) {
    assert.throws(() => runTileCatalogPosition(out, record, 0, count), WebAssembly.RuntimeError);
    assert.deepEqual(tileRenderBytes, before, tileCatalogPositionName);
  }
  assert.deepEqual(tileCatalogBytes, catalogBefore, tileCatalogPositionName);
}

const runRectRecord = (name, dst, src) => wasmExports[name](recordBase + dst, recordBase + src);
for (const { name, srcSize, slots } of rectRecordCases) {
  recordBytes.fill(0xa5);
  const src = 1;
  const dst = recordBytes.length - 16;
  [-0, -5, 7, -2].slice(0, slots.length).forEach((value, i) => {
    recordView.setFloat32(src + slots[i], value, true);
  });
  const before = recordBytes.slice();
  runRectRecord(name, dst, src);
  assert.deepEqual([0, 4, 8, 12].map((i) => recordView.getFloat32(dst + i, true)),
    slots.length === 2 ? [-0, -5, 16, 11] : [-0, -5, 7, -7], name);
  assert.deepEqual(recordBytes.subarray(0, dst), before.subarray(0, dst), name);
  const after = recordBytes.slice();
  for (const [d, s] of [[dst + 1, src], [dst, recordBytes.length - srcSize + 1], [-1, src], [dst, -1]]) {
    assert.throws(() => runRectRecord(name, d, s), WebAssembly.RuntimeError, name);
  }
  assert.deepEqual(recordBytes, after, `${name}: alamat tidak valid mengubah area kerja`);
}

const runLayout = (engine, base, name, dst, ...args) => {
  if (name === layoutAnchor) args[0] += base;
  engine[name](base + dst, ...args);
};
const runRustLayout = (name, ...args) => runLayout(wasmExports, translationBase, name, ...args);
const putIntBounds = (dst, bounds) => {
  bounds.forEach((value, i) => translationMemory.setInt32(dst + 4 * i, value, true));
};
const integerBounds = [1, 2, 7, 8];
const anchorExpected = [[0, 0], [4, 6], [4, 12], [8, 0], [0, 12], [4, 0], [0, 6], [8, 12], [8, 6]];
setFloats(17, [8, 12]);
for (const [mode, expected] of anchorExpected.entries()) {
  runRustLayout(layoutAnchor, 1, 17, mode);
  assert.deepEqual([1, 5].map((i) => translationMemory.getFloat32(i, true)), expected);
}
for (const [name, expected] of [[layoutExpand, [-2, 4, 10, 6]], [layoutTranslate, [4, 0, 10, 6]]]) {
  putIntBounds(1, integerBounds);
  runRustLayout(name, 1, 3, -2);
  assert.deepEqual([1, 5, 9, 13].map((i) => translationMemory.getInt32(i, true)), expected);
}
const beforeInvalidLayoutCalls = rectBytes.slice();
for (const [name, args] of [
  [layoutAnchor, [-1, 0, 1]], [layoutAnchor, [25, 0, 1]], [layoutAnchor, [0, 25, 1]],
  [layoutExpand, [17, 1, 1]], [layoutTranslate, [-1, 1, 1]],
]) {
  assert.throws(() => runRustLayout(name, ...args), WebAssembly.RuntimeError, name);
}
assert.deepEqual(rectBytes, beforeInvalidLayoutCalls, "alamat tata letak tidak valid mengubah area kerja");

const matrixBase = wasmExports.geom_mat4_buffer();
const matrixBytes = new Uint8Array(wasmExports.memory.buffer, matrixBase, 128);
const matrixView = new DataView(matrixBytes.buffer, matrixBase, matrixBytes.length);
const putMatrixFloats = (offset, values) => {
  values.forEach((value, i) => matrixView.setFloat32(offset + i * 4, value, true));
};
const readMatrixFloats = (offset, slots) =>
  Array.from({ length: slots }, (_, i) => matrixView.getFloat32(offset + i * 4, true));
const matZero = "geom_mat4_zero";
const matTranslate = "geom_mat4_translation_2d";
const matMultiply = "geom_mat4_multiply";
const matMultiplyInPlace = "geom_mat4_multiply_in_place";
const matProject = "geom_mat4_project_point";
const matrixFunctions = [[1418, matZero], [2168, matTranslate], [1708, matMultiply], [3179, matProject]];
const runMatrix = (name, args) => {
  const pointerCount = name === matProject ? 3 : name === matMultiply || name === matMultiplyInPlace ? 2 : 1;
  wasmExports[name](...args.map((arg, i) => i < pointerCount ? matrixBase + arg : arg));
};
const identity = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];
const projectCases = [
  [2, [3, 2, 3]],
  [0, [6, 4, 6]],
  [-0, [6, 4, 6]],
  [-2, [-3, -2, -3]],
  [Infinity, [0, 0, 0]],
  [NaN, [NaN, NaN, NaN]],
];
const setProjectionCase = (w) => {
  putMatrixFloats(1, identity);
  putMatrixFloats(49, [4, 5, 0, w]);
  putMatrixFloats(65, [2, -1, 6]);
  if (Object.is(w, -0)) {
    // Tiga produk -0 membuat w tetap -0, bukan +0.
    [13, 29, 45].forEach((offset, i) => matrixView.setFloat32(offset, i === 1 ? 0 : -0, true));
  }
};

matrixBytes.fill(0xa5);
runMatrix(matZero, [1]);
assert.deepEqual(readMatrixFloats(1, 16), Array(16).fill(0));
assert.equal(matrixBytes[0], 0xa5);
assert.equal(matrixBytes[65], 0xa5);
runMatrix(matTranslate, [1, -0, 5]);
assert.deepEqual(readMatrixFloats(1, 16), identity.with(12, -0).with(13, 5));
putMatrixFloats(0, identity.with(0, 2).with(5, 3));
runMatrix(matTranslate, [64, 5, -7]);
runMatrix(matMultiply, [0, 64]);
assert.deepEqual(readMatrixFloats(0, 16), identity.with(0, 2).with(5, 3).with(12, 10).with(13, -21));
// Perkalian di tempat memberi hasil sama, termasuk saat alias total `a = a × a`.
putMatrixFloats(0, identity.with(0, 2).with(5, 3));
putMatrixFloats(64, identity.with(12, 5).with(13, -7));
runMatrix(matMultiplyInPlace, [0, 64]);
assert.deepEqual(readMatrixFloats(0, 16), identity.with(0, 2).with(5, 3).with(12, 10).with(13, -21));
putMatrixFloats(0, identity.with(0, 3).with(12, 2));
runMatrix(matMultiplyInPlace, [0, 0]);
assert.deepEqual(readMatrixFloats(0, 16), identity.with(0, 9).with(12, 8));
for (const [w, expected] of projectCases) {
  setProjectionCase(w);
  runMatrix(matProject, [79, 1, 65]);
  assert.deepEqual(readMatrixFloats(79, 3), expected);
}
const beforeInvalidMatrixCalls = matrixBytes.slice();
for (const [name, args] of [
  [matZero, [-1]], [matZero, [65]], [matTranslate, [65, 1, 2]],
  [matMultiply, [65, 0]], [matMultiply, [0, 65]],
  [matMultiplyInPlace, [65, 0]], [matMultiplyInPlace, [0, 65]],
  [matProject, [117, 0, 0]], [matProject, [0, 65, 0]], [matProject, [0, 0, 117]],
]) {
  assert.throws(() => runMatrix(name, args), WebAssembly.RuntimeError, name);
}
assert.deepEqual(matrixBytes, beforeInvalidMatrixCalls, "alamat matriks tidak valid mengubah area kerja");

// Kasus yang membedakan jalur x=1 dari saturasi atan2f biasa.
assert.equal(wasmExports.geom_atan2f(Infinity, 1), Math.fround(1.570796251296997));
assert.equal(wasmExports.geom_atan2f(Infinity, 2), Math.fround(Math.PI / 2));
assert.equal(wasmExports.geom_atan2f(-0, Infinity), -0);
assert.equal(wasmExports.geom_vec2_angle_degrees(3, 4, 3, 2), 90);
assert.equal(wasmExports.geom_vec2_angle_degrees(1, -0, 0, 0), -0);
assert.equal(wasmExports.geom_acosf(1), 0);
// Konstanta pi WAT adalah 0x1.921fb4p+1 (0x40490fda), satu ULP di bawah pi f32.
assert.equal(wasmExports.geom_acosf(-1), 3.141592502593994140625);
assert.equal(wasmExports.geom_acosf(0), 1.5707962512969970703125);
assert.equal(wasmExports.geom_acosf(-0), 1.5707962512969970703125);
assert.ok(Number.isNaN(wasmExports.geom_acosf(2)), "acosf di luar [-1, 1] harus NaN");
assert.ok(Number.isNaN(wasmExports.geom_acosf(NaN)));

// WAT 390/393: move_towards dan move_towards_angle.
assert.equal(wasmExports.geom_move_towards(10, 0, 3), 7);
assert.equal(wasmExports.geom_move_towards(0, 10, 3), 3);
assert.equal(wasmExports.geom_move_towards(10, 12, 3), 12);
assert.equal(wasmExports.geom_move_towards(100, 0, 5), 95);
assert.equal(wasmExports.geom_move_towards(0, 100, 5), 5);
assert.equal(wasmExports.geom_move_towards_angle(350, 10, 30), 20);
assert.equal(wasmExports.geom_move_towards_angle(10, 350, 30), 340);
assert.equal(wasmExports.geom_move_towards_angle(10, 50, 30), 40);
assert.equal(wasmExports.geom_move_towards_angle(50, 10, 30), 20);
assert.equal(wasmExports.geom_move_towards_angle(0, 200, 30), 330);
assert.equal(wasmExports.geom_move_towards_angle(200, 0, 30), 230);
assert.equal(wasmExports.geom_move_towards_angle(300, 10, 10), 310);
assert.equal(wasmExports.geom_move_towards_angle(10, 300, 10), 0);
assert.equal(wasmExports.geom_move_towards_angle(359, 1, 5), 4);

// WAT 5631: skala item. Argumen: (kind, count).
assert.equal(wasmExports.geom_item_scale(0, 0), 1);
assert.equal(wasmExports.geom_item_scale(0, 5), 1);
assert.equal(wasmExports.geom_item_scale(0, 20), 1);
assert.equal(wasmExports.geom_item_scale(20, 0), 1);
assert.ok(Math.abs(wasmExports.geom_item_scale(20, 5) - 0.02499999850988388) < 1e-9);
assert.equal(wasmExports.geom_item_scale(20, -3), 1);
assert.equal(wasmExports.geom_item_scale(7, 3), 1);

// WAT 1324: skala resolusi tinggi.
assert.equal(wasmExports.geom_scale_high_res(1, 480, 480), 1);
assert.equal(wasmExports.geom_scale_high_res(-3, 480, 480), -3);
assert.equal(wasmExports.geom_scale_high_res(1, 481, 480), 2.028125047683716);
assert.equal(wasmExports.geom_scale_high_res(320, 800, 600), 649);
assert.equal(wasmExports.geom_scale_high_res(0.5, 320, 240), 0.5);
assert.equal(wasmExports.geom_scale_high_res(1, 480, 481), 2.028125047683716);

// WAT 6069: flag -> skala.
assert.equal(wasmExports.geom_flag_to_scale(8), 0);
assert.equal(wasmExports.geom_flag_to_scale(7), 1);
assert.equal(wasmExports.geom_flag_to_scale(0), 1);

// WAT 707: uji keanggotaan ID item/tile khusus.
for (const id of [2216, 6298, 6966, 7100, 8898, 8900, 8902, 8904, 10066, 10236, 11168, 12890, 13058, 13264]) {
  assert.equal(wasmExports.geom_is_special_tile_id(id), 1, `anggota ${id}`);
}
for (const id of [8899, 8901, 8906, 8908, 0, -5, 10065, 12889]) {
  assert.equal(wasmExports.geom_is_special_tile_id(id), 0, `bukan anggota ${id}`);
}

// WAT 4792/5443/5437/5584/5971: pembantu integer kecil.
assert.equal(wasmExports.geom_lcg_rand_range(0, 1000), 38);
assert.equal(wasmExports.geom_lcg_rand_range(1, 1000), 41);
assert.equal(wasmExports.geom_lcg_rand_range(12345, 1000), 584);
assert.equal(wasmExports.geom_lcg_rand_range(-7, 1000), 15);
assert.equal(wasmExports.geom_lcg_rand_range(0, 7), 3);
assert.equal(wasmExports.geom_lcg_rand_range(1, 7), 6);
assert.equal(wasmExports.geom_is_even(0), 1);
assert.equal(wasmExports.geom_is_even(1), 0);
assert.equal(wasmExports.geom_is_even(-1), 0);
assert.equal(wasmExports.geom_is_power_of_two_or_zero(0), 1);
assert.equal(wasmExports.geom_is_power_of_two_or_zero(8), 1);
assert.equal(wasmExports.geom_is_power_of_two_or_zero(12), 0);
assert.equal(wasmExports.geom_scale_index_16(0), 334048);
assert.equal(wasmExports.geom_scale_index_16(5), 334128);
assert.equal(wasmExports.geom_grid_row_offset(0, 0), 580);
assert.equal(wasmExports.geom_grid_row_offset(1, 2), 1181);
assert.equal(wasmExports.geom_grid_row_offset(3, 5), 2083);
assert.equal(wasmExports.geom_grid_row_offset_2248(0, 0), 2248);
assert.equal(wasmExports.geom_grid_row_offset_2248(1, 2), 2849);
assert.equal(wasmExports.geom_grid_row_offset_2248(3, 5), 3751);
assert.equal(wasmExports.geom_non_negative_or(1, 2), 1);
assert.equal(wasmExports.geom_non_negative_or(-3, 9), 9);
assert.equal(wasmExports.geom_non_negative_or(0, -1), 0);
assert.equal(wasmExports.geom_select_small_byte(5, 200), 5);
assert.equal(wasmExports.geom_select_small_byte(-1, 100), 100);
assert.equal(wasmExports.geom_ascii_to_upper(97), 65);
assert.equal(wasmExports.geom_ascii_to_upper(95), 95);
assert.equal(wasmExports.geom_ascii_to_upper(123), 123);
assert.equal(wasmExports.geom_ascii_to_upper_masked(97), 65);
assert.equal(wasmExports.geom_ascii_to_upper_masked(95), 95);
assert.equal(wasmExports.geom_ascii_to_lower(65), 97);
assert.equal(wasmExports.geom_ascii_to_lower(91), 91);
assert.equal(wasmExports.geom_ascii_to_lower_masked(65), 97);
assert.equal(wasmExports.geom_ascii_to_lower_masked(91), 91);
assert.equal(wasmExports.geom_unsigned_span_min(3, 10, 7), 7);
assert.equal(wasmExports.geom_unsigned_span_min(10, 3, 7), 7);
assert.equal(wasmExports.geom_unsigned_span_min(5, 5, 2), 0);
assert.equal(wasmExports.geom_swap_low_bytes(1), 256);
assert.equal(wasmExports.geom_swap_low_bytes(0x1234), 0x3412);
assert.equal(wasmExports.geom_rotate_xor_mask(1) >>> 0, 16777216);
assert.equal(wasmExports.geom_rotate_xor_mask(0x12345678) >>> 0, 2018915346);
assert.equal(wasmExports.geom_rotate_xor_mask(-1) >>> 0, 4294967295);

// WAT 6162: selisih field record 24 byte ditulis ke area kerja.
{
  const base = wasmExports.geom_rect_translate_buffer();
  const view = new DataView(wasmExports.memory.buffer, base, 32);
  const out = 4;
  const rec = 8;
  // rec[2..5] = [rec12, rec16, rec20, rec24] menurut WAT; rec[0..1] tak dipakai.
  for (const [fields, want] of [
    [[10, 20, 1, 2], [-18, -9]],
    [[0, 0, 0, 0], [0, 0]],
    [[300, 400, 100, 200], [-200, -200]],
  ]) {
    fields.forEach((v, i) => view.setFloat32(rec + 8 + i * 4, v, true));
    wasmExports.geom_rect_corner_delta(base + out, base + rec);
    assert.deepEqual(
      [view.getFloat32(out, true), view.getFloat32(out + 4, true)],
      want,
      `rect_corner_delta(${fields})`,
    );
  }
}

// WAT 362: LCG state di memori linear; cocokkan deret referensi harness.
{
  const statePtr = 0x1000;
  const view = new DataView(wasmExports.memory.buffer);
  view.setBigInt64(statePtr, 0n, true);
  const want = [0, 0.345000505, 0.75270921, 0.795745254, 0.777392447];
  for (const expected of want) {
    const got = wasmExports.geom_lerp_random(0, 1, statePtr);
    assert.ok(
      Math.abs(got - expected) < 1e-7,
      `lerp_random seed 0: ${got} != ${expected}`,
    );
  }
}

const colorBase = wasmExports.color_hsv_buffer();
const colorBytes = new Uint8Array(wasmExports.memory.buffer, colorBase, 16);
const colorView = new DataView(colorBytes.buffer, colorBase, colorBytes.length);
const runHsv = (args, offsets) =>
  wasmExports.color_hsv_to_rgb(...args, ...offsets.map((offset) => colorBase + offset));

colorBytes.fill(0xa5);
runHsv([1 / 3, 1, 1], [1, 5, 9]);
assert.deepEqual([1, 5, 9].map((offset) => colorView.getFloat32(offset, true)), [0, 1, 0]);
assert.deepEqual([colorBytes[0], ...colorBytes.slice(13)], Array(4).fill(0xa5));
// Urutan penyimpanan dapat diamati saat ketiga alamat beralias.
runHsv([0, 1, 1], [1, 1, 1]);
assert.equal(colorView.getFloat32(1, true), 0);
runHsv([NaN, -0, 1], [0, 1, 2]);
assert.deepEqual([...colorBytes.slice(0, 6)], [0, 0, 128, 63, 63, 63]);
const beforeInvalidColorCalls = colorBytes.slice();
for (const offsets of [[-1, 4, 8], [0, 13, 8], [0, 4, 13]]) {
  assert.throws(() => runHsv([0, 1, 1], offsets), WebAssembly.RuntimeError);
  assert.deepEqual(colorBytes, beforeInvalidColorCalls);
}
assert.equal(wasmExports.color_pack_rgba(0.5, 0.25, 0.75, 1) >>> 0, 0xffbf4080);
assert.equal(wasmExports.color_pack_rgba(NaN, Infinity, -1, -Infinity), 0xff00);
assert.equal(wasmExports.color_blend_opaque(0x12345678, 0xfeabcdef) >>> 0, 0xff345678);
assert.equal(wasmExports.color_blend_opaque(0x12345678, 0xffabcdef) >>> 0, 0xffabcdef);
assert.equal(wasmExports.color_pack_rgba_scaled(0, 0, 0, 1, 0.5) >>> 0, 0x80000000);
assert.equal(wasmExports.color_scale_packed_alpha(0xff123456, 0.5), 0x7f123456);
assert.equal(wasmExports.color_scale_packed_alpha(0xff123456, NaN), 0x123456);
assert.equal(wasmExports.color_pack_palette_color(0, 0, 0, 1, 0.5, 0.5), 0x40000000);
// WAT 895: interpolasi per kanal warna packed.
assert.equal(wasmExports.color_lerp_packed_color(0x00000000, 0xffffffff, 0.5) >>> 0, 0x7f7f7f7f);
assert.equal(wasmExports.color_lerp_packed_color(0xff0000ff, 0x00ff0000, 0.25) >>> 0, 0xbf3f00bf);
assert.equal(wasmExports.color_lerp_packed_color(0x11223344, 0x55667788, 1) >>> 0, 0x55667788);
assert.equal(wasmExports.color_lerp_packed_color(0x11223344, 0x55667788, 0) >>> 0, 0x11223344);
assert.equal(wasmExports.color_lerp_packed_color(0x00000000, 0xffffffff, 2) >>> 0, 0xfffffffe);
assert.equal(wasmExports.color_lerp_packed_color(0x00000000, 0xffffffff, -1) >>> 0, 0x00000001);
// WAT 424: gabung warna dengan mask terbalik.
assert.equal(wasmExports.color_blend_inverted_mask(0xffffffff, 0x0f0f0f0f, 0.5) >>> 0, 0x0f0f0f07);
assert.equal(wasmExports.color_blend_inverted_mask(0xffffffff, 0xffffffff, 0.5) >>> 0, 0xffffff7f);
assert.equal(wasmExports.color_blend_inverted_mask(0xffffffff, 0xffffffff, 1) >>> 0, 0xffffffff);
assert.equal(wasmExports.color_blend_inverted_mask(0x12345678, 0x87654321, 0.5) >>> 0, 0);
assert.equal(wasmExports.color_blend_inverted_mask(0x80ff80ff, 0, 1) >>> 0, 0);
assert.equal(wasmExports.color_blend_inverted_mask(0x80ff80ff, 0, 0.25) >>> 0, 0);

for (const [, name, , divisor] of quantizationFunctions) {
  const run = wasmExports[name];
  assert.equal(run(0.75, 10), Math.fround(7 / divisor), name);
  assert.equal(run(-0.75, 10), Math.fround(-7 / divisor), name);
  assert.equal(run(0.75, -10), Math.fround(-7 / divisor), name);
  assert.equal(run(-0.25, 1), 0, name);
  assert.equal(run(NaN, 10), 0, name);
  assert.equal(run(Infinity, 0), 0, name);
  assert.equal(run(Infinity, 1), Math.fround(0x80000000 / divisor), name);
  assert.equal(run(-Infinity, 1), Math.fround(-0x80000000 / divisor), name);
}

// Opsional: node scripts/verify-wasm.mjs --original-wat ../decompiled/regrowtopia.wat
// Kompilasi hanya fungsi geometri/warna terpilih dan 64 byte tabel trigonometrinya.
if (process.argv[2] === "--original-wat") {
  assert.ok(process.argv[3], "jalur WAT asli diperlukan");
  const originalWat = readFileSync(process.argv[3], "utf8");
  await verifySurfaceWat(originalWat, wasmExports);
  // Exercise the Rust flush API without adding test exports to the release WASM.
  execFileSync("cargo", ["test", "--locked", "--lib",
    "sprite::flush_diff::wat_470_mode_0_trace_matches_rust", "--",
    "--exact", "--ignored", "--nocapture"], {
    env: { ...process.env, REGROWTOPIA_ORIGINAL_WAT: process.argv[3] },
    stdio: "inherit",
  });
  const fn = (id, name) => {
    const pattern = new RegExp(`^  \\(func \\(;${id};\\) \\(type \\d+\\)([\\s\\S]*?)(?=^  \\S)`, "m");
    const match = originalWat.match(pattern);
    assert.ok(match, `fungsi WAT ${id} tidak ditemukan`);
    const body = match[1].replace(/\bcall (538|820|822|857|1418|1725|2656|2666|2667|3239)\b/g, "call $f$1");
    return `(func $f${id}${name ? ` (export "${name}")` : ""}${body}`;
  };
  // Jalankan blok UV WAT 455 apa adanya, tanpa cabang render sebelum/sesudahnya.
  // Pemetaan lokal mengikuti fungsi asli: 0=rekaman, 12=dst, 3/4=sel,
  // 10/11=flip, 13=inset, 14=dst-112; ukuran sel ada pada offset 96/100.
  const atlasBlock = /local\.get 14\s+i32\.const 112\s+i32\.add\s+local\.tee 12\s+local\.get 0\s+f32\.load offset=96[\s\S]*?local\.get 20\s+f32\.store offset=4\s+end(?=\s+local\.get 18\s+local\.set 19)/
    .exec(fn(spriteAtlasId));
  assert.ok(atlasBlock, `blok UV WAT ${spriteAtlasId} tidak ditemukan`);
  const spriteAtlasReference = `(func (export "${spriteAtlasName}")
    (param i32 f32 f32 i32 i32 i32 i32 i32)
    (local f32 i32 i32 i32 i32 i32 i32 i32 f32 f32 f32 f32 f32 f32)
    local.get 0 i32.const 112 i32.sub local.set 14
    local.get 5 local.set 13
    local.get 6 local.set 10
    local.get 7 local.set 11
    i32.const 1024 local.set 0
    local.get 0 local.get 1 f32.store offset=96
    local.get 0 local.get 2 f32.store offset=100
    ${atlasBlock[0]})`;
  const slice = (body, pattern, label) => {
    const match = pattern.exec(body);
    assert.ok(match, `irisan WAT ${label} tidak ditemukan`);
    return match[0];
  };
  // Sambungkan irisan jalur langsung 455 ke irisan simpul 1217. Diagnostik
  // jangkar tak dikenal diganti trap; jalur cepat dan dispatch lain tidak dimuat.
  const sprite455 = fn(spriteAtlasId);
  const quadBlock = slice(sprite455,
    /local\.get 14\s+i32\.const 112\s+i32\.add\s+local\.tee 12[\s\S]*?call 1217\s+br 1 \(;@1;\)\s+end/,
    "455: atlas → batch").replace(
    /global\.get 10\s+local\.tee 3[\s\S]*?call 365\s+unreachable/, "unreachable",
  ).replace("call 1217", "call $quadBatch");
  const batch1217 = fn(1217);
  // Jalankan kedua gerbang dan blok snap asli; konteks render dan dimensinya
  // diisi secara sintetis. Culling dan pengelolaan batch bukan bagian kernel.
  const screenSnap = slice(batch1217,
    /block  ;; label = @2\s+call 363\s+i32\.load8_u offset=1796[\s\S]*?local\.set 17\s+end/,
    "1217: penjajaran kisi layar")
    .replace("call 363", "call $renderContext")
    .replace("call 1245", "call $f1245");
  // Jalankan instruksi posisi asli. Wrapper trig memakai fungsi WAT asli
  // untuk sudut derajat, atau koefisien fixture untuk uji ABI sebelumnya.
  const rotationBlock = slice(batch1217,
    /local\.get 2\s+f32\.load offset=8\s+local\.set 14[\s\S]*?\bend(?=\s+local\.set 18\s+local\.get 7\s+local\.get 17\s+f32\.store offset=64)/,
    "1217: cabang rotasi")
    .replace("call 386", "call $rotationCos")
    .replace("call 382", "call $rotationSin");
  const xyStores = slice(batch1217,
    /local\.set 18\s+local\.get 7\s+local\.get 17\s+f32\.store offset=64[\s\S]*?local\.get 18\s+f32\.store\b(?! offset)/,
    "1217: posisi simpul");
  const uvStores = slice(batch1217,
    /local\.get 3\s+f32\.load offset=4\s+local\.set 17[\s\S]*?f32\.store offset=12(?=\s+local\.get 11\s+i32\.load offset=20)/,
    "1217: UV simpul");
  const spriteQuadReference = `(func (export "${spriteQuadName}")
    (param i32 f32 f32 i32 i32 i32 i32 i32 f32 i32 i32 i32 i32 i32)
    (local i32 i32 f32 f32 f32 f32 f32 f32)
    i32.const 2048 local.set 14
    block
      local.get 5 f32.load local.tee 16 f32.const 0 f32.eq
      local.get 5 f32.load offset=4 local.tee 17 f32.const 0 f32.eq
      i32.and br_if 0
      local.get 12 local.set 15
      ${quadBlock}
      unreachable
    end)
  (func $renderContext (result i32) i32.const 8192)
  (func $rotationSin (param f32) (result f32)
    i32.const 1224 i32.load
    if (result f32) local.get 0 call $f382 else i32.const 1216 f32.load end)
  (func $rotationCos (param f32) (result f32)
    i32.const 1224 i32.load
    if (result f32) local.get 0 call $f386 else i32.const 1220 f32.load end)
  (func $quadBatch (param i32 i32 i32 i32 i32 f32 i32)
    (local i32 i32 i32 i32 i32 i32 i32 f32 f32 f32 f32 f32 f32 f32 f32 f32 f32 f32 f32 f64)
    i32.const 6144 local.set 7
    call $renderContext local.set 11
    local.get 2 f32.load offset=4 local.set 15
    local.get 2 f32.load offset=12 local.set 17
    ${screenSnap}
    local.get 0 local.set 7
    ${rotationBlock}
    ${xyStores}
    ${uvStores})`;
  // Jalankan WAT 1981 utuh dengan dispatch virtual 4789 atau batch 1217.
  // Kait GPU mencatat atribut dan RGBA sebelum draw; satu entri batch sintetis
  // cocok dengan tekstur uji, sehingga alokasi/flush tidak dijalankan.
  const link = (id, refs, name) => fn(id, name).replace(/\bcall (\d+)\b/g, (_, callee) => {
    assert.ok(refs[callee], `dependensi WAT ${id} → ${callee} belum ditangani`);
    return `call $${refs[callee]}`;
  });
  const fastReference = [
    link(1981, { 775: "f775", 1503: "f1503", 1831: "f1831", 1217: "f1217" }, fastQuadName),
    link(1831, { 475: "discard2" }),
    link(4789, { 363: "renderContext", 1245: "f1245", 1980: "f1980", 1503: "f1503",
      579: "captureAttribute", 845: "captureDraw", 691: "captureColor", 528: "discard1",
      745: "discard2", 744: "discard0" }),
    link(1980, { 632: "discard0", 470: "discard2", 36: "discard2", 1107: "discardRotation", 2786: "f2786" })
      .replace("call_indirect (type 0)", "call_indirect (type $loadTexture)"),
    link(2786, { 548: "discard1", 745: "discard2", 691: "captureColor" }),
    link(1217, { 632: "discard0", 1246: "batchContext", 363: "renderContext", 1245: "f1245",
      1062: "unexpectedGrowth", 386: "f386", 382: "f382", 1162: "captureBatch" }),
    `(type $loadTexture (func (param i32)))
     (type $fastDispatch (func (param i32 i32 i32 i32 f32 i32)))
     (table 3 funcref)
     (elem (i32.const 0) $f4789 $discard1 $captureFastVirtual)
     (func $discard0)
     (func $discard1 (param i32))
     (func $discard2 (param i32 i32))
     (func $discardRotation (param f32 i32))
     (func $unexpectedGrowth (param i32) unreachable)
     (func $batchContext (param i32) (result i32) i32.const 8192)
     (func $captureAttribute (param i32 i32 i32 i32 i32)
       i32.const 5100 local.get 0 i32.const 5 i32.shl i32.add
       local.get 4 i32.const 32 memory.copy)
     (func $captureDraw (param i32 i32 i32)
       local.get 0 i32.const 6 i32.ne
       local.get 1 i32.or
       local.get 2 i32.const 4 i32.ne i32.or
       if unreachable end
       i32.const 5180 i32.const 1 i32.store)
     (func $captureColor (param i32 i32 i32 i32)
       ;; 4789 juga mereset warna sesudah draw. Rekam hanya sebelum draw.
       i32.const 5180 i32.load i32.eqz if
         i32.const 5164 local.get 0 i32.store
         i32.const 5168 local.get 1 i32.store
         i32.const 5172 local.get 2 i32.store
         i32.const 5176 local.get 3 i32.store
         i32.const 5184 i32.const 1 i32.store
       end)
     (func $captureBatch (param i32 i32 i32 i32)
       i32.const 5000 local.get 2 i32.const 80 memory.copy
       i32.const 5180 i32.const 1 i32.store)`,
  ];
  fastReference[0] = fastReference[0].replace("call_indirect (type 21)", "call_indirect (type $fastDispatch)");
  // Jalankan WAT 455 utuh. Kait menangkap batas persis di titik dispatch
  // virtual, atau meneruskan jalur yang didukung ke WAT 1981 dan 1217 asli.
  const dispatchReference = [
    link(455, { 1981: "dispatchFast", 1217: "dispatchBatch", 2: "captureDiagnostic",
      8: "diagnosticResult", 365: "discard1" }, dispatchName)
      .replace("global.get 10", "global.get $diagnosticFlag")
      .replace("call_indirect (type 21)", "call $captureAtlasVirtual"),
    `(global $diagnosticFlag i32 (i32.const 4900))
     (func $captureDiagnostic (param i32 i32 i32)
       i32.const 4900 i32.const 1 i32.store
       i32.const 5192 i32.const 7 i32.store)
     (func $diagnosticResult (param i32) (result i32) i32.const 0)
     (func $captureFastVirtual (param i32 i32 i32 i32 f32 i32)
       i32.const 5192 i32.const 5 i32.store)
     (func $captureAtlasVirtual (param i32 i32 i32 i32 f32 i32 i32)
       i32.const 5000 local.get 1 i32.const 16 memory.copy
       i32.const 5016 local.get 2 i32.const 16 memory.copy
       i32.const 5192 i32.const 6 i32.store)
     (func $selectBatchGate (param i32)
       local.get 0 if
         i32.const 8233 local.get 0 i32.load8_u offset=41 i32.store8
       end)
     (func $dispatchFast (param i32 f32 f32 i32 i32 i32 f32 i32 i32)
       i32.const 5192 i32.const 1 i32.store
       local.get 8 call $selectBatchGate
       local.get 0 local.get 1 local.get 2 local.get 3 local.get 4
       local.get 5 local.get 6 local.get 7 local.get 8 call $f1981)
     (func $dispatchBatch (param i32 i32 i32 i32 i32 f32 i32)
       i32.const 5192 i32.const 4 i32.store
       local.get 0 call $selectBatchGate
       local.get 0 local.get 1 local.get 2 local.get 3 local.get 4
       local.get 5 local.get 6 call $f1217)`,
  ];
  const functions = [
    spriteAtlasReference,
    ...dispatchReference,
    spriteQuadReference,
    ...fastReference,
    ...[382, 386, 820, 822, 857, 1245, 2666, 2667].map((id) => fn(id)),
    fn(tileBoundsId, tileBoundsName),
    fn(tileAnchorId, tileAnchorName), fn(tileAdjustId, tileAdjustName),
    fn(tilePositionId, tilePositionName),
    ...tileFunctions.map(([id, name]) => fn(id, name)),
    ...pointTransformFunctions.map(([id, name]) => fn(id, name)),
    ...quantizationFunctions.map(([id, name]) => fn(id, name)),
    ...layoutFunctions.map(([id, name]) => fn(id, name)),
    ...matrixFunctions.map(([id, name]) => fn(id, name)),
    ...colorFunctions.map(([id, name]) => fn(id, name)),
    ...rectCases.map(({ id, name }) => fn(id, name)),
    ...rectRecordCases.map(({ id, name }) => fn(id, name)),
    fn(2656), fn(538, "geom_atan2f"), fn(441, "geom_vec2_angle_degrees"),
    fn(846, "geom_vec2_normalize"), fn(1005, "geom_acosf"),
    fn(1503, "geom_rect_translate_scalars"), fn(1701, "geom_mat4_multiply_in_place"),
  ];
  const init = /i32\.const (\d+)\s+i32\.const 0\s+i32\.const (\d+)\s+memory\.init 21\b/.exec(originalWat);
  const segment = /^  \(data \(;21;\) "/m.exec(originalWat);
  assert.ok(init && segment, "inisialisasi segmen 21 tidak ditemukan");
  const tableStart = 387984;
  // Tabel atan2 serta subset tabel reduksi trig untuk argumen f32.
  const tableSize = 390864 - tableStart;
  const base = Number(init[1]);
  assert.ok(base <= tableStart && tableStart + tableSize <= base + Number(init[2]));
  const byte = /\\(?:[\da-f]{2}|[nrt\\"])|[^"\\]/iy;
  byte.lastIndex = segment.index + segment[0].length;
  let table = "";
  for (let address = base; address < tableStart + tableSize; address += 1) {
    const token = byte.exec(originalWat);
    assert.ok(token, `byte segmen 21 tidak ditemukan pada ${address}`);
    if (address >= tableStart) table += token[0];
  }
  // Tujuh halaman juga mencakup slot state warna asli di alamat 441888.
  const reference = `(module (memory (export "memory") 7)
    (global (export "stackPointer") (mut i32) (i32.const 458752))
    (data (i32.const ${tableStart}) "${table}")
    ${functions.join("\n")})`;
  const temp = mkdtempSync(join(tmpdir(), "regrowtopia-geometry-"));
  const referencePath = join(temp, "original.wasm");
  let binary;
  try {
    execFileSync("wat2wasm", ["-", "-o", referencePath], { input: reference });
    binary = readFileSync(referencePath);
  } finally {
    rmSync(temp, { recursive: true });
  }
  const { instance: { exports: original } } = await WebAssembly.instantiate(binary);
  const originalBytes = new Uint8Array(original.memory.buffer, 0, rectBytes.length);

  {
    const view = new DataView(original.memory.buffer);
    const result = new Uint8Array(original.memory.buffer, 5000, 80);
    const capture = new Uint8Array(original.memory.buffer, 5000, 188);
    const image = 1024, scale = 1200, pivot = 1208, batch = 4096, vtable = 5300;
    const int = (addr, value) => view.setInt32(addr, value, true);
    const float = (addr, value) => view.setFloat32(addr, value, true);
    const runReference = (c, dispatch = false) => {
      capture.fill(0);
      int(5192, 0);
      int(image, vtable);
      int(vtable + 16, 0);
      int(vtable + 32, 1);
      int(image + 20, c.textureId);
      [...c.texture, ...c.image].forEach((n, i) => int(image + 24 + i * 4, n));
      view.setUint8(image + 40, c.flags);
      int(image + 48, c.blend);
      int(image + 68, c.nameLen);
      view.setInt8(image + 75, c.longName ? -128 : c.nameLen);
      float(449452, c.maxY);
      int(batch + 24, 5500);
      int(batch + 36, 0);
      int(batch + 40, 1);
      int(5500, 5600);
      int(5600, image);
      int(5604, c.blend);
      [449004, 449008, 449524, 449520].forEach((addr, i) => int(addr, c.grid[i]));
      view.setUint8(8192 + 1796, c.gates[0]);
      view.setUint8(8192 + 41, c.gates[1]);
      c.scale.forEach((n, i) => float(scale + i * 4, n));
      c.pivot.forEach((n, i) => float(pivot + i * 4, n));
      if (dispatch) {
        const fallback = 4200;
        new Uint8Array(original.memory.buffer, fallback, 48).set(
          new Uint8Array(original.memory.buffer, batch, 48));
        view.setUint8(batch + 41, c.explicitSnap);
        view.setUint8(fallback + 41, c.fallbackSnap);
        int(449424, c.fallback ? fallback : 0);
        int(vtable + 16, c.known ? 0 : 2);
        (c.cellSize ?? c.image).forEach((n, i) => float(image + 96 + i * 4, n));
        const stack = original.stackPointer.value;
        try {
          original[dispatchName](image, ...c.position, ...c.cell, scale, c.anchor,
            c.color, c.degrees, pivot, ...c.flips, c.explicit ? batch : 0, c.inset);
        } catch (error) {
          // Kait diagnostik memilih cabang trap asli, yang tidak memulihkan stack.
          if (!(error instanceof WebAssembly.RuntimeError) || view.getInt32(5192, true) !== 7) throw error;
          original.stackPointer.value = stack;
          return 7;
        }
        const route = view.getInt32(5192, true);
        if (route >= 5) return route;
        if (view.getInt32(5180, true) && (c.explicit || c.fallback)) return route;
      } else {
        original[fastQuadName](image, ...c.position, scale, c.anchor, c.color, c.degrees, pivot, c.batch ? batch : 0);
      }
      if (!view.getInt32(5180, true)) {
        assert.ok(capture.every((n) => n === 0), "WAT 1981 menulis tanpa draw");
        return 0;
      }
      if (c.batch) return 1;
      // WAT 4789 menghasilkan atribut XY dan UV planar; ABI menyelinginya.
      for (let i = 0; i < 4; i += 1) {
        result.set(capture.subarray(100 + 8 * i, 108 + 8 * i), 16 * i);
        result.set(capture.subarray(132 + 8 * i, 140 + 8 * i), 16 * i + 8);
      }
      result.set(capture.subarray(164, 180), 64);
      return view.getInt32(5184, true) ? 2 : dispatch ? 3 : 1;
    };
    const geometry = [
      {}, { position: [3, -0.25], image: [3, 1], scale: [1, 1] },
      { position: [2 ** 24, 2 ** 24], image: [3, 7], scale: [3.125, -2] },
      { position: [-0, -0], scale: [-0, 0] }, { scale: [-1, 0.125] },
      { scale: [0.25, -1], position: [17, 0] },
      { position: [NaN, NaN], scale: [Infinity, 1] },
      { image: [0, 4] }, { image: [4, -1] }, { texture: [0, 64] }, { texture: [64, -1] },
      { image: [117, 61], texture: [173, 89], position: [-1.1, 30] },
    ];
    const modes = [
      {}, { gates: [1, 1], grid: [1, 2, 3, 1] }, { gates: [1, 2], grid: [11, 5, 4, 13] },
      { gates: [2, 1] }, { gates: [1, 1], grid: [0, 2, 1, -1] },
      { degrees: -0, pivot: [Infinity, NaN] },
      ...[90, -17.125, 1e20, NaN, Infinity].map((degrees) => ({ degrees, gates: [1, 1] })),
    ];
    const gatesAndColors = [
      { textureId: 2000000000 }, { textureId: 2000000000, longName: true },
      { textureId: 2000000000, nameLen: 1 }, { textureId: 2000000000, nameLen: 256, longName: true },
      { maxY: 16 }, { maxY: 15.99 }, { maxY: NaN },
      { position: [10, -4] }, { position: [10, -4.01] },
      ...[-1, 0, 1, 2, 3, 4].flatMap((blend) =>
        [0xc8643200, 0xc8643201, 0xc86432fe, 0xffffffff].map((color) => ({ blend, color }))),
      { color: 0xffffffff, flags: 1 },
    ];
    const stats = { exact: 0, nan: 0, skipped: 0 };
    for (const batch of [0, 1]) {
      const cases = geometry.flatMap((g) => modes.flatMap((m) =>
        [0, 1, 2, 3, 4, 5, 6, 7, 8, -1, 9].map((anchor) => ({ ...g, ...m, anchor }))));
      cases.push(...gatesAndColors);
      for (const [i, overrides] of cases.entries()) {
        const c = { ...fastDefaults, ...overrides, batch };
        const status = runReference(c);
        for (const dst of [0, 1, 16]) {
          const label = `WAT 1981: batch=${batch}, kasus=${i}, dst=${dst}`;
          fastQuadBytes.fill(0xa5);
          const expected = fastQuadBytes.slice();
          assert.equal(runFastQuad(dst, c), status, label);
          if (status) expected.set(result, dst);
          if (fastQuadBytes.every((n, j) => n === expected[j])) {
            stats[status ? "exact" : "skipped"] += 1;
            continue;
          }
          const expectedView = new DataView(expected.buffer);
          const actualView = new DataView(fastQuadBytes.buffer, fastQuadBytes.byteOffset, 96);
          if (status) for (let v = 0; v < 4; v += 1) {
            for (let f = 0; f < 4; f += 1) {
              const offset = dst + v * (batch ? 20 : 16) + 4 * f;
              if (Number.isNaN(expectedView.getFloat32(offset, true))) {
                assert.ok(Number.isNaN(actualView.getFloat32(offset, true)),
                  `${label}, offset=${offset}, aktual=${actualView.getFloat32(offset, true)}`);
                expected.set(fastQuadBytes.subarray(offset, offset + 4), offset);
              }
            }
          }
          assert.deepEqual(fastQuadBytes, expected, label);
          stats.nan += 1;
        }
      }
    }
    console.log(`OK: WAT 1981 → 4789/1217, ${stats.exact} identik byte demi byte, ${stats.nan} hanya berbeda representasi NaN, ${stats.skipped} tanpa penulisan.`);

    const routes = [
      {}, { known: 0 }, { fallback: 2, fallbackSnap: 1 },
      { explicit: -1, explicitSnap: 1 },
      { explicit: -1, fallback: 2, explicitSnap: 2, fallbackSnap: 1 },
      { explicit: -1, fallback: 2, explicitSnap: 1, fallbackSnap: 2 },
    ];
    const dispatchGeometry = [
      {}, { cellSize: [8, 4] }, { cellSize: [32, 4] }, { cellSize: [8, 16] },
      { flips: [-1, 0] }, { flips: [0, 2] }, { flips: [2, -1], inset: -2147483648 },
      { image: [16777217, 16], cellSize: [16777216, 16] },
      { cellSize: [NaN, 16] }, { cellSize: [32, Infinity] },
      { cellSize: [-0, 16], image: [0, 16] }, { texture: [0, 16], flips: [1, 0] },
      { cellSize: [8, 4], scale: [-0, 0] }, { cellSize: [8, 4], scale: [0, 1] },
      { cellSize: [8, 4], scale: [-1, 0.125] }, { position: [-0, -0], flips: [1, 0] },
    ];
    const fixtures = dispatchGeometry.flatMap((g) => [-1, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9].map((anchor) =>
      ({ position: [3, 10.25], gates: [1, 0], grid: [3, 2, 2, 3], degrees: -17.125, ...g, anchor })));
    for (const common of [{}, { cellSize: [8, 4] }]) {
      for (const g of [...gatesAndColors, { scale: [0, -0] }, { gates: [2, 1] },
        { position: [3, -2], anchor: 0 }, { position: [3, -2.01], anchor: 0 },
        { maxY: 18, anchor: 1 }, { maxY: 19, anchor: 1 }, { degrees: NaN }]) {
        fixtures.push({ ...common, ...g });
      }
    }
    const counts = Array(8).fill(0);
    let exact = 0, nan = 0;
    for (const [i, fixture] of fixtures.entries()) {
      for (const route of routes) {
        const c = { ...dispatchDefaults, ...fixture, ...route };
        const status = runReference(c, true);
        const size = status === 6 ? 32 : status > 0 && status < 5 ? 80 : 0;
        for (const dst of [0, 1, 16]) {
          const label = `WAT 455: kasus=${i}, rute=${JSON.stringify(route)}, dst=${dst}`;
          fastQuadBytes.fill(0xa5);
          const expected = fastQuadBytes.slice();
          assert.equal(runDispatch(dst, c), status, label);
          counts[status] += 1;
          if (size) expected.set(result.subarray(0, size), dst);
          if (fastQuadBytes.every((n, j) => n === expected[j])) {
            exact += 1;
            continue;
          }
          const expectedView = new DataView(expected.buffer);
          const actualView = new DataView(fastQuadBytes.buffer, fastQuadBytes.byteOffset, 96);
          const stride = status === 1 || status === 4 ? 20 : 16;
          const end = status === 6 ? 32 : size ? 4 * stride : 0;
          for (let i = 0; i < end; i += 4) {
            if (i % stride === 16 || !Number.isNaN(expectedView.getFloat32(dst + i, true))) continue;
            assert.ok(Number.isNaN(actualView.getFloat32(dst + i, true)), `${label}, offset=${i}`);
            expected.set(fastQuadBytes.subarray(dst + i, dst + i + 4), dst + i);
          }
          assert.deepEqual(fastQuadBytes, expected, label);
          nan += 1;
        }
      }
    }
    assert.ok(counts.every((n) => n > 0), `WAT 455: cakupan kode hasil ${counts}`);
    console.log(`OK: WAT 455 dispatch, ${exact} identik byte demi byte, ${nan} hanya berbeda representasi NaN; jumlah per kode 0–7: ${counts.join(", ")}.`);
  }

  {
    const floatMax = 3.4028234663852886e38;
    const sizes = [
      [32, 16], [0.1, 2.25], [-32, -0.125], [-0, 0],
      [2 ** -149, -(2 ** -149)], [floatMax, -floatMax], [1, 1],
      [Infinity, -Infinity], [NaN, 16], [16, NaN],
    ];
    const cells = [[0, 0], [2, 3], [-1, -7], [16_777_216, 16_777_217],
      [-0x80000000, 0x7fffffff], [0x7fffffff, -0x80000000]];
    const insets = [0, 1, -3, 17, 0x40000000, -0x80000000, 0x7fffffff];
    const flips = [[0, 0], [-1, 0], [0, 2], [-1, 2]];
    const referenceView = new DataView(original.memory.buffer);
    let exact = 0;
    let nan = 0;
    for (const size of sizes) {
      for (const cell of cells) {
        for (const inset of insets) {
          for (const flip of flips) {
            for (const dst of [0, 1, 16]) {
              const args = [...size, ...cell, inset, ...flip];
              const context = `WAT ${spriteAtlasId}: dst=${dst}, masukan=${args.join(",")}`;
              rectBytes.fill(0xa5);
              originalBytes.set(rectBytes);
              original[spriteAtlasName](dst, ...args);
              wasmExports[spriteAtlasName](translationBase + dst, ...args);
              const expected = originalBytes.slice();
              if (rectBytes.every((byte, i) => byte === expected[i])) {
                exact += 1;
                continue;
              }
              // WASM mengizinkan perbedaan payload/tanda NaN, tetapi bukan bit nilai lain.
              for (let i = dst; i < dst + 16; i += 4) {
                if (Number.isNaN(referenceView.getFloat32(i, true))) {
                  assert.ok(Number.isNaN(translationMemory.getFloat32(i, true)), context);
                  expected.set(rectBytes.subarray(i, i + 4), i);
                }
              }
              assert.deepEqual(rectBytes, expected, context);
              nan += 1;
            }
          }
        }
      }
    }
    console.log(`OK: WAT ${spriteAtlasId} (${spriteAtlasName}), ${exact + nan} kasus: ${exact} identik byte demi byte, ${nan} hanya berbeda representasi NaN.`);
  }

  {
    // Muat rekaman grafis sintetis, lalu buang empat byte warna per simpul
    // dari stride batch 20 byte. Bidang warna harus tetap tidak disentuh.
    const image = 1024;
    const scale = 1200;
    const pivot = 1208;
    const batch = 4096;
    const view = new DataView(original.memory.buffer);
    const batchBytes = new Uint8Array(original.memory.buffer, batch, 80);
    const profiles = [
      spriteQuadArgs,
      [10, 20, -1, 0, 4, 6, -1, 2, 1, 0, 12, 24, 16, 32],
      [-2.3, 17.25, 0.1, 2.7, 3.25, 7.1, 3, -3, -2, 0, 117, 61, 173, 89],
      [2 ** 24, -(2 ** 24), 3.125, -2, 0.5, 1, 16_777_217, -3, 1, 0, 31, 7, 63, 17],
      [-0, -0, 1, 1, -(2 ** -149), 2 ** -149, 0, 0, 0, 0, 1, 5, 3, 7],
      [1, 2, 1, -0.5, 5, 2, 0x7fffffff, -0x80000000, -0x80000000, 0, 3, 11, 2, 19],
      [Infinity, 0, 1, NaN, NaN, 16, 2, 3, 0, 0, 33, 15, 63, 31],
      [0, -0, -0, 0, 32, 16, 2, 3, 1, 0, 128, 64, 256, 128],
    ];
    const snapProfiles = [
      [3, -0.25, 1, 1, 3, 0.5, ...spriteQuadArgs.slice(6, 14)],
      [3 - 2 ** -22, 3 + 2 ** -22, -0.5, 1, 1, 2, ...spriteQuadArgs.slice(6, 14)],
      [-Infinity, -0, 1, 1, 1, 0, ...spriteQuadArgs.slice(6, 14)],
    ];
    const grids = [
      [1, 1, 1, 1], [1, 2, 3, 1], [11, 5, 4, 13],
      [0, 2, 1, 1], [2, 2, 1, -1], [-1, 0, 1, 0],
      [1, 0x7fffffff, 0x7fffffff, 1], [0x7fffffff, 1, 3, 0x7fffffff],
    ];
    const modes = [
      { gates: [0, 1], grid: grids[1] },
      { gates: [1, 0], grid: grids[1] },
      { gates: [2, 1], grid: grids[1] },
      { gates: [1, 2], grid: grids[1] },
      ...grids.map((grid) => ({ gates: [1, 1], grid })),
    ];
    const rotations = [
      null,
      [0, 0, 1, 0], [1.25, 2.75, -1, -0], [-8.5, 7.25, 0.6, 0.8],
      [2 ** 24, -(2 ** 24), 0.8, -0.6], [-0, -0, -0, -1],
      [2 ** -149, -(2 ** -149), 2 ** -149, 1],
      [Infinity, -3, 0, 1], [1, 2, NaN, Infinity],
    ];
    const degreesCases = [0, -0, 2 ** -149, -(2 ** -149), 0.0001, 0.123,
      ...[45, 90, 135, 180, 225, 270, 315, 360, 405].flatMap((angle) =>
        [angle, -angle, angle - 0.00004, angle + 0.00004]),
      1e6, -1e8, 2 ** 34, -(2 ** 34), 1e20, -1e30, 1e38, 3e38,
      Infinity, -Infinity, NaN];
    const stats = Object.create(null);
    const scenarios = [
      ...modes.flatMap((mode) => rotations.map((rotation) => ({ ...mode, rotation }))),
      ...[modes[0], modes[5]].flatMap((mode) => degreesCases.map((degrees) => ({
        ...mode, angle: [degrees === 0 ? Infinity : -2.75, 1.125, degrees],
      }))),
    ];
    for (const { gates: [globalGate, batchGate], grid, rotation, angle } of scenarios) {
      const snap = globalGate === 1 && batchGate === 1;
      const name = angle || rotation ? `${angle ? angleQuadName : rotatedQuadName} ${snap ? "dengan" : "tanpa"} snap`
        : snap ? snappedQuadName : spriteQuadName;
      (angle?.slice(0, 2) ?? rotation)?.forEach((value, i) => view.setFloat32(pivot + 4 * i, value, true));
      view.setUint32(1224, Number(!!angle), true);
      const counts = stats[name] ??= { exact: 0, nan: 0, skipped: 0 };
      view.setUint8(8192 + 1796, globalGate);
      view.setUint8(8192 + 41, batchGate);
      // WAT 1245: penyebut X ada di 449524, penyebut Y di 449520.
      [449004, 449008, 449524, 449520].forEach((address, i) => view.setInt32(address, grid[i], true));
      const cases = snap ? [...profiles, ...snapProfiles] : profiles;
      for (const [p, profile] of cases.entries()) {
        const [x, y, sx, sy, w, h, col, row, inset, , iw, ih, tw, th] = profile;
        view.setFloat32(scale, sx, true);
        view.setFloat32(scale + 4, sy, true);
        view.setFloat32(image + 96, w, true);
        view.setFloat32(image + 100, h, true);
        [tw, th, iw, ih].forEach((value, i) => view.setInt32(image + 24 + i * 4, value, true));
        for (let anchor = 0; anchor <= 8; anchor += 1) {
          for (const flips of [0, 1, 2, 3]) {
            for (const dst of [0, 1, 16]) {
              const context = `WAT 455 → 1217: rotasi=${rotation}, sudut=${angle}, gerbang=${globalGate},${batchGate}, kisi=${grid}, profil=${p}, jangkar=${anchor}, flip=${flips}, dst=${dst}`;
              batchBytes.fill(0xa5);
              spriteQuadBytes.fill(0xa5);
              const expected = spriteQuadBytes.slice();
              original[spriteQuadName](image, x, y, col, row, scale, anchor, 255, angle?.[2] ?? Number(!!rotation), pivot,
                flips & 1, flips & 2, batch, inset);
              const wrote = sx !== 0 || sy !== 0;
              const args = [...profile.slice(0, 9), flips, iw, ih, tw, th, anchor];
              const status = angle ? runAngleQuad(dst, args, angle, snap, grid)
                : rotation ? runRotatedQuad(dst, args, rotation, snap, grid)
                : snap ? runSnappedQuad(dst, args, grid) : runSpriteQuad(dst, args);
              assert.equal(status, Number(wrote), context);
              if (!wrote) {
                assert.ok(batchBytes.every((value) => value === 0xa5), context);
                assert.deepEqual(spriteQuadBytes, expected, context);
                counts.skipped += 1;
                continue;
              }
              for (let vertex = 0; vertex < 4; vertex += 1) {
                const start = vertex * 20;
                expected.set(batchBytes.subarray(start, start + 16), dst + vertex * 16);
                assert.ok(batchBytes.subarray(start + 16, start + 20).every((value) => value === 0xa5), context);
              }
              if (spriteQuadBytes.every((value, i) => value === expected[i])) {
                counts.exact += 1;
                continue;
              }
              const expectedView = new DataView(expected.buffer);
              const actualView = new DataView(spriteQuadBytes.buffer, spriteQuadBytes.byteOffset, 80);
              for (let i = dst; i < dst + 64; i += 4) {
                if (Number.isNaN(expectedView.getFloat32(i, true))) {
                  assert.ok(Number.isNaN(actualView.getFloat32(i, true)), context);
                  expected.set(spriteQuadBytes.subarray(i, i + 4), i);
                }
              }
              assert.deepEqual(spriteQuadBytes, expected, context);
              counts.nan += 1;
            }
          }
        }
      }
    }
    for (const [name, { exact, nan, skipped }] of Object.entries(stats)) {
      console.log(`OK: WAT 455 → 1217 (${name}), ${exact + nan + skipped} kasus: ${exact} identik byte demi byte, ${nan} hanya berbeda representasi NaN, ${skipped} tanpa penulisan.`);
    }
  }

  for (const [id, name] of tileFunctions) {
    let count = 0;
    const compare = (dst, src, x, y) => {
      rectBytes.fill(0xa5);
      rectBytes.set([x, y], src + 6);
      originalBytes.set(rectBytes);
      original[name](dst, src);
      wasmExports[name](translationBase + dst, translationBase + src);
      assert.deepEqual(rectBytes, originalBytes, `WAT ${id}: dst=${dst}, src=${src}, x=${x}, y=${y}`);
      count += 1;
    };
    // Uji semua pasangan indeks u8 pada rentang terpisah dan tidak sejajar.
    const last = rectBytes.length - 8;
    for (let x = 0; x < 256; x += 1) {
      for (let y = 0; y < 256; y += 1) compare(17, 1, x, y);
    }
    // Uji setiap pasangan offset valid, termasuk alias total dan parsial per byte.
    for (let dst = 0; dst <= last; dst += 1) {
      for (let src = 0; src <= last; src += 1) compare(dst, src, 255, 1);
    }
    console.log(`OK: WAT ${id} (${name}), ${count} kasus identik byte demi byte.`);
  }

  // Semua pasangan offset valid, termasuk alias parsial pada batas byte.
  // Batasi byte ke 0x7e agar setiap jendela f32 masukan berhingga.
  const initial = Uint8Array.from({ length: rectBytes.length }, (_, i) => (i * 29 + 7) % 127);
  for (const { id, name, sizes: [dstSize, srcSize], cases } of rectCases) {
    let count = 0;
    const compare = (dst, src) => {
      originalBytes.set(rectBytes);
      wasmExports[name](translationBase + dst, translationBase + src);
      original[name](dst, src);
      assert.deepEqual(rectBytes, originalBytes, `WAT ${id}: dst=${dst}, src=${src}`);
      count += 1;
    };
    for (const [dst, src, inputs] of cases) {
      rectBytes.fill(0);
      inputs.forEach(([offset, values]) => setFloats(offset, values));
      compare(dst, src);
    }
    for (let dst = 0; dst <= rectBytes.length - dstSize; dst += 1) {
      for (let src = 0; src <= rectBytes.length - srcSize; src += 1) {
        rectBytes.set(initial);
        compare(dst, src);
      }
    }
    console.log(`OK: WAT ${id} (${name}), ${count} kasus identik byte demi byte.`);
  }

  const scratch = new DataView(new ArrayBuffer(4));
  const fromBits = (bits) => {
    scratch.setUint32(0, bits, true);
    return scratch.getFloat32(0, true);
  };
  const toBits = (value) => {
    scratch.setFloat32(0, value, true);
    return scratch.getUint32(0, true);
  };
  const renderRef = new DataView(original.memory.buffer);
  // Katalog sintetis: satu entri 332 byte dengan ID 42. Tidak perlu memuat katalog gim.
  const catalog = 4096 + 1804;
  const itemTable = 8192;
  const entry = itemTable + 42 * 332;
  const setCatalog = (flag, dx, dy) => {
    renderRef.setInt32(450388, 4096, true);
    renderRef.setInt32(catalog + 4, itemTable, true);
    renderRef.setInt32(catalog + 8, 43, true);
    renderRef.setUint8(entry + 320, flag);
    renderRef.setInt32(entry + 324, dx, true);
    renderRef.setInt32(entry + 328, dy, true);
  };
  for (const [id, name] of [[tileAdjustId, tileAdjustName], [tileAnchorId, tileAnchorName]]) {
    let exact = 0;
    let nan = 0;
    const compare = (out, bounds, shift, item, flip, flag, dx, dy) => {
      originalBytes.set(rectBytes);
      const active = flag === 1 && item === 42 ? 1 : 0;
      if (id === tileAnchorId) {
        original[name](out, bounds, shift, flip, item);
        wasmExports[name](translationBase + out, translationBase + bounds,
          translationBase + shift, flip, item, active, dx, dy);
      } else {
        original[name](out, item, flip);
        wasmExports[name](translationBase + out, item, flip, active, dx, dy);
      }
      const context = `WAT ${id}: item=${item}, flip=${flip}, out=${out}, bounds=${bounds}, shift=${shift}`;
      let sameBits = true;
      for (const offset of [out, out + 4]) {
        const actual = translationMemory.getUint32(offset, true);
        const expected = renderRef.getUint32(offset, true);
        if (actual === expected) continue;
        assert.ok(Number.isNaN(fromBits(actual)) && Number.isNaN(fromBits(expected)), context);
        renderRef.setUint32(offset, actual, true);
        sameBits = false;
      }
      assert.deepEqual(rectBytes, originalBytes, context);
      if (sameBits) exact += 1;
      else nan += 1;
    };
    const fx = [218, 652, 4418, 4448, 6162, 6164, 6206, 6324, 7738, 8966, 9128, 9196,
      10776, 10896, 11056, 11516, 11528, 12058, 12060, 12854];
    const ids = new Set([-0x80000000, -1, 0, 41, 42, 43, 0x7fffffff,
      ...fx.flatMap((item) => [item - 1, item, item + 1])]);
    for (const [flag, dx, dy] of [[0, 3, -4], [1, 3, -4], [2, 3, -4], [1, 0, 0], [1, -0x80000000, 0x7fffffff]]) {
      setCatalog(flag, dx, dy);
      for (const item of ids) {
        for (const flip of [0, 1, -1]) {
          rectBytes.fill(0xa5);
          setFloats(1, [-31.5, 33.25, -0.5, 47]);
          setFloats(21, [1.25]);
          setFloats(24, [-0, 20]);
          compare(24, 1, 21, item, flip, flag, dx, dy);
        }
      }
    }
    setCatalog(1, 3, -4);
    // Uji semua offset byte keluaran, termasuk alias dengan batas dan faktor geser.
    for (let out = 0; out <= 24; out += 1) {
      for (const bits of [0, 0x80000000, 1, 0x80000001, 0x7f7fffff, 0xff7fffff,
        0x7f800000, 0xff800000, 0x7fc12345, 0xff812345]) {
        rectBytes.fill(0xa5);
        setFloats(1, [-31.5, 33.25, -0.5, 47]);
        setFloats(21, [1.25]);
        const edge = id === tileAdjustId ? out : [1, 5, 9, 13, 21][out % 5];
        translationMemory.setUint32(edge, bits, true);
        compare(out, 1, 21, 42, out % 2, 1, 3, -4);
      }
    }
    console.log(`OK: WAT ${id} (${name}), ${exact + nan} kasus: ${exact} identik byte demi byte, ${nan} hanya berbeda representasi NaN.`);
  }
  {
    const source = 1024;
    const output = 7;
    const layoutEntry = itemTable + 7 * 332;
    const fields = tileRenderFields;
    let exact = 0;
    let nan = 0;
    const compare = (dst, src, item, mode, flipped, layoutItem, flags, flag, dx, dy) => {
      setCatalog(flag, dx, dy);
      renderRef.setUint8(layoutEntry + 164, flags);
      fields.forEach((offset, i) => {
        renderRef.setUint32(source + offset, recordView.getUint32(src + 4 * i, true), true);
      });
      renderRef.setInt32(source + 96, item, true);
      renderRef.setUint8(source + 132, flipped);
      renderRef.setUint8(source + 277, mode);
      // Referensi memakai rentang terpisah; ABI ringkas membaca masukan sebelum menulis.
      const expected = recordBytes.slice();
      const resolvedFlags = layoutItem === 7 ? flags : 0;
      const active = item === 42 && flag === 1;
      original[tilePositionName](output, source, layoutItem);
      runTilePosition(dst, src, resolvedFlags, Number(active), dx, dy);
      const context = `WAT ${tilePositionId}: dst=${dst}, src=${src}, mode=${mode}, flip=${flipped}, item=${item}, layout=${layoutItem}, flags=${flags}, metadata=${flag}`;
      let sameBits = true;
      for (const offset of [0, 4]) {
        const want = renderRef.getUint32(output + offset, true);
        const got = recordView.getUint32(dst + offset, true);
        if (want !== got) {
          assert.ok(Number.isNaN(fromBits(want)) && Number.isNaN(fromBits(got)), context);
          sameBits = false;
        }
      }
      expected.set(new Uint8Array(original.memory.buffer, output, 8), dst);
      // Hanya representasi NaN keluaran yang boleh berbeda; byte lain harus tetap sama.
      if (!sameBits) expected.set(recordBytes.subarray(dst, dst + 8), dst);
      assert.deepEqual(recordBytes, expected, context);
      if (sameBits) exact += 1;
      else nan += 1;
    };
    const run = (dst, src, item, mode, flip, layout, flags, flag, dx, dy, edge) => {
      recordBytes.fill(0xa5);
      writeTilePosition(src, tilePositionInputs, item, mode, flip);
      if (edge) recordView.setUint32(src + 4 * edge[0], edge[1], true);
      compare(dst, src, item, mode, flip, layout, flags, flag, dx, dy);
    };
    for (const mode of [0, 1, 2, 255]) {
      for (const flip of [0, 1, 2, 255]) {
        for (const item of [-1, 0, 42, 43, 652, 12058]) {
          for (const [layout, flags] of [[-1, 8], [43, 8], [7, 0], [7, 4], [7, 8], [7, 255]]) {
            for (const flag of [0, 1, 2]) run(71, 1, item, mode, flip, layout, flags, flag, 3, -4);
          }
        }
      }
    }
    // Cakup semua pasangan alamat ABI valid dengan dan tanpa jangkar.
    for (let src = 0; src <= recordBytes.length - tilePositionSize; src += 1) {
      for (let dst = 0; dst <= recordBytes.length - 8; dst += 1) {
        for (const mode of [0, 1]) run(dst, src, 42, mode, 255, 7, 8, 1, -0x80000000, 0x7fffffff);
      }
    }
    for (let field = 0; field < fields.length; field += 1) {
      for (const bits of [0, 0x80000000, 1, 0x80000001, 0x7f7fffff, 0xff7fffff,
        0x7f800000, 0xff800000, 0x7fc12345, 0xff812345]) {
        for (const mode of [0, 1]) {
          for (const flags of [0, 8]) run(35, 19, 42, mode, 1, 7, flags, 1, 3, -4, [field, bits]);
        }
      }
    }
    console.log(`OK: WAT ${tilePositionId} (${tilePositionName}), ${exact + nan} kasus: ${exact} identik byte demi byte, ${nan} hanya berbeda representasi NaN.`);
  }
  {
    // Area referensi berada di luar scratch WAT (di bawah 512) dan katalog sintetis.
    const refBase = 1024;
    const refBytes = new Uint8Array(original.memory.buffer, refBase, tileRenderBytes.length);
    const refView = new DataView(refBytes.buffer, refBase, refBytes.length);
    const layoutEntry = itemTable + 7 * 332;
    let exact = 0;
    let nan = 0;
    let alias = 0;
    const compare = (dst, src, item, mode, flip, layout, flags, flag, dx, dy, patches = []) => {
      writeTileRenderRecord(src, item, mode, flip);
      for (const [offset, bits] of patches) tileRenderView.setUint32(src + offset, bits, true);
      setCatalog(flag, dx, dy);
      renderRef.setUint8(layoutEntry + 164, flags);
      refBytes.set(tileRenderBytes);
      original[tilePositionName](refBase + dst, refBase + src, layout);
      runTileRenderRecord(dst, src, layout === 7 ? flags : 0, 42, Number(flag === 1), dx, dy);
      const context = `WAT ${tilePositionId} (${tileRenderRecordName}): dst=${dst}, src=${src}, item=${item}, mode=${mode}, flip=${flip}, layout=${layout}, flags=${flags}, metadata=${flag}, patches=${JSON.stringify(patches)}`;
      let sameBits = true;
      for (const offset of [dst, dst + 4]) {
        const want = refView.getUint32(offset, true);
        const got = tileRenderView.getUint32(offset, true);
        if (want === got) continue;
        assert.ok(Number.isNaN(fromBits(want)) && Number.isNaN(fromBits(got)), context);
        refView.setUint32(offset, got, true);
        sameBits = false;
      }
      assert.deepEqual(tileRenderBytes, refBytes, context);
      if (sameBits) exact += 1;
      else nan += 1;
      if (dst < src + tileRenderRecordSize && src < dst + 8) alias += 1;
    };
    // Semua pasangan alamat valid, termasuk alias parsial dan alamat tidak sejajar.
    for (let src = 0; src <= tileRenderBytes.length - tileRenderRecordSize; src += 1) {
      for (let dst = 0; dst <= tileRenderBytes.length - 8; dst += 1) {
        for (const mode of [0, 1]) {
          for (const flags of [0, 8]) compare(dst, src, 42, mode, 255, 7, flags, 1, 3, -4);
        }
      }
    }
    // Balikkan hasil baca mode/cermin dan aktifkan katalog melalui penimpaan ID.
    const src = 1;
    compare(src + 277, src, 42, 0, 255, 7, 8, 1, 3, -4, [[56, 1], [88, 0]]);
    compare(src + 96, src, 43, 1, 255, 7, 8, 1, 3, -4, [[56, 42], [88, 0]]);
    compare(src + 132, src, 652, 1, 255, 7, 8, 1, 3, -4);
    for (const field of tileRenderFields) {
      for (const bits of [0, 0x80000000, 1, 0x80000001, 0x7f7fffff, 0xff7fffff,
        0x7f800000, 0xff800000, 0x7fc12345, 0xff812345]) {
        for (const dst of [src + field - 3, tileRenderBytes.length - 8]) {
          for (const mode of [1, 2]) {
            for (const layout of [7, 43]) {
              compare(dst, src, 42, mode, 0, layout, 8, 1, -0x80000000, 0x7fffffff, [[field, bits]]);
            }
          }
        }
      }
    }
    console.log(`OK: WAT ${tilePositionId} (${tileRenderRecordName}), ${exact + nan} kasus (${alias} alias): ${exact} identik byte demi byte, ${nan} hanya berbeda representasi NaN.`);
  }
  {
    const refBase = 1024;
    const refBytes = new Uint8Array(original.memory.buffer, refBase, tileRenderBytes.length);
    const refCatalog = new Uint8Array(original.memory.buffer, itemTable, tileCatalogBytes.length);
    refCatalog.set(tileCatalogBytes);
    let cases = 0;
    let alias = 0;
    const compare = (dst, src, item, layout, mode, flip, count = tileCatalogCount, newXBits) => {
      writeTileRenderRecord(src, item, mode, flip);
      if (newXBits !== undefined) {
        tileRenderView.setUint32(src + 56, newXBits, true);
        tileRenderView.setUint32(src + 88, 0, true);
      }
      renderRef.setInt32(catalog + 8, count, true);
      refBytes.set(tileRenderBytes);
      original[tilePositionName](refBase + dst, refBase + src, layout);
      runTileCatalogPosition(dst, src, layout, count);
      assert.deepEqual(tileRenderBytes, refBytes,
        `WAT ${tilePositionId}/${tileAdjustId}: dst=${dst}, src=${src}, item=${item}, layout=${layout}, mode=${mode}, flip=${flip}, count=${count}, aliasX=${newXBits}`);
      if (dst < src + tileRenderRecordSize && src < dst + 8) alias += 1;
      cases += 1;
    };
    const last = tileRenderBytes.length - 8;
    for (const count of [0, 43, 44, tileCatalogCount]) {
      for (const item of [-2147483648, -1, 0, 7, 41, 42, 43, 652, 653, 2147483647]) {
        for (const layout of [-2147483648, -1, 0, 7, 41, 42, 43, 652, 653, 2147483647]) {
          for (const mode of [0, 1, 2]) {
            for (const flip of [0, 255]) compare(last, 1, item, layout, mode, flip, count);
          }
        }
      }
    }
    // Semua alamat keluaran valid untuk dua rekaman tak sejajar dan ID berbeda.
    for (const src of [1, 23]) {
      for (let dst = 0; dst <= last; dst += 1) {
        compare(dst, src, 42, 43, 1, 0);
        compare(dst, src, 43, 7, 1, 255);
      }
      // Store awal mengganti ID atau mode sebelum lookup jangkar.
      for (const newItem of [0, 41, 42, 43, 652, 653, 0xffffffff]) {
        compare(src + 96, src, 42, 43, 1, 255, tileCatalogCount, newItem);
      }
      compare(src + 277, src, 43, 0, 0, 255, tileCatalogCount, 1);
    }
    assert.deepEqual(tileCatalogBytes, refCatalog, "katalog tidak boleh ditulis oleh renderer");
    console.log(`OK: WAT ${tilePositionId}/${tileAdjustId} (${tileCatalogPositionName}), ${cases} kasus (${alias} alias) identik byte demi byte.`);
  }
  const refPointTransform = new DataView(original.memory.buffer);
  for (const [id, name, args] of pointTransformFunctions) {
    let exact = 0;
    let nan = 0;
    const compare = (dst, values) => {
      // Original ABI: (out, record, point). The Rust ABI takes scalar inputs.
      const record = 33;
      const point = 73;
      const [x, y, ...fields] = values;
      refPointTransform.setFloat32(point, x, true);
      refPointTransform.setFloat32(point + 4, y, true);
      [4, 8, 20, 24, 28, 32].forEach((offset, i) => {
        refPointTransform.setFloat32(record + offset, fields[i], true);
      });
      rectBytes.fill(0xa5);
      originalBytes.set(rectBytes);
      original[name](dst, record, point);
      wasmExports[name](translationBase + dst, ...values);
      const context = `WAT ${id}: dst=${dst}, inputs=${values.map(toBits).map((bits) => bits.toString(16))}`;
      let sameBits = true;
      for (const offset of [dst, dst + 4]) {
        const actual = translationMemory.getUint32(offset, true);
        const expected = refPointTransform.getUint32(offset, true);
        if (actual === expected) continue;
        assert.ok(Number.isNaN(fromBits(actual)) && Number.isNaN(fromBits(expected)), context);
        refPointTransform.setUint32(offset, actual, true);
        sameBits = false;
      }
      assert.deepEqual(rectBytes, originalBytes, context);
      if (sameBits) exact += 1;
      else nan += 1;
    };
    const lastDst = rectBytes.length - 8;
    // Exercise every destination alignment with a normal transform, a reciprocal
    // rounding discriminator (7 * (1/3) vs. 7 / 3), and signed zero scales.
    for (let dst = 0; dst <= lastDst; dst += 1) {
      compare(dst, args);
      compare(dst, [7, -7, 0, 0, 3, 3, 0, 0]);
      compare(dst, [0, 1, 0, 0, 0, -0, 0, 0]);
    }
    const edges = [0, -0, 1, -1, fromBits(1), fromBits(0x80000001),
      fromBits(0x00800000), fromBits(0x80800000), fromBits(0x7f7fffff),
      fromBits(0xff7fffff), Infinity, -Infinity, fromBits(0x7fc12345), fromBits(0xff812345)];
    for (let field = 0; field < args.length; field += 1) {
      for (const edge of edges) {
        const values = args.slice();
        values[field] = edge;
        compare(1, values);
      }
    }
    let seed = 0x6d2b79f5;
    const nextFloat = () => {
      seed = (Math.imul(seed, 1664525) + 1013904223) | 0;
      return fromBits(seed);
    };
    for (let i = 0; i < 512; i += 1) {
      compare(i % (lastDst + 1), Array.from({ length: args.length }, nextFloat));
    }
    console.log(`OK: WAT ${id} (${name}), ${exact + nan} cases: ${exact} byte-identical, ${nan} differ only in NaN representation.`);
  }

  const quantizationMemory = new DataView(original.memory.buffer);
  const quantizationEdgeBits = [
    0, 0x80000000, 1, 0x80000001, 0x3f3fffff, 0x3f400000,
    0x3f7fffff, 0x3f800000, 0x3f800001, 0xbf7fffff, 0xbf800000, 0xbf800001,
    0x4effffff, 0x4f000000, 0x4f000001, 0xceffffff, 0xcf000000, 0xcf000001,
    0x7f7fffff, 0xff7fffff, 0x7f800000, 0xff800000, 0x7fc12345, 0xff812345,
  ];
  for (const [id, name, address] of quantizationFunctions) {
    let count = 0;
    const compare = (bits, extent) => {
      const value = fromBits(bits);
      quantizationMemory.setInt32(address, extent, true);
      assert.equal(toBits(wasmExports[name](value, extent)), toBits(original[name](value)),
        `WAT ${id}: f32=0x${(bits >>> 0).toString(16)}, dimensi=${extent}`);
      count += 1;
    };
    for (const extent of [0, 1, -1, 10, -10, 320, 480, 768, 1024, 1920, 0x1000001, 0x7fffffff, -0x80000000]) {
      for (const bits of quantizationEdgeBits) compare(bits, extent);
    }
    let state = 0x6d2b79f5;
    const next = () => (state = (Math.imul(state, 1664525) + 1013904223) | 0);
    for (let i = 0; i < 512; i += 1) {
      const bits = next();
      compare(bits, next());
    }
    console.log(`OK: WAT ${id} (${name}), ${count} hasil f32 identik bit demi bit.`);
  }

  const referenceRecordBytes = new Uint8Array(original.memory.buffer, 0, recordBytes.length);
  const referenceRecordView = new DataView(referenceRecordBytes.buffer, 0, referenceRecordBytes.length);
  const recordInitial = Uint8Array.from({ length: recordBytes.length }, (_, i) => (i * 29 + 7) % 127);
  {
    let count = 0;
    const compare = (dst, grid, x, y, width) => {
      recordBytes.set(recordInitial);
      recordView.setInt32(grid + 4, width, true);
      referenceRecordBytes.set(recordBytes);
      original[tileBoundsName](dst, x, y, grid);
      runTileBounds(dst, x, y, grid);
      assert.deepEqual(recordBytes, referenceRecordBytes,
        `WAT ${tileBoundsId}: dst=${dst}, grid=${grid}, x=${x}, y=${y}, lebar=${width}`);
      count += 1;
    };
    // Semua pasangan offset, termasuk overlap pada setiap byte yang ditulis.
    for (let dst = 0; dst <= recordBytes.length - 36; dst += 1) {
      for (let grid = 0; grid <= recordBytes.length - 8; grid += 1) compare(dst, grid, -37, 257, 101);
    }
    // Uji pemotongan byte, pembulatan f32, dan luapan indeks linear.
    const edges = [-0x80000000, -16777217, -257, -1, 0, 1, 255, 256, 16777217, 0x7fffffff];
    for (const x of edges) {
      for (const y of edges) {
        for (const width of [-0x80000000, -1, 0, 100, 0x7fffffff]) compare(1, 72, x, y, width);
      }
    }
    console.log(`OK: WAT ${tileBoundsId} (${tileBoundsName}), ${count} kasus identik byte demi byte.`);
  }
  const recordEdgeBits = [0, 0x80000000, 1, 0x80000001, 0x7f7fffff, 0xff7fffff,
    0x7f800000, 0xff800000, 0x7fc12345, 0xff812345];
  for (const { id, name, srcSize, slots } of rectRecordCases) {
    let exact = 0;
    let nan = 0;
    const compare = (dst, src) => {
      const context = `WAT ${id}: dst=${dst}, src=${src}`;
      referenceRecordBytes.set(recordBytes);
      runRectRecord(name, dst, src);
      original[name](dst, src);
      let sameBits = true;
      // Hanya hasil penjumlahan boleh berbeda representasi NaN, bukan koordinat salinan.
      for (const offset of [dst + 8, dst + 12]) {
        const actual = recordView.getUint32(offset, true);
        const expected = referenceRecordView.getUint32(offset, true);
        if (actual === expected) continue;
        assert.ok(Number.isNaN(fromBits(actual)) && Number.isNaN(fromBits(expected)), context);
        referenceRecordView.setUint32(offset, actual, true);
        sameBits = false;
      }
      assert.deepEqual(recordBytes, referenceRecordBytes, context);
      if (sameBits) exact += 1;
      else nan += 1;
    };
    for (let dst = 0; dst <= recordBytes.length - 16; dst += 1) {
      for (let src = 0; src <= recordBytes.length - srcSize; src += 1) {
        recordBytes.set(recordInitial);
        compare(dst, src);
      }
    }
    // Masukan f32 khusus, termasuk nol bertanda, overflow, NaN dan alias parsial.
    for (const [dst, src] of [[64, 1], [1, 1], [9, 1], [10, 1], [1, 9], [45, 1]]) {
      for (const a of recordEdgeBits) {
        for (const b of recordEdgeBits) {
          recordBytes.set(recordInitial);
          slots.forEach((slot, i) => recordView.setUint32(src + slot, [a, b, b, a][i], true));
          compare(dst, src);
        }
      }
    }
    console.log(`OK: WAT ${id} (${name}), ${exact + nan} kasus: ${exact} identik byte demi byte, ${nan} hanya berbeda representasi NaN.`);
  }

  const compareLayout = (id, name, args, allowNaN = false) => {
    originalBytes.set(rectBytes);
    runRustLayout(name, ...args);
    runLayout(original, 0, name, ...args);
    let exact = true;
    if (allowNaN) {
      const reference = new DataView(originalBytes.buffer, 0, originalBytes.length);
      for (const offset of [args[0], args[0] + 4]) {
        const actual = translationMemory.getUint32(offset, true);
        const expected = reference.getUint32(offset, true);
        if (actual === expected) continue;
        assert.ok(Number.isNaN(fromBits(actual)) && Number.isNaN(fromBits(expected)), `WAT ${id}: ${args}`);
        reference.setUint32(offset, actual, true);
        exact = false;
      }
    }
    assert.deepEqual(rectBytes, originalBytes, `WAT ${id}: ${args}`);
    return exact;
  };
  for (const [id, name] of layoutFunctions) {
    let exact = 0;
    let nan = 0;
    if (name === layoutAnchor) {
      for (const mode of [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, -1, 0x80000000]) {
        for (let dst = 0; dst <= rectBytes.length - 8; dst += 1) {
          for (let src = 0; src <= rectBytes.length - 8; src += 1) {
            rectBytes.set(initial);
            if (compareLayout(id, name, [dst, src, mode], true)) exact += 1;
            else nan += 1;
          }
        }
        const edges = [0, -0, fromBits(1), fromBits(0x80000001), fromBits(0x7f7fffff),
          -Infinity, Infinity, fromBits(0x7fc12345), fromBits(0xff812345)];
        for (const width of edges) {
          for (const height of edges) {
            for (const [dst, src] of [[1, 17], [1, 1], [5, 1], [1, 5]]) {
              rectBytes.set(initial);
              setFloats(src, [width, height]);
              if (compareLayout(id, name, [dst, src, mode], true)) exact += 1;
              else nan += 1;
            }
          }
        }
      }
    } else {
      const intEdges = [-0x80000000, -0x7fffffff, -2, -1, 0, 1, 2, 0x7ffffffe, 0x7fffffff];
      for (let dst = 0; dst <= rectBytes.length - 16; dst += 1) {
        for (const bounds of [integerBounds, [0x7fffffff, -0x80000000, -0x80000000, 0x7fffffff],
          [-0x80000000, 0x7fffffff, 0x7fffffff, -0x80000000]]) {
          for (const dx of intEdges) {
            for (const dy of intEdges) {
              rectBytes.set(initial);
              putIntBounds(dst, bounds);
              compareLayout(id, name, [dst, dx, dy]);
              exact += 1;
            }
          }
        }
      }
    }
    console.log(`OK: WAT ${id} (${name}), ${exact + nan} kasus: ${exact} identik byte demi byte, ${nan} hanya berbeda representasi NaN.`);
  }

  const counts = new Map([[538, [0, 0]], [441, [0, 0]]]);
  const compareFloat = (id, actual, expected, args) => {
    const count = counts.get(id);
    // WASM tidak menjamin payload atau tanda NaN dari operasi aritmetika.
    if (Number.isNaN(expected)) {
      assert.ok(Number.isNaN(actual), `WAT ${id}: keluaran seharusnya NaN`);
      count[1] += 1;
    } else {
      const a = toBits(actual);
      const b = toBits(expected);
      if (a !== b) assert.equal(a, b, `WAT ${id}: masukan ${args.map(toBits).map((n) => n.toString(16))}`);
      count[0] += 1;
    }
  };
  const compareAtan = (y, x) => {
    compareFloat(538, wasmExports.geom_atan2f(y, x), original.geom_atan2f(y, x), [y, x]);
  };
  const refPoints = new DataView(original.memory.buffer, 0, 32);
  const compareAngle = (ax, ay, bx, by) => {
    const args = [ax, ay, bx, by];
    args.forEach((value, i) => refPoints.setFloat32(1 + 4 * i, value, true));
    compareFloat(441, wasmExports.geom_vec2_angle_degrees(...args), original.geom_vec2_angle_degrees(1, 9), args);
  };

  // Nol bertanda, subnormal, ambang reduksi atanf (termasuk rasio 2^26), dan NaN.
  const edges = [0, 1, 0x007fffff, 0x00800000, 0x3f800000, 0x7f7fffff, 0x7f800000, 0x7fc12345];
  for (const b of [0x39800000, 0x3ee00000, 0x3f300000, 0x3f980000, 0x401c0000, 0x4c800000, 0x32800000]) {
    edges.push(b - 1, b, b + 1);
  }
  const signedEdges = edges.flatMap((b) => [fromBits(b), fromBits(b | 0x80000000)]);
  for (const y of signedEdges) {
    for (const x of signedEdges) {
      compareAtan(y, x);
      compareAngle(x, y, 0, 0);
    }
  }
  compareAngle(3, 4, 3, 2);
  compareAngle(3, 2, 3, 4);
  compareAngle(2, 2, 2, 2);
  compareAngle(Infinity, 1, Infinity, 0);

  let state = 0x6d2b79f5;
  const randomFloat = () => {
    state ^= state << 13;
    state ^= state >>> 17;
    state ^= state << 5;
    return fromBits(state);
  };
  for (let i = 0; i < 100_000; i += 1) {
    const a = randomFloat();
    const b = randomFloat();
    compareAtan(a, b);
    compareAtan(a, 1); // Uji kernel 2656 langsung lewat jalur pintas 538.
    compareAngle(a, b, randomFloat(), randomFloat());
  }
  for (const [id, [bits, nans]] of counts) {
    console.log(`OK: WAT ${id}, ${bits} hasil identik bit demi bit; ${nans} sama-sama NaN.`);
  }

  const originalMatrix = new Uint8Array(original.memory.buffer, 0, matrixBytes.length);
  const originalMatrixView = new DataView(originalMatrix.buffer, 0, originalMatrix.length);
  const matrixCounts = new Map(matrixFunctions.map(([id, name]) => [name, { id, exact: 0, nan: 0 }]));
  const compareMatrix = (name, args) => {
    const count = matrixCounts.get(name);
    const [dst] = args;
    const end = dst + (name === matProject ? 12 : 64);
    const context = `WAT ${count.id}: ${args}`;
    originalMatrix.set(matrixBytes);
    runMatrix(name, args);
    original[name](...args);
    let equalBits = true;
    for (let offset = dst; offset < end; offset += 4) {
      const actual = matrixView.getUint32(offset, true);
      const expected = originalMatrixView.getUint32(offset, true);
      if (actual !== expected) {
        // Hanya payload atau tanda NaN yang boleh berbeda.
        assert.ok(Number.isNaN(fromBits(actual)) && Number.isNaN(fromBits(expected)), `${context}, byte ${offset}: ${actual.toString(16)} != ${expected.toString(16)}`);
        equalBits = false;
      }
    }
    for (let i = 0; i < matrixBytes.length; i += 1) {
      if (i < dst || i >= end) assert.equal(matrixBytes[i], originalMatrix[i], context);
    }
    count[equalBits ? "exact" : "nan"] += 1;
  };

  const matrixInitial = Uint8Array.from({ length: matrixBytes.length }, (_, i) => (i * 29 + 7) % 127);
  const lastMat = matrixBytes.length - 64;
  for (let dst = 0; dst <= lastMat; dst += 1) {
    matrixBytes.set(matrixInitial);
    compareMatrix(matZero, [dst]);
    for (const [x, y] of [[3, -7], [-0, 0], [Infinity, -Infinity], [fromBits(1), fromBits(0x7fc12345)]]) {
      matrixBytes.set(matrixInitial);
      compareMatrix(matTranslate, [dst, x, y]);
    }
    for (let rhs = 0; rhs <= lastMat; rhs += 1) {
      matrixBytes.set(matrixInitial);
      compareMatrix(matMultiply, [dst, rhs]);
    }
  }
  for (const [w] of projectCases) {
    matrixBytes.set(matrixInitial);
    setProjectionCase(w);
    compareMatrix(matProject, [79, 1, 65]);
  }
  // Uji irisan antar-rentang, termasuk perubahan matriks oleh koordinat yang baru ditulis.
  for (const matrix of [0, 1, 64]) {
    for (const dst of [0, 1, 4, 12, 53, 64, 65, 116]) {
      for (const point of [0, 1, 4, 8, 53, 64, 65, 116]) {
        matrixBytes.set(matrixInitial);
        compareMatrix(matProject, [dst, matrix, point]);
      }
    }
  }
  // Campurkan pola bit f32 dengan nilai berhingga yang besarnya sebanding.
  const fillMatrix = (n) => {
    for (let i = 0; i < matrixBytes.length; i += 4) {
      const x = randomFloat();
      matrixView.setFloat32(i, n % 2 === 0 ? x : (toBits(x) | 0) / 0x100000, true);
    }
  };
  for (let i = 0; i < 4096; i += 1) {
    fillMatrix(i);
    compareMatrix(matMultiply, [0, 64]);
    fillMatrix(i);
    compareMatrix(matProject, [76, 0, 64]);
  }
  for (const [name, { id, exact, nan }] of matrixCounts) {
    console.log(`OK: WAT ${id} (${name}), ${exact + nan} kasus: ${exact} identik byte demi byte, ${nan} hanya berbeda representasi NaN.`);
  }

  // Normalkan vektor di tempat; bandingkan seluruh area kerja 32 byte.
  {
    let count = 0;
    const compareNormalize = (dst) => {
      originalBytes.set(rectBytes);
      wasmExports.geom_vec2_normalize(translationBase + dst);
      original.geom_vec2_normalize(dst);
      assert.deepEqual(rectBytes, originalBytes, `WAT 846: dst=${dst}`);
      count += 1;
    };
    for (let dst = 0; dst <= rectBytes.length - 8; dst += 1) {
      rectBytes.set(initial);
      compareNormalize(dst);
    }
    // Nol bertanda, panjang nol, NaN, dan tak hingga.
    const normalizeBits = [0, 0x80000000, 0x3f800000, 0xbf800000, 0x7f800000,
      0xff800000, 0x7fc12345, 0x00000001, 0x7f7fffff, 0x40000000, 0x00800000];
    for (const x of normalizeBits) {
      for (const y of normalizeBits) {
        for (let dst = 0; dst <= rectBytes.length - 8; dst += 4) {
          rectBytes.set(initial);
          translationMemory.setUint32(dst, x, true);
          translationMemory.setUint32(dst + 4, y, true);
          compareNormalize(dst);
        }
      }
    }
    console.log(`OK: WAT 846 (geom_vec2_normalize), ${count} kasus identik byte demi byte.`);
  }

  // Geser batas persegi panjang dengan dua skalar di tempat.
  {
    let count = 0;
    const compareTranslateScalars = (dst, dx, dy) => {
      originalBytes.set(rectBytes);
      wasmExports.geom_rect_translate_scalars(translationBase + dst, dx, dy);
      original.geom_rect_translate_scalars(dst, dx, dy);
      assert.deepEqual(rectBytes, originalBytes,
        `WAT 1503: dst=${dst}, dx=0x${toBits(dx).toString(16)}, dy=0x${toBits(dy).toString(16)}`);
      count += 1;
    };
    for (let dst = 0; dst <= rectBytes.length - 16; dst += 1) {
      rectBytes.set(initial);
      compareTranslateScalars(dst, 1.5, -2.25);
    }
    for (const dx of signedEdges) {
      for (const dy of signedEdges) {
        for (const dst of [0, 1, 4, 8, 12, 16]) {
          rectBytes.set(initial);
          compareTranslateScalars(dst, dx, dy);
        }
      }
    }
    console.log(`OK: WAT 1503 (geom_rect_translate_scalars), ${count} kasus identik byte demi byte.`);
  }

  // Kalikan matriks di tempat; alias total dan parsial didukung.
  {
    let exact = 0;
    let nan = 0;
    const compareMulInPlace = (dst, rhs) => {
      const context = `WAT 1701: dst=${dst}, rhs=${rhs}`;
      originalMatrix.set(matrixBytes);
      wasmExports.geom_mat4_multiply_in_place(matrixBase + dst, matrixBase + rhs);
      original.geom_mat4_multiply_in_place(dst, rhs);
      let sameBits = true;
      for (let offset = 0; offset < matrixBytes.length; offset += 4) {
        const actual = matrixView.getUint32(offset, true);
        const expected = originalMatrixView.getUint32(offset, true);
        if (actual !== expected) {
          assert.ok(Number.isNaN(fromBits(actual)) && Number.isNaN(fromBits(expected)),
            `${context}, byte ${offset}`);
          originalMatrixView.setUint32(offset, actual, true);
          sameBits = false;
        }
      }
      assert.deepEqual(matrixBytes, originalMatrix, context);
      if (sameBits) exact += 1;
      else nan += 1;
    };
    const lastMatrix = matrixBytes.length - 64;
    for (let dst = 0; dst <= lastMatrix; dst += 1) {
      for (let rhs = 0; rhs <= lastMatrix; rhs += 1) {
        matrixBytes.set(matrixInitial);
        compareMulInPlace(dst, rhs);
      }
    }
    for (let i = 0; i < 4096; i += 1) {
      fillMatrix(i);
      compareMulInPlace(0, 64);
      fillMatrix(i);
      compareMulInPlace(64, 0);
      if (i % 8 === 0) {
        matrixBytes.set(matrixInitial);
        compareMulInPlace(0, 0);
      }
    }
    console.log(`OK: WAT 1701 (geom_mat4_multiply_in_place), ${exact + nan} kasus: ${exact} identik byte demi byte, ${nan} hanya berbeda representasi NaN.`);
  }

  // `acosf` murni f32 -> f32; bandingkan bit demi bit, termasuk |x| > 1.
  {
    let exact = 0;
    let nan = 0;
    const compareAcos = (bits) => {
      const x = fromBits(bits);
      const actual = wasmExports.geom_acosf(x);
      const expected = original.geom_acosf(x);
      if (Number.isNaN(expected)) {
        assert.ok(Number.isNaN(actual), `WAT 1005: 0x${(bits >>> 0).toString(16)} harus NaN`);
        nan += 1;
      } else {
        assert.equal(toBits(actual), toBits(expected), `WAT 1005: 0x${(bits >>> 0).toString(16)}`);
        exact += 1;
      }
    };
    const acosEdges = [0, 0x80000000, 0x00000001, 0x80000001,
      0x32800000, 0x32800001, 0x32800002, 0xb2800000, 0xb2800001,
      0x3effffff, 0x3f000000, 0x3f7fffff, 0x3f800000, 0x3f800001,
      0xbf7fffff, 0xbf800000, 0xbf800001, 0x40000000, 0xc0000000,
      0x7f7fffff, 0xff7fffff, 0x7f800000, 0xff800000, 0x7fc12345, 0xff812345];
    for (const base of [0x32800001, 0x3effffff, 0x3f000000, 0x3f800000]) {
      for (const delta of [-2, -1, 0, 1, 2]) {
        const bits = (base + delta) >>> 0;
        acosEdges.push(bits, (bits ^ 0x80000000) >>> 0);
      }
    }
    for (const bits of acosEdges) compareAcos(bits >>> 0);
    let acosState = 0x1234abcd;
    for (let i = 0; i < 200_000; i += 1) {
      acosState = (Math.imul(acosState, 1664525) + 1013904223) | 0;
      compareAcos(acosState >>> 0);
    }
    console.log(`OK: WAT 1005 (geom_acosf), ${exact + nan} kasus: ${exact} identik bit demi bit, ${nan} sama-sama NaN.`);
  }

  // HSV: bandingkan seluruh area (termasuk byte di luar ketiga keluaran).
  const hsvReference = new Uint8Array(original.memory.buffer, 256, colorBytes.length);
  const referenceView = new DataView(original.memory.buffer);
  let hsvExact = 0;
  let hsvNaN = 0;
  const compareHsv = (args, offsets, separate = false) => {
    colorBytes.fill(0xa5);
    hsvReference.set(colorBytes);
    runHsv(args, offsets);
    original.color_hsv_to_rgb(...args, ...offsets.map((offset) => hsvReference.byteOffset + offset));
    const context = `WAT 945: ${args.map(toBits)}, offset ${offsets}`;
    let sameBits = true;
    if (separate) {
      for (const offset of offsets) {
        const referenceOffset = hsvReference.byteOffset + offset;
        const expected = referenceView.getUint32(referenceOffset, true);
        const actual = colorView.getUint32(offset, true);
        if (actual !== expected) {
          assert.ok(Number.isNaN(fromBits(actual)) && Number.isNaN(fromBits(expected)), context);
          // Representasi NaN boleh berbeda; normalisasi hanya setelah verifikasi.
          referenceView.setUint32(referenceOffset, actual, true);
          sameBits = false;
        }
      }
    }
    assert.deepEqual(colorBytes, hsvReference, context);
    if (sameBits) hsvExact += 1;
    else hsvNaN += 1;
  };
  for (let r = 0; r <= 12; r += 1) {
    for (let g = 0; g <= 12; g += 1) {
      for (let b = 0; b <= 12; b += 1) {
        compareHsv([0.7, 0.75, 0.9], [r, g, b]);
        compareHsv([NaN, -0, 0.9], [r, g, b]);
      }
    }
  }
  const hueEdges = [...signedEdges];
  for (let i = 1; i <= 6; i += 1) {
    const bits = toBits(i / 6);
    for (const delta of [-1, 0, 1]) {
      const hue = fromBits(bits + delta);
      hueEdges.push(hue, -hue);
    }
  }
  const colorEdges = [-Infinity, -1, -0, 0, fromBits(1), fromBits(0x00080000),
    0.5, fromBits(0x3f7fffff), 1, fromBits(0x3f800001), 2, fromBits(0x7f7fffff), Infinity, NaN];
  for (const hue of hueEdges) {
    for (const saturation of colorEdges) {
      for (const value of colorEdges) compareHsv([hue, saturation, value], [1, 6, 12], true);
    }
  }
  for (let i = 0; i < 4096; i += 1) {
    compareHsv([randomFloat(), randomFloat(), randomFloat()], [1, 6, 12], true);
  }
  console.log(`OK: WAT 945 (color_hsv_to_rgb), ${hsvExact + hsvNaN} kasus: ${hsvExact} identik byte demi byte, ${hsvNaN} hanya berbeda representasi NaN.`);

  // Nilai eksplisit ABI Rust dituliskan ke lokasi yang dibaca WAT asli.
  const rgbaPointer = 1025;
  const writeRgba = (pointer, rgba) => {
    rgba.forEach((value, i) => referenceView.setFloat32(pointer + 4 * i, value, true));
  };
  const packedCounts = new Map(colorFunctions.slice(1).map(([id, name]) => [name, { id, count: 0 }]));
  const comparePacked = (name, actualArgs, originalArgs) => {
    const record = packedCounts.get(name);
    assert.equal(wasmExports[name](...actualArgs) >>> 0, original[name](...originalArgs) >>> 0,
      `WAT ${record.id}: ${actualArgs}`);
    record.count += 1;
  };
  const comparePalette = (rgba, opacity, scale, packed, sample) => {
    const statePointer = sample % 2 === 0 ? 8192 : 12288;
    const index = [-1, 0, 1, 8][sample % 4];
    referenceView.setUint32(441888, statePointer, true);
    referenceView.setFloat32(statePointer + 2956, scale, true);
    writeRgba(rgbaPointer, rgba);
    writeRgba(statePointer + 3196 + 16 * index, rgba);
    comparePacked("color_pack_rgba", rgba, [rgbaPointer]);
    comparePacked("color_pack_rgba_scaled", [...rgba, scale], [rgbaPointer]);
    comparePacked("color_scale_packed_alpha", [packed, scale], [packed]);
    comparePacked("color_pack_palette_color", [...rgba, opacity, scale], [index, opacity]);
  };
  for (const scale of colorEdges) {
    for (const alpha of colorEdges) {
      for (const opacity of colorEdges) {
        comparePalette([0.125, 0.25, 0.75, alpha], opacity, scale, 0xff123456, 0);
      }
    }
  }
  // Setiap ambang pembulatan byte dan kedua tetangga f32-nya.
  for (let byte = 0; byte < 255; byte += 1) {
    const boundary = toBits((byte + 0.5) / 255);
    for (const delta of [-1, 0, 1]) {
      const x = fromBits(boundary + delta);
      comparePalette([x, x, x, x], 1, 1, (byte << 24) | 0xabcdef, byte);
    }
  }
  for (let alpha = 0; alpha <= 255; alpha += 1) {
    comparePacked("color_blend_opaque", [0x12345678, (alpha << 24) | 0xabcdef],
      [0x12345678, (alpha << 24) | 0xabcdef]);
  }
  for (let i = 0; i < 4096; i += 1) {
    const randomChannel = () => i % 2 === 0 ? randomFloat() : toBits(randomFloat()) / 0xffffffff;
    const rgba = Array.from({ length: 4 }, randomChannel);
    const packed = toBits(randomFloat());
    const source = toBits(randomFloat());
    comparePalette(rgba, randomChannel(), randomChannel(), packed, i);
    comparePacked("color_blend_opaque", [packed, source], [packed, source]);
  }
  for (const [name, { id, count }] of packedCounts) {
    console.log(`OK: WAT ${id} (${name}), ${count} warna terkemas identik bit demi bit.`);
  }
}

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
  `OK: ${scripts.length} skrip Lua identik, regresi geometri dan warna lolos, dan ${rounds} ronde UNO selesai.`,
);
