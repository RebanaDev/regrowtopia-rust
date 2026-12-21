//! Dispatch, geometri atlas, dan antrean batch sprite untuk WAT 455, 1217, dan 1981.

use std::{collections::BTreeMap, num::NonZeroU32};

pub mod gpu;
pub mod surface;

/// Masukan geometri; ukuran sel sprite (f32) berbeda dari ukuran gambar (i32)
/// yang dipakai untuk menormalkan koordinat pada tekstur penyimpanan.
#[derive(Clone, Copy, Debug)]
pub struct AtlasSprite {
    pub position: [f32; 2],
    pub scale: [f32; 2],
    pub cell_size: [f32; 2],
    pub cell: [i32; 2],
    pub inset: i32,
    pub flip: [bool; 2],
    pub image_size: [i32; 2],
    pub texture_size: [i32; 2],
    pub anchor: i32,
}

/// Pivot dalam koordinat layar dan koefisien rotasi.
#[derive(Clone, Copy, Debug)]
pub struct SpriteRotation {
    pub pivot: [f32; 2],
    pub sin: f32,
    pub cos: f32,
}

impl SpriteRotation {
    /// WAT 1217 melewati rotasi untuk ±0 derajat, sebelum membaca pivot.
    /// Untuk sudut lain, perkalian dan pembagian masing-masing dibulatkan ke f32.
    #[must_use]
    pub fn from_degrees(pivot: [f32; 2], degrees: f32) -> Option<Self> {
        if degrees == 0.0 {
            return None;
        }
        let radians = (degrees * core::f32::consts::PI) / 180.0;
        let (sin, cos) = crate::geom::sin_cos_f32(radians);
        Some(Self { pivot, sin, cos })
    }
}

impl AtlasSprite {
    /// Keluarkan empat simpul `[x, y, u, v]` dalam urutan batch WAT 1217:
    /// kiri-atas, kanan-atas, kanan-bawah, kiri-bawah (tanpa mengurutkan ulang
    /// tepi jika skala negatif). Flip hanya mengubah UV.
    ///
    /// Ini kernel jalur atlas umum tanpa rotasi dan tanpa pembulatan ke kisi
    /// layar. Pemanggil memilih jalur ini dan menangani culling/render sendiri.
    /// Skala nol pada kedua sumbu, jangkar di luar 0–8, atau dimensi gambar/
    /// tekstur nonpositif menghasilkan `None`.
    #[must_use]
    pub fn unrotated_quad(self) -> Option<[[f32; 4]; 4]> {
        self.quad(None, None)
    }

    /// Jalur tanpa rotasi dengan penjajaran ke kisi layar WAT 1217 aktif.
    /// `pixels` dan `units` adalah pembilang dan penyebut WAT 1245 untuk tiap
    /// sumbu `[x, y]`. Bila salah satunya nonpositif, faktor sumbu itu 1.
    /// Setiap tepi dibulatkan ke atas secara terpisah; UV tidak berubah.
    #[must_use]
    pub fn unrotated_snapped_quad(
        self,
        pixels: [i32; 2],
        units: [i32; 2],
    ) -> Option<[[f32; 4]; 4]> {
        self.quad(Some([pixels, units]), None)
    }

    /// Cabang rotasi WAT 1217; untuk sudut ±0 gunakan jalur tanpa rotasi.
    /// `grid`, jika diisi, berisi `[pixels, units]` seperti pada jalur tanpa rotasi.
    /// Snap diterapkan ke empat tepi sebelum rotasi, bukan ke pivot atau hasilnya.
    /// Aturan `None`, urutan simpul, dan UV sama dengan jalur tanpa rotasi.
    #[must_use]
    pub fn rotated_quad(
        self,
        rotation: SpriteRotation,
        grid: Option<[[i32; 2]; 2]>,
    ) -> Option<[[f32; 4]; 4]> {
        self.quad(grid, Some(rotation))
    }

    fn quad(
        self,
        grid: Option<[[i32; 2]; 2]>,
        rotation: Option<SpriteRotation>,
    ) -> Option<[[f32; 4]; 4]> {
        if self.scale == [0.0; 2]
            || self.image_size.into_iter().any(|size| size <= 0)
            || self.texture_size.into_iter().any(|size| size <= 0)
        {
            return None;
        }
        let [horizontal, vertical] = self.bounds()?;
        Some(self.quad_from_bounds(horizontal, vertical, self.uv_pixels(), grid, rotation))
    }

    fn bounds(self) -> Option<[[f32; 2]; 2]> {
        let [ax, ay] = anchor_alignment(self.anchor)?;
        let [x, y] = self.position;
        let [sx, sy] = self.scale;
        let [w, h] = self.cell_size;
        Some([
            axis_bounds(x, w, sx, ax, self.anchor == 0),
            axis_bounds(y, h, sy, ay, self.anchor == 0),
        ])
    }

    fn uv_pixels(self) -> [f32; 4] {
        crate::geom::sprite_atlas_uv_pixels(self.cell_size, self.cell, self.inset, self.flip)
    }

    fn quad_from_bounds(
        self,
        mut horizontal: [f32; 2],
        mut vertical: [f32; 2],
        uv_pixels: [f32; 4],
        grid: Option<[[i32; 2]; 2]>,
        rotation: Option<SpriteRotation>,
    ) -> [[f32; 4]; 4] {
        if let Some([[px, py], [ux, uy]]) = grid {
            let gx = screen_grid_factor(px, ux);
            let gy = screen_grid_factor(py, uy);
            horizontal = horizontal.map(|edge| snap_edge(edge, gx));
            vertical = vertical.map(|edge| snap_edge(edge, gy));
        }
        atlas_vertices(
            quad_corners(horizontal, vertical, rotation),
            atlas_uv(self.image_size, self.texture_size, uv_pixels),
        )
    }
}

