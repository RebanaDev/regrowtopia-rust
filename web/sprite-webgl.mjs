function legacyBlend(gl, src, dst, state) {
    if (state?.compatMode === 2 && dst === gl.ONE) dst = gl.ONE_MINUS_SRC_ALPHA;
    if (state?.passActive !== 1) {
        gl.blendFunc(src, dst);
    } else if (src === gl.SRC_ALPHA && dst === gl.ONE && (state.passFlags & 1) !== 0) {
        gl.blendFuncSeparate(src, dst, gl.ZERO, gl.ONE);
    } else {
        gl.blendFuncSeparate(src, dst, gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    }
}

// WAT 1704 menautkan GLSL efek dunia, bukan menjalankan pipeline fixed-function.
// Spesialisasi material 11 untuk WAT 5937/5932: layar berawal di kiri atas,
// tetapi sampler framebuffer berawal di kiri bawah. Alpha sumber diabaikan.
function createCaptureComposite(gl) {
    const webgl2 = typeof gl.createVertexArray === "function";
    const ext = webgl2 ? null : gl.getExtension("OES_vertex_array_object");
    if (!webgl2 && !ext) throw new Error("Komposit capture memerlukan VAO WebGL");
    const vaoBinding = webgl2 ? gl.VERTEX_ARRAY_BINDING : ext.VERTEX_ARRAY_BINDING_OES;
    const bindVao = vao => webgl2 ? gl.bindVertexArray(vao) : ext.bindVertexArrayOES(vao);
    const program = gl.createProgram();
    if (!program) throw new Error("Alokasi program komposit gagal");
    let buffer, vao;
    function dispose() {
        if (vao) {
            if (webgl2) gl.deleteVertexArray(vao);
            else ext.deleteVertexArrayOES(vao);
        }
        if (buffer) gl.deleteBuffer(buffer);
        gl.deleteProgram(program);
    }
    function attach(type, source) {
        const shader = gl.createShader(type);
        if (!shader) throw new Error("Alokasi shader komposit gagal");
        try {
            gl.shaderSource(shader, source);
            gl.compileShader(shader);
            if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(shader));
            gl.attachShader(program, shader);
        } finally {
            gl.deleteShader(shader);
        }
    }
    let sampler;
    try {
        const version = webgl2 ? "#version 300 es\n" : "";
        const vertexOut = webgl2 ? "out" : "varying";
        const fragmentIn = webgl2 ? "in" : "varying";
        const fragmentOut = webgl2 ? "fragColor" : "gl_FragColor";
        const sample = webgl2 ? "texture" : "texture2D";
        const precision = `#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
`;
        attach(gl.VERTEX_SHADER, `${version}${precision}
            ${webgl2 ? "in" : "attribute"} vec2 screen;
            ${vertexOut} vec2 uv;
            void main() {
                gl_Position = vec4(2.0 * screen.x - 1.0, 1.0 - 2.0 * screen.y, 0.0, 1.0);
                uv = vec2(screen.x, 1.0 - screen.y);
            }`);
        attach(gl.FRAGMENT_SHADER, `${version}${precision}
            uniform sampler2D scene;
            ${fragmentIn} vec2 uv;
            ${webgl2 ? "out vec4 fragColor;" : ""}
            void main() { ${fragmentOut} = vec4(${sample}(scene, uv).rgb, 1.0); }`);
        gl.bindAttribLocation(program, 0, "screen");
        gl.linkProgram(program);
        if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(program));
        sampler = gl.getUniformLocation(program, "scene");
        buffer = gl.createBuffer();
        vao = webgl2 ? gl.createVertexArray() : ext.createVertexArrayOES();
        if (!buffer || !vao) throw new Error("Alokasi geometri komposit gagal");
        const oldVao = gl.getParameter(vaoBinding);
        const oldBuffer = gl.getParameter(gl.ARRAY_BUFFER_BINDING);
        try {
            bindVao(vao);
            gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
            // XY dari enam vertex di 324480; material dan UV lokal tidak dipakai.
            gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([0, 0, 0, 1, 1, 1, 0, 0, 1, 1, 1, 0]), gl.STATIC_DRAW);
            gl.enableVertexAttribArray(0);
            gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
        } finally {
            bindVao(oldVao);
            gl.bindBuffer(gl.ARRAY_BUFFER, oldBuffer);
        }
    } catch (error) {
        dispose();
        throw error;
    }
    function draw(texture) {
        const previous = gl.getParameter(gl.CURRENT_PROGRAM);
        const previousVao = gl.getParameter(vaoBinding);
        const active = gl.getParameter(gl.ACTIVE_TEXTURE);
        const caps = [gl.BLEND, gl.DEPTH_TEST, gl.CULL_FACE];
        const enabled = caps.map(cap => gl.isEnabled(cap));
        const factors = [gl.BLEND_SRC_RGB, gl.BLEND_DST_RGB, gl.BLEND_SRC_ALPHA, gl.BLEND_DST_ALPHA]
            .map(pname => gl.getParameter(pname));
        gl.activeTexture(gl.TEXTURE0);
        const binding = gl.getParameter(gl.TEXTURE_BINDING_2D);
        const oldSampler = webgl2 ? gl.getParameter(gl.SAMPLER_BINDING) : null;
        try {
            gl.bindTexture(gl.TEXTURE_2D, texture);
            if (oldSampler) gl.bindSampler(0, null);
            gl.enable(gl.BLEND);
            gl.disable(gl.DEPTH_TEST);
            gl.disable(gl.CULL_FACE);
            // WAT 1416 mengubah faktor, bukan persamaan blend atau color mask.
            gl.blendFuncSeparate(gl.ONE, gl.ONE_MINUS_SRC_ALPHA, gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
            gl.useProgram(program);
            gl.uniform1i(sampler, 0);
            bindVao(vao);
            gl.drawArrays(gl.TRIANGLES, 0, 6);
        } finally {
            bindVao(previousVao);
            gl.useProgram(previous);
            gl.bindTexture(gl.TEXTURE_2D, binding);
            if (oldSampler) gl.bindSampler(0, oldSampler);
            gl.activeTexture(active);
            gl.blendFuncSeparate(...factors);
            caps.forEach((cap, i) => enabled[i] ? gl.enable(cap) : gl.disable(cap));
        }
    }
    return { draw, dispose };
}

