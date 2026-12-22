// Verifikasi bit-exact fungsi hasil translasi literal (scripts/wat2rust.mjs) terhadap WAT asli.
// Pakai: node scripts/verify-generated-wat.mjs <WAT> <id> [n]
// Alur: generate Rust -> crate sementara -> bandingkan bit keluaran vs instance Wasm rujukan.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync, mkdirSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const [watPath, idArg, nArg] = process.argv.slice(2);
const id = Number(idArg);
const N = Number(nArg || 500);
const wat = readFileSync(watPath, "utf8");

const match = new RegExp(`^  \\(func \\(;${id};\\) \\(type \\d+\\)([\\s\\S]*?)(?=^  \\S)`, "m").exec(wat);
assert.ok(match, `fungsi WAT ${id} tidak ditemukan`);
const header = match[1].split("\n").slice(0, 3).join("\n");
const params = (/\(param([^)]*)\)/.exec(header)?.[1] || "").trim().split(/\s+/).filter(Boolean);
const results = (/\(result([^)]*)\)/.exec(header)?.[1] || "").trim().split(/\s+/).filter(Boolean);

const work = mkdtempSync(join(tmpdir(), `v${id}-`));
const crate = join(work, "c");
mkdirSync(join(crate, "src"), { recursive: true });

const rust = execFileSync("node", [join("scripts", "wat2rust.mjs"), watPath, String(id)], {
  encoding: "utf8",
});
writeFileSync(join(crate, "src", "lib.rs"), rust);
writeFileSync(
  join(crate, "Cargo.toml"),
  `[package]\nname = "v${id}"\nversion = "0.1.0"\nedition = "2021"\n`,
);

const parseArg = (t, e) =>
  t === "f32" ? `f32::from_bits(u32::from_str_radix(${e},16).unwrap())`
  : t === "f64" ? `f64::from_bits(u64::from_str_radix(${e},16).unwrap())`
  : t === "i32" ? `(u32::from_str_radix(${e},16).unwrap() as i32)`
  : `(u64::from_str_radix(${e},16).unwrap() as i64)`;
const rt = results[0];
const fmtRes =
  rt === "f32" ? `format!("{:08x}", r.to_bits())`
  : rt === "f64" ? `format!("{:016x}", r.to_bits())`
  : rt === "i64" ? `format!("{:016x}", r as u64)`
  : rt ? `format!("{:08x}", r as u32)`
  : `String::new()`;
// trap (unreachable / pembagian nol) dicetak "trap" dan tak dibandingkan bit-nya.
const catchFn = rt ? `std::panic::catch_unwind(|| wat_${id}(${params.map((t, k) => parseArg(t, `p[${k}]`)).join(", ")}))` : null;

writeFileSync(
  join(crate, "src", "main.rs"),
  `include!("lib.rs");
use std::io::Read;
fn main() {
    let mut inp = String::new();
    std::io::stdin().read_to_string(&mut inp).unwrap();
    let mut out = String::new();
    for line in inp.lines() {
        let p: Vec<&str> = line.split_whitespace().collect();
        if p.len() < ${params.length} { continue; }
        ${rt
          ? `let r = match ${catchFn} {
            Ok(r) => r,
            Err(_) => { out.push_str("trap\\n"); continue; }
        };`
          : `let _ = std::panic::catch_unwind(|| wat_${id}(${params.map((t, k) => parseArg(t, `p[${k}]`)).join(", ")}));`}
        out.push_str(&${fmtRes});
        out.push('\\n');
    }
    print!("{out}");
}
`,
);
execFileSync("cargo", ["build", "--quiet", "--offline"], { cwd: crate, stdio: "inherit" });
const bin = join(crate, "target", "debug", `v${id}`);

// --- rujukan Wasm (target + callee transien, nama simbolik) ---
writeFileSync(join(work, "ref.wat"), execFileSync("node", [join("scripts", "wat2rust.mjs"), watPath, String(id), "--ref"], { encoding: "utf8" }));
execFileSync("wat2wasm", [join(work, "ref.wat"), "-o", join(work, "ref.wasm")]);
const {
  instance: { exports: ref },
} = await WebAssembly.instantiate(readFileSync(join(work, "ref.wasm")));

