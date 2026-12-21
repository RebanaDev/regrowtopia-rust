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

// State draw efek dunia WAT 1416, dengan VAO privat agar atribut pemanggil tetap utuh.
function createWorldDraw(gl, vertex, fragment, attributes, vertices) {
    const webgl2 = typeof gl.createVertexArray === "function";
    const ext = webgl2 ? null : gl.getExtension("OES_vertex_array_object");
    if (!webgl2 && !ext) throw new Error("Efek dunia memerlukan VAO WebGL");
    const vaoBinding = webgl2 ? gl.VERTEX_ARRAY_BINDING : ext.VERTEX_ARRAY_BINDING_OES;
    const bindVao = vao => webgl2 ? gl.bindVertexArray(vao) : ext.bindVertexArrayOES(vao);
    const program = gl.createProgram();
    if (!program) throw new Error("Alokasi program efek dunia gagal");
    let buffer, vao;
    function dispose() {
        if (vao) {
            if (webgl2) gl.deleteVertexArray(vao);
            else ext.deleteVertexArrayOES(vao);
        }
        if (buffer) gl.deleteBuffer(buffer);
        gl.deleteProgram(program);
    }
    const version = webgl2 ? "#version 300 es\n" : "";
    const precision = `precision mediump float;
#ifdef GL_FRAGMENT_PRECISION_HIGH
#define WORLD_COORD highp
#else
#define WORLD_COORD mediump
#endif
`;
    function attach(type, source, defines) {
        const shader = gl.createShader(type);
        if (!shader) throw new Error("Alokasi shader efek dunia gagal");
        try {
            gl.shaderSource(shader, version + precision + defines + source);
            gl.compileShader(shader);
            if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(shader));
            gl.attachShader(program, shader);
        } finally {
            gl.deleteShader(shader);
        }
    }
    try {
        attach(gl.VERTEX_SHADER, vertex, webgl2 ? "#define ATTR in\n#define VARY out\n" :
            "#define ATTR attribute\n#define VARY varying\n");
        attach(gl.FRAGMENT_SHADER, fragment, webgl2 ?
            "#define VARY in\n#define SAMPLE texture\n#define FRAG fragColor\nout vec4 fragColor;\n" :
            "#define VARY varying\n#define SAMPLE texture2D\n#define FRAG gl_FragColor\n");
        attributes.forEach(([name], i) => gl.bindAttribLocation(program, i, name));
        gl.linkProgram(program);
        if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(program));
        buffer = gl.createBuffer();
        vao = webgl2 ? gl.createVertexArray() : ext.createVertexArrayOES();
        if (!buffer || !vao) throw new Error("Alokasi geometri efek dunia gagal");
        const oldVao = gl.getParameter(vaoBinding);
        const oldBuffer = gl.getParameter(gl.ARRAY_BUFFER_BINDING);
        try {
            bindVao(vao);
            gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
            if (vertices) gl.bufferData(gl.ARRAY_BUFFER, vertices, gl.STATIC_DRAW);
            const stride = attributes.reduce((size, [, count]) => size + count * 4, 0);
            let offset = 0;
            attributes.forEach(([, count], i) => {
                gl.enableVertexAttribArray(i);
                gl.vertexAttribPointer(i, count, gl.FLOAT, false, stride, offset);
                offset += count * 4;
            });
        } finally {
            bindVao(oldVao);
            gl.bindBuffer(gl.ARRAY_BUFFER, oldBuffer);
        }
    } catch (error) {
        dispose();
        throw error;
    }
    function draw(textures, data, render) {
        const previous = gl.getParameter(gl.CURRENT_PROGRAM);
        const previousVao = gl.getParameter(vaoBinding);
        const previousBuffer = data ? gl.getParameter(gl.ARRAY_BUFFER_BINDING) : null;
        const active = gl.getParameter(gl.ACTIVE_TEXTURE);
        const caps = [gl.BLEND, gl.DEPTH_TEST, gl.CULL_FACE];
        const enabled = caps.map(cap => gl.isEnabled(cap));
        const factors = [gl.BLEND_SRC_RGB, gl.BLEND_DST_RGB, gl.BLEND_SRC_ALPHA, gl.BLEND_DST_ALPHA]
            .map(pname => gl.getParameter(pname));
        const bindings = [];
        try {
            textures.forEach((texture, unit) => {
                gl.activeTexture(gl.TEXTURE0 + unit);
                const binding = gl.getParameter(gl.TEXTURE_BINDING_2D);
                const sampler = webgl2 ? gl.getParameter(gl.SAMPLER_BINDING) : null;
                bindings.push({ unit, binding, sampler });
                gl.bindTexture(gl.TEXTURE_2D, texture);
                if (sampler) gl.bindSampler(unit, null);
            });
            gl.enable(gl.BLEND);
            gl.disable(gl.DEPTH_TEST);
            gl.disable(gl.CULL_FACE);
            // WAT 1416 mengubah faktor, bukan persamaan blend atau color mask.
            gl.blendFuncSeparate(gl.ONE, gl.ONE_MINUS_SRC_ALPHA, gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
            gl.useProgram(program);
            bindVao(vao);
            if (data) {
                gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
                gl.bufferData(gl.ARRAY_BUFFER, data, gl.STREAM_DRAW);
            }
            render();
        } finally {
            bindVao(previousVao);
            if (data) gl.bindBuffer(gl.ARRAY_BUFFER, previousBuffer);
            gl.useProgram(previous);
            for (const { unit, binding, sampler } of bindings) {
                gl.activeTexture(gl.TEXTURE0 + unit);
                gl.bindTexture(gl.TEXTURE_2D, binding);
                if (sampler) gl.bindSampler(unit, sampler);
            }
            gl.activeTexture(active);
            gl.blendFuncSeparate(...factors);
            caps.forEach((cap, i) => enabled[i] ? gl.enable(cap) : gl.disable(cap));
        }
    }
    return { draw, dispose, uniform: name => gl.getUniformLocation(program, name) };
}