/// Masukan WAT 455 di luar state tekstur dan kisi layar.
#[derive(Clone, Copy, Debug)]
pub struct SpriteDraw {
    pub atlas: AtlasSprite,
    pub pivot: [f32; 2],
    pub degrees: f32,
    /// Warna masukan WAT: `0xBBGGRRAA`.
    pub color: u32,
}

/// Handle nol berarti tidak ada batch. Jika keduanya nonnol, batch eksplisit
/// menang. Setiap pasangan memuat `(handle, gerbang snap)`.
#[derive(Clone, Copy, Debug)]
pub struct SpriteDispatchTarget {
    pub explicit_batch: (u32, u8),
    pub default_batch: (u32, u8),
    /// Slot virtual tekstur diketahui menunjuk ke WAT 4789.
    pub immediate_is_4789: bool,
}

impl SpriteDispatchTarget {
    fn batch(self) -> (u32, u8) {
        if self.explicit_batch.0 != 0 {
            self.explicit_batch
        } else {
            self.default_batch
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum SpriteDispatch {
    Skipped,
    Fast(FastAtlasQuad),
    AtlasBatch {
        vertices: [[f32; 4]; 4],
        color: u32,
    },
    /// WAT 1981 akan memanggil target virtual yang tidak diketahui.
    DeferFastVirtual,
    /// Jalur atlas umum memanggil slot virtual dengan batas sebelum snap.
    DeferAtlasVirtual {
        bounds: [f32; 4],
        uv_pixels: [f32; 4],
    },
    /// Jangkar atlas umum tak dikenal: hasil bergantung pada kait diagnostik WAT.
    DeferAnchorDiagnostic,
}

impl SpriteDraw {
    /// Reproduksi prioritas WAT 455 dan keluarkan geometri yang didukung.
    /// Tidak memanggil GPU, kait diagnostik, atau pengelola batch.
    #[must_use]
    pub fn dispatch(
        self,
        context: FastAtlasContext,
        target: SpriteDispatchTarget,
    ) -> SpriteDispatch {
        let atlas = self.atlas;
        if atlas.scale == [0.0; 2] {
            return SpriteDispatch::Skipped;
        }
        let (batch, batch_snap_gate) = target.batch();
        if atlas.cell_size == atlas.image_size.map(|n| n as f32) && !atlas.flip[0] && !atlas.flip[1]
        {
            let fast_target = if batch != 0 {
                FastAtlasTarget::Batch {
                    snap_gate: batch_snap_gate,
                }
            } else if target.immediate_is_4789 {
                FastAtlasTarget::Immediate
            } else {
                return SpriteDispatch::DeferFastVirtual;
            };
            // WAT 455 tidak meneruskan indeks sel atau inset ke 1981.
            return FastAtlasSprite {
                position: atlas.position,
                scale: atlas.scale,
                image_size: atlas.image_size,
                texture_size: atlas.texture_size,
                anchor: atlas.anchor,
                pivot: self.pivot,
                degrees: self.degrees,
                color: self.color,
            }
            .quad(context, fast_target)
            .map_or(SpriteDispatch::Skipped, SpriteDispatch::Fast);
        }

        let Some([horizontal, vertical]) = atlas.bounds() else {
            return SpriteDispatch::DeferAnchorDiagnostic;
        };
        let uv_pixels = atlas.uv_pixels();
        if batch == 0 {
            return SpriteDispatch::DeferAtlasVirtual {
                bounds: [horizontal[0], vertical[0], horizontal[1], vertical[1]],
                uv_pixels,
            };
        }
        if context.missing_texture()
            || atlas
                .image_size
                .into_iter()
                .chain(atlas.texture_size)
                .any(|n| n <= 0)
            || batch_culled(vertical, self.color, context.max_y)
        {
            return SpriteDispatch::Skipped;
        }
        let grid = (context.snap_gate == 1 && batch_snap_gate == 1).then_some(context.grid);
        SpriteDispatch::AtlasBatch {
            vertices: atlas.quad_from_bounds(
                horizontal,
                vertical,
                uv_pixels,
                grid,
                SpriteRotation::from_degrees(self.pivot, self.degrees),
            ),
            color: batch_color(self.color, context.blend_mode),
        }
    }
}

/// Identitas objek tekstur WAT, bukan ID tekstur GPU (`FastAtlasContext::texture_id`).
pub type SpriteTexture = NonZeroU32;

/// Simpul 20 byte WAT 1217: XY, UV, lalu warna `0xAABBGGRR`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpriteBatchVertex {
    pub xyuv: [f32; 4],
    pub color: u32,
}

/// State objek saat flush, bukan snapshot saat submit. WAT 470 membaca ulang
/// penanda tekstur hilang (+20 dan nama) serta seluruh byte +40.
#[derive(Clone, Copy, Debug)]
pub struct SpriteBatchTextureState {
    pub texture_id: i32,
    pub texture_name_len: i32,
    pub flags: u8,
}

impl SpriteBatchTextureState {
    fn is_missing(self) -> bool {
        missing_texture(self.texture_id, self.texture_name_len)
    }
}

/// Parameter untuk batas WAT 2786/2779. Mode tersimpan pada entri, bukan
/// mode hidup objek tekstur: WAT 470 memasangnya sementara lalu memulihkannya.
/// Warna berasal dari simpul pertama setelah pengemasan/premultiplikasi WAT
/// 1217, dalam urutan `0xBBGGRRAA`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpriteBatchMaterial {
    pub texture: SpriteTexture,
    pub blend_mode: i32,
    pub color: u32,
}

/// Urutan penyerahan CPU WAT 470 mode 0. Event bind/apply/reset adalah
/// permintaan ke backend, bukan padanan satu-ke-satu panggilan GL.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SpriteBatchEvent<'a> {
    Begin {
        vertices: &'a [SpriteBatchVertex],
    },
    Bind(SpriteTexture),
    Apply(SpriteBatchMaterial),
    /// Indeks lokal untuk draw ini; `first_vertex` adalah basis dalam `Begin`.
    DrawIndexed {
        first_vertex: usize,
        index_count: usize,
    },
    DrawTriangles(&'a [SpriteBatchVertex]),
    Reset(SpriteBatchMaterial),
    End,
}

#[derive(Debug)]
struct SpriteBatchRun {
    texture: SpriteTexture,
    blend_mode: i32,
    vertex_count: usize,
}

#[derive(Debug, Default)]
struct SpriteBatch {
    runs: Vec<SpriteBatchRun>,
    vertices: Vec<SpriteBatchVertex>,
    triangles: Vec<SpriteBatchVertex>,
    last_texture: Option<SpriteTexture>,
    gpu_buffers: gpu::Buffers,
}

const MAX_DRAW_QUADS: usize = 16_384;

/// Antrean per handle batch WAT. Buffer CPU dipakai ulang setelah flush;
/// layout deque WAT 1062 dan registry/sinkronisasi WAT 1246 tidak disalin.
#[derive(Debug, Default)]
pub struct SpriteBatches {
    batches: BTreeMap<u32, SpriteBatch>,
}

impl SpriteBatches {
    /// Jalankan dispatch yang sama dengan ABI geometri, lalu antrekan hasil
    /// WAT 1217 (atlas umum maupun jalur cepat). Hasil lain tetap milik
    /// pemanggil; tidak ada eksekusi GPU, diagnostik, atau dispatch virtual.
    #[must_use]
    pub fn submit(
        &mut self,
        draw: SpriteDraw,
        context: FastAtlasContext,
        target: SpriteDispatchTarget,
        texture: SpriteTexture,
    ) -> SpriteDispatch {
        let result = draw.dispatch(context, target);
        let (vertices, color) = match result {
            SpriteDispatch::AtlasBatch { vertices, color }
            | SpriteDispatch::Fast(FastAtlasQuad {
                vertices,
                color: FastAtlasColor::Batch(color),
            }) => (vertices, color),
            _ => return result,
        };
        let batch = self.batches.entry(target.batch().0).or_default();
        // WAT 1217 hanya melihat ekor: objek dan blend harus sama. Warna
        // bukan kunci, karena tiap simpul membawa warnanya sendiri.
        match batch.runs.last_mut() {
            Some(run) if run.texture == texture && run.blend_mode == context.blend_mode => {
                run.vertex_count += 4;
            }
            _ => batch.runs.push(SpriteBatchRun {
                texture,
                blend_mode: context.blend_mode,
                vertex_count: 4,
            }),
        }
        batch.last_texture = Some(texture);
        // WAT 1162 menambah empat simpul di ujung dan menumbuhkan kapasitas
        // setidaknya dua kali lipat bila perlu; tidak memanggil flush.
        let needed = batch.vertices.len() + 4;
        let capacity = batch.vertices.capacity();
        if needed > capacity {
            batch
                .vertices
                .reserve_exact(needed.max(capacity * 2) - batch.vertices.len());
        }
        batch
            .vertices
            .extend(vertices.map(|xyuv| SpriteBatchVertex { xyuv, color }));
        result
    }

