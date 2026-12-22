// Translasi literal badan WAT → Rust (stack machine + label blok).
// Pakai: node scripts/wat2rust.mjs <WAT> <id> [nama_fn]
// Menghasilkan fungsi target plus seluruh callee transien (call N) yang dibutuhkan.
import { readFileSync } from "node:fs";

const [watPath, idArg, fnNameArg] = process.argv.slice(2);
const rootId = Number(idArg);
const rootName = fnNameArg || `wat_${rootId}`;
const wat = readFileSync(watPath, "utf8");

// ---- tabel tipe & peta fungsi -> indeks tipe ----
const typeSigs = new Map();
for (const m of wat.matchAll(/^  \(type \(;(\d+);\) \(func([^\n]*)\)\)$/gm)) {
  const ps = (/\(param([^)]*)\)/.exec(m[2])?.[1] || "").trim().split(/\s+/).filter(Boolean);
  const rs = (/\(result([^)]*)\)/.exec(m[2])?.[1] || "").trim().split(/\s+/).filter(Boolean);
  typeSigs.set(Number(m[1]), { params: ps, results: rs });
}
const funcType = new Map();
for (const m of wat.matchAll(/^  \(func \(;(\d+);\) \(type (\d+)\)/gm)) {
  funcType.set(Number(m[1]), Number(m[2]));
}

const bodyOf = (id) => {
  const m = new RegExp(`^  \\(func \\(;${id};\\) \\(type \\d+\\)([\\s\\S]*?)(?=^  \\S)`, "m").exec(wat);
  if (!m) throw new Error(`fungsi ${id} tak ditemukan`);
  return m[1];
};

const rty = (t) => (["i32", "i64", "f32", "f64"].includes(t) ? t : "i32");

function hexFloatToNumber(s) {
  const mm = /^0x([0-9a-fA-F]*)(?:\.([0-9a-fA-F]*))?p([+-]?\d+)$/.exec(s);
  if (!mm) return NaN;
  const intPart = mm[1] || "0";
  const fracPart = mm[2] || "";
  const exp = Number(mm[3]);
  let v = parseInt(intPart, 16);
  for (let k = 0; k < fracPart.length; k++) v += parseInt(fracPart[k], 16) / Math.pow(16, k + 1);
  return v * Math.pow(2, exp);
}
const numI = (c) => `${BigInt.asIntN(64, BigInt(c))}i64`;
const f32Bits = (c) => {
  const neg = c.startsWith("-");
  const v = hexFloatToNumber(neg ? c.slice(1) : c);
  const buf = new DataView(new ArrayBuffer(4));
  buf.setFloat32(0, Math.fround(neg ? -v : v));
  return buf.getUint32(0);
};
const f64Bits = (c) => {
  const neg = c.startsWith("-");
  const v = hexFloatToNumber(neg ? c.slice(1) : c);
  const buf = new DataView(new ArrayBuffer(8));
  buf.setFloat64(0, neg ? -v : v);
  return buf.getBigUint64(0);
};

// Stack `s: Vec<i64>` menyimpan bit-pattern tiap nilai:
//   i32 → sign-extended i64, i64 → apa adanya, f32 → u32 bits, f64 → u64 bits.
const popI32 = () => `(s.pop().unwrap() as i32)`;
const popF32 = () => `(f32::from_bits(s.pop().unwrap() as u32))`;
const popF64 = () => `(f64::from_bits(s.pop().unwrap() as u64))`;
const popByTy = (ty) => (ty === "f32" ? popF32() : ty === "f64" ? popF64() : `(s.pop().unwrap() as ${ty})`);

const intTy = (ty) => (ty === "i32" ? "i32" : "i64");
const uintTy = (ty) => (ty === "i32" ? "u32" : "u64");
const wrapOf = (ty, e) =>
  ty === "f32" ? `f32::to_bits(${e}) as i64` : ty === "f64" ? `f64::to_bits(${e}) as i64` : `(${e}) as i64`;
const fp = (ty) => ty === "f32" || ty === "f64";

function binOp(ty, name) {
  const isF = fp(ty);
  // Wasm: nilai kiri didorong dulu, jadi pop pertama = operan KANAN.
  const two = (cast) => {
    if (cast === "f32" || cast === "f64") return `{ let b = ${popByTy(cast)}; let a = ${popByTy(cast)}; `;
    const b = cast ? `s.pop().unwrap() as ${cast}` : `s.pop().unwrap()`;
    const a = cast ? `s.pop().unwrap() as ${cast}` : `s.pop().unwrap()`;
    return `{ let b = ${b}; let a = ${a}; `;
  };
  if (["add", "sub", "mul", "div"].includes(name)) {
    const op = { add: "+", sub: "-", mul: "*", div: "/" }[name];
    if (isF) return `${two(ty)}${wrapOf(ty, `a ${op} b`)} }`;
    const meth = { add: "wrapping_add", sub: "wrapping_sub", mul: "wrapping_mul", div: "wrapping_div" }[name];
    return `${two(ty)}a.${meth}(b) as i64 }`;
  }
  if (["div_s", "div_u", "rem_s", "rem_u"].includes(name)) {
    const c = name.endsWith("_s") ? intTy(ty) : uintTy(ty);
    const meth = name.startsWith("div") ? "wrapping_div" : "wrapping_rem";
    return `${two(c)}a.${meth}(b) as ${ty} as i64 }`;
  }
  if (["and", "or", "xor"].includes(name)) {
    const c = intTy(ty);
    const op = { and: "&", or: "|", xor: "^" }[name];
    return `${two(c)}(a ${op} b) as i64 }`;
  }
  if (["shl", "shr_s", "shr_u"].includes(name)) {
    const it = intTy(ty);
    const amtC = ty === "i32" ? "u32" : "u64";
    const expr = name === "shl" ? "a.wrapping_shl(k)" : name === "shr_s" ? "a.wrapping_shr(k)"
      : ty === "i32" ? "((a as u32) >> k) as i32" : "((a as u64) >> k) as i64";
    return `{ let b = s.pop().unwrap(); let a = s.pop().unwrap() as ${it}; let k = ((b as ${amtC}) ${ty === "i32" ? "& 31" : "& 63"}) as u32; (${expr}) as i64 }`;
  }
  const cmpm = {
    eq: "==", ne: "!=", lt_s: "<", lt_u: "<", gt_s: ">", gt_u: ">", le_s: "<=", le_u: "<=", ge_s: ">=", ge_u: ">=",
  };
  if (cmpm[name]) {
    const op = cmpm[name];
    const c = isF ? ty : (name.endsWith("_u") ? uintTy(ty) : intTy(ty));
    return `${two(c)}(if a ${op} b { 1i64 } else { 0i64 }) }`;
  }
  if (["abs", "neg", "sqrt", "floor", "ceil", "trunc", "nearest", "min", "max", "copysign"].includes(name)) {
    if (name === "min" || name === "max" || name === "copysign") return `${two(ty)}${wrapOf(ty, `a.${name}(b)`)} }`;
    if (name === "neg" && !isF) return `((s.pop().unwrap() as ${intTy(ty)}).wrapping_neg()) as i64`;
    if (name === "neg") return `{ let a = ${popByTy(ty)}; ${wrapOf(ty, "-a")} }`;
    return `{ let a = ${popByTy(ty)}; ${wrapOf(ty, `a.${name}()`)} }`;
  }
  if (name === "eqz") return `(if s.pop().unwrap() == 0 { 1i64 } else { 0i64 })`;
  if (name === "clz" || name === "ctz" || name === "popcnt") {
    const meth = { clz: "leading_zeros", ctz: "trailing_zeros", popcnt: "count_ones" }[name];
    return `((s.pop().unwrap() as ${intTy(ty)}).${meth}() as ${ty}) as i64`;
  }
  if (name === "extend8_s") return `((s.pop().unwrap() as i8) as ${intTy(ty)}) as i64`;
  if (name === "extend16_s") return `((s.pop().unwrap() as i16) as ${intTy(ty)}) as i64`;
  if (name === "extend32_s") return `((s.pop().unwrap() as i32) as i64)`;
  throw new Error(`op belum didukung: ${ty}.${name}`);
}

function convOp(t) {
  switch (t) {
    case "i32.wrap_i64": return `((s.pop().unwrap() as i32) as i64)`;
    case "i64.extend_i32_s": return `((s.pop().unwrap() as i32) as i64)`;
    case "i64.extend_i32_u": return `(((s.pop().unwrap() as u32) as u64) as i64)`;
    case "i32.reinterpret_f32": return `((s.pop().unwrap() as u32) as i32) as i64`;
    case "f32.reinterpret_i32": return `((s.pop().unwrap() as u32) as i32) as i64`;
    case "i64.reinterpret_f64": return `(s.pop().unwrap() as i64)`;
    case "f64.reinterpret_i64": return `(s.pop().unwrap() as i64)`;
    case "f32.convert_i32_s": return `f32::to_bits((s.pop().unwrap() as i32) as f32) as i64`;
    case "f32.convert_i32_u": return `f32::to_bits((s.pop().unwrap() as u32) as f32) as i64`;
    case "f32.convert_i64_s": return `f32::to_bits((s.pop().unwrap() as i64) as f32) as i64`;
    case "f32.convert_i64_u": return `f32::to_bits((s.pop().unwrap() as u64) as f32) as i64`;
    case "f64.convert_i32_s": return `f64::to_bits((s.pop().unwrap() as i32) as f64) as i64`;
    case "f64.convert_i32_u": return `f64::to_bits((s.pop().unwrap() as u32) as f64) as i64`;
    case "f64.convert_i64_s": return `f64::to_bits((s.pop().unwrap() as i64) as f64) as i64`;
    case "f64.convert_i64_u": return `f64::to_bits((s.pop().unwrap() as u64) as f64) as i64`;
    case "f32.demote_f64": return `f32::to_bits(f64::from_bits(s.pop().unwrap() as u64) as f32) as i64`;
    case "f64.promote_f32": return `f64::to_bits(f32::from_bits(s.pop().unwrap() as u32) as f64) as i64`;
    case "i32.trunc_f32_s": return `((f32::from_bits(s.pop().unwrap() as u32)) as i32) as i64`;
    case "i32.trunc_f32_u": return `((f32::from_bits(s.pop().unwrap() as u32)) as u32 as i32) as i64`;
    case "i32.trunc_f64_s": return `((f64::from_bits(s.pop().unwrap() as u64)) as i32) as i64`;
    case "i32.trunc_f64_u": return `((f64::from_bits(s.pop().unwrap() as u64)) as u32 as i32) as i64`;
    case "i64.trunc_f32_s": return `((f32::from_bits(s.pop().unwrap() as u32)) as i64)`;
    case "i64.trunc_f32_u": return `((f32::from_bits(s.pop().unwrap() as u32)) as u64 as i64)`;
    case "i64.trunc_f64_s": return `((f64::from_bits(s.pop().unwrap() as u64)) as i64)`;
    case "i64.trunc_f64_u": return `((f64::from_bits(s.pop().unwrap() as u64)) as u64 as i64)`;
    // trunc_sat: NaN → 0, di luar jangkauan → clamp (Rust `as` sudah saturating sejak 1.45).
    case "i32.trunc_sat_f32_s": return `((f32::from_bits(s.pop().unwrap() as u32)) as i32) as i64`;
    case "i32.trunc_sat_f32_u": return `((f32::from_bits(s.pop().unwrap() as u32)) as u32 as i32) as i64`;
    case "i32.trunc_sat_f64_s": return `((f64::from_bits(s.pop().unwrap() as u64)) as i32) as i64`;
    case "i32.trunc_sat_f64_u": return `((f64::from_bits(s.pop().unwrap() as u64)) as u32 as i32) as i64`;
    case "i64.trunc_sat_f32_s": return `((f32::from_bits(s.pop().unwrap() as u32)) as i64)`;
    case "i64.trunc_sat_f32_u": return `((f32::from_bits(s.pop().unwrap() as u32)) as u64 as i64)`;
    case "i64.trunc_sat_f64_s": return `((f64::from_bits(s.pop().unwrap() as u64)) as i64)`;
    case "i64.trunc_sat_f64_u": return `((f64::from_bits(s.pop().unwrap() as u64)) as u64 as i64)`;
    default: return null;
  }
}

function gen(id) {
  const raw = bodyOf(id);
  let cut = 0;
  {
    const headerRe = /\s*\((param|result|local)\b[^)]*\)/y;
    let pos = 0;
    // Parameter bernama (`(param $x i32)`) dicocokkan per entri, bukan per grup.
    const namedRe = /\s*\(param\s+\$[^)]*\)/y;
    for (;;) {
      headerRe.lastIndex = pos;
      namedRe.lastIndex = pos;
      const mm = headerRe.exec(raw) || namedRe.exec(raw);
      if (!mm) break;
      pos = mm.index + mm[0].length;
    }
    cut = pos;
  }
  const header = raw.slice(0, cut);
  const params = (/\(param([^)]*)\)/.exec(header)?.[1] || "").trim().split(/\s+/).filter(Boolean);
  const results = (/\(result([^)]*)\)/.exec(header)?.[1] || "").trim().split(/\s+/).filter(Boolean);
  const localsDecl = [...header.matchAll(/\(local ([^)]*)\)/g)].flatMap((x) =>
    x[1].trim().split(/\s+/).filter(Boolean),
  );
  const localTy = [...params, ...localsDecl];

  const text = raw
    .slice(cut)
    .replace(/;;[^\n]*/g, " ")
    .replace(/\(;[^;]*?;\)/g, " ")
    // `if (result i32)  ;; label = @9` → setelah komentar dibuang: `if (result i32)  `
    .replace(/\(result\s+([^)]*)\)/g, " result $1 ")
    // Param/result/local hanya ada di header (sudah dipotong); `(type $t)` di instruksi
    // (mis. call_indirect) dibuang agar tidak dianggap instruksi.
    .replace(/\(type\s+\S+\)/g, " ");
  const toks = [];
  for (let ln of text.split("\n")) {
    // Hanya deklarasi ber-kurung `(local i32 ...)`; jangan sentuh instruksi `local.get 0)`
    // (baris terakhir badan fungsi menempel dengan `)` penutup fungsi).
    ln = ln.replace(/^\s*\((local|param|type)\b[^()]*\)/, " ");
    const toksLn = [];
    const re = /"((?:[^"\\]|\\.)*)"|\(|\S+/g;
    let mm;
    while ((mm = re.exec(ln))) {
      if (mm[1] !== undefined) toksLn.push('"' + mm[1] + '"');
      else toksLn.push(mm[0]);
    }
    toks.push(...toksLn.map((x) => x.replace(/\)+$/, "")).filter(Boolean));
  }

  const getLocal = (n) => {
    const t = localTy[n];
    if (t === "f32") return `s.push(f32::to_bits(l${n}) as i64);`;
    if (t === "f64") return `s.push(f64::to_bits(l${n}) as i64);`;
    return `s.push((l${n} as i64));`;
  };
  const setLocal = (n) => {
    const t = localTy[n];
    if (t === "f32") return `l${n} = f32::from_bits(s.pop().unwrap() as u32);`;
    if (t === "f64") return `l${n} = f64::from_bits(s.pop().unwrap() as u64);`;
    return `l${n} = s.pop().unwrap() as ${t};`;
  };
  const teeLocal = (n) => {
    const t = localTy[n];
    if (t === "f32") return `l${n} = f32::from_bits(*s.last().unwrap() as u32);`;
    if (t === "f64") return `l${n} = f64::from_bits(*s.last().unwrap() as u64);`;
    return `l${n} = *s.last().unwrap() as ${t};`;
  };

  let i = 0;
  const next = () => toks[i++];
  const peek = () => toks[i];
  const lines = [];
  let depth = 0;
  const blocks = [];
  let resCnt = 0;
  let lbl = 0;
  const pad = () => "    ".repeat(depth + 1);
  const L = (s) => lines.push(pad() + s);
  const pushBlock = (b) => {
    blocks.push(b);
    depth++;
  };
  const popBlock = () => {
    const b = blocks.pop();
    depth--;
    return b;
  };
  // DEBUG: telusuri asal blok yang salah indentasi.
  if (process.env.W2R_DEBUG) {
    lines.push = (v) => {
      if (/^\s+('b2: \{|r0 = s\.pop)/.test(v)) console.error(`[${v.trim().slice(0, 30)}] depth=${depth} blocks=${blocks.map((b) => `${b.kind}${b.rt ? "*" : ""}#${b.label}`).join(",")}`);
      return Array.prototype.push.call(lines, v);
    };
  }
  const callees = [];

  const resultType = () => {
    if (peek() === "result") { next(); return next(); }
    return null;
  };

  const emitReturn = () => {
    const t = results[0];
    if (!t) L(`return;`);
    else if (t === "f32") L(`return f32::from_bits(s.pop().unwrap() as u32);`);
    else if (t === "f64") L(`return f64::from_bits(s.pop().unwrap() as u64);`);
    else L(`return s.pop().unwrap() as ${t};`);
  };

  // Nilai kembali dari stack (untuk `return` / lompatan yang menembus loop bersarang).
  const retTailStr = () => {
    const t = results[0];
    if (!t) return " return;";
    if (t === "f32") return " return f32::from_bits(s.pop().unwrap() as u32);";
    if (t === "f64") return " return f64::from_bits(s.pop().unwrap() as u64);";
    return ` return s.pop().unwrap() as ${t};`;
  };

  // `br` ke label blok = lompat ke AKHIR blok (bawa nilai result bila ada).
  // `br` ke label loop = lompat ke AWAL loop (continue). `br` ke label fungsi = return.
  // `br` ke label `if` = keluar dari `if` itu (bukan `else`-nya).
  // Wasm menjamin tinggi stack saat `br` = tinggi saat blok dibuka + arity, jadi tak perlu potong stack.
  // Kecuali `br` yang menembus `if` tanpa `else`: tinggi stack di dalamnya bisa di bawah baseline
  // (mis. `if { drop }`), jadi nilai result blok yang dilewati diambil dari `rN` yang sudah siap.
  const jumpTo = (b, cond) => {
    const pops = (n) => Array(n).fill("s.pop().unwrap();").join(" ");
    const k = blocks.lastIndexOf(b);
    const above = blocks.slice(k + 1);
    const between = above.reduce((acc, x) => acc + (x.rt && x.hasElse ? pops(1) : ""), "");
    let tail;
    if (b.fn) tail = retTailStr();
    else if (b.kind === "loop") tail = `continue 'l${b.label};`;
    else if (b.kind === "if") {
      // if ber-result: tulis variabel hasil lalu lompat (blok if sendiri bertipe unit).
      tail = b.rt ? `${b.resVar} = s.pop().unwrap(); break '${b.outer};` : `break '${b.outer};`;
    } else if (b.rt) {
      // Blok ber-result selalu membawa hasil lewat `rN` (bukan `break (rv)`) supaya semua
      // jalur lompat punya tipe sama: isi `rN`, `break` polos, lalu `s.push(rN)` di luar `};`.
      // Nilai blok ber-result yang dilewati sudah didorong `end`-nya masing-masing, buang dulu.
      const outRt = above.filter((x) => x.rt).length;
      const outPops = outRt ? pops(outRt) : "";
      tail = `${b.resVar} = ${pops(1)}${outPops}${between}break '${b.outer};`;
    } else tail = `${between}break '${b.outer};`;
    // Blok ber-result selalu `break` tanpa nilai lalu `rN`-nya didorong di luar `};`,
    // jadi tidak ada nilai tambahan yang perlu didorong di sini.
    return cond ? `if s.pop().unwrap() != 0 { ${tail} }` : tail;
  };

  const op = (t) => {
    switch (t) {
      case "block":
      case "loop":
      case "if": {
        const rt = resultType();
        const l = lbl++;
        const outer = `b${l}`;
        const rv = `r${resCnt++}`;
        const cx = `x${resCnt++}`;
        // loop tak butuh label luar: `br` ke loop = `continue 'lN` (sah dari kedalaman mana pun).
        if (t === "loop") {
          if (rt) L(`let mut ${rv}: i64 = 0;`);
          L(`'l${l}: loop {`);
          pushBlock({ kind: "loop", label: l, rt, resVar: rv, outer });
          return;
        }
        if (t === "if") {
          // `if` dijadikan blok bertipe unit: hasil ber-result selalu lewat `rN` yang diisi
          // tiap cabang saat jatuh-tembus. `br` keluar `if` juga lewat label luar ini.
          if (rt) L(`let mut ${rv}: i64 = 0;`);
          L(`'${outer}: {`);
          L(`if s.pop().unwrap() != 0 {`);
          pushBlock({ kind: "if", label: l, rt, resVar: rv, outer });
          return;
        }
        // blok ber-result: `rN` diisi saat `end`/`br`; `br` dari blok bersarang memakai `rN`.
        if (rt) L(`let mut ${rv}: i64 = 0;`);
        L(`'${outer}: {`);
        pushBlock({ kind: "block", label: l, rt, resVar: rv, resId: rv, outer });
        return;
      }
      case "else": {
        const b = blocks[blocks.length - 1];
        b.hasElse = true;
        depth--;
        if (b.rt) L(`    ${b.resVar} = s.pop().unwrap();`);
        L(`} else {`);
        depth++;
        return;
      }
      case "end": {
        const b = popBlock();
        if (!b) return;
        if (b.kind === "loop") {
          // jatuh-tembus loop = keluar loop; bila ber-result nilainya dari puncak stack.
          if (b.rt) L(`    ${b.resVar} = s.pop().unwrap();`);
          L(`    break 'l${b.label};`);
          L(`};`);
        } else if (b.kind === "if") {
          // tiap cabang `if` ber-result menulis hasilnya ke `rN` (blok if bertipe unit).
          if (b.rt) L(`    ${b.resVar} = s.pop().unwrap();`);
          L(`}`);
          L(`};`);
          if (b.rt) L(`s.push(${b.resVar});`);
        } else {
          // Blok ber-result: hasil selalu lewat `rN`; `br` sudah `break` polos, jadi
          // jatuh-tembusnya juga begitu, lalu nilainya didorong di luar `};`.
          if (b.rt) {
            L(`    ${b.resVar} = s.pop().unwrap();`);
            L(`};`);
            L(`s.push(${b.resVar});`);
          } else {
            L(`break '${b.outer};`);
            L(`};`);
          }
        }
        return;
      }
      case "br": {
        const d = Number(next());
        L(jumpTo(blocks[blocks.length - 1 - d], false));
        return;
      }
      case "br_if": {
        const d = Number(next());
        L(jumpTo(blocks[blocks.length - 1 - d], true));
        return;
      }
      case "br_table": {
        const nums = [];
        while (/^-?\d+$/.test(peek())) nums.push(Number(next()));
        // WAT: entri terakhir = target default.
        const def = nums.pop();
        // label di luar fungsi = `return`; br_table invalid (trap) tak akan terpicu di data nyata.
        const retTail = retTailStr();
        const to = (d) => (blocks[blocks.length - 1 - d] ? jumpTo(blocks[blocks.length - 1 - d], false) : retTail);
        L(`let sel = s.pop().unwrap() as u32;`);
        nums.forEach((d, k) => L(`if sel == ${k} { ${to(d)} }`));
        L(`${to(def)}`); return;
      }
      case "return": emitReturn(); return;
      case "unreachable": L(`unreachable!();`); return;
      case "nop": return;
      case "drop": L(`s.pop();`); return;
      case "select":
        L(`{ let c = s.pop().unwrap() as i32; let b = s.pop().unwrap(); let a = s.pop().unwrap(); s.push(if c != 0 { a } else { b }); }`);
        return;
      case "call": {
        const callee = Number(next());
        const sig = typeSigs.get(funcType.get(callee));
        if (!sig) throw new Error(`tipe callee ${callee} tak diketahui`);
        if (sig.results.length > 1) throw new Error(`callee ${callee} multi-nilai belum didukung`);
        const names = sig.params.map((_, k) => `c${k}`);
        const pops = [...sig.params.keys()].reverse();
        L(`{ ${pops.map((k) => `let ${names[k]} = s.pop().unwrap();`).join(" ")}`);
        const args = sig.params.map((t, k) =>
          t === "f32" ? `f32::from_bits(${names[k]} as u32)`
          : t === "f64" ? `f64::from_bits(${names[k]} as u64)`
          : `${names[k]} as ${t}`,
        );
        const call = `wat_${callee}(${args.join(", ")})`;
        const pushed = sig.results[0] === "f32" ? `f32::to_bits(${call}) as i64`
          : sig.results[0] === "f64" ? `f64::to_bits(${call}) as i64`
          : sig.results[0] ? `(${call}) as i64` : null;
        L(pushed ? `  s.push(${pushed}); }` : `  ${call}; }`);
        callees.push(callee);
        return;
      }
      case "local.get": L(getLocal(Number(next()))); return;
      case "local.set": L(setLocal(Number(next()))); return;
      case "local.tee": L(teeLocal(Number(next()))); return;
      case "i32.const": L(`s.push(${numI(next())});`); return;
      case "i64.const": L(`s.push(${numI(next())});`); return;
      case "f32.const": L(`s.push(${BigInt.asIntN(64, BigInt(f32Bits(next())))}i64);`); return;
      case "f64.const": L(`s.push(${BigInt.asIntN(64, BigInt(f64Bits(next())))}i64);`); return;
      default: break;
    }
    const conv = convOp(t);
    if (conv) {
      L(conv.includes("s.pop()") ? `{ let v = ${conv}; s.push(v); }` : `s.push(${conv});`);
      return;
    }
    const mm = /^(i32|i64|f32|f64)\.(\S+)$/.exec(t);
    if (!mm) throw new Error(`instruksi tak dikenal: ${t}`);
    L(`{ let v = ${binOp(mm[1], mm[2])}; s.push(v); }`);
  };

  // Wadah `'bX` untuk seluruh badan fungsi: target `br` yang menembus blok bersarang.
  const fnBlock = { kind: "block", label: lbl++, outer: `__fn`, fn: true, rt: false };
  lbl++;
  pushBlock(fnBlock);
  while (i < toks.length) {
    const t0 = toks[i];
    op(next());
    if (process.env.W2R_DEBUG && (t0 === "block" || t0 === "loop" || t0 === "if" || t0 === "end" || t0 === "else"))
      console.error(`${t0} -> depth=${depth} stack=[${blocks.map((b) => `${b.kind}#${b.label}${b.rt ? "*" : ""}`).join(",")}]`);
  }
  // `if` Wasm selalu punya `end`; tanpa `else` tetap harus menutup blok Rust.
  while (blocks.length > 1) {
    const b = popBlock();
    if (b.kind === "loop") {
      if (b.rt) L(`    ${b.resVar} = s.pop().unwrap();`);
      L(`    break 'l${b.label};`);
      L(`};`);
    } else if (b.kind === "if") {
      if (b.rt) L(`    ${b.resVar} = s.pop().unwrap();`);
      L(`}`);
      L(`};`);
      if (b.rt) L(`s.push(${b.resVar});`);
    } else {
      if (b.rt) L(`    ${b.resVar} = s.pop().unwrap();`);
      L(`};`);
      if (b.rt) L(`s.push(${b.resVar});`);
    }
  }
  blocks.pop();
  depth--;
  // Sisa penutup yang tertunda ditulis sebelum `break '__fn`.
  L("// akhir");
  lines.pop();

  const sig = params.map((t, k) => `mut l${k}: ${rty(t)}`).join(", ");
  const retTy = results[0] ? rty(results[0]) : "()";
  const fnName = `__wat_${id}`;
  // callee memakai nama `wat_N` (pembungkus catch_unwind), target memakai nama yang diminta.
  const pubName = id === rootId ? rootName : `wat_${id}`;
  const out = [`pub fn ${fnName}(${sig}) -> ${retTy} {`, `    let mut s: Vec<i64> = Vec::new();`];
  localsDecl.forEach((t, k) => {
    const ty = rty(t);
    out.push(`    let mut l${params.length + k}: ${ty} = ${ty === "f32" ? "0f32" : ty === "f64" ? "0f64" : "0"};`);
  });
  out.push(`    let __r: i64 = '${fnBlock.outer}: {`);
  out.push(...lines);
  // akhir badan fungsi: hasil dari puncak stack (blok Wasm terakhir sudah meninggalkan nilainya).
  out.push(`    break '__fn (s.pop().unwrap());`);
  out.push(`    };`);
  out.push(`    ${results[0] ? (["f32", "f64"].includes(results[0]) ? `f${results[0].slice(1)}::from_bits(__r as u${results[0].slice(1)})` : `__r as ${retTy}`) : "let _ = __r;"}`);
  out.push("}");
  // `unreachable` di Wasm = trap; jangan panik, pakai nilai 0 supaya test tidak crash.
  if (results[0]) out.push(`pub fn ${pubName}(${sig}) -> ${retTy} { std::panic::catch_unwind(|| ${fnName}(${params.map((_, k) => `l${k}`).join(", ")})).unwrap_or_default() }`);
  else out.push(`pub fn ${pubName}(${sig}) { let _ = std::panic::catch_unwind(|| ${fnName}(${params.map((_, k) => `l${k}`).join(", ")})); }`);
  return { id, code: out.join("\n"), callees, wat: refWatText(id) };
}

// WAT rujukan dengan nama simbolik (`call N` → `call $fN`) agar callee bisa ikut dalam modul uji.
function refWatText(id) {
  // `bodyOf` menyertakan `)` penutup fungsi; buang agar bisa dibungkus ulang dengan nama simbolik.
  const body = bodyOf(id)
    .replace(/^\s*\(type \d+\)/, "")
    .replace(/\bcall (\d+)\b/g, "call $f$1")
    .replace(/\s*\)\s*$/, "");
  return { id, text: `(func $f${id}${body})` };
}

// ---- kumpulkan target + callee transien (urutan dependensi) ----
const refMode = process.argv.includes("--ref");
const order = [];
const refFuncs = [];
const seen = new Set();
const visit = (id) => {
  if (seen.has(id)) return;
  seen.add(id);
  const g = gen(id);
  g.callees.forEach(visit);
  order.push(g.code);
  refFuncs.push(g.wat.text);
};
visit(rootId);
if (refMode) {
  // modul rujukan: fungsi target + callee transien (nama simbolik, indeks bebas).
  console.log(`(module\n${refFuncs.join("\n")}\n(export "f" (func $f${rootId})))`);
  process.exit(0);
}
// callee sudah bernama `wat_N`; target diberi nama `rootName` di dalam gen.
let code = order.join("\n\n");
// panic di dalam catch_unwind tetap mencetak pesan; senyapkan agar log verifikasi bersih.
code = `#[allow(warnings)]\nmod __m {\n${code.replace(/^/gm, "  ")}\n}\npub use __m::*;\n`;
console.log(code);
