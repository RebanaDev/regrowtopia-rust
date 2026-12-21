"""Uji piksel dari server akar repo setelah build WASM fitur sprite-webgl.

cargo build --locked --release --target wasm32-unknown-unknown --features sprite-webgl --target-dir target/sprite-webgl
python scripts/test-sprite-webgl.py http://127.0.0.1:8765
"""

import sys

from playwright.sync_api import sync_playwright


with sync_playwright() as playwright:
    browser = playwright.chromium.launch(
        headless=True, args=["--use-angle=swiftshader", "--enable-unsafe-swiftshader"]
    )
    try:
        page = browser.new_page()
        page.goto(sys.argv[1])
        page.wait_for_load_state("networkidle")
        result = page.evaluate('''async () => {
            const { createSpriteWebGL, createLegacySpriteMaterialHooks } = await import('/web/sprite-webgl.mjs');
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
            return 'Lulus: 3 jalur × 2 frame × 240 piksel RGBA identik per frame; 5 state pass × 8 draw legacy (mode 0–4)';
        }''')
        print(result)
    finally:
        browser.close()
