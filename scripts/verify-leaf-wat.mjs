// Bandingkan fungsi daun Rust dengan badan WAT asli.
// node scripts/verify-leaf-wat.mjs <WAT>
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
const body = (id) => {
  const match = new RegExp(
    `^  \\(func \\(;${id};\\) \\(type \\d+\\)([\\s\\S]*?)(?=^  \\S)`,
    "m",
  ).exec(wat);
  assert.ok(match, `fungsi WAT ${id} tidak ditemukan`);
  return match[1].replace(/\s+$/, "").replace(/\)$/, "");
};
const i32min = -2147483648;
const i32max = 2147483647;

// Setiap entri: id WAT, nama ekspor Rust, daftar argumen.
const vectors = {
  532: { name: "geom_identity_i32", args: [[0, 1, -1, i32min, i32max]] },
  2356: { name: "geom_second_i32", args: [[0, 1, -1, i32min, i32max]] },
  3704: { name: "geom_first_i32", args: [[0, 1, -1, i32min, i32max]] },
  576: { name: "geom_constant_zero_i32", args: [[]] },
  919: { name: "geom_constant_zero_i32", args: [[]] },
  4066: { name: "geom_constant_zero_i32", args: [[]] },
  4520: { name: "geom_constant_zero_i32", args: [[]] },
  6246: { name: "geom_constant_zero_i32", args: [[]] },
  6288: { name: "geom_constant_zero_i32", args: [[]] },
  1146: { name: "geom_constant_one_i32", args: [[]] },
  4542: { name: "geom_constant_one_i32", args: [[]] },
  2302: { name: "geom_constant_two_i32", args: [[]] },
  3943: { name: "geom_constant_three_i32", args: [[]] },
  1472: { name: "geom_constant_four_i32", args: [[]] },
  1464: { name: "geom_constant_127_i32", args: [[]] },
  2334: { name: "geom_constant_minus_one_i32", args: [[]] },
  2381: { name: "geom_constant_minus_one_i32", args: [[]] },
  2962: { name: "geom_constant_minus_one_i32", args: [[]] },
  4370: { name: "geom_constant_zero_i64", args: [[0, 0n, 0], [1, 5n, -1]] },
  5649: { name: "geom_constant_zero_f32", args: [[]] },
  6161: { name: "geom_constant_zero_f32", args: [[]] },
  6142: { name: "geom_constant_one_f32", args: [[]] },
  6114: { name: "geom_constant_0_45_f32", args: [[]] },
  6327: { name: "geom_constant_minus_4_46_f32", args: [[]] },
  6216: { name: "geom_offset_plus_20", args: [[0, 1, -1, i32min, i32max]] },
  2623: {
    name: "geom_classify_f32_exponent",
    args: [[
      0, 1, -1, 0x3f800000, 0x3f7fffff, 0x3f800001, 0x40000000, 0x4b000000,
      0x4b7fffff, 0x4b800000, 0x00000000, 0x7f800000, 0x7fc00000, 0x00800000,
      0x01000000, i32min, i32max, 0x3effffff, 0x3f000000,
    ]],
  },
  2624: {
    name: "geom_classify_f64_exponent",
    args: [[
      0n, 1n, -1n, 0x3fe0000000000000n, 0x3ff0000000000000n, 0x3ff0000000000001n,
      0x4000000000000000n, 0x432fffffffffffffn, 0x4330000000000000n,
      0x4330000000000001n, 0x7ff0000000000000n, -0x3ff0000000000000n,
      0x0000000000000001n, 0x7fffffffffffffffn, -0x8000000000000000n,
      0x40f0000000000000n, 0x40efffffffffffffn, 0x433fffffffffffffn,
    ]],
  },
  1504: {
    name: "geom_round_f64_half_even",
    args: [[
      0, -0, 0.5, -0.5, 1.5, 2.5, -1.5, -2.5, 0.49999999999999994, 1e300,
      4.503599627370496e15, 1.0000000000000002, -3.7, 3.7, 4503599627370495.5,
      Number.NaN, Number.POSITIVE_INFINITY, Number.NEGATIVE_INFINITY, 2 ** -1074,
      2 ** -1075, 1e-300,
    ]],
  },
  1088: {
    name: "geom_cmp_f128",
    args: [
      [0n, 0n, 0n, 0n], [1n, 0n, 2n, 0n], [2n, 0n, 1n, 0n], [1n, 0n, 1n, 0n],
      [-1n, 0n, 0n, 0n], [0n, -1n, 0n, 0n], [0n, 0n, 0n, -1n], [-5n, -1n, -5n, -1n],
      [5n, 1n, 5n, 1n], [3n, 0n, 3n, 1n], [1n, 0x7ff8000000000000n, 0n, 0n],
      [0n, 0n, 1n, 0x7ff8000000000000n],
    ],
  },
  1338: {
    name: "geom_cos_kernel_correction_1338",
    args: [
      [0, 0, 0], [0.5, 0, 0], [0.5, 1, 0], [1, 0, 0], [-1, 0.5, 3],
      [3.141592653589793, 0, 0], [10, 2, -1], [123.456, -0.5, 7],
    ],
  },
  1340: {
    name: "geom_cos_correction_f64",
    args: [
      [0, 0], [0.5, 0], [0.5, 1], [1, 0], [-1, 0.5], [3.141592653589793, 0],
      [1e-10, 0], [10, 2], [123.456, -0.5], [1e300, 0],
    ],
  },
  1364: {
    name: "geom_sin_poly_f64",
    args: [[
      0, 1e-10, -1e-10, 0.1, -0.1, 0.5, -0.5, 1, -1, 3.141592653589793,
      1.5707963267948966, 2, -2, 10, 1e-300, -1e300, Number.NaN,
      Number.POSITIVE_INFINITY, 123.456,
    ]],
  },
  1640: {
    name: "geom_is_special_char_1640",
    args: [[
      0, 9, 10, 11, 13, 20, 23, 33, 34, 43, 50, 51, 54, 56, 57, 69, 101, 102,
      103, 122, 123, 124, 125, 126, 127, 133, 134, 135, 136, 12289, 12290, 12301,
      12539, 65280, 65281, 65307, 65371, 65372, 65373, 65374, 65509, 65510, -1,
      i32min, i32max,
    ]],
  },
  2672: {
    name: "geom_cmp_f128_f64",
    args: [
      [0n, 0n, 0n], [1n, 0n, 2n], [2n, 0n, 1n], [1n, 0n, 1n], [-1n, 0n, 0n],
      [0n, -1n, 0n], [0n, 0n, -1n], [5n, 1n, 5n], [3n, 0n, 3n],
      [1n, 0x7ff8000000000000n, 0n], [0n, 0n, 1n], [5n, 0n, 3n], [3n, 0n, 5n],
    ],
  },
  1986: {
    name: "geom_is_id_set_1986",
    args: [[
      7675, 7676, 7677, 7678, 7679, 7680, 7681, 7682, 7683, 9610, 9609, 9611,
      0, -1, i32min, i32max,
    ]],
  },
};
const ids = Object.keys(vectors).map(Number);
const refIds = [...ids, 2542];
const reference = `(module
  ${refIds.map((id) => `(func $f${id} (export "f${id}")${body(id).replace(/\s+$/, "")})`).join("\n")}
)`;
const temp = mkdtempSync(join(tmpdir(), "regrowtopia-leaf-"));
let original;
try {
  const path = join(temp, "leaf.wasm");
  execFileSync("wat2wasm", ["-", "-o", path], { input: reference });
  ({ instance: { exports: original } } = await WebAssembly.instantiate(readFileSync(path)));
} finally {
  rmSync(temp, { recursive: true });
}
let cases = 0;
for (const id of ids) {
  const { name, args } = vectors[id];
  const fn = rust[name];
  assert.equal(typeof fn, "function", `ekspor ${name} tidak ditemukan`);
  for (const call of args) {
    const ref = original[`f${id}`];
    assert.equal(typeof ref, "function", `ekspor rujukan f${id} tidak ditemukan`);
    const want = ref(...call);
    const got = fn(...call);
    if (typeof want === "bigint") {
      assert.equal(BigInt(got), want, `${id}(${call})`);
    } else if (Number.isInteger(want)) {
      assert.equal(got | 0, want | 0, `${id}(${call})`);
    } else {
      assert.equal(Object.is(got, want), true, `${id}(${call})`);
    }
    cases++;
  }
}
// 2542: geser kiri i64 dengan perilaku WAT.
{
  const shift = rust.geom_shl_i64_wat;
  for (const value of [0n, 1n, -1n, 0x7fffffffffffffffn, -0x8000000000000000n]) {
    for (const amount of [0n, 1n, 62n, 63n, 64n, 65n, -1n, -63n, -62n, -64n, -65n]) {
      const want = BigInt(original.f2542(value, amount));
      assert.equal(shift(value, amount), want, `2542(${value},${amount})`);
      cases++;
    }
  }
}
console.log(`OK: ${cases} kasus daun identik dengan WAT (532/2356/3704/576/919/4066/4520/6246/6288/1146/4542/2302/3943/1472/1464/2334/2381/2962/4370/5649/6161/6142/6114/6327/6216/2623/2624/1986/2542).`);