/**
 * Kendali pass opt-in per konteks; teruskan sebagai `pass` ke kait material.
 * `begin` dan `beginAlpha` menerima target milik pemanggil. Jangan ubah attachment
 * selama pass; `reuseAttachment` hanya untuk attachment lengkap dengan ukuran sama.
 * `begin` tidak membersihkan target. Siapkan capture sendiri untuk `beginAlpha`.
 * `beginCapturedAlpha()` menyalin viewport dari framebuffer baca yang terikat,
 * membuka target internal dan mengisi RGB dengan komposit material 11. Hasilnya
 * {texture, width, height} atau false. Setelah `end()`, `compositeCaptured()`
 * menggambar hasil terakhir ke viewport aktif dengan alpha fragmen 1 (WAT 5932).
 * Jangan gunakan tekstur internal sebagai attachment tujuan komposit, mengubah,
 * atau menghapusnya; isi dapat berubah pada capture berikutnya. Draw bawaan
 * memerlukan VAO (WebGL 2 atau OES_vertex_array_object) dan mengikuti persamaan
 * blend serta state raster lain yang tidak diubah WAT 1416.
 * Seperti WAT, alokasi/copy memanggil getError; masuk dengan antrean galat GL kosong.
 * Callback opsional `beginCapturedAlpha(drawCapture)` mengganti draw bawaan dan
 * menerima (teksturCapture, lebar, tinggi) secara sinkron. Callback tidak boleh
 * mengubah binding framebuffer, color mask, scissor, atau siklus pass.
 * Tutup pass yang berhasil dengan `end()` dan panggil `dispose()` saat selesai.
 * `compatMode` membaca mode hidup dan tidak boleh melempar. Efek dunia selain
 * material 11, matriks kompatibilitas, dan cache/platform tidak dipindahkan.
 */
