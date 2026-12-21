// Host test oracle: node scripts/trace-sprite-flush.mjs <WAT> < fixtures.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createLegacySpriteMaterialHooks } from "../web/sprite-webgl.mjs";

const wat = readFileSync(process.argv[2], "utf8");
function functionBody(id) {
  const body = new RegExp(`^  \\(func \\(;${id};\\) \\(type \\d+\\)([\\s\\S]*?)(?=^  \\S)`, "m").exec(wat);
  assert.ok(body, `WAT function ${id} not found`);
  return body[1];
}
const hooks = {
  1246: ["context", 1, 1], 548: ["begin", 1], 588: ["enableArray", 1], 691: ["white", 4],
  2785: ["bind", 1], 2786: ["apply", 2], 2779: ["reset", 2],
  579: ["attribute", 5], 528: ["end", 1], 690: ["disableArray", 1], 1141: ["bindBuffer", 2],
  83: ["glAttribute", 6], 1140: ["glBind", 2], 3: ["allocate", 2, 1],
  79: ["blendSeparate", 4], 253: ["blend", 2],
  959: ["hasContext", 0, 1], 151: ["genBuffer", 2], 3165: ["prepare", 1, 1],
  2160: ["stageIndices", 5, 1], 89: ["glBufferData", 4], 129: ["glArrays", 3], 182: ["glElements", 4],
};
// Trap on unmodeled paths: registry, init/synchronization, exceptions, deque
// rotation, scratch allocation, and GL compatibility state beyond these calls.
const unused = { 0: [0, 1], 2: [3], 4: [1], 5: [4], 6: [2], 8: [1, 1], 12: [6],
  359: [1], 361: [1, 1], 363: [0, 1], 365: [1], 367: [1], 368: [1], 375: [1, 1],
  376: [1], 379: [1, 1], 383: [1], 408: [1], 416: [1, 1], 609: [1], 696: [1], 3162: [0] };
const helperIds = [4860, 1700, 3167, 3174, 3169, 845, 745];
const signature = (params, result) =>
  `${params ? ` (param ${Array(params).fill("i32").join(" ")})` : ""}${result ? " (result i32)" : ""}`;
const translate = (body) => body.replace(/\bcall (\d+)\b/g, (_, callee) => {
  assert.ok(hooks[callee] || unused[callee] || helperIds.includes(Number(callee)), `unhandled WAT dependency: ${callee}`);
  return `call $f${callee}`;
}).replace(/\bglobal\.get 10\b/g, "global.get $exception")
  .replace(/\bglobal\.(get|set) 0\b/g, "global.$1 $stack");