// --- kasus uji ---
const edge = {
  i32: [0, 1, 2, 0xffffffff, 0x7fffffff, 0x80000000, 65, 97, 122, 32, 255, 128, 0x7f],
  i64: [0n, 1n, 2n, 0xffffffffffffffffn, 0x7fffffffffffffffn, 0x8000000000000000n, 0xffffffffn],
  f32: [0, 1, 0x7f800000, 0xff800000, 0x7fc00000, 0x3f800000, 0xbf800000, 0x00000001,
    0x80000001, 0x7f7fffff, 0x00800000, 0x40000000, 0x40400000, 0x41200000, 0x3f000000],
  f64: [0n, 1n, 0x7ff0000000000000n, 0xfff0000000000000n, 0x7ff8000000000000n,
    0x3ff0000000000000n, 0xbff0000000000000n, 1n, 0x7fefffffffffffffn,
    0x0010000000000000n, 0x4000000000000000n, 0x4008000000000000n, 0x4024000000000000n],
};
// i32/i64/f32 dipakai sebagai bit-pattern, jadi cetak unsigned (negatif → "f..." bukan "-f...").
const hexOf = (t, v) =>
  t === "i32" || t === "f32" ? (v >>> 0).toString(16).padStart(8, "0")
  : t === "i64" ? BigInt.asUintN(64, BigInt(v)).toString(16).padStart(16, "0")
  : v.toString(16).padStart(16, "0");
const toJs = (t, v) =>
  t === "i32" ? Number(BigInt.asIntN(32, BigInt(v)))
  : t === "i64" ? BigInt.asIntN(64, BigInt(v))
  : t === "f32" ? new Float32Array(new Uint32Array([Number(v)]).buffer)[0]
  : new Float64Array(new BigUint64Array([BigInt(v)]).buffer)[0];

let seed = 12345;
const rnd = () => (seed = (seed * 1103515245 + 12345) >>> 0);
const randomOf = (t) =>
  t === "i32" ? rnd()
  : t === "i64" ? (BigInt(rnd()) << 32n) | BigInt(rnd())
  : t === "f32" ? ((rnd() % 200 + 30) << 23) | (rnd() & 0x7fffff) | ((rnd() & 1) << 31)
  : (BigInt(rnd() % 200 + 30) << 52n) | (BigInt(rnd() & 0xfffff) << 32n) | BigInt(rnd());

const cases = [];
if (params.length === 0) cases.push([]);
else if (params.length === 1) for (const v of edge[params[0]]) cases.push([v]);
else {
  // cartesian edge (dibatasi) lalu acak
  const limit = params.map(() => 6);
  const rec = (k, acc) => {
    if (k === params.length) return cases.push([...acc]);
    for (let i = 0; i < Math.min(limit[k], edge[params[k]].length); i++) rec(k + 1, [...acc, edge[params[k]][i]]);
  };
  rec(0, []);
  for (let k = 0; k < N; k++) cases.push(params.map((t) => randomOf(t)));
}

const input = cases.map((c) => c.map((v, k) => hexOf(params[k], v)).join(" ")).join("\n");
const out = execFileSync(bin, { input }).toString().trim().split("\n");

const wasmBits = (args) => {
  let r;
  try {
    r = ref.f(...args);
  } catch {
    // Wasm trap → pembanding hanya cocok dengan hasil "trap".
    return "trap";
  }
  if (!rt) return "";
  if (rt === "i32") return (r >>> 0).toString(16).padStart(8, "0");
  if (rt === "i64") return BigInt.asUintN(64, r).toString(16).padStart(16, "0");
  if (rt === "f32") {
    const dv = new DataView(new ArrayBuffer(4));
    dv.setFloat32(0, r);
    return dv.getUint32(0).toString(16).padStart(8, "0");
  }
  const dv = new DataView(new ArrayBuffer(8));
  dv.setFloat64(0, r);
  return dv.getBigUint64(0).toString(16).padStart(16, "0");
};

let bad = 0;
for (let k = 0; k < cases.length; k++) {
  const want = wasmBits(cases[k].map((v, j) => toJs(params[j], v)));
  const got = out[k] || "";
  if (got !== want) {
    if (bad < 8) console.log(`MISMATCH #${k} args=${input.split("\n")[k]} got=${got} want=${want}`);
    bad++;
  }
}
rmSync(work, { recursive: true });
console.log(`id=${id} params=${params.join(",")} total=${cases.length} mismatch=${bad}`);
process.exit(bad ? 1 : 0);