export function createLegacySpritePass(gl, { compatMode = () => 0 } = {}) {
    // WebGL 2: jangan ikut mengubah binding framebuffer baca.
    const target = gl.DRAW_FRAMEBUFFER ?? gl.FRAMEBUFFER;
    let saved;
    let passFlags = 0;
    let disposed = false;
    let framebuffer;
    let reuseAttachment = false;
    let composite;
    let capturedOutput = false;
    const capture = { width: 0, height: 0 };
    const output = { width: 0, height: 0 };
    const renderState = () => ({ passActive: saved ? 1 : 0, passFlags, compatMode: compatMode() });
    const mask = (r, g, b, a) => gl.colorMask(r, g, b, a);
    const enable = (cap, value) => value ? gl.enable(cap) : gl.disable(cap);
    function begin({ framebuffer, texture, width, height, reuseAttachment = false }) {
        if (disposed || saved || !framebuffer || !texture || !Number.isInteger(width) || !Number.isInteger(height) ||
            width <= 0 || height <= 0 || width > 0x7fffffff || height > 0x7fffffff) return false;
        // WAT 1417: kegagalan kelengkapan hanya memulihkan binding framebuffer.
        const previous = gl.getParameter(gl.FRAMEBUFFER_BINDING);
        gl.bindFramebuffer(target, framebuffer);
        if (!reuseAttachment) {
            gl.framebufferTexture2D(target, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, texture, 0);
            if (gl.checkFramebufferStatus(target) !== gl.FRAMEBUFFER_COMPLETE) {
                gl.bindFramebuffer(target, previous);
                return false;
            }
        }
        saved = {
            framebuffer: previous,
            viewport: gl.getParameter(gl.VIEWPORT),
            scissor: gl.getParameter(gl.SCISSOR_BOX),
            factors: [gl.BLEND_SRC_RGB, gl.BLEND_DST_RGB, gl.BLEND_SRC_ALPHA, gl.BLEND_DST_ALPHA]
                .map(pname => gl.getParameter(pname)),
            clearColor: gl.getParameter(gl.COLOR_CLEAR_VALUE),
            depthWrite: gl.getParameter(gl.DEPTH_WRITEMASK),
            colorMask: gl.getParameter(gl.COLOR_WRITEMASK),
            depthTest: gl.isEnabled(gl.DEPTH_TEST),
            scissorTest: gl.isEnabled(gl.SCISSOR_TEST),
            blend: gl.isEnabled(gl.BLEND),
        };
        gl.viewport(0, 0, width, height);
        gl.disable(gl.DEPTH_TEST);
        gl.depthMask(false);
        mask(true, true, true, true);
        gl.clearColor(0, 0, 0, 0);
        legacyBlend(gl, gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA, renderState());
        return true;
    }
    function end() {
        if (!saved) return false;
        // WAT 1705: faktor lama dipulihkan langsung, bukan melalui WAT 745.
        gl.bindFramebuffer(target, saved.framebuffer);
        gl.viewport(...saved.viewport);
        gl.clearColor(...saved.clearColor);
        mask(...saved.colorMask);
        gl.depthMask(saved.depthWrite);
        enable(gl.DEPTH_TEST, saved.depthTest);
        enable(gl.SCISSOR_TEST, saved.scissorTest);
        gl.scissor(...saved.scissor);
        enable(gl.BLEND, saved.blend);
        gl.blendFuncSeparate(...saved.factors);
        passFlags = 0;
        saved = undefined;
        return true;
    }
    function beginAlpha(target, drawCapture) {
        // WAT 5937: callback sinkron menggambar capture terpisah, bukan tekstur
        // yang sedang menjadi attachment. Jika callback gagal, pass ditutup.
        if (!begin(target)) return false;
        passFlags = 1;
        gl.disable(gl.SCISSOR_TEST);
        mask(false, false, false, true);
        gl.clear(gl.COLOR_BUFFER_BIT);
        mask(true, true, true, false);
        try {
            drawCapture();
        } catch (error) {
            end();
            throw error;
        }
        mask(true, true, true, true);
        if (saved.scissorTest) {
            gl.enable(gl.SCISSOR_TEST);
            const [x, y, w, h] = saved.scissor;
            gl.scissor(x - saved.viewport[0], y - saved.viewport[1], w, h);
        }
        return true;
    }
    function resize(image, width, height, format, filter) {
        if (image.width === width && image.height === height) return true;
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, filter);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, filter);
        gl.texImage2D(gl.TEXTURE_2D, 0, format, width, height, 0, format, gl.UNSIGNED_BYTE, null);
        if (gl.getError() !== gl.NO_ERROR) return false;
        image.width = width;
        image.height = height;
        return true;
    }
    function copyCapture(x, y, width, height) {
        // WAT 3173: RGB/LINEAR, salin viewport tanpa membalik koordinat Y.
        const previous = gl.getParameter(gl.TEXTURE_BINDING_2D);
        capture.texture ??= gl.createTexture();
        if (!capture.texture) return false;
        gl.bindTexture(gl.TEXTURE_2D, capture.texture);
        try {
            if (!resize(capture, width, height, gl.RGB, gl.LINEAR)) return false;
            gl.copyTexSubImage2D(gl.TEXTURE_2D, 0, 0, 0, x, y, width, height);
        } finally {
            gl.bindTexture(gl.TEXTURE_2D, previous);
        }
        return gl.getError() === gl.NO_ERROR;
    }
    function beginCapturedAlpha(drawCapture) {
        if (disposed || saved || (drawCapture !== undefined && typeof drawCapture !== "function")) return false;
        const [x, y, width, height] = gl.getParameter(gl.VIEWPORT);
        if (x < 0 || y < 0 || width <= 0 || height <= 0 || width * height > 8_388_608) return false;
        if (!drawCapture) composite ??= createCaptureComposite(gl);
        if (!copyCapture(x, y, width, height)) return false;

        // WAT 5937: target RGBA/NEAREST terpisah; resize membatalkan reuse FBO.
        output.texture ??= gl.createTexture();
        if (!output.texture) return false;
        const previous = gl.getParameter(gl.TEXTURE_BINDING_2D);
        gl.bindTexture(gl.TEXTURE_2D, output.texture);
        try {
            if (output.width !== width || output.height !== height) {
                reuseAttachment = false;
                capturedOutput = false;
            }
            if (!resize(output, width, height, gl.RGBA, gl.NEAREST)) return false;
        } finally {
            gl.bindTexture(gl.TEXTURE_2D, previous);
        }
        // WAT 1417: buat FBO hanya saat dibutuhkan; attachment diperiksa oleh begin.
        framebuffer ??= gl.createFramebuffer();
        if (!framebuffer) return false;
        const texture = output.texture;
        if (!beginAlpha({ framebuffer, texture, width, height, reuseAttachment }, () => {
            reuseAttachment = true;
            capturedOutput = false;
            if (drawCapture) drawCapture(capture.texture, width, height);
            else composite.draw(capture.texture);
        })) return false;
        capturedOutput = true;
        return { texture, width, height };
    }
    function compositeCaptured() {
        if (disposed || saved || !capturedOutput) return false;
        const [, , width, height] = gl.getParameter(gl.VIEWPORT);
        if (width <= 0 || height <= 0) return false;
        composite ??= createCaptureComposite(gl);
        composite.draw(output.texture);
        return true;
    }
    function dispose() {
        if (disposed) return;
        end();
        disposed = true;
        if (framebuffer) gl.deleteFramebuffer(framebuffer);
        if (capture.texture) gl.deleteTexture(capture.texture);
        if (output.texture) gl.deleteTexture(output.texture);
        composite?.dispose();
    }
    return { begin, beginAlpha, beginCapturedAlpha, compositeCaptured, end, renderState, dispose };
}

