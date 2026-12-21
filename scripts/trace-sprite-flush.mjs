// Host test oracle: node scripts/trace-sprite-flush.mjs <WAT> < fixtures.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const wat = readFileSync(process.argv[2], "utf8");
const body = /^  \(func \(;470;\) \(type \d+\)([\s\S]*?)(?=^  \S)/m.exec(wat);
assert.ok(body, "WAT function 470 not found");
// Run the full function. Log the two texture ID reads without changing
// their values, so the order and short-circuit behavior stay observable.
const observe = /local\.get (10|4)\s+i32\.load offset=20(?=\s+i32\.const 2000000000)/g;
assert.equal([...body[1].matchAll(observe)].length, 2);
const hooks = {
  1246: ["context", 1, 1],
  548: ["begin", 1], 588: ["enableArray", 1], 691: ["white", 4],
  2785: ["bind", 1], 2786: ["apply", 2], 2779: ["reset", 2],
  579: ["attribute", 5], 3169: ["indexed", 2], 845: ["triangles", 3],
  528: ["end", 1], 690: ["disableArray", 1],
  3167: ["noBuffer", 1], 1141: ["bindBuffer", 2],
};
// Out of scope: other modes, global initialization, exception handling,
// context registry/synchronization, GPU buffers/uploads, scratch allocation,
// deque block rotation, and the material/GL routines behind the hooks.
// Trap if execution reaches an unsupported dependency.
const unused = { 0: [0], 2: [3], 3: [2, 1], 4: [0], 5: [4], 6: [2],
  8: [1, 1], 12: [6], 359: [1], 361: [1, 1], 363: [0, 1], 365: [1],
  367: [1], 368: [1], 375: [1, 1], 376: [1], 379: [1, 1], 383: [1],
  408: [1], 3174: [4] };
const signature = (params, result) =>
  `${params ? ` (param ${Array(params).fill("i32").join(" ")})` : ""}${result ? " (result i32)" : ""}`;
const flush = body[1].replace(observe, "local.get $1 call $observeId")
  .replace(/\bcall (\d+)\b/g, (_, callee) => {
    assert.ok(hooks[callee] || unused[callee], `unhandled WAT 470 dependency: ${callee}`);
    return `call $f${callee}`;
  }).replace(/\bglobal\.get 10\b/g, "global.get $exception")
  .replace(/\bglobal\.(get|set) 0\b/g, "global.$1 $stack");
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

const batch = 512, context = 640, deque = 8192, entries = 16384;
const source = 524288, scratch = 2097152, indices = 448 * 1024 - 32;
const stride = 20;
let view, name, gate, textures, runs, attributes, setup, close, bufferCalls, bufferAttempts;
let active, drawBlend, vertexCount, records;
const bytes = (pointer, count) => Buffer.from(view.buffer, pointer, count * stride).toString("hex");
const int = (offset) => view.getUint32(offset, true);
const put = (offset, value) => view.setUint32(offset, value, true);
const record = (...parts) => records.push(parts.join(" "));
const checkAttributes = (pointer) => {
  assert.deepEqual(attributes, [[0, 2, 5126, stride, pointer],
    [1, 2, 5126, stride, pointer + 8], [2, 4, 5121, stride, pointer + 16]], name);
  attributes = [];
};
const material = (tag, texture, color) => record(tag, texture, int(texture + 48), color >>> 0);
const checkDrawBlend = () => {
  assert.notEqual(active, undefined, name);
  assert.equal(int(active + 48), drawBlend, name);
};
const { instance: { exports: wasm } } = await WebAssembly.instantiate(binary, { trace: {
  context: (handle) => { assert.equal(handle, batch); return context; },
  begin: (blend) => {
    assert.equal(blend, 3042);
    assert.equal(view.getUint8(context + 40), 1);
    record("begin", bytes(int(context + 16), vertexCount));
  },
  enableArray: (attribute) => setup.push(attribute),
  white: (...color) => {
    assert.deepEqual(color, [65536, 65536, 65536, 65536]);
    (close.length ? close : setup).push("white");
  },
  state: (texture) => { assert.ok(textures.has(texture), name); record("state", texture); },
  bind: (texture) => {
    assert.deepEqual(setup, [32884, 32888, 32886, "white"], name);
    assert.deepEqual(close, [], name);
    assert.equal(textures.has(texture), true, name);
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
  indexed: (count, pointer) => {
    assert.equal(gate, 1);
    assert.equal(pointer, indices);
    assert.ok(count > 0 && count % 6 === 0, name);
    assert.equal(attributes.length, 3, name);
    const base = attributes[0][4];
    const first = (base - source) / stride;
    assert.ok(Number.isInteger(first) && first >= 0 && first + count / 6 * 4 <= vertexCount, name);
    checkAttributes(base);
    checkDrawBlend();
    record("indexed", first, count);
  },
  triangles: (primitive, first, count) => {
    assert.notEqual(gate, 1);
    assert.deepEqual([primitive, first], [4, 0]);
    assert.ok(count > 0 && count % 6 === 0, name);
    checkAttributes(scratch);
    checkDrawBlend();
    record("triangles", count, bytes(scratch, count));
  },
  end: (blend) => {
    assert.equal(blend, 3042);
    close.push(blend);
    record("end");
  },
  disableArray: (attribute) => close.push(attribute),
  noBuffer: (pointer) => bufferAttempts.push(pointer),
  bindBuffer: (...args) => bufferCalls.push(args),
} });
view = new DataView(wasm.memory.buffer);

// Seed post-submit buffers without running geometry function 1217.
function runScene() {
  assert.ok(runs.length < 256, "fixture must fit in one deque block");
  put(batch + 24, deque);
  put(batch + 36, 0);
  put(batch + 40, runs.length);
  put(deque, entries);
  put(context + 16, source);
  put(context + 28, scratch);
  put(context + 32, scratch);
  put(context + 36, scratch + 100000 * stride);
  new Uint8Array(view.buffer, context + 40, 13).fill(0);
  view.setUint8(context + 52, 1);
  view.setUint8(449392, gate);
  view.setUint8(449408, 1);
  put(449396, indices);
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
  records = [`scene ${name}`];
  attributes = []; setup = []; close = []; bufferCalls = []; bufferAttempts = [];
  active = undefined;
  drawBlend = undefined;
  wasm.flush(batch, 0);
  const count = records.length;
  // The second flush must not perform any rendering or advance the deque.
  wasm.flush(batch, 0);
  assert.equal(records.length, count, `second flush must be silent: ${name}`);
  assert.equal(int(batch + 40), 0, name);
  assert.equal(int(batch + 36), runs.length, name);
  assert.equal(int(context + 20), source, name);
  assert.equal(view.getUint8(context + 40), 0, name);
  assert.deepEqual(attributes, [], name);
  assert.deepEqual(setup, runs.length ? [32884, 32888, 32886, "white"] : [], name);
  assert.deepEqual(close, runs.length ? [3042, 32886, "white"] : [], name);
  const indexed = runs.length > 0 && gate === 1;
  assert.deepEqual(bufferAttempts, indexed ? [context + 44, context + 48] : [], name);
  assert.deepEqual(bufferCalls, indexed ? [[34962, 0], [34963, 0]] : [], name);
  for (const [texture, liveBlend] of textures) assert.equal(int(texture + 48), liveBlend, name);
  process.stdout.write(`${records.join("\n")}\n`);
}

for (const line of readFileSync(0, "utf8").trimEnd().split("\n")) {
  const [tag, ...args] = line.split(" ");
  if (tag === "scene") {
    [name] = args;
    gate = Number(args[1]);
    textures = new Map();
    runs = [];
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
    runScene();
  }
}
