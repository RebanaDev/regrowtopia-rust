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
 * kait lain default no-op. Bind tekstur, shader, blending dan pemulihan state
 * material lama tidak diimplementasikan. Kait jangan mengubah VAO/atribut/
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