/**
 * Buat kait opt-in untuk createSpriteWebGL(gl, source, hooks). textureState(handle)
 * memberi metadata hidup untuk reuse dan boleh menyertakan webglTexture. Nilai
 * undefined tidak mengubah binding; null melepas binding pada unit tekstur aktif.
 * Pemanggil memiliki tekstur, program, unit aktif, dan persamaan/faktor awal blend.
 * setColorFixed(r, g, b, a) opsional meneruskan state warna konstan 16.16, bukan
 * warna vertex; hook ini tidak memilih shader atau mengubah atribut RGBA batch.
 * renderState() opsional membaca state hidup pemanggil saat faktor diubah:
 * { passActive, passFlags, compatMode }. Nilainya mengikuti WAT 745: byte pass
 * (422761) harus tepat 1 untuk alpha terpisah; bit 0 dari passFlags (422763)
 * hanya mengkhususkan pasangan aditif. compatMode (+12816) == 2 mengganti
 * tujuan ONE dengan ONE_MINUS_SRC_ALPHA sebelum pemilihan cabang.
 * `pass` dari createLegacySpritePass pada konteks yang sama mengambil prioritas
 * atas renderState; pemanggil membuka/menutup pass di luar hook batch. Tanpa
 * keduanya, jalur lama tetap berlaku. Hook batch tidak memulihkan state GL.
 */
