"""Uji piksel dari server akar repo setelah build WASM fitur sprite-webgl.

cargo build --locked --release --target wasm32-unknown-unknown --features sprite-webgl --target-dir target/sprite-webgl
python scripts/test-sprite-webgl.py http://127.0.0.1:8765
"""

import os
import re
import struct
import sys
from pathlib import Path

from playwright.sync_api import sync_playwright


def original_composite():
    # Ambil GLSL 1704 dan quad 5937 dari segmen pasif yang dimuat ke memori.
    default = Path(__file__).resolve().parents[2] / 'decompiled/regrowtopia.wat'
    wat = Path(os.environ.get('REGROWTOPIA_ORIGINAL_WAT', default)).read_text(encoding='utf-8')
    segments = {}
    for address, offset, size, index in re.findall(
        r'i32.const (\d+)\s+i32.const (\d+)\s+i32.const (\d+)\s+memory.init (\d+)\b', wat
    ):
        segments.setdefault(int(index), (int(address), int(offset), int(size)))
    memory = bytearray(324744)
    for index in (0, 6, 7, 8, 9, 10, 11):
        address, offset, size = segments[index]
        text = re.search(rf'^  \(data \(;{index};\) "(.*)"\)$', wat, re.M)[1].encode('latin1')
        data = re.sub(rb'\\([0-9a-f]{2}|.)', lambda m: bytes.fromhex(m[1].decode()) if len(m[1]) == 2
                      else {b'n': b'\n', b'r': b'\r', b't': b'\t'}.get(m[1], m[1]), text)
        assert len(data) == size
        size = min(size, len(memory) - address)
        memory[address:address + size] = data[offset:offset + size]
    def string(address):
        return memory[address:memory.index(0, address)].decode()
    prefix = string(204116)
    return [prefix + string(202520), prefix + string(185932),
            struct.unpack_from('<66f', memory, 324480)]