// Log the live texture ID reads without changing order or short-circuit behavior.
const observe = /local\.get (10|4)\s+i32\.load offset=20(?=\s+i32\.const 2000000000)/g;
const flushBody = functionBody(470);
assert.equal([...flushBody.matchAll(observe)].length, 2);
const flush = translate(flushBody.replace(observe, "local.get $1 call $observeId"));
const reference = `(module
  ${Object.entries(hooks).map(([id, [name, ...sig]]) =>
    `(import "trace" "${name}" (func $f${id}${signature(...sig)}))`).join("\n")}
  (import "trace" "state" (func $state (param i32)))
  (memory (export "memory") 70 70 shared)
  (global $stack (mut i32) (i32.const 262144))
  (global $exception i32 (i32.const 256))
  (func $observeId (param i32) (result i32)
    local.get 0 call $state local.get 0 i32.load offset=20)
  ${Object.entries(unused).map(([id, sig]) => `(func $f${id}${signature(...sig)} unreachable)`).join("\n")}
  ${helperIds.map(id => `(func $f${id} (export "f${id}")${translate(functionBody(id))}`).join("\n")}
  ${[2786, 2779].map(id => `(func (export "f${id}")${translate(functionBody(id))}`).join("\n")}
  (func (export "flush")${flush})`;
const temp = mkdtempSync(join(tmpdir(), "regrowtopia-sprite-flush-"));
let binary;
try {
  const path = join(temp, "flush.wasm");
  execFileSync("wat2wasm", ["--enable-threads", "-", "-o", path], { input: reference });
  binary = readFileSync(path);
} finally {
  rmSync(temp, { recursive: true });
}

const batch = 512, context = 640, ctor = 768, deque = 8192, entries = 16384;
const source = 524288, scratch = 2097152, indices = 4194304, compat = 32768, descriptor = 49152;
const stride = 20, array = 34962, element = 34963;
let view, name, gate, textures, runs, attributes, setup, close, allowed, round;
let active, drawBlend, vertexCount, records, staged, preparedCount, vertexBinding;
const bytes = (pointer, size) => Buffer.from(view.buffer, pointer, size).toString("hex");
const int = (offset) => view.getUint32(offset, true);
const put = (offset, value) => view.setUint32(offset, value, true);
const record = (...parts) => records.push(parts.join(" "));
const material = (tag, texture, color) => record(tag, texture, int(texture + 48), color >>> 0);
const checkDrawBlend = () => {
  assert.notEqual(active, undefined, name);
  assert.equal(int(active + 48), drawBlend, name);
};
const vertexAttributes = [];
function prepare(count) {
  preparedCount = count;
  assert.equal(attributes.length, 3, name);
  vertexAttributes.length = 0;
  // Clear the compatibility cache to expose each logical draw's layout.
  new Uint8Array(view.buffer, compat + 12488, 3 * 44).fill(0);
  // WAT 3165 passes each enabled attribute to 1700. Simulate its staging
  // boundary, retaining 1700's actual formats and normalization at import 83.
  const base = attributes[0][4];
  for (const [index, size, type, stride, pointer] of attributes) {
    put(descriptor + 4, size);
    put(descriptor + 8, type);
    put(descriptor + 12, stride);
    wasm.f1700(index, descriptor, vertexBinding, vertexBinding ? pointer : pointer - base);
  }
  attributes = [];
  return 1;
}
let materialCalls;
const { instance: { exports: wasm } } = await WebAssembly.instantiate(binary, { trace: {
  blend: (...args) => materialCalls.push(["faktor", ...args]),
  blendSeparate: (...args) => materialCalls.push(["faktorTerpisah", ...args]),
  context: (handle) => { assert.equal(handle, batch); return context; },
  begin: (blend) => {
    assert.equal(blend, 3042);
    if (materialCalls) { materialCalls.push(["aktif", blend]); return; }
    assert.equal(view.getUint8(context + 40), 1);
    record("begin");
  },
  enableArray: (attribute) => setup.push(attribute),
  white: (...color) => {
    if (materialCalls) { materialCalls.push(["warna", ...color]); return; }
    assert.deepEqual(color, [65536, 65536, 65536, 65536]);
    (close.length ? close : setup).push("white");
  },
  state: (texture) => { assert.ok(textures.has(texture), name); record("state", texture); },
  bind: (texture) => {
    assert.deepEqual(setup, [32884, 32888, 32886, "white"], name);
    assert.deepEqual(close, [], name);
    assert.equal(int(texture + 48), textures.get(texture), name);
    active = texture;
    record("bind", texture);
  },
  apply: (texture, color) => {
    drawBlend = int(texture + 48);
    material("apply", texture, color);
  },
  reset: (texture, color) => material("reset", texture, color),
  attribute: (...args) => attributes.push(args),
  glAttribute: (...args) => vertexAttributes.push(args.join(",")),
  glBind: () => {}, // Ignore wrapper-internal cached binds, not calls made by 470.
  prepare: (count) => {
    staged = attributes[0]?.[4];
    return prepare(count);
  },
  stageIndices: (slot, target, pointer, size, output) => {
    assert.deepEqual([slot, target, pointer], [3, element, indices], name);
    assert.equal(size, preparedCount / 4 * 12, name);
    put(output, 0);
    return 1;
  },
  glElements: (mode, count, type, offset) => {
    checkDrawBlend();
    assert.equal(gate, 1);
    assert.equal(offset, 0);
    assert.ok(count > 0 && count % 6 === 0, name);
    const base = vertexBinding ? staged : staged - source;
    assert.equal(base % stride, 0, name);
    assert.ok(base >= 0 && base / stride + count / 6 * 4 <= vertexCount, name);
    record("elements", mode, count, type, ...vertexAttributes,
      vertexBinding ? `offset:${base}` : bytes(staged, preparedCount * stride),
      vertexBinding ? `offset:${offset}` : bytes(indices, count * 2));
  },
  glArrays: (mode, first, count) => {
    assert.notEqual(gate, 1);
    assert.equal(staged, scratch);
    checkDrawBlend();
    record("arrays", mode, first, count, ...vertexAttributes, bytes(staged, count * stride));
  },
  end: (blend) => {
    assert.equal(blend, 3042);
    if (materialCalls) { materialCalls.push(["nonaktif", blend]); return; }
    close.push(blend);
    record("end");
  },
  disableArray: (attribute) => close.push(attribute),
  allocate: (slot, size) => { assert.deepEqual([slot, size], [117, 196608]); return indices; },
  hasContext: () => 1,
  genBuffer: (count, pointer) => {
    assert.equal(count, 1);
    assert.ok([context + 44, context + 48].includes(pointer));
    const kind = pointer === context + 44 ? 1 : 2;
    record("create", kind === 1 ? array : element);
    put(pointer, allowed & kind || round > 0 ? 100 + kind : 0);
  },
  bindBuffer: (target, handle) => {
    assert.ok([array, element].includes(target));
    if (target === array) vertexBinding = handle;
    put(compat + (target === array ? 12408 : 12412), handle);
    record("buffer", target, handle);
  },
  glBufferData: (target, size, pointer, usage) => record("upload", target, usage, bytes(pointer, size)),
} });
view = new DataView(wasm.memory.buffer);
// Pakai kompatibilitas yang sudah diinisialisasi; WAT 745 berjalan hingga impor 253/79.
put(448968, compat);
view.setUint8(448972, 1);
const probe = 1024;
let actual, flags, state;
const gl = {
  BLEND: 3042, ZERO: 0, ONE: 1, SRC_ALPHA: 770, ONE_MINUS_SRC_ALPHA: 771, DST_COLOR: 774,
  enable: (...args) => actual.push(["aktif", ...args]),
  disable: (...args) => actual.push(["nonaktif", ...args]),
  blendFunc: (...args) => actual.push(["faktor", ...args]),
  blendFuncSeparate: (...args) => actual.push(["faktorTerpisah", ...args]),
};
const options = {
  textureState: () => ({ flags }),
  setColorFixed: (...args) => actual.push(["warna", ...args]),
};
const defaults = createLegacySpriteMaterialHooks(gl, options);
const legacy = createLegacySpriteMaterialHooks(gl, { ...options, renderState: () => state });
function compareMaterial(passActive, passFlags, compatMode, adapter) {
  view.setUint8(422761, passActive);
  view.setUint8(422763, passFlags);
  put(compat + 12816, compatMode);
  for (const blendMode of [-1, 0, 1, 2, 3, 4, 5]) {
    for (flags of [0, 1, 128, 129]) {
      for (const color of [0xffffffff, 0xf0a05080, 0xff00ff01]) {
        view.setUint8(probe + 40, flags);
        put(probe + 48, blendMode);
        for (const [hook, id] of [["apply", 2786], ["reset", 2779]]) {
          materialCalls = [];
          actual = [];
          wasm[`f${id}`](probe, color);
          adapter[hook]({ texture: probe, blendMode, color });
          assert.deepEqual(actual, materialCalls, `WAT ${id}: pass ${passActive}/${passFlags}, kompat ${compatMode}, mode ${blendMode}, flags tekstur ${flags}, warna ${color}`);
        }
      }
    }
  }
}
compareMaterial(0, 0, 0, defaults);
for (const passActive of [0, 1, 2, 129]) {
  for (const passFlags of [0, 1, 128, 129]) {
    for (const compatMode of [0, 2, 3]) {
      state = { passActive, passFlags, compatMode };
      compareMaterial(passActive, passFlags, compatMode, legacy);
    }
  }
}
materialCalls = undefined;
view.setUint8(422761, 0);
view.setUint8(422763, 0);
put(compat + 12816, 0);
// Execute the WAT constructor to obtain the original full index table.
wasm.f4860(ctor);
put(449396, int(ctor + 44));
put(449400, int(ctor + 48));
view.setUint8(449408, 1);

// Seed post-submit buffers without running geometry function 1217.
function runScene(rounds) {
  assert.ok(runs.length < 256, "fixture must fit in one deque block");
  new Uint8Array(view.buffer, context + 40, 13).fill(0);
  view.setUint8(context + 52, 1);
  view.setUint8(449392, gate);
  put(deque, entries);
  for (round = 0; round < rounds; round++) {
    put(batch + 24, deque);
    put(batch + 36, 0);
    put(batch + 40, runs.length);
    put(context + 16, source);
    put(context + 28, scratch);
    put(context + 32, scratch);
    put(context + 36, scratch + 100000 * stride);
    vertexCount = 0;
    for (const [i, [texture, blend, quads, color]] of runs.entries()) {
      put(entries + i * 16, texture);
      put(entries + i * 16 + 4, blend);
      put(entries + i * 16 + 8, quads * 4);
      for (let v = 0; v < quads * 4; v++, vertexCount++) {
        const base = source + vertexCount * stride;
        for (let field = 0; field < 4; field++) put(base + field * 4, 0x3f800000 ^ (vertexCount * 4 + field));
        put(base + 16, color ^ (v >>> 2));
      }
    }
    put(context + 20, source + vertexCount * stride);
    attributes = []; setup = []; close = [];
    active = undefined;
    drawBlend = undefined;
    wasm.flush(batch, 0);
    const count = records.length;
    wasm.flush(batch, 0);
    assert.equal(records.length, count, `second flush must be silent: ${name}`);
    assert.equal(int(batch + 40), 0, name);
    assert.equal(int(batch + 36), runs.length, name);
    assert.equal(int(context + 20), source, name);
    assert.equal(view.getUint8(context + 40), 0, name);
    assert.deepEqual(attributes, [], name);
    assert.deepEqual(setup, runs.length ? [32884, 32888, 32886, "white"] : [], name);
    assert.deepEqual(close, runs.length ? [3042, 32886, "white"] : [], name);
    for (const [texture, liveBlend] of textures) assert.equal(int(texture + 48), liveBlend, name);
  }
  process.stdout.write(`${records.join("\n")}\n`);
}

for (const line of readFileSync(0, "utf8").trimEnd().split("\n")) {
  const [tag, ...args] = line.split(" ");
  if (tag === "scene") {
    [name] = args;
    gate = Number(args[1]);
    allowed = Number(args[2]);
    textures = new Map();
    runs = [];
    records = [`scene ${name}`];
  } else if (tag === "texture") {
    const [address, id, flags, liveBlend, nameLength] = args.map(Number);
    textures.set(address, liveBlend);
    put(address + 20, id);
    view.setUint8(address + 40, flags);
    put(address + 48, liveBlend);
    put(address + 68, nameLength > 10 ? nameLength : 0);
    view.setInt8(address + 75, nameLength > 10 ? -1 : nameLength);
  } else if (tag === "run") {
    runs.push(args.map(Number));
  } else {
    assert.equal(tag, "flush");
    runScene(Number(args[0]));
  }
}