// Material 11 (WAT 5937/5932): sampler framebuffer membalik Y dan mengabaikan alpha.
function createCaptureComposite(gl) {
    const renderer = createWorldDraw(gl, `
        ATTR vec2 screen;
        VARY WORLD_COORD vec2 uv;
        void main() {
            gl_Position = vec4(2.0 * screen.x - 1.0, 1.0 - 2.0 * screen.y, 0.0, 1.0);
            uv = vec2(screen.x, 1.0 - screen.y);
        }`, `
        uniform sampler2D scene;
        VARY WORLD_COORD vec2 uv;
        void main() { FRAG = vec4(SAMPLE(scene, uv).rgb, 1.0); }`,
    // XY enam vertex di 324480; material dan UV lokal tidak dipakai.
    [["screen", 2]], new Float32Array([0, 0, 0, 1, 1, 1, 0, 0, 1, 1, 1, 0]));
    const sampler = renderer.uniform("scene");
    return {
        draw(texture) {
            renderer.draw([texture], null, () => {
                gl.uniform1i(sampler, 0);
                gl.drawArrays(gl.TRIANGLES, 0, 6);
            });
        },
        dispose: renderer.dispose,
    };
}

// Keluarga refleksi permukaan: jalur keluaran Paint(..., alpha * coverage) dari GLSL WAT 1704.
function createMaskedSurfaces(gl) {
    const renderer = createWorldDraw(gl, `
        ATTR vec4 aQuad;
        ATTR vec4 aMaterial;
        ATTR vec3 aMaskUV;
        VARY WORLD_COORD vec2 vScreen;
        VARY WORLD_COORD vec2 vUV;
        VARY WORLD_COORD vec4 vMaterial;
        VARY WORLD_COORD vec3 vMaskUV;
        void main() {
            vScreen = aQuad.xy;
            vUV = aQuad.zw;
            vMaterial = aMaterial;
            vMaskUV = aMaskUV;
            gl_Position = vec4(vScreen.x * 2.0 - 1.0, 1.0 - vScreen.y * 2.0, 0.0, 1.0);
        }`, `
        uniform sampler2D uScene;
        uniform sampler2D uTileMask;
        uniform bool uTileMaskEnabled;
        uniform sampler2D uOcclusion;
        uniform bool uOcclusionEnabled;
        uniform WORLD_COORD vec4 uWorldTiles;
        uniform vec4 uSky;
        uniform WORLD_COORD float uTime;
        uniform WORLD_COORD float uAspect;
        uniform float uLight;
        uniform float uCaptured;
        VARY WORLD_COORD vec2 vScreen;
        VARY WORLD_COORD vec2 vUV;
        VARY WORLD_COORD vec4 vMaterial;
        VARY WORLD_COORD vec3 vMaskUV;

        WORLD_COORD vec2 textureUV(WORLD_COORD vec2 position) {
            return vec2(position.x, 1.0 - position.y);
        }
        vec3 frosted(WORLD_COORD vec2 source, WORLD_COORD float radius) {
            WORLD_COORD vec2 uv = textureUV(source);
            WORLD_COORD vec2 blur = vec2(radius / uAspect, radius);
            vec3 center = SAMPLE(uScene, uv).rgb;
            vec3 sides = SAMPLE(uScene, uv + vec2(blur.x, 0.0)).rgb + SAMPLE(uScene, uv - vec2(blur.x, 0.0)).rgb;
            vec3 vertical = SAMPLE(uScene, uv + vec2(0.0, blur.y)).rgb + SAMPLE(uScene, uv - vec2(0.0, blur.y)).rgb;
            return center * 0.80 + (sides + vertical) * 0.05;
        }
        float visibility(WORLD_COORD vec2 source) {
            WORLD_COORD vec2 margin = min(source, 1.0 - source);
            return smoothstep(0.0, 0.018, min(margin.x, margin.y)) * uCaptured;
        }
        vec4 iceFace(vec4 reflection, WORLD_COORD vec2 source, WORLD_COORD float blur, float weight) {
            float amount = weight * visibility(source);
            if (amount <= 0.0) return reflection;
            return mix(reflection, vec4(frosted(source, blur) * 0.53, 0.53), amount);
        }
        float flag(WORLD_COORD float flags, WORLD_COORD float bit) {
            return mod(floor(flags / bit), 2.0);
        }
        vec2 edgeFade(float position, float width) {
            return smoothstep(vec2(0.0), vec2(width), vec2(position, 1.0 - position));
        }
        float exposure(float face, vec2 transition, vec2 fade) {
            vec2 join = transition * (1.0 - fade);
            return mix(face, 0.5, max(join.x, join.y));
        }

        void main() {
            float coverage = 1.0;
            if (uTileMaskEnabled) {
                coverage = smoothstep(0.0, 0.38, SAMPLE(uTileMask, vMaskUV.xy).a);
                if (uOcclusionEnabled) coverage *= 1.0 - SAMPLE(uOcclusion, textureUV(vScreen)).a;
                if (coverage <= 0.0) discard;
            }
            float kind = vMaterial.x;
            WORLD_COORD float tile = max(vMaterial.z, 0.001);
            WORLD_COORD float depth = max(0.0, (vScreen.y - vMaterial.y) / tile);
            WORLD_COORD vec2 world = uWorldTiles.xy + vScreen * uWorldTiles.zw;
            // Siklus utuh menjaga kontinuitas saat jam 120 detik kembali ke nol.
            WORLD_COORD float clock = uTime / 120.0;
            WORLD_COORD float phase = dot(world, vec2(0.25, 0.125));
            float waveA = sin(6.2831853 * fract(phase + 50.0 * clock));
            float waveB = sin(6.2831853 * fract(dot(world, vec2(0.44, -0.17)) - 33.0 * clock));
            float ripple = waveA + 0.42 * waveB;
            WORLD_COORD vec2 source = vec2(vScreen.x, vMaterial.y - depth * tile * 0.87);
            vec3 tint;
            float strength;
            float glint;
            float edge = 1.0;
            WORLD_COORD float edgeFlags = floor(vMaskUV.z + 0.5);
            float skyFacing = max(0.0, -uSky.w);
            vec3 skyTint = uLight < 0.7 ? vec3(1.0, 0.92, 0.72) :
                (uLight < 1.5 ? vec3(1.0, 0.68, 0.43) : vec3(0.55, 0.73, 1.0));
            if (kind > 5.5) {
                // Mask mengikuti seluruh sprite; kilau basah hanya di tiga perempat atas.
                float film = 1.0 - smoothstep(0.0, 0.75, vUV.y);
                vec2 fade = edgeFade(vUV.x, 0.26);
                film *= mix(1.0, fade.x, flag(edgeFlags, 1.0)) * mix(1.0, fade.y, flag(edgeFlags, 2.0));
                source.y = vMaterial.y - depth * tile * 2.2;
                source.x += ripple * tile * 0.035 / uAspect;
                glint = (0.06 + 0.15 * pow(max(waveA * waveB, 0.0), 6.0)) * film * vMaterial.w;
                tint = vec3(0.37, 0.53, 0.69);
                strength = 0.55 * film * vMaterial.w;
                edge = film * vMaterial.w;
            } else if (kind < 3.5) {
                bool polishedLock = kind > 2.5 && vMaterial.w > 2.5 && vMaterial.w < 3.5;
                bool litGlass = kind > 2.5 && vMaterial.w > 3.5;
                source.x += waveA * tile * (kind < 2.5 ? 0.018 : 0.045) / uAspect;
                tint = kind < 2.5 ? vec3(0.49, 0.85, 0.99) : vec3(0.34, 0.73, 0.78);
                if (kind > 2.5 && vMaterial.w > 0.5 && vMaterial.w < 2.5)
                    tint = mix(tint, vMaterial.w < 1.5 ? vec3(0.92, 0.28, 0.43) : vec3(0.24, 0.44, 0.98), 0.55);
                WORLD_COORD float streakPhase = dot(world, vec2(0.46 - uSky.z * 0.24, 0.52)) + 14.0 * clock;
                float streak = 1.0 - abs(fract(streakPhase) * 2.0 - 1.0);
                float facing = clamp(skyFacing - uSky.z * 0.38 * waveA, 0.0, 1.0);
                glint = 0.014 * facing + pow(streak, 11.0) * (0.06 + 0.13 * facing) +
                    0.18 * facing * exp(-depth * 17.0);
                strength = 0.40 * exp(-depth * 0.6);
                if (polishedLock) {
                    tint = vec3(0.70, 0.72, 0.76);
                    strength *= 0.72;
                    glint *= 0.72;
                }
                if (litGlass) {
                    tint = vec3(0.88, 0.83, 0.72);
                    strength *= 0.16;
                    glint *= 0.30;
                    edge = 0.18;
                }
            } else {
                source.x = 2.0 * vMaterial.y - vScreen.x + vMaterial.w * tile * 0.64 / uAspect;
                source.y = vScreen.y + 0.05 * ripple * tile;
                vec2 border = min(vUV, 1.0 - vUV);
                edge = smoothstep(0.06, 0.20, min(border.x, border.y));
                tint = vec3(0.56, 0.73, 0.97);
                strength = 0.69 * edge;
                glint = edge * 0.11 * pow(max(0.0, 1.0 - abs(vUV.x + vUV.y - (0.85 - uSky.z * 0.2))), 5.0);
            }

            float valid = visibility(source);
            vec3 scene;
            if (kind < 2.5) {
                WORLD_COORD float blur = min(0.0035, tile * (0.019 + 0.005 * depth));
                WORLD_COORD float faces = floor(vMaterial.w + 0.5);
                vec2 horizontal = edgeFade(vUV.x, 0.30);
                vec2 vertical = edgeFade(vUV.y, 0.30);
                float left = exposure(flag(faces, 1.0), vec2(flag(faces, 16.0), flag(faces, 32.0)), vertical);
                float right = exposure(flag(faces, 2.0), vec2(flag(faces, 64.0), flag(faces, 128.0)), vertical);
                float bottom = exposure(flag(faces, 4.0), vec2(flag(faces, 256.0), flag(faces, 512.0)), horizontal);
                float top = exposure(flag(faces, 8.0), vec2(flag(edgeFlags, 16.0), flag(edgeFlags, 32.0)), horizontal);
                float sideLight = left * max(-uSky.z, 0.0) * (1.0 - horizontal.x) +
                    right * max(uSky.z, 0.0) * (1.0 - horizontal.y);
                glint = glint * (0.45 + 0.55 * top) + 0.10 * sideLight;
                float topWeight = top * strength * valid;
                vec4 ice = vec4(0.0);
                if (topWeight > 0.0) ice = vec4(frosted(source, blur) * topWeight, topWeight);
                if (bottom > 0.0 && vUV.y > 0.38) {
                    float faceDepth = 1.0 - vUV.y;
                    WORLD_COORD vec2 underside = vScreen + vec2(0.012 * ripple * tile / uAspect, faceDepth * tile * 2.8);
                    ice = iceFace(ice, underside, blur, bottom * (1.0 - smoothstep(0.0, 0.62, faceDepth)));
                }
                float sideLimit = 0.60;
                if (left > 0.0 && vUV.x < sideLimit) {
                    WORLD_COORD vec2 side = vScreen + vec2(-vUV.x * tile * 3.2 / uAspect, 0.009 * ripple * tile);
                    ice = iceFace(ice, side, blur, left * (1.0 - smoothstep(0.0, sideLimit, vUV.x)));
                }
                if (right > 0.0 && 1.0 - vUV.x < sideLimit) {
                    float sideDepth = 1.0 - vUV.x;
                    WORLD_COORD vec2 side = vScreen + vec2(sideDepth * tile * 3.2 / uAspect, 0.009 * ripple * tile);
                    ice = iceFace(ice, side, blur, right * (1.0 - smoothstep(0.0, sideLimit, sideDepth)));
                }
                vec4 boundary = smoothstep(vec4(0.0), vec4(0.16), vec4(vUV.x, 1.0 - vUV.x, vUV.y, 1.0 - vUV.y));
                vec4 exterior = vec4(flag(edgeFlags, 1.0), flag(edgeFlags, 2.0), flag(edgeFlags, 4.0), flag(edgeFlags, 8.0));
                vec4 feathered = mix(vec4(1.0), boundary, exterior);
                coverage *= feathered.x * feathered.y * feathered.z * feathered.w;
                valid = ice.a;
                strength = 1.0;
                scene = ice.rgb / max(0.001, ice.a);
            } else {
                scene = SAMPLE(uScene, textureUV(source)).rgb;
            }
            float gray = dot(scene, vec3(0.299, 0.587, 0.114));
            scene = clamp(mix(vec3(gray), scene, 1.18), 0.0, 1.0);
            vec3 reflected = mix(scene, tint, 0.17);
            float reflection = strength * valid;
            float base = 0.075 * edge;
            float alpha = min(0.88, base + reflection + glint);
            vec3 color = mix(tint, reflected, reflection / max(0.001, base + reflection));
            color = mix(color, mix(vec3(0.84, 0.96, 1.0), skyTint, 0.35), glint / max(0.001, base + reflection + glint));
            alpha *= coverage;
            FRAG = vec4(color * alpha, alpha);
        }`, [["aQuad", 4], ["aMaterial", 4], ["aMaskUV", 3]]);
    const u = Object.fromEntries(["Scene", "TileMask", "TileMaskEnabled", "Occlusion", "OcclusionEnabled",
        "Time", "Aspect", "Light", "Captured", "Sky", "WorldTiles"].map(name => [name, renderer.uniform(`u${name}`)]));
    function draw({ vertices, scene, layers, occlusion, time, light, sky, worldTiles }, width, height) {
        // Semua sampler harus lengkap di WebGL, termasuk ketika cabangnya tidak aktif.
        const textures = [scene];
        if (layers.length) textures[2] = layers[0].texture;
        if (layers.length && occlusion) textures[3] = occlusion;
        renderer.draw(textures, vertices, () => {
            gl.uniform1i(u.Scene, 0);
            gl.uniform1i(u.TileMask, 0);
            gl.uniform1i(u.Occlusion, 0);
            gl.uniform1i(u.TileMaskEnabled, 0);
            gl.uniform1i(u.OcclusionEnabled, 0);
            gl.uniform1f(u.Time, time);
            gl.uniform1f(u.Aspect, width / height);
            gl.uniform1f(u.Light, light);
            // WAT 1416: scene eksplisit berarti uCaptured = 1.
            gl.uniform1f(u.Captured, 1);
            gl.uniform4fv(u.Sky, sky ?? [0.75, light === 1 ? 0.36 : 0.2, 0.7071, -0.7071]);
            gl.uniform4fv(u.WorldTiles, worldTiles ?? [0, 0, (width / height) * 17.5, 18]);
            if (!layers.length) {
                gl.drawArrays(gl.TRIANGLES, 0, vertices.length / 11);
                return;
            }
            // WAT 1416: first pada layer pertama adalah panjang prefix tanpa mask.
            if (layers[0].first) gl.drawArrays(gl.TRIANGLES, 0, layers[0].first);
            if (occlusion) {
                gl.uniform1i(u.Occlusion, 3);
                gl.uniform1i(u.OcclusionEnabled, 1);
            }
            gl.uniform1i(u.TileMask, 2);
            gl.uniform1i(u.TileMaskEnabled, 1);
            gl.activeTexture(gl.TEXTURE2);
            for (const { texture, first, count } of layers) {
                gl.bindTexture(gl.TEXTURE_2D, texture);
                gl.drawArrays(gl.TRIANGLES, first, count);
            }
        });
    }
    return { draw, dispose: renderer.dispose };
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
 * `drawMaskedSurfaces({vertices, scene, layers = [], occlusion, time = 0, light = 0,
 * sky, worldTiles})` menggambar material 2/3/4/6 ke viewport aktif di luar pass.
 * Layout Float32Array: [screenXY, uv, kind/y/z/w, maskUV, flagTepi] (11 float),
 * XY layar berawal di kiri atas dan kind harus tetap per segitiga. Layer berurutan
 * {texture, first, count} memakai satuan vertex; sebelum first pertama digambar
 * tanpa mask, dan tanpa layer semua vertex digambar tanpa mask. Celah setelah
 * prefix tidak digambar. Occlusion hanya berlaku saat mask aktif.
 * Pemanggil memiliki tekstur lengkap TEXTURE_2D (scene wajib), geometri dan
 * urutan pass. Jangan sampling tekstur yang terpasang pada framebuffer gambar.
 * `sky` dan `worldTiles` opsional (vec4); nilai baku berasal dari WAT 1416.
 * Renderer tidak membuat atlas mask, tidak mengatur kamera, dan tidak memindahkan
 * material dunia lain, cache/platform, atau matriks kompatibilitas.
 * `compatMode` membaca mode hidup dan tidak boleh melempar.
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
    let surfaces;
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
    function drawMaskedSurfaces({ vertices, scene, layers = [], occlusion, time = 0, light = 0,
        sky, worldTiles } = {}) {
        if (disposed || saved || !(vertices instanceof Float32Array) || !vertices.length ||
            vertices.length % 33 !== 0 || !scene || !Array.isArray(layers)) return false;
        const vertexCount = vertices.length / 11;
        let end = 0;
        for (const layer of layers) {
            if (!layer?.texture || !Number.isInteger(layer.first) || !Number.isInteger(layer.count) ||
                layer.first < end || layer.first % 3 !== 0 || layer.count <= 0 || layer.count % 3 !== 0 ||
                layer.count > vertexCount - layer.first) return false;
            end = layer.first + layer.count;
        }
        for (let i = 4; i < vertices.length; i += 33) {
            const kind = vertices[i];
            if ((kind !== 2 && kind !== 3 && kind !== 4 && kind !== 6) ||
                vertices[i + 11] !== kind || vertices[i + 22] !== kind) return false;
        }
        const [, , width, height] = gl.getParameter(gl.VIEWPORT);
        if (width <= 0 || height <= 0) return false;
        surfaces ??= createMaskedSurfaces(gl);
        surfaces.draw({ vertices, scene, layers, occlusion, time, light, sky, worldTiles }, width, height);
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
        surfaces?.dispose();
    }
    return { begin, beginAlpha, beginCapturedAlpha, compositeCaptured, drawMaskedSurfaces, end, renderState, dispose };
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