    /// Objek terakhir yang ditulis WAT 1217 ke batch +4, termasuk setelah flush.
    #[must_use]
    pub fn last_texture(&self, handle: u32) -> Option<SpriteTexture> {
        self.batches.get(&handle)?.last_texture
    }

    /// Drain the mode 0 CPU trace without preparing GPU commands. `indexed`
    /// represents the index gate, not buffer availability. For renderer
    /// commands use [`Self::flush_gpu`]. Texture handles must stay valid until
    /// the queue is drained; queries read live texture state.
    ///
    /// The caller owns flush barriers: WAT 632 may flush before culling, and
    /// WAT 1980 flushes before an immediate draw.
    pub fn flush(
        &mut self,
        handle: u32,
        indexed: bool,
        texture_state: impl FnMut(SpriteTexture) -> SpriteBatchTextureState,
        mut emit: impl FnMut(SpriteBatchEvent<'_>),
    ) {
        if let Some(batch) = self.batches.get_mut(&handle) {
            let mut texture_state = texture_state;
            batch.flush_events(
                indexed,
                &mut (),
                |(), t| texture_state(t),
                |(), _, e| emit(e),
            );
        }
    }
}

impl SpriteBatch {
    fn flush_events<S>(
        &mut self,
        indexed: bool,
        sink: &mut S,
        mut texture_state: impl FnMut(&mut S, SpriteTexture) -> SpriteBatchTextureState,
        mut event: impl FnMut(&mut S, &mut gpu::Buffers, SpriteBatchEvent<'_>),
    ) {
        if self.runs.is_empty() {
            return;
        }
        let batch = self;
        macro_rules! emit {
            ($event:expr) => {
                event(sink, &mut batch.gpu_buffers, $event)
            };
        }
        emit!(SpriteBatchEvent::Begin {
            vertices: &batch.vertices,
        });
        let mut first_vertex = 0;
        let mut previous: Option<SpriteBatchMaterial> = None;
        for run in &batch.runs {
            let end = first_vertex + run.vertex_count;
            let color = batch.vertices[first_vertex].color.rotate_left(8);
            let material = SpriteBatchMaterial {
                texture: run.texture,
                blend_mode: run.blend_mode,
                color,
            };
            // WAT 470 still binds and draws each run separately. Material can
            // stay active if both textures are available and their full flags,
            // queued blend, and first vertex color match.
            let reuse = previous.is_some_and(|prev| {
                // WAT checks the previous texture first and skips the next
                // lookup if it is missing. Availability precedes blend/color.
                let prev_state = texture_state(sink, prev.texture);
                if prev_state.is_missing() {
                    return false;
                }
                let next_state = texture_state(sink, material.texture);
                !next_state.is_missing()
                    && prev.blend_mode == material.blend_mode
                    && prev.color == material.color
                    && prev_state.flags == next_state.flags
            });
            if !reuse && let Some(prev) = previous {
                emit!(SpriteBatchEvent::Reset(prev));
            }
            emit!(SpriteBatchEvent::Bind(material.texture));
            if !reuse {
                emit!(SpriteBatchEvent::Apply(material));
            }
            previous = Some(material);
            while first_vertex < end {
                let count = (end - first_vertex).min(4 * MAX_DRAW_QUADS);
                if indexed {
                    emit!(SpriteBatchEvent::DrawIndexed {
                        first_vertex,
                        index_count: count / 4 * 6,
                    });
                } else {
                    batch.triangles.clear();
                    // WAT 470 menyalin pola 0,1,2,0,2,3 ke buffer kerja.
                    let (quads, []) =
                        batch.vertices[first_vertex..first_vertex + count].as_chunks::<4>()
                    else {
                        unreachable!("entri batch selalu berisi quad utuh");
                    };
                    for &[a, b, c, d] in quads {
                        batch.triangles.extend([a, b, c, a, c, d]);
                    }
                    emit!(SpriteBatchEvent::DrawTriangles(&batch.triangles));
                }
                first_vertex += count;
            }
        }
        if let Some(prev) = previous {
            emit!(SpriteBatchEvent::Reset(prev));
        }
        emit!(SpriteBatchEvent::End);
        batch.runs.clear();
        batch.vertices.clear();
        batch.triangles.clear();
    }
}

/// Masukan jalur gambar penuh WAT 1981. Pemilihan jalur oleh WAT 455
/// (ukuran sel, flip, dan skala) terjadi di luar kernel ini.
#[derive(Clone, Copy, Debug)]
pub struct FastAtlasSprite {
    pub position: [f32; 2],
    pub scale: [f32; 2],
    pub image_size: [i32; 2],
    pub texture_size: [i32; 2],
    pub anchor: i32,
    pub pivot: [f32; 2],
    pub degrees: f32,
    /// Masukan WAT dalam urutan bit `0xBBGGRRAA`.
    pub color: u32,
}

/// State yang diperlukan untuk mereproduksi gerbang dan simpul, bukan state GPU.
#[derive(Clone, Copy, Debug)]
pub struct FastAtlasContext {
    pub texture_id: i32,
    /// Panjang yang dipilih dari rekaman string tekstur WAT (+68 atau +75).
    pub texture_name_len: i32,
    pub max_y: f32,
    pub blend_mode: i32,
    pub texture_flags: u8,
    pub snap_gate: u8,
    /// `[pixels, units]`, masing-masing untuk sumbu X/Y.
    pub grid: [[i32; 2]; 2],
}

#[derive(Clone, Copy, Debug)]
pub enum FastAtlasTarget {
    /// Dispatch virtual WAT 4789; simpul diserahkan ke GPU sebagai triangle fan.
    Immediate,
    /// Batch WAT 1217; snap hanya aktif jika kedua byte gerbang bernilai 1.
    Batch { snap_gate: u8 },
}

#[derive(Clone, Copy, Debug)]
pub struct FastAtlasQuad {
    /// Empat simpul `[x, y, u, v]`: kiri-atas, kanan-atas, kanan-bawah, kiri-bawah.
    /// Pada jalur langsung dengan rotasi, posisi relatif terhadap pivot;
    /// matriks GPU yang memakai sudut dan pivot asli tidak diterapkan di sini.
    pub vertices: [[f32; 4]; 4],
    pub color: FastAtlasColor,
}

#[derive(Clone, Copy, Debug)]
pub enum FastAtlasColor {
    /// Word `0xAABBGGRR` yang disalin ke tiap simpul batch.
    Batch(u32),
    /// Argumen RGBA titik tetap 16.16 untuk WAT 691, atau `None` bila warna diwarisi.
    Immediate(Option<[u32; 4]>),
}

impl FastAtlasSprite {
    #[must_use]
    pub fn quad(self, context: FastAtlasContext, target: FastAtlasTarget) -> Option<FastAtlasQuad> {
        let [w, h] = self.image_size.map(|n| n as f32);
        let [x, y] = self.position;
        // WAT 775 → 1503 → 1831. Jangkar tak dikenal hanya mencatat diagnostik;
        // offset nol dan persegi panjang hasil translasi tetap dipakai.
        let [mut horizontal, mut vertical] = match anchor_alignment(self.anchor) {
            Some([ax, ay]) => [
                fast_axis(x, w, self.scale[0], ax),
                fast_axis(y, h, self.scale[1], ay),
            ],
            None => [[x + 0.0, x + w], [y + 0.0, y + h]],
        };
        let alpha = self.color & 255;
        if context.missing_texture()
            || (matches!(target, FastAtlasTarget::Batch { .. })
                && self
                    .image_size
                    .into_iter()
                    .chain(self.texture_size)
                    .any(|n| n <= 0))
            || vertical[1] < 0.0
            || alpha == 0
            || vertical[0] > context.max_y
        {
            return None;
        }
        let snap = context.snap_gate == 1
            && match target {
                FastAtlasTarget::Immediate => true,
                FastAtlasTarget::Batch { snap_gate } => snap_gate == 1,
            };
        if snap {
            let [[px, py], [ux, uy]] = context.grid;
            horizontal = horizontal.map(|edge| snap_edge(edge, screen_grid_factor(px, ux)));
            vertical = vertical.map(|edge| snap_edge(edge, screen_grid_factor(py, uy)));
            if matches!(target, FastAtlasTarget::Immediate) {
                // WAT 4789 menambah +0 hanya pada tepi awal setelah snap.
                horizontal[0] += 0.0;
                vertical[0] += 0.0;
            }
        }
        let [r, g, b] = [8, 16, 24].map(|shift| (self.color >> shift) & 255);
        let (rotation, color) = match target {
            FastAtlasTarget::Immediate => {
                if self.degrees != 0.0 {
                    horizontal = horizontal.map(|edge| -self.pivot[0] + edge);
                    vertical = vertical.map(|edge| -self.pivot[1] + edge);
                }
                // WAT 2786 tidak selalu menyetel warna. Mode 2 memakai produk
                // byte, bukan premultiplikasi dengan pembagi 255 seperti batch.
                let fixed = match context.blend_mode {
                    0 if self.color == u32::MAX && context.texture_flags & 1 == 0 => None,
                    2 => Some([alpha * r, alpha * g, alpha * b, alpha << 8]),
                    0 | 1 | 3 | 4 => Some([r << 8, g << 8, b << 8, alpha << 8]),
                    _ => None,
                };
                (None, FastAtlasColor::Immediate(fixed))
            }
            FastAtlasTarget::Batch { .. } => (
                SpriteRotation::from_degrees(self.pivot, self.degrees),
                FastAtlasColor::Batch(batch_color(self.color, context.blend_mode)),
            ),
        };
        let mut uv = atlas_uv(self.image_size, self.texture_size, [0.0, 0.0, w, h]);
        // Jalur langsung tidak menolak ukuran gambar nol. Nyatakan hasil 0/0
        // secara eksplisit agar optimisasi pembagian 0/x tidak mengubahnya.
        for axis in 0..2 {
            if self.image_size[axis] == 0 {
                for vertex in &mut uv {
                    vertex[axis] = f32::NAN;
                }
            }
        }
        Some(FastAtlasQuad {
            vertices: atlas_vertices(quad_corners(horizontal, vertical, rotation), uv),
            color,
        })
    }
}

impl FastAtlasContext {
    fn missing_texture(self) -> bool {
        missing_texture(self.texture_id, self.texture_name_len)
    }
}

fn missing_texture(texture_id: i32, name_len: i32) -> bool {
    texture_id == 2_000_000_000 && name_len == 0
}

fn batch_culled([top, bottom]: [f32; 2], color: u32, max_y: f32) -> bool {
    bottom < 0.0 || color & 255 == 0 || top > max_y
}

fn batch_color(color: u32, blend_mode: i32) -> u32 {
    let alpha = color & 255;
    let mut rgb = [8, 16, 24].map(|shift| (color >> shift) & 255);
    if blend_mode == 2 {
        let factor = alpha as f32 / 255.0;
        rgb = rgb.map(|channel| (factor * channel as f32) as u32);
    }
    let [r, g, b] = rgb;
    r | (g << 8) | (b << 16) | (alpha << 24)
}

fn anchor_alignment(anchor: i32) -> Option<[u8; 2]> {
    // Posisi acuan tiap sumbu: 0 di awal, 1 di tengah, 2 di akhir.
    Some(match anchor {
        0 => [0, 0],
        1 => [1, 1],
        2 => [1, 2],
        3 => [2, 0],
        4 => [0, 2],
        5 => [1, 0],
        6 => [0, 1],
        7 => [2, 2],
        8 => [2, 1],
        _ => return None,
    })
}

fn fast_axis(position: f32, size: f32, scale: f32, alignment: u8) -> [f32; 2] {
    let offset = match alignment {
        0 => 0.0,
        1 => size * 0.5,
        _ => size,
    };
    let origin = position - offset;
    let start = origin + 0.0;
    let end = origin + size;
    let extra = (scale + -1.0) * (end - start);
    match alignment {
        0 => [start, end + extra],
        1 => [start - extra * 0.5, end + extra * 0.5],
        _ => [start - extra, end],
    }
}

fn quad_corners(
    [left, right]: [f32; 2],
    [top, bottom]: [f32; 2],
    rotation: Option<SpriteRotation>,
) -> [[f32; 2]; 4] {
    let corners = [[left, top], [right, top], [right, bottom], [left, bottom]];
    if let Some(SpriteRotation {
        pivot: [px, py],
        sin,
        cos,
    }) = rotation
    {
        corners.map(|[x, y]| {
            let dx = x - px;
            let dy = y - py;
            // Ikuti pengelompokan f32 WAT; jangan gunakan FMA.
            [px + (dx * cos + dy * -sin), py + (dx * sin + cos * dy)]
        })
    } else {
        corners
    }
}

fn atlas_uv(image: [i32; 2], texture: [i32; 2], [u0, v0, u1, v1]: [f32; 4]) -> [[f32; 2]; 4] {
    let [iw, ih] = image.map(|n| n as f32);
    let [tw, th] = texture.map(|n| n as f32);
    let u_ratio = iw / tw;
    let v_ratio = ih / th;
    // Pertahankan rasio gambar/tekstur dan urutan pembulatan untuk sumbu V terbalik.
    let u0 = u_ratio * (u0 / iw);
    let u1 = u_ratio * (u1 / iw);
    let v0 = v_ratio * ((ih - v0) / ih) + (1.0 - v_ratio);
    let v1 = 1.0 - v_ratio * (v1 / ih);
    [[u0, v0], [u1, v0], [u1, v1], [u0, v1]]
}

fn atlas_vertices(corners: [[f32; 2]; 4], uv: [[f32; 2]; 4]) -> [[f32; 4]; 4] {
    core::array::from_fn(|i| {
        let [x, y] = corners[i];
        let [u, v] = uv[i];
        [x, y, u, v]
    })
}

fn screen_grid_factor(pixels: i32, units: i32) -> f32 {
    if pixels > 0 && units > 0 {
        pixels as f32 / units as f32
    } else {
        1.0
    }
}

fn snap_edge(edge: f32, factor: f32) -> f32 {
    // WAT 1217 mempromosikan faktor f32 dan tepi ke f64 sebelum mengalikan.
    let factor = f64::from(factor);
    ((f64::from(edge) * factor).ceil() / factor) as f32
}

fn axis_bounds(position: f32, size: f32, scale: f32, alignment: u8, anchor_zero: bool) -> [f32; 2] {
    // Pertahankan pembulatan per operasi dan penjumlahan +0 asli WAT 455.
    if anchor_zero {
        let end = position + size;
        let start = position + 0.0;
        return [start, end + (end - start) * (scale + -1.0)];
    }
    let offset = match alignment {
        0 => 0.0,
        1 => size * 0.5,
        _ => size,
    };
    let start = position - offset;
    let end = size + start;
    let start = start + 0.0;
    let extra = (scale + -1.0) * (end - start);
    match alignment {
        0 => [start, end + extra],
        1 => [start - extra * 0.5, end + extra * 0.5],
        _ => [start - extra, end],
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod flush_diff;

#[cfg(test)]
mod tests {
    use super::*;

    fn dispatch_fixture() -> (SpriteDraw, FastAtlasContext, SpriteDispatchTarget) {
        (
            SpriteDraw {
                atlas: AtlasSprite {
                    position: [3.25, 4.25],
                    scale: [1.0; 2],
                    cell_size: [32.0, 16.0],
                    anchor: 0,
                    ..sprite()
                },
                pivot: [0.0; 2],
                degrees: -0.0,
                color: 0xc8643280,
            },
            FastAtlasContext {
                texture_id: 1,
                texture_name_len: 0,
                max_y: 10.0,
                blend_mode: 2,
                texture_flags: 0,
                snap_gate: 1,
                grid: [[1; 2]; 2],
            },
            SpriteDispatchTarget {
                explicit_batch: (0, 0),
                default_batch: (0, 0),
                immediate_is_4789: true,
            },
        )
    }

    #[test]
    fn jejak_flush_fifo_memisahkan_entri_dan_memakai_ulang_state() {
        // Jejak WAT 1217 (+0/+4/+8 pada entri) dan WAT 470 baris
        // 37372–37586, 38113–38173. ID GPU sengaja sama untuk semua objek.
        let (mut draw, mut context, mut target) = dispatch_fixture();
        let [a, b, c] = [11, 22, 33].map(|id| SpriteTexture::new(id).unwrap());
        let mut batches = SpriteBatches::default();
        target.default_batch = (7, 0);
        let first = batches.submit(draw, context, target, a);
        let SpriteDispatch::AtlasBatch { vertices, color } = first else {
            panic!("jalur atlas tidak terantre");
        };
        let quad_a = vertices.map(|xyuv| SpriteBatchVertex { xyuv, color });
        let original_color = draw.color;
        draw.atlas.cell_size = draw.atlas.image_size.map(|n| n as f32);
        draw.atlas.flip = [false; 2];
        draw.color = u32::MAX;
        assert!(matches!(
            batches.submit(draw, context, target, a),
            SpriteDispatch::Fast(_)
        ));
        draw.color = original_color;
        for texture in [b, a, c] {
            let _ = batches.submit(draw, context, target, texture);
        }
        context.blend_mode = 1;
        let _ = batches.submit(draw, context, target, c);
        target.explicit_batch = (8, 0);
        let _ = batches.submit(draw, context, target, b);
        draw.color &= !255;
        assert!(matches!(
            batches.submit(draw, context, target, c),
            SpriteDispatch::Skipped
        ));

        let material = |texture, blend_mode, color| SpriteBatchMaterial {
            texture,
            blend_mode,
            color,
        };
        let state = |texture| SpriteBatchTextureState {
            texture_id: 1,
            texture_name_len: 0,
            flags: if texture == c { 2 } else { 0 },
        };
        let mut trace = Vec::new();
        let mut snapshot = Vec::new();
        batches.flush(7, true, state, |event| match event {
            SpriteBatchEvent::Begin { vertices } => {
                snapshot.extend_from_slice(vertices);
                trace.push(SpriteBatchEvent::Begin { vertices: &[] });
            }
            SpriteBatchEvent::DrawTriangles(_) => panic!("jalur terindeks"),
            // Buat ulang varian tanpa pinjaman buffer flush.
            SpriteBatchEvent::Bind(t) => trace.push(SpriteBatchEvent::Bind(t)),
            SpriteBatchEvent::Apply(m) => trace.push(SpriteBatchEvent::Apply(m)),
            SpriteBatchEvent::Reset(m) => trace.push(SpriteBatchEvent::Reset(m)),
            SpriteBatchEvent::DrawIndexed {
                first_vertex,
                index_count,
            } => trace.push(SpriteBatchEvent::DrawIndexed {
                first_vertex,
                index_count,
            }),
            SpriteBatchEvent::End => trace.push(SpriteBatchEvent::End),
        });
        use SpriteBatchEvent::{Apply, Begin, Bind, DrawIndexed, End, Reset};
        let indexed = |first_vertex, index_count| DrawIndexed {
            first_vertex,
            index_count,
        };
        let mode2 = 0x64321980;
        assert_eq!(
            trace,
            [
                Begin { vertices: &[] },
                Bind(a),
                Apply(material(a, 2, mode2)),
                indexed(0, 12),
                Bind(b),
                indexed(8, 6),
                Bind(a),
                indexed(12, 6),
                Reset(material(a, 2, mode2)),
                Bind(c),
                Apply(material(c, 2, mode2)),
                indexed(16, 6),
                Reset(material(c, 2, mode2)),
                Bind(c),
                Apply(material(c, 1, original_color)),
                indexed(20, 6),
                Reset(material(c, 1, original_color)),
                End,
            ]
        );
        assert_eq!(std::mem::size_of::<SpriteBatchVertex>(), 20);
        assert_eq!(snapshot.len(), 24);
        assert_eq!(snapshot[..4], quad_a);
        assert!(snapshot[4..8].iter().all(|v| v.color == u32::MAX));
        assert_eq!(batches.last_texture(7), Some(c));
        assert_eq!(batches.last_texture(8), Some(b));
        batches.flush(7, true, state, |_| panic!("batch sudah kosong"));

        batches.flush(8, false, state, |event| match event {
            SpriteBatchEvent::Begin { vertices } => {
                assert_eq!(vertices.len(), 4);
                snapshot = vertices.to_vec();
            }
            SpriteBatchEvent::DrawTriangles(vertices) => {
                assert_eq!(vertices, [0, 1, 2, 0, 2, 3].map(|i| snapshot[i]));
            }
            SpriteBatchEvent::DrawIndexed { .. } => panic!("jalur nonindeks"),
            _ => {}
        });
    }

    #[test]
    fn batch_tumbuh_tanpa_flush_dan_membatasi_draw_bukan_antrean() {
        let (draw, context, mut target) = dispatch_fixture();
        let texture = SpriteTexture::new(1).unwrap();
        let mut batches = SpriteBatches::default();
        target.default_batch = (7, 0);
        // Tepat satu quad melewati batas draw WAT 470.
        for _ in 0..=MAX_DRAW_QUADS {
            let _ = batches.submit(draw, context, target, texture);
        }
        let batch = &batches.batches[&7];
        assert_eq!(batch.runs.len(), 1);
        assert_eq!(batch.vertices.len(), (MAX_DRAW_QUADS + 1) * 4);
        let capacity = batch.vertices.capacity();
        assert_eq!(capacity, 2 * MAX_DRAW_QUADS * 4);
        let ptr = batch.vertices.as_ptr();
        let mut chunks = Vec::new();
        batches.flush(
            7,
            true,
            |_| unreachable!(),
            |event| {
                if let SpriteBatchEvent::DrawIndexed {
                    first_vertex,
                    index_count,
                } = event
                {
                    chunks.push((first_vertex, index_count));
                }
            },
        );
        assert_eq!(chunks, [(0, MAX_DRAW_QUADS * 6), (MAX_DRAW_QUADS * 4, 6)]);
        let _ = batches.submit(draw, context, target, texture);
        let batch = &batches.batches[&7];
        assert_eq!(batch.vertices.len(), 4);
        assert_eq!(batch.vertices.capacity(), capacity);
        assert_eq!(batch.vertices.as_ptr(), ptr);
    }

    #[test]
    fn flush_memeriksa_ulang_ketersediaan_tekstur() {
        let (draw, context, mut target) = dispatch_fixture();
        let [a, b] = [1, 2].map(|id| SpriteTexture::new(id).unwrap());
        let mut batches = SpriteBatches::default();
        assert!(matches!(
            batches.submit(draw, context, target, a),
            SpriteDispatch::DeferAtlasVirtual { .. }
        ));
        assert!(batches.batches.is_empty());
        target.default_batch = (7, 0);
        for texture in [a, b, a] {
            let _ = batches.submit(draw, context, target, texture);
        }
        let mut applied = Vec::new();
        batches.flush(
            7,
            true,
            |texture| SpriteBatchTextureState {
                texture_id: if texture == b { 2_000_000_000 } else { 1 },
                texture_name_len: 0,
                flags: 0,
            },
            |event| {
                if let SpriteBatchEvent::Apply(material) = event {
                    applied.push(material.texture);
                }
            },
        );
        // Tekstur yang berubah menjadi hilang memutus reuse, bukan draw.
        assert_eq!(applied, [a, b, a]);
    }

    #[test]
    fn dispatch_mendahulukan_skala_dan_jalur_cepat() {
        let (mut draw, context, mut target) = dispatch_fixture();
        draw.atlas.image_size = [32, 16];
        draw.atlas.flip = [false; 2];
        draw.atlas.anchor = -1;
        draw.atlas.scale = [-0.0, 0.0];
        assert!(matches!(
            draw.dispatch(context, target),
            SpriteDispatch::Skipped
        ));
        draw.atlas.scale[1] = 1.0;
        assert!(matches!(
            draw.dispatch(context, target),
            SpriteDispatch::Fast(_)
        ));
        target.immediate_is_4789 = false;
        assert!(matches!(
            draw.dispatch(context, target),
            SpriteDispatch::DeferFastVirtual
        ));
        draw.atlas.flip[1] = true;
        assert!(matches!(
            draw.dispatch(context, target),
            SpriteDispatch::DeferAnchorDiagnostic
        ));
    }

    #[test]
    fn dispatch_batch_eksplisit_mengalahkan_fallback_dan_culling_sebelum_snap() {
        let (mut draw, mut context, mut target) = dispatch_fixture();
        draw.atlas.flip = [true, false];
        target.default_batch = (2, 1);
        let SpriteDispatch::AtlasBatch { vertices, color } = draw.dispatch(context, target) else {
            panic!("batch fallback tidak dipilih");
        };
        assert_eq!(vertices[0][..2], [4.0, 5.0]);
        assert_eq!(color, 0x80643219);
        target.explicit_batch = (u32::MAX, 2);
        let SpriteDispatch::AtlasBatch { vertices, .. } = draw.dispatch(context, target) else {
            panic!("batch eksplisit tidak dipilih");
        };
        assert_eq!(vertices[0][..2], [3.25, 4.25]);
        target.explicit_batch.1 = 1;
        context.max_y = 4.25;
        assert!(matches!(
            draw.dispatch(context, target),
            SpriteDispatch::AtlasBatch { .. }
        ));
        context.max_y = 4.0;
        assert!(matches!(
            draw.dispatch(context, target),
            SpriteDispatch::Skipped
        ));
        target.explicit_batch.0 = 0;
        target.default_batch.0 = 0;
        assert!(matches!(
            draw.dispatch(context, target),
            SpriteDispatch::DeferAtlasVirtual {
                bounds: [3.25, 4.25, 35.25, 20.25],
                ..
            }
        ));
    }

    #[test]
    fn jalur_gambar_penuh_memisahkan_pivot_dan_warna_per_target() {
        let sprite = FastAtlasSprite {
            position: [10.0, 20.0],
            scale: [2.0, 0.5],
            image_size: [32, 16],
            texture_size: [64, 64],
            anchor: 1,
            pivot: [3.0, 5.0],
            degrees: 90.0,
            color: 0xc8643280,
        };
        let context = FastAtlasContext {
            texture_id: 1,
            texture_name_len: 0,
            max_y: 16.0,
            blend_mode: 2,
            texture_flags: 0,
            snap_gate: 0,
            grid: [[1; 2]; 2],
        };
        let direct = sprite.quad(context, FastAtlasTarget::Immediate).unwrap();
        assert_eq!(direct.vertices[0], [-25.0, 11.0, 0.0, 1.0]);
        assert!(matches!(
            direct.color,
            FastAtlasColor::Immediate(Some([6400, 12800, 25600, 32768]))
        ));
        let batch = FastAtlasTarget::Batch { snap_gate: 0 };
        assert!(matches!(
            sprite.quad(context, batch).unwrap().color,
            FastAtlasColor::Batch(0x80643219)
        ));
        let empty = FastAtlasSprite {
            texture_size: [0, 64],
            ..sprite
        };
        assert!(empty.quad(context, batch).is_none());
        assert!(empty.quad(context, FastAtlasTarget::Immediate).is_some());
    }

    fn sprite() -> AtlasSprite {
        AtlasSprite {
            position: [100.0, 60.0],
            scale: [2.0, 0.5],
            cell_size: [32.0, 16.0],
            cell: [2, 3],
            inset: 1,
            flip: [true, false],
            image_size: [128, 64],
            texture_size: [256, 128],
            anchor: 1,
        }
    }

    #[test]
    fn quad_memasangkan_posisi_dan_uv_sesuai_urutan_batch() {
        assert_eq!(
            sprite().unrotated_quad(),
            Some([
                [68.0, 56.0, 95.0 / 256.0, 79.0 / 128.0],
                [132.0, 56.0, 65.0 / 256.0, 79.0 / 128.0],
                [132.0, 64.0, 65.0 / 256.0, 65.0 / 128.0],
                [68.0, 64.0, 95.0 / 256.0, 65.0 / 128.0],
            ])
        );
    }

    #[test]
    fn snap_memakai_faktor_f32_dan_produk_f64_tanpa_mengubah_uv() {
        let input = AtlasSprite {
            position: [3.0, -0.25],
            scale: [1.0; 2],
            cell_size: [3.0, 0.5],
            anchor: 0,
            ..sprite()
        };
        // Dalam f32, 3 * (1/3) tepat 1; dalam f64 hasilnya sedikit di atas 1.
        let snapped = input.unrotated_snapped_quad([1, 2], [3, 1]).unwrap();
        assert_eq!(snapped.map(|[x, _, _, _]| x), [6.0, 9.0, 9.0, 6.0]);
        assert_eq!(
            snapped.map(|[_, y, _, _]| y.to_bits()),
            [
                (-0.0_f32).to_bits(),
                (-0.0_f32).to_bits(),
                0.5_f32.to_bits(),
                0.5_f32.to_bits(),
            ]
        );
        let uv_bits = |quad: [[f32; 4]; 4]| quad.map(|[_, _, u, v]| [u.to_bits(), v.to_bits()]);
        assert_eq!(uv_bits(snapped), uv_bits(input.unrotated_quad().unwrap()));
    }

    #[test]
    fn faktor_nonpositif_kembali_ke_kisi_satuan_per_sumbu() {
        let input = AtlasSprite {
            position: [2.25, -1.25],
            scale: [-1.0, 0.0],
            cell_size: [4.0, 6.0],
            anchor: 0,
            ..sprite()
        };
        let xy = |pixels, units| {
            input
                .unrotated_snapped_quad(pixels, units)
                .unwrap()
                .map(|[x, y, _, _]| [x, y])
        };
        assert_eq!(
            xy([0, 2], [1, 1]),
            [[3.0, -1.0], [-1.0, -1.0], [-1.0, -1.0], [3.0, -1.0]]
        );
        assert_eq!(
            xy([2, 2], [1, -1]),
            [[2.5, -1.0], [-1.5, -1.0], [-1.5, -1.0], [2.5, -1.0]]
        );
    }

    #[test]
    fn rotasi_memakai_pivot_eksplisit_dan_mempertahankan_uv() {
        let input = sprite();
        let rotation = SpriteRotation {
            pivot: [90.0, 50.0],
            sin: 1.0,
            cos: 0.0,
        };
        let original = input.unrotated_quad().unwrap();
        let rotated = input.rotated_quad(rotation, None).unwrap();
        assert_eq!(
            rotated.map(|[x, y, _, _]| [x, y]),
            [[84.0, 28.0], [84.0, 92.0], [76.0, 92.0], [76.0, 28.0]]
        );
        let uv_bits = |quad: [[f32; 4]; 4]| quad.map(|[_, _, u, v]| [u.to_bits(), v.to_bits()]);
        assert_eq!(uv_bits(rotated), uv_bits(original));
    }

    #[test]
    fn rotasi_membulatkan_tepi_sebelum_pivot_tanpa_membulatkan_hasil() {
        let input = AtlasSprite {
            position: [3.0, -0.25],
            scale: [1.0; 2],
            cell_size: [3.0, 0.5],
            anchor: 0,
            ..sprite()
        };
        let rotation = SpriteRotation {
            pivot: [1.25, 2.75],
            sin: 1.0,
            cos: 0.0,
        };
        let quad = input
            .rotated_quad(rotation, Some([[1, 2], [3, 1]]))
            .unwrap();
        assert_eq!(
            quad.map(|[x, y, _, _]| [x, y]),
            [[4.0, 7.5], [4.0, 10.5], [3.5, 10.5], [3.5, 7.5]]
        );
    }

    #[test]
    fn quad_melewati_masukan_di_luar_subset() {
        for input in [
            AtlasSprite {
                scale: [-0.0, 0.0],
                ..sprite()
            },
            AtlasSprite {
                anchor: 9,
                ..sprite()
            },
            AtlasSprite {
                image_size: [0, 64],
                ..sprite()
            },
            AtlasSprite {
                texture_size: [256, -1],
                ..sprite()
            },
        ] {
            assert!(input.unrotated_quad().is_none());
        }
    }
}