with sync_playwright() as playwright:
    browser = playwright.chromium.launch(
        headless=True, args=["--use-angle=swiftshader", "--enable-unsafe-swiftshader"]
    )
    try:
        page = browser.new_page()
        page.goto(sys.argv[1])
        page.wait_for_load_state("networkidle")
        result = page.evaluate('''async ([originalVertex, originalFragment, originalQuad]) => {
            const { createSpriteWebGL, createLegacySpriteMaterialHooks, createLegacySpritePass } =
                await import('/web/sprite-webgl.mjs');
            const path = '/target/sprite-webgl/wasm32-unknown-unknown/release/regrowtopia_rust.wasm';
            const response = await fetch(path);
            if (!response.ok) throw new Error(`WASM tidak ditemukan: ${response.status}`);
            const module = await WebAssembly.compile(await response.arrayBuffer());
            const check = (ok, hint) => { if (!ok) throw new Error(hint); };
            const equal = (a, b, hint) => check(JSON.stringify(a) === JSON.stringify(b), hint);
            const w = 20, h = 12;

            async function render(kind, renderState) {
                const canvas = Object.assign(document.createElement('canvas'), { width: w, height: h });
                const gl = canvas.getContext('webgl', { antialias: false, premultipliedAlpha: false });
                check(gl, 'WebGL tidak tersedia');
                const program = gl.createProgram();
                function shader(type, source) {
                    const sh = gl.createShader(type);
                    gl.shaderSource(sh, source);
                    gl.compileShader(sh);
                    check(gl.getShaderParameter(sh, gl.COMPILE_STATUS), gl.getShaderInfoLog(sh));
                    gl.attachShader(program, sh);
                    gl.deleteShader(sh);
                }
                shader(gl.VERTEX_SHADER, `
                    attribute vec2 xy; attribute vec2 uv; attribute vec4 rgba;
                    varying vec2 tex; varying vec4 tint;
                    void main() {
                        gl_Position = vec4(xy * vec2(2.0 / ${w}.0, -2.0 / ${h}.0)
                            + vec2(-1.0, 1.0), 0.0, 1.0);
                        tex = uv; tint = rgba;
                    }`);
                shader(gl.FRAGMENT_SHADER, `
                    precision mediump float;
                    uniform sampler2D atlas;
                    varying vec2 tex; varying vec4 tint;
                    void main() { gl_FragColor = texture2D(atlas, tex) * tint; }`);
                ['xy', 'uv', 'rgba'].forEach((name, i) => gl.bindAttribLocation(program, i, name));
                gl.linkProgram(program);
                check(gl.getProgramParameter(program, gl.LINK_STATUS), gl.getProgramInfoLog(program));
                gl.useProgram(program);
                gl.disable(gl.DITHER);
                gl.clearColor(0, 0, 0, 0);
                const textures = [[255, 0, 255], [0, 255, 255]].map(rgb => {
                    const texture = gl.createTexture();
                    gl.bindTexture(gl.TEXTURE_2D, texture);
                    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 2, 2, 0, gl.RGBA, gl.UNSIGNED_BYTE,
                        new Uint8Array([255, 0, 0, 255, 255, 255, 0, 255,
                            255, 255, 255, 255, ...rgb, 255]));
                    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
                    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
                    return texture;
                });

                if (kind === 'pass') {
                    const pass = createLegacySpritePass(gl);
                    let sampledTexture = textures[0];
                    const adapter = await createSpriteWebGL(gl, module, createLegacySpriteMaterialHooks(gl, {
                        pass, textureState: () => ({ webglTexture: sampledTexture }),
                    }));
                    const framebuffer = gl.createFramebuffer();
                    const previous = gl.createFramebuffer();
                    const texture = gl.createTexture();
                    const incomplete = gl.createTexture();
                    const target = { framebuffer, texture, width: w, height: h };
                    const mask = () => gl.getParameter(gl.COLOR_WRITEMASK);
                    const box = pname => [...gl.getParameter(pname)];
                    const factors = () => [gl.BLEND_SRC_RGB, gl.BLEND_DST_RGB, gl.BLEND_SRC_ALPHA,
                        gl.BLEND_DST_ALPHA].map(pname => gl.getParameter(pname));
                    const snapshot = () => [box(gl.VIEWPORT), box(gl.SCISSOR_BOX), box(gl.COLOR_CLEAR_VALUE),
                        mask(), gl.getParameter(gl.DEPTH_WRITEMASK), gl.isEnabled(gl.DEPTH_TEST),
                        gl.isEnabled(gl.SCISSOR_TEST), gl.isEnabled(gl.BLEND), factors()];
                    const pixel = (x, y, expected) => {
                        const rgba = new Uint8Array(4);
                        gl.readPixels(x, h - 1 - y, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, rgba);
                        equal([...rgba], expected, `pass: piksel (${x}, ${y}) = ${rgba}, bukan ${expected}`);
                    };
                    const sprite = (x, y, blendMode = 0, color = 0xffffffff) => {
                        check(adapter.submit(7, 1, { x, y, scaleX: 2, scaleY: 2, cellWidth: 1, cellHeight: 1,
                            row: 1, imageWidth: 2, imageHeight: 2, textureId: 1, blendMode, color }), 'pass: submit');
                        adapter.flush(7);
                    };
                    try {
                        gl.bindTexture(gl.TEXTURE_2D, textures[0]);
                        gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 2, 2, 0, gl.RGBA, gl.UNSIGNED_BYTE,
                            new Uint8Array(16).fill(255));
                        gl.bindTexture(gl.TEXTURE_2D, texture);
                        gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, w, h, 0, gl.RGBA, gl.UNSIGNED_BYTE,
                            new Uint8Array(Array(w * h).fill([10, 20, 30, 64]).flat()));
                        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
                        gl.bindFramebuffer(gl.FRAMEBUFFER, previous);
                        gl.viewport(3, 4, w, h);
                        gl.scissor(7, 6, 8, 7);
                        gl.colorMask(false, true, false, true);
                        gl.clearColor(0.25, 0.5, 0.75, 1);
                        gl.enable(gl.DEPTH_TEST);
                        gl.enable(gl.SCISSOR_TEST);
                        gl.enable(gl.BLEND);
                        gl.blendFuncSeparate(gl.ONE, gl.ZERO, gl.ZERO, gl.ONE);
                        const before = snapshot();
                        const restored = () => {
                            check(gl.getParameter(gl.FRAMEBUFFER_BINDING) === previous, 'pass: FBO sebelumnya');
                            equal(snapshot(), before, 'pass: state dipulihkan');
                            equal(pass.renderState(), {passActive: 0, passFlags: 0, compatMode: 0}, 'pass: byte state akhir');
                        };
                        check(!pass.begin({ ...target, width: 0 }), 'pass: ukuran tidak valid');
                        gl.bindTexture(gl.TEXTURE_2D, incomplete);
                        check(!pass.begin({ ...target, texture: incomplete }), 'pass: attachment tidak lengkap');
                        check(gl.getError() === gl.NO_ERROR, 'pass: status tidak lengkap bukan galat GL');
                        check(!pass.end(), 'pass: tidak aktif setelah gagal');
                        restored();
                        check(pass.beginAlpha(target, () => {
                            check(gl.getParameter(gl.FRAMEBUFFER_BINDING) === framebuffer, 'alpha: FBO tujuan');
                            check(!gl.isEnabled(gl.SCISSOR_TEST) && !gl.isEnabled(gl.DEPTH_TEST) &&
                                !gl.getParameter(gl.DEPTH_WRITEMASK), 'alpha: depth/scissor dinonaktifkan');
                            equal(mask(), [true, true, true, false], 'alpha: mask saat menggambar capture');
                            equal(box(gl.VIEWPORT), [0, 0, w, h], 'alpha: viewport');
                            pixel(0, 0, [10, 20, 30, 0]);
                            sprite(0, 0);
                            pixel(0, 0, [255, 255, 255, 0]);
                        }), 'alpha: mulai');
                        check(!pass.begin(target), 'pass: tidak boleh bersarang');
                        equal(mask(), [true, true, true, true], 'alpha: mask sesudah capture');
                        check(gl.isEnabled(gl.SCISSOR_TEST), 'alpha: scissor kembali aktif');
                        equal(box(gl.SCISSOR_BOX), [4, 2, 8, 7], 'alpha: scissor relatif ke viewport asal');
                        sprite(0, 4, 1, 0x78502880);
                        sprite(4, 4, 1, 0x78502880);
                        pixel(0, 4, [10, 20, 30, 0]);
                        pixel(4, 4, [30, 60, 90, 0]);
                        check(pass.end(), 'alpha: akhir');
                        restored();
                        // Pass normal memakai attachment yang sama; flag alpha tidak boleh bocor.
                        check(pass.begin({ ...target, reuseAttachment: true }), 'normal: reuse');
                        gl.disable(gl.SCISSOR_TEST);
                        sprite(4, 4, 1, 0x78502880);
                        pixel(4, 4, [50, 100, 150, 128]);
                        check(pass.end(), 'normal: akhir');
                        restored();
                        const failure = new Error('capture gagal');
                        let thrown;
                        try {
                            pass.beginAlpha({ ...target, reuseAttachment: true }, () => { throw failure; });
                        } catch (error) {
                            thrown = error;
                        }
                        check(thrown === failure && !pass.end(), 'alpha: callback gagal dan pass ditutup');
                        restored();
                        check(gl.getError() === gl.NO_ERROR, 'pass: galat WebGL');

                        // Pertahankan pengujian jalur callback kustom dengan shader sprite fixture.
                        gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, texture, 0);
                        let source, output;
                        for (const [x, y, width, height, red] of [[3, 4, 7, 5, 140], [2, 1, 7, 5, 90], [1, 2, 9, 3, 200]]) {
                            gl.viewport(x, y, width, height);
                            gl.colorMask(true, true, true, true);
                            gl.disable(gl.SCISSOR_TEST);
                            gl.clearColor(0, 1, 0, 1);
                            gl.clear(gl.COLOR_BUFFER_BIT);
                            gl.enable(gl.SCISSOR_TEST);
                            gl.scissor(x, y, width, height);
                            gl.clearColor(red / 255, 0, 0, 0.25);
                            gl.clear(gl.COLOR_BUFFER_BIT);
                            gl.scissor(x, y + height - 1, width, 1);
                            gl.clearColor(0, 0, 1, 0.25);
                            gl.clear(gl.COLOR_BUFFER_BIT);
                            const sourceState = snapshot();
                            gl.bindTexture(gl.TEXTURE_2D, textures[0]);
                            const result = pass.beginCapturedAlpha((capture, cw, ch) => {
                                equal([cw, ch], [width, height], 'capture: ukuran callback');
                                check(!source || capture === source, 'capture: reuse tekstur');
                                check(gl.getParameter(gl.TEXTURE_BINDING_2D) === textures[0], 'capture: binding dipulihkan');
                                check(!pass.beginCapturedAlpha(() => {}), 'capture: tidak boleh bersarang');
                                source = sampledTexture = capture;
                                check(adapter.submit(7, 1, { x: 0, y: 0, scaleX: w / width, scaleY: h / height,
                                    cellWidth: width, cellHeight: height, imageWidth: width, imageHeight: height,
                                    textureId: 1, color: 0xffffffff }), 'capture: submit');
                                adapter.flush(7);
                                const rgba = new Uint8Array(4);
                                gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, rgba);
                                equal([...rgba], [red, 0, 0, 0], `capture: piksel bawah = ${rgba}`);
                                gl.readPixels(width - 1, height - 1, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, rgba);
                                equal([...rgba], [0, 0, 255, 0], `capture: piksel atas = ${rgba}`);
                            });
                            check(result && result.texture !== source, 'capture: target RGBA terpisah');
                            check(!output || result.texture === output, 'capture: reuse tekstur tujuan');
                            output = result.texture;
                            equal([result.width, result.height], [width, height], 'capture: ukuran tujuan');
                            check(pass.end(), 'capture: akhir');
                            check(gl.getParameter(gl.FRAMEBUFFER_BINDING) === previous, 'capture: FBO asal');
                            equal(snapshot(), sourceState, 'capture: state asal dipulihkan');
                            check(gl.getError() === gl.NO_ERROR, 'capture: galat WebGL');
                        }
                        pass.dispose();
                        pass.dispose();
                        check(!gl.isTexture(source) && !gl.isTexture(output) && gl.isTexture(texture), 'capture: dispose');
                        check(!pass.beginCapturedAlpha(() => {}), 'capture: pass sudah dibuang');
                    } finally {
                        pass.dispose();
                        adapter.dispose();
                        [texture, incomplete, ...textures].forEach(t => gl.deleteTexture(t));
                        gl.deleteFramebuffer(framebuffer);
                        gl.deleteFramebuffer(previous);
                        gl.deleteProgram(program);
                    }
                    return;
                }

                if (kind === 'legacy') {
                    const tint = 0xf0a05080, white = 0xffffffff;
                    const standard = [gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA];
                    const bindings = new Map([[1, textures[0]], [2, textures[1]], [3, textures[0]]]);
                    let fixed;
                    const hooks = createLegacySpriteMaterialHooks(gl, {
                        textureState: handle => ({ textureId: handle, flags: handle === 3 ? 1 : 0,
                            webglTexture: bindings.get(handle) }),
                        setColorFixed: (...rgba) => { fixed = rgba; },
                        ...(renderState && { renderState: () => renderState }),
                    });
                    const adapter = await createSpriteWebGL(gl, module, hooks);
                    const states = [];
                    const state = () => [gl.isEnabled(gl.BLEND), gl.getParameter(gl.BLEND_SRC_RGB),
                        gl.getParameter(gl.BLEND_DST_RGB), gl.getParameter(gl.BLEND_SRC_ALPHA),
                        gl.getParameter(gl.BLEND_DST_ALPHA), fixed];
                    const draw = gl.drawElements.bind(gl);
                    gl.drawElements = (...args) => {
                        states.push([state(), gl.getParameter(gl.TEXTURE_BINDING_2D)]);
                        draw(...args);
                    };
                    const full = [65536, 65536, 65536, 65536];
                    const nearWhite = [65280, 65280, 65280, 65280];
                    const separate = renderState?.passActive === 1;
                    const compat = renderState?.compatMode === 2;
                    const preserveAlpha = separate && !compat && (renderState.passFlags & 1) !== 0;
                    const initial = [...standard, ...standard];
                    const factors = (rgb, alpha = [gl.ONE, gl.ONE_MINUS_SRC_ALPHA]) =>
                        [...rgb, ...(separate ? alpha : rgb)];
                    const restored = factors(standard);
                    const additive = factors(compat ? standard : [gl.SRC_ALPHA, gl.ONE],
                        preserveAlpha ? [gl.ZERO, gl.ONE] : undefined);
                    const straight = [20480, 40960, 61440, 32768];
                    const additiveAlpha = preserveAlpha || (compat && !separate) ? 128 : 192;
                    // Tiap quad di atas latar RGBA yang sama; dua draw aditif memakai ulang material.
                    const cases = [
                        [1, 0, tint, 0, true, initial, straight, [60, 120, 180, 128]],
                        [1, 1, tint, 0, true, additive, straight,
                            [...(compat ? [60, 120, 180] : [80, 160, 240]), additiveAlpha]],
                        [2, 1, tint, 1, true, additive, straight,
                            [...(compat ? [20, 120, 180] : [40, 160, 240]), additiveAlpha]],
                        [1, 0, white, 0, false, restored, full, [255, 255, 255, 255]],
                        [3, 0, white, 0, true, restored, nearWhite, [255, 255, 255, 255]],
                        [1, 2, tint, 0, true, factors([gl.ONE, gl.ONE_MINUS_SRC_ALPHA]),
                            [5120, 10240, 15360, 32768], [60, 120, 180, 192]],
                        [1, 3, tint, 0, true, factors([gl.DST_COLOR, gl.ZERO]),
                            straight, [13, 50, 113, separate ? 192 : 64]],
                        [1, 4, tint, 0, true, factors([gl.DST_COLOR, gl.ONE_MINUS_SRC_ALPHA]),
                            straight, [33, 90, 173, separate ? 192 : 128]],
                    ];
                    try {
                        gl.blendFunc(...standard);
                        gl.clearColor(40 / 255, 80 / 255, 120 / 255, 128 / 255);
                        gl.clear(gl.COLOR_BUFFER_BIT);
                        cases.forEach(([handle, blendMode, color, column], i) => {
                            check(adapter.submit(7, handle, {
                                x: i * 2, y: 2, scaleX: 2, scaleY: 6, cellWidth: 1, cellHeight: 1,
                                column, imageWidth: 2, imageHeight: 2, textureId: handle, color, blendMode,
                            }), `legacy ${i}: submit`);
                        });
                        adapter.flush(7);
                        equal(states.length, cases.length, 'legacy: jumlah draw');
                        const pixel = new Uint8Array(4);
                        cases.forEach(([handle, mode, , , blend, factors, constant, expected], i) => {
                            const hint = `legacy draw ${i}, mode ${mode}`;
                            equal(states[i][0], [blend, ...factors, constant], `${hint}: state`);
                            check(states[i][1] === bindings.get(handle), `${hint}: binding tekstur`);
                            gl.readPixels(i * 2, h - 1 - 5, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, pixel);
                            check(pixel.every((v, c) => Math.abs(v - expected[c]) <= 1),
                                `${hint}: ${pixel} != ${expected}`);
                        });
                        equal(state(), [false, ...restored, full], 'legacy: state akhir');
                        check(gl.getParameter(gl.TEXTURE_BINDING_2D) === textures[0], 'legacy: binding akhir');
                        // Tanpa binding baru, jangan lepas tekstur milik pemanggil.
                        hooks.bindTexture(99);
                        check(gl.getParameter(gl.TEXTURE_BINDING_2D) === textures[0], 'legacy: binding tidak tersedia');
                        bindings.set(99, null);
                        hooks.bindTexture(99);
                        check(gl.getParameter(gl.TEXTURE_BINDING_2D) === null, 'legacy: lepas binding eksplisit');
                        check(gl.getError() === gl.NO_ERROR, 'legacy: galat WebGL');
                    } finally {
                        adapter.dispose();
                        textures.forEach(texture => gl.deleteTexture(texture));
                        gl.deleteProgram(program);
                    }
                    return;
                }

                const events = [], draws = [], uploads = [], created = [], deleted = [];
                const create = gl.createBuffer.bind(gl);
                const deleteBuffer = gl.deleteBuffer.bind(gl);
                let failNext;
                // Hanya alokasi persisten pertama tiap flush yang gagal; staging tetap WebGL asli.
                gl.createBuffer = () => {
                    if (failNext) { failNext = false; return null; }
                    const buffer = create();
                    created.push(buffer);
                    return buffer;
                };
                gl.deleteBuffer = buffer => { deleted.push(buffer); deleteBuffer(buffer); };
                for (const name of ['drawElements', 'drawArrays', 'bufferData']) {
                    const call = gl[name].bind(gl);
                    gl[name] = (...args) => {
                        if (name === 'bufferData') uploads.push([args[0], args[1].byteLength, args[2]]);
                        else draws.push([name, ...args]);
                        call(...args);
                    };
                }

                const tint = 0xf0a05080;
                const adapter = await createSpriteWebGL(gl, module, {
                    begin() { events.push('mulai'); failNext = kind === 'fallback'; },
                    end() { events.push('akhir'); },
                    textureState(handle) {
                        events.push(['state', handle]);
                        return { textureId: handle, textureNameLen: 0, flags: 129 };
                    },
                    bindTexture(handle) {
                        events.push(['ikat', handle]);
                        gl.bindTexture(gl.TEXTURE_2D, textures[handle - 1]);
                    },
                    apply({ texture, blendMode, color }) { events.push(['pasang', texture, blendMode, color]); },
                    reset({ texture, blendMode, color }) { events.push(['reset', texture, blendMode, color]); },
                });
                const frames = [];
                try {
                    for (const shift of [0, 1]) {
                        events.length = draws.length = uploads.length = 0;
                        gl.clear(gl.COLOR_BUFFER_BIT);
                        for (const [handle, x, column] of [[1, 2, 0], [2, 10, 1]]) {
                            check(adapter.submit(7, handle, {
                                x: x + shift, y: 2, scaleX: 6, scaleY: 7, cellWidth: 1, cellHeight: 1,
                                column, imageWidth: 2, imageHeight: 2, textureId: handle, color: tint,
                            }), 'Sprite tidak masuk antrean Rust');
                        }
                        adapter.flush(7, kind === 'arrays' ? 2 : 1);
                        equal(events, ['mulai', ['ikat', 1], ['pasang', 1, 0, tint], ['state', 1],
                            ['state', 2], ['ikat', 2], ['reset', 2, 0, tint], 'akhir'], `${kind}: kait`);
                        const draw = kind === 'arrays' ? ['drawArrays', gl.TRIANGLES, 0, 6]
                            : ['drawElements', gl.TRIANGLES, 6, gl.UNSIGNED_SHORT, 0];
                        equal(draws, [draw, draw], `${kind}: topologi`);
                        const vertex = n => [gl.ARRAY_BUFFER, n, gl.STREAM_DRAW];
                        const staticIndex = [gl.ELEMENT_ARRAY_BUFFER, 196608, gl.STATIC_DRAW];
                        const stagedIndex = [gl.ELEMENT_ARRAY_BUFFER, 12, gl.STREAM_DRAW];
                        equal(uploads, kind === 'buffered' ? [...(shift ? [] : [staticIndex]), vertex(160)]
                            : kind === 'fallback' ? [...(shift ? [] : [staticIndex]), vertex(80), stagedIndex,
                                vertex(80), stagedIndex] : [vertex(120), vertex(120)], `${kind}: upload`);
                        check(gl.getParameter(gl.ARRAY_BUFFER_BINDING) === null &&
                            gl.getParameter(gl.ELEMENT_ARRAY_BUFFER_BINDING) === null &&
                            [0, 1, 2].every(i => !gl.getVertexAttrib(i, gl.VERTEX_ATTRIB_ARRAY_ENABLED)),
                            `${kind}: cleanup state`);
                        const pixels = new Uint8Array(w * h * 4);
                        gl.readPixels(0, 0, w, h, gl.RGBA, gl.UNSIGNED_BYTE, pixels);
                        check(gl.getError() === gl.NO_ERROR, `${kind}: galat WebGL`);
                        for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
                            const expected = y < 2 || y >= 9 ? [0, 0, 0, 0]
                                : x >= 2 + shift && x < 8 + shift ? [80, 160, 240, 128]
                                : x >= 10 + shift && x < 16 + shift ? [0, 160, 240, 128] : [0, 0, 0, 0];
                            const at = ((h - 1 - y) * w + x) * 4;
                            const actual = [...pixels.subarray(at, at + 4)];
                            equal(actual, expected, `${kind}/${shift} (${x},${y}): ${actual} != ${expected}`);
                        }
                        frames.push([...pixels]);
                        const counts = [events.length, draws.length, uploads.length];
                        adapter.flush(7);
                        equal([events.length, draws.length, uploads.length], counts, `${kind}: antrean kosong`);
                    }
                    check(created.length === {buffered: 2, fallback: 3, arrays: 1}[kind], `${kind}: reuse buffer`);
                } finally {
                    adapter.dispose();
                    adapter.dispose();
                    check(deleted.length === created.length && created.every(b => deleted.includes(b)), `${kind}: dispose`);
                    textures.forEach(texture => gl.deleteTexture(texture));
                    gl.deleteProgram(program);
                }
                return frames;
            }
            const buffered = await render('buffered');
            equal(await render('fallback'), buffered, 'Framebuffer indexed fallback berbeda');
            equal(await render('arrays'), buffered, 'Framebuffer triangle arrays berbeda');
            await render('legacy');
            await render('legacy', { passActive: 1, passFlags: 128 });
            await render('legacy', { passActive: 1, passFlags: 129 });
            await render('legacy', { passActive: 1, passFlags: 129, compatMode: 2 });
            await render('legacy', { passActive: 129, passFlags: 129 });
            await render('pass');

            function compareComposite(api) {
                const canvas = Object.assign(document.createElement('canvas'), { width: 16, height: 12 });
                const gl = canvas.getContext(api, { antialias: false, premultipliedAlpha: false });
                check(gl, `${api}: konteks`);
                const is2 = api === 'webgl2';
                const ext = is2 ? null : gl.getExtension('OES_vertex_array_object');
                const bindVao = v => is2 ? gl.bindVertexArray(v) : ext.bindVertexArrayOES(v);
                const vaoBinding = is2 ? gl.VERTEX_ARRAY_BINDING : ext.VERTEX_ARRAY_BINDING_OES;
                const vao = is2 ? gl.createVertexArray() : ext.createVertexArrayOES();
                const pass = createLegacySpritePass(gl);
                const reference = gl.createProgram();
                for (const [type, source] of [[gl.VERTEX_SHADER, originalVertex], [gl.FRAGMENT_SHADER, originalFragment]]) {
                    const shader = gl.createShader(type);
                    gl.shaderSource(shader, source);
                    gl.compileShader(shader);
                    check(gl.getShaderParameter(shader, gl.COMPILE_STATUS), gl.getShaderInfoLog(shader));
                    gl.attachShader(reference, shader);
                    gl.deleteShader(shader);
                }
                ['aQuad', 'aMaterial', 'aMaskUV'].forEach((name, i) => gl.bindAttribLocation(reference, i, name));
                gl.linkProgram(reference);
                check(gl.getProgramParameter(reference, gl.LINK_STATUS), gl.getProgramInfoLog(reference));
                const buffer = gl.createBuffer();
                bindVao(vao);
                gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
                gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(originalQuad), gl.STREAM_DRAW);
                [4, 4, 3].forEach((size, i) => {
                    gl.enableVertexAttribArray(i);
                    gl.vertexAttribPointer(i, size, gl.FLOAT, false, 44, i * 16);
                });
                gl.useProgram(reference);
                const uniform = name => gl.getUniformLocation(reference, name);
                gl.uniform1i(uniform('uScene'), 0);
                gl.uniform1f(uniform('uCaptured'), 1);
                gl.disable(gl.DITHER);
                const src = gl.createTexture(), local = gl.createTexture(), sentinel = gl.createTexture();
                const fbo = gl.createFramebuffer(), inspect = gl.createFramebuffer();
                const sampler = is2 ? gl.createSampler() : null;
                function image(texture, w, h, data) {
                    gl.bindTexture(gl.TEXTURE_2D, texture);
                    for (const key of [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T]) gl.texParameteri(gl.TEXTURE_2D, key, gl.CLAMP_TO_EDGE);
                    for (const key of [gl.TEXTURE_MIN_FILTER, gl.TEXTURE_MAG_FILTER]) gl.texParameteri(gl.TEXTURE_2D, key, gl.LINEAR);
                    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, w, h, 0, gl.RGBA, gl.UNSIGNED_BYTE, data);
                }
                const read = (x, y, w, h) => {
                    const bytes = new Uint8Array(w * h * 4);
                    gl.readPixels(x, y, w, h, gl.RGBA, gl.UNSIGNED_BYTE, bytes);
                    return bytes;
                };
                const factors = () => [gl.BLEND_SRC_RGB, gl.BLEND_DST_RGB, gl.BLEND_SRC_ALPHA, gl.BLEND_DST_ALPHA]
                    .map(p => gl.getParameter(p));
                const state = () => [gl.VIEWPORT, gl.SCISSOR_BOX, gl.COLOR_WRITEMASK].map(p => [...gl.getParameter(p)])
                    .concat([factors(), [gl.BLEND, gl.CULL_FACE, gl.DEPTH_TEST, gl.SCISSOR_TEST].map(p => gl.isEnabled(p))]);
                const bindings = () => {
                    check(gl.getParameter(vaoBinding) === vao && gl.getParameter(gl.ARRAY_BUFFER_BINDING) === buffer &&
                        gl.getVertexAttrib(1, gl.VERTEX_ATTRIB_ARRAY_ENABLED) &&
                        gl.getVertexAttribOffset(2, gl.VERTEX_ATTRIB_ARRAY_POINTER) === 32 &&
                        gl.getParameter(gl.CURRENT_PROGRAM) === reference, `${api}: program dan geometri dipulihkan`);
                    check(gl.getParameter(gl.ACTIVE_TEXTURE) === gl.TEXTURE1 &&
                        gl.getParameter(gl.TEXTURE_BINDING_2D) === sentinel, `${api}: unit aktif dipulihkan`);
                    gl.activeTexture(gl.TEXTURE0);
                    check(gl.getParameter(gl.TEXTURE_BINDING_2D) === local &&
                        (!is2 || gl.getParameter(gl.SAMPLER_BINDING) === sampler), `${api}: binding unit nol dipulihkan`);
                    gl.activeTexture(gl.TEXTURE1);
                };
                try {
                    check(!pass.compositeCaptured(), `${api}: belum ada hasil`);
                    let output;
                    for (const [x, y, cw, ch, shift] of [[3, 4, 7, 5, 0], [2, 1, 7, 5, 18], [1, 2, 9, 3, 29]]) {
                        // Pola asimetris dalam kedua sumbu; alpha sumber juga bervariasi.
                        const scene = new Uint8Array(16 * 12 * 4);
                        const cropped = new Uint8Array(cw * ch * 4);
                        for (let j = 0; j < ch; j++) for (let i = 0; i < cw; i++) {
                            const rgba = [5 + 19*i + shift, 11 + 37*j, 2 + 11*i + 17*j, i*9 + j*13];
                            cropped.set(rgba, 4*(j*cw + i));
                            scene.set(rgba, 4*((y+j)*16 + x+i));
                        }
                        gl.activeTexture(gl.TEXTURE0);
                        if (is2) gl.bindSampler(0, null);
                        image(local, cw, ch, cropped);
                        gl.disable(gl.SCISSOR_TEST);
                        gl.disable(gl.DEPTH_TEST);
                        gl.disable(gl.CULL_FACE);
                        gl.enable(gl.BLEND);
                        gl.colorMask(true, true, true, true);
                        gl.blendFuncSeparate(gl.ONE, gl.ONE_MINUS_SRC_ALPHA, gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
                        gl.bindFramebuffer(gl.FRAMEBUFFER, null);
                        gl.viewport(0, 0, cw, ch);
                        gl.uniform1f(uniform('uAspect'), cw/ch);
                        gl.drawArrays(gl.TRIANGLES, 0, 6);
                        const expected = read(0, 0, cw, ch);
                        const opaque = cropped.map((v, i) => i % 4 === 3 ? 255 : v);
                        equal([...expected], [...opaque], `${api}: orientasi GLSL asli`);

                        gl.activeTexture(gl.TEXTURE1);
                        image(src, 16, 12, scene);
                        gl.bindTexture(gl.TEXTURE_2D, sentinel);
                        if (is2) {
                            gl.samplerParameteri(sampler, gl.TEXTURE_MIN_FILTER, gl.NEAREST_MIPMAP_LINEAR);
                            gl.bindSampler(0, sampler);
                        }
                        gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
                        gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, src, 0);
                        if (is2) gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, null);
                        gl.viewport(x, y, cw, ch);
                        gl.scissor(x + 1, y + 1, cw - 2, ch - 2);
                        gl.enable(gl.SCISSOR_TEST);
                        gl.enable(gl.CULL_FACE);
                        gl.cullFace(gl.FRONT_AND_BACK);
                        gl.enable(gl.DEPTH_TEST);
                        gl.disable(gl.BLEND);
                        gl.blendFuncSeparate(gl.ZERO, gl.ONE, gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
                        const before = state();
                        const result = pass.beginCapturedAlpha();
                        check(result && (!output || output === result.texture), `${api}: capture dan reuse`);
                        output = result.texture;
                        equal([result.width, result.height], [cw, ch], `${api}: ukuran capture`);
                        check(!pass.compositeCaptured() && !pass.beginCapturedAlpha(), `${api}: dilarang saat pass aktif`);
                        bindings();
                        check(gl.isEnabled(gl.CULL_FACE) && !gl.isEnabled(gl.DEPTH_TEST) && !gl.isEnabled(gl.BLEND),
                            `${api}: state draw dipulihkan di dalam pass`);
                        equal(factors(), [gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA, gl.ONE, gl.ONE_MINUS_SRC_ALPHA],
                            `${api}: faktor pass dipulihkan`);
                        if (is2) check(gl.getParameter(gl.READ_FRAMEBUFFER_BINDING) === fbo, `${api}: FBO baca tidak berubah`);
                        check(pass.end(), `${api}: akhir pass`);
                        equal(state(), before, `${api}: state pass dipulihkan`);
                        check(gl.getParameter(gl.FRAMEBUFFER_BINDING) === (is2 ? null : fbo), `${api}: FBO gambar asal`);

                        gl.bindFramebuffer(gl.FRAMEBUFFER, inspect);
                        gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, output, 0);
                        equal([...read(0, 0, cw, ch)], [...expected.map((v, i) => i % 4 === 3 ? 0 : v)],
                            `${api}: seluruh piksel capture cocok dengan GLSL asli, hanya alpha dimask`);
                        gl.bindFramebuffer(gl.FRAMEBUFFER, null);
                        gl.disable(gl.SCISSOR_TEST);
                        const beforeComposite = state();
                        check(pass.compositeCaptured(), `${api}: komposit hasil`);
                        equal([...read(x, y, cw, ch)], [...expected], `${api}: komposit hasil menulis alpha 255 pada viewport`);
                        equal(state(), beforeComposite, `${api}: state komposit dipulihkan`);
                        bindings();
                        check(gl.getError() === gl.NO_ERROR, `${api}: galat WebGL`);
                    }

                    // Referensi memakai kedua shader asli WAT 1704, dengan urutan draw WAT 1416.
                    const maskA = gl.createTexture(), maskB = gl.createTexture(), occlusion = gl.createTexture();
                    try {
                        const cw = 12, ch = 8;
                        const scene = local;
                        gl.activeTexture(gl.TEXTURE0);
                        if (is2) gl.bindSampler(0, null);
                        image(scene, cw, ch, new Uint8Array(cw * ch * 4).map((_, i) => {
                            const x = (i >> 2) % cw, y = Math.floor((i >> 2) / cw);
                            return [13 + 18*x, 27 + 22*y, (31*x + 23*y) % 256, 9 + 2*x][i % 4];
                        }));
                        const alpha = values => new Uint8Array(values.flatMap(a => [239, 17, 103, a]));
                        image(maskA, 3, 2, alpha([0, 42, 255, 0, 42, 255]));
                        image(maskB, 3, 2, alpha([255, 77, 0, 255, 77, 0]));
                        for (const texture of [maskA, maskB]) {
                            gl.bindTexture(gl.TEXTURE_2D, texture);
                            for (const p of [gl.TEXTURE_MIN_FILTER, gl.TEXTURE_MAG_FILTER])
                                gl.texParameteri(gl.TEXTURE_2D, p, gl.NEAREST);
                        }
                        image(occlusion, 1, ch, alpha([255, 255, 128, 128, 0, 0, 0, 0]));
                        const { exports: geometry } = new WebAssembly.Instance(module, {
                            sprite_webgl: { dispatch() { throw new Error('Geometri tidak boleh memanggil GL'); } },
                        });
                        const quad = (kind, y, z, p, flags, reverse = false) => {
                            const ptr = geometry.geom_surface_workspace();
                            const workspace = new Float32Array(geometry.memory.buffer, ptr, 86);
                            workspace.set([0, 0, cw, 0, cw, ch, 0, ch]);
                            workspace.set(reverse ? [1, 0, 0, 0, 0, 1, 1, 1] : [0, 0, 1, 0, 1, 1, 0, 1], 8);
                            workspace.fill(0, 16, 20);
                            check(geometry.geom_surface_vertices(kind, cw, ch, y, z, p, flags) === 6,
                                `${api}: geometri permukaan Rust`);
                            return workspace.slice(20);
                        };
                        const vertices = new Float32Array([
                            ...quad(3, 0.48, 0.28, 4, 0), ...quad(2, 0.57, 0.16, 15 + 16 + 128 + 256, 15 + 32),
                            ...quad(4, 0.45, 0.24, 0.2, 0, true), ...quad(6, 0.61, 0.21, 0.83, 3),
                            ...quad(3, 0.43, 0.33, 1, 0), ...quad(3, 0.57, 0.29, 2, 0),
                            ...quad(3, 0.64, 0.21, 3, 0),
                        ]);
                        const layers = [{texture: maskA, first: 6, count: 6}, {texture: maskB, first: 12, count: 12},
                            {texture: maskA, first: 30, count: 12}];
                        gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
                        gl.bufferData(gl.ARRAY_BUFFER, vertices, gl.STREAM_DRAW);
                        const clear = [19, 43, 79, 59];
                        const clearTarget = () => {
                            gl.disable(gl.SCISSOR_TEST);
                            gl.colorMask(true, true, true, true);
                            gl.clearColor(...clear.map(v => v / 255));
                            gl.clear(gl.COLOR_BUFFER_BIT);
                        };
                        const settings = (clipped) => {
                            gl.viewport(2, 1, cw, ch);
                            gl.scissor(3, 2, cw - 2, ch - 2);
                            if (clipped) gl.enable(gl.SCISSOR_TEST);
                            gl.colorMask(true, !clipped, true, true);
                            gl.blendEquationSeparate(clipped ? gl.FUNC_REVERSE_SUBTRACT : gl.FUNC_ADD, gl.FUNC_ADD);
                        };
                        const pixels = () => read(0, 0, 16, 12);
                        const binds = (...textures) => textures.forEach((texture, unit) => {
                            gl.activeTexture(gl.TEXTURE0 + unit);
                            gl.bindTexture(gl.TEXTURE_2D, texture);
                            if (is2) gl.bindSampler(unit, null);
                        });
                        const scenarios = [
                            { time: 17.25, light: 1, layers, occlusion },
                            { time: 64.75, light: 0, layers: layers.slice(0, 2) },
                            { time: 27, light: 3, layers: [], occlusion, clipped: true,
                                sky: [0.24, 0.7, -0.71, -0.62], worldTiles: [-7, 4.6, 9.25, 15.2] },
                            { time: 17.25, light: 1, layers, occlusion: null },
                            { time: 17.25, light: 1, layers: [] },
                            { time: 17.25, light: 1, layers: [{texture: maskA, first: 0, count: 6}], occlusion },
                        ];
                        const frames = [];
                        for (const [index, s] of scenarios.entries()) {
                            gl.bindFramebuffer(gl.FRAMEBUFFER, null);
                            clearTarget();
                            settings(s.clipped);
                            binds(scene, sentinel, maskA, s.occlusion || scene);
                            gl.disable(gl.DEPTH_TEST);
                            gl.disable(gl.CULL_FACE);
                            gl.enable(gl.BLEND);
                            gl.blendFuncSeparate(gl.ONE, gl.ONE_MINUS_SRC_ALPHA, gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
                            const set = (name, value) => gl.uniform1i(uniform(name), value);
                            for (const name of ['uScene', 'uTileMask', 'uOcclusion', 'uTileMaskEnabled', 'uOcclusionEnabled'])
                                set(name, 0);
                            gl.uniform1f(uniform('uTime'), s.time);
                            gl.uniform1f(uniform('uLight'), s.light);
                            gl.uniform1f(uniform('uAspect'), cw/ch);
                            gl.uniform4fv(uniform('uSky'), s.sky || [0.75, s.light === 1 ? 0.36 : 0.2, 0.7071, -0.7071]);
                            gl.uniform4fv(uniform('uWorldTiles'), s.worldTiles || [0, 0, cw/ch*17.5, 18]);
                            const draw = (first, count) => gl.drawArrays(gl.TRIANGLES, first, count);
                            draw(0, s.layers.length ? s.layers[0].first : vertices.length / 11);
                            if (s.layers.length) {
                                set('uTileMaskEnabled', 1);
                                set('uTileMask', 2);
                                if (s.occlusion) { set('uOcclusionEnabled', 1); set('uOcclusion', 3); }
                                gl.activeTexture(gl.TEXTURE2);
                                for (const layer of s.layers) {
                                    gl.bindTexture(gl.TEXTURE_2D, layer.texture);
                                    draw(layer.first, layer.count);
                                }
                            }
                            const expected = pixels();
                            frames.push(expected);
                            clearTarget();
                            settings(s.clipped);
                            const savedTextures = [sentinel, maskA, local, maskB];
                            binds(...savedTextures);
                            if (is2) savedTextures.forEach((_, i) => gl.bindSampler(i, sampler));
                            gl.activeTexture(gl.TEXTURE5);
                            gl.bindTexture(gl.TEXTURE_2D, sentinel);
                            if (is2) gl.bindFramebuffer(gl.READ_FRAMEBUFFER, fbo);
                            gl.disable(gl.BLEND);
                            gl.enable(gl.DEPTH_TEST);
                            gl.enable(gl.CULL_FACE);
                            gl.blendFuncSeparate(gl.ZERO, gl.ONE, gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
                            const before = [...state(), gl.getParameter(gl.BLEND_EQUATION_RGB), gl.getParameter(gl.BLEND_EQUATION_ALPHA)];
                            const options = { ...s, scene, vertices };
                            if (index === 0) {
                                check(!pass.drawMaskedSurfaces({ ...options, layers: [layers[0], layers[0]] }) &&
                                    !pass.drawMaskedSurfaces({ ...options, vertices: originalQuad }) &&
                                    !pass.drawMaskedSurfaces({ ...options, vertices: new Float32Array(originalQuad) }),
                                    `${api}: tolak rentang tumpang tindih, layout/kind yang tidak didukung`);
                            }
                            check(pass.drawMaskedSurfaces(options), `${api}: draw material ber-mask`);
                            equal([...state(), gl.getParameter(gl.BLEND_EQUATION_RGB), gl.getParameter(gl.BLEND_EQUATION_ALPHA)],
                                before, `${api}: state raster dan persamaan blend dipertahankan`);
                            check(gl.getParameter(gl.CURRENT_PROGRAM) === reference && gl.getParameter(vaoBinding) === vao &&
                                gl.getParameter(gl.ARRAY_BUFFER_BINDING) === buffer && gl.getVertexAttribOffset(2, gl.VERTEX_ATTRIB_ARRAY_POINTER) === 32,
                                `${api}: binding program, VAO, dan buffer`);
                            check(gl.getParameter(gl.ACTIVE_TEXTURE) === gl.TEXTURE5 && gl.getParameter(gl.TEXTURE_BINDING_2D) === sentinel &&
                                gl.getParameter(gl.FRAMEBUFFER_BINDING) === null, `${api}: unit aktif dan FBO gambar`);
                            savedTextures.forEach((texture, i) => {
                                gl.activeTexture(gl.TEXTURE0 + i);
                                check(gl.getParameter(gl.TEXTURE_BINDING_2D) === texture &&
                                    (!is2 || gl.getParameter(gl.SAMPLER_BINDING) === sampler), `${api}: state unit ${i}`);
                            });
                            if (is2) {
                                check(gl.getParameter(gl.READ_FRAMEBUFFER_BINDING) === fbo, `${api}: FBO baca tetap`);
                                gl.bindFramebuffer(gl.READ_FRAMEBUFFER, null);
                            }
                            const actual = pixels();
                            const diff = actual.findIndex((value, i) => Math.abs(value - expected[i]) > 1);
                            check(diff < 0, `${api}: kasus mask ${index}, byte ${diff}: ${actual[diff]} != ${expected[diff]}`);
                            check(gl.getError() === gl.NO_ERROR, `${api}: mask/layer tanpa galat GL`);
                        }
                        const differs = (a, b) => frames[a].some((v, i) => Math.abs(v - frames[b][i]) > 4);
                        check(differs(0, 3) && differs(3, 4), `${api}: occlusion dan mask mengubah piksel`);
                        const at = (x, y) => [...frames[5].slice(4*(16*y+x), 4*(16*y+x)+4)];
                        equal(at(3, 7), clear, `${api}: buang fragmen saat alpha mask nol`);
                        equal(at(12, 1), clear, `${api}: buang fragmen saat occlusion penuh di bawah`);
                        check(at(8, 7)[3] > clear[3] && at(8, 7)[3] < at(12, 7)[3], `${api}: alpha mask parsial`);
                        const active = pass.beginCapturedAlpha();
                        check(active && !pass.drawMaskedSurfaces({ vertices, scene, layers }) && pass.end(),
                            `${api}: draw permukaan ditolak selama pass capture`);
                        pass.dispose();
                        check(!pass.drawMaskedSurfaces({ vertices, scene, layers }) && gl.isTexture(scene) &&
                            gl.isTexture(maskA) && gl.isTexture(occlusion), `${api}: dispose tidak menghapus tekstur pemanggil`);
                    } finally {
                        [maskA, maskB, occlusion].forEach(t => gl.deleteTexture(t));
                    }
                } finally {
                    pass.dispose();
                    check(!pass.compositeCaptured() && !pass.beginCapturedAlpha(), `${api}: dispose`);
                    [src, local, sentinel].forEach(t => gl.deleteTexture(t));
                    [fbo, inspect].forEach(f => gl.deleteFramebuffer(f));
                    if (is2) { gl.deleteSampler(sampler); gl.deleteVertexArray(vao); }
                    else ext.deleteVertexArrayOES(vao);
                    gl.deleteBuffer(buffer);
                    gl.deleteProgram(reference);
                }
            }
            compareComposite('webgl');
            compareComposite('webgl2');
            return 'Lulus: sprite, blend legacy, pass normal/alpha, serta diferensial GLSL material 11 dan 2/3/4/6 pada WebGL 1/2';
        }''', original_composite())
        print(result)
    finally:
        browser.close()