export function createLegacySpriteMaterialHooks(gl, { textureState, setColorFixed, renderState, pass } = {}) {
    const factors = [undefined, [gl.SRC_ALPHA, gl.ONE], [gl.ONE, gl.ONE_MINUS_SRC_ALPHA],
        [gl.DST_COLOR, gl.ZERO], [gl.DST_COLOR, gl.ONE_MINUS_SRC_ALPHA]];
    const blend = (src, dst) => legacyBlend(gl, src, dst, pass ? pass.renderState() : renderState?.());
    const white = () => setColorFixed?.(65536, 65536, 65536, 65536);
    const needsBlend = (texture, mode, color) => mode !== 0 || color !== 0xffffffff ||
        (textureState?.(texture)?.flags & 1) !== 0;
    const tint = (color, scale) => setColorFixed?.(
        ((color >>> 8) & 255) * scale, ((color >>> 16) & 255) * scale,
        (color >>> 24) * scale, (color & 255) << 8,
    );
    return {
        textureState,
        bindTexture(handle) {
            // WAT 2785 mengikat TEXTURE_2D; registry/pemuatan tekstur bukan bagian adapter.
            const binding = textureState?.(handle)?.webglTexture;
            if (binding !== undefined) gl.bindTexture(gl.TEXTURE_2D, binding);
        },
        begin() { gl.enable(gl.BLEND); white(); }, // WAT 470
        apply({ texture, blendMode, color }) { // WAT 2786
            // Putih tanpa flag dan mode 0 membiarkan blend serta warna tetap.
            if (!needsBlend(texture, blendMode, color)) return;
            gl.enable(gl.BLEND);
            const pair = factors[blendMode];
            if (pair) blend(...pair);
            if (blendMode >= 0 && blendMode <= 4) tint(color, blendMode === 2 ? color & 255 : 256);
        },
        reset({ texture, blendMode, color }) { // WAT 2779
            if (!needsBlend(texture, blendMode, color)) return;
            white();
            gl.disable(gl.BLEND);
            if (blendMode !== 0) blend(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
        },
        end() { gl.disable(gl.BLEND); white(); }, // WAT 470
    };
}

/**
 * Buat satu antrean Rust per konteks WebGL dari byte/modul WASM fitur sprite-webgl.
 * Pemanggil menyiapkan program (lokasi 0: XY, 1: UV, 2: RGBA), viewport dan state
 * render. Adapter memakai VAO aktif, menonaktifkan atribut yang dipakainya, dan
 * melepas kedua binding buffer di akhir flush; state sebelumnya tidak dipulihkan.
 *
 * Kait sinkron opsional: begin/end, textureState(handle) =>
 * { textureId, textureNameLen, flags }, bindTexture(handle), serta
 * apply/reset({ texture, blendMode, color }) dengan warna 0xBBGGRRAA.
 * Tanpa textureState, objek dianggap hilang untuk keputusan reuse material;
 * kait lain default no-op. Pakai createLegacySpriteMaterialHooks untuk opt-in
 * blending dan binding material. Kait jangan mengubah VAO/atribut/
 * binding buffer, masuk kembali ke antrean, atau melempar; buang instance
 * jika flush gagal atau konteks hilang. Panggil dispose bila sudah selesai.
 */
export async function createSpriteWebGL(gl, source, hooks = {}) {
    const buffers = [];
    const enabled = new Set();
    let memory;
    let vertexScratch;
    let indexScratch;
    let disposed = false;

    const bytes = (ptr, len) => new Uint8Array(memory.buffer, ptr >>> 0, len >>> 0);
    function stage(target, buffer, ptr, len) {
        if (!buffer) throw new Error("Alokasi buffer staging sprite gagal");
        gl.bindBuffer(target, buffer);
        gl.bufferData(target, bytes(ptr, len), gl.STREAM_DRAW);
    }
    function dispatch(op, a, b, c, d, e, f) {
        switch (op) {
            case 0: { // Buat buffer persisten; nol meminta fallback Rust.
                const buffer = gl.createBuffer();
                return buffer ? buffers.push(buffer) : 0;
            }
            case 1: { // State tekstur hidup untuk keputusan reuse material.
                const state = hooks.textureState?.(a >>> 0);
                const out = new DataView(memory.buffer, b >>> 0, 12);
                out.setInt32(0, state?.textureId ?? 2_000_000_000, true);
                out.setInt32(4, state?.textureNameLen ?? 0, true);
                out.setInt32(8, state?.flags ?? 0, true);
                break;
            }
            case 2: hooks.begin?.(); break;
            case 3: gl.bindBuffer(a, b === 0 ? null : buffers[(b >>> 0) - 1]); break;
            case 4: gl.bufferData(a, bytes(b, c), d); break;
            case 5: hooks.bindTexture?.(a >>> 0); break;
            case 6:
            case 12:
                hooks[op === 6 ? "apply" : "reset"]?.({
                    texture: a >>> 0,
                    blendMode: b,
                    color: c >>> 0,
                });
                break;
            case 7:
                vertexScratch ??= gl.createBuffer();
                stage(gl.ARRAY_BUFFER, vertexScratch, a, b);
                break;
            case 8:
                indexScratch ??= gl.createBuffer();
                stage(gl.ELEMENT_ARRAY_BUFFER, indexScratch, a, b);
                break;
            case 9:
                if (!enabled.has(a)) {
                    gl.enableVertexAttribArray(a);
                    enabled.add(a);
                }
                gl.vertexAttribPointer(a, b, c, d !== 0, e, f >>> 0);
                break;
            case 10: gl.drawElements(a, b, c, d >>> 0); break;
            case 11: gl.drawArrays(a, b, c); break;
            case 13:
                for (const index of enabled) gl.disableVertexAttribArray(index);
                enabled.clear();
                gl.bindBuffer(gl.ARRAY_BUFFER, null);
                gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, null);
                hooks.end?.();
                break;
            default: throw new Error(`Opcode sprite tidak dikenal: ${op}`);
        }
        return 0;
    }

    const loaded = await WebAssembly.instantiate(source, { sprite_webgl: { dispatch } });
    const wasm = (loaded.instance ?? loaded).exports;
    memory = wasm.memory;

    function checkActive() {
        if (disposed || gl.isContextLost()) throw new Error("Adapter sprite WebGL tidak aktif");
    }
    return {
        // textureId/name/flags di sini adalah snapshot untuk dispatch saat submit.
        submit(batch, texture, {
            x, y, scaleX = 1, scaleY = 1, cellWidth, cellHeight,
            column = 0, row = 0, inset = 0, flipU = false, flipV = false,
            imageWidth, imageHeight, textureWidth = imageWidth, textureHeight = imageHeight,
            anchor = 0, pivotX = 0, pivotY = 0, degrees = 0, color = 0xffffffff,
            textureId = -1, textureNameLen = 0, maxY = Infinity, blendMode = 0, textureFlags = 0,
            snap = 0, batchSnap = 0, pixelsX = 1, pixelsY = 1, unitsX = 1, unitsY = 1,
        }) {
            checkActive();
            return wasm.sprite_webgl_submit(
                batch, texture, x, y, scaleX, scaleY, cellWidth, cellHeight,
                column, row, inset, Number(flipU) | (Number(flipV) << 1),
                imageWidth, imageHeight, textureWidth, textureHeight, anchor,
                pivotX, pivotY, degrees, color, textureId, textureNameLen, maxY, blendMode,
                textureFlags, snap, batchSnap, pixelsX, pixelsY, unitsX, unitsY,
            ) === 1;
        },
        flush(batch, indexGate = 1) {
            checkActive();
            wasm.sprite_webgl_flush(batch, indexGate);
        },
        dispose() {
            if (disposed) return;
            disposed = true;
            for (const buffer of buffers) gl.deleteBuffer(buffer);
            buffers.length = 0;
            if (vertexScratch) gl.deleteBuffer(vertexScratch);
            if (indexScratch) gl.deleteBuffer(indexScratch);
            vertexScratch = indexScratch = undefined;
        },
    };
}
