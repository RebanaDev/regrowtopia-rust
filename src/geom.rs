//! Primitif geometri 2D dan trigonometri dari WebAssembly asli.
//!
//! Pertahankan urutan operasi dan presisi aslinya; jangan ganti dengan
//! `hypot` atau `mul_add`.

/// Fungsi WASM asli `5946`: panjang vektor `(x, y)`.
#[must_use]
pub fn vec2_length(x: f32, y: f32) -> f32 {
    (x * x + y * y).sqrt()
}

/// Fungsi WASM asli `5947`: jarak antara dua titik.
#[must_use]
pub fn vec2_distance(ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    vec2_length(ax - bx, ay - by)
}

/// Axis-aligned point transform used by WAT 410 and 871.
#[derive(Clone, Copy, Debug)]
pub struct PointTransform2d {
    pub origin: [f32; 2],
    pub scale: [f32; 2],
    pub offset: [f32; 2],
}

impl PointTransform2d {
    /// WAT 410: subtract the origin, add the offset, then scale each axis.
    #[must_use]
    pub fn forward(self, [x, y]: [f32; 2]) -> [f32; 2] {
        let [ox, oy] = self.origin;
        let [sx, sy] = self.scale;
        let [dx, dy] = self.offset;
        [sx * (dx + (x - ox)), ((y - oy) + dy) * sy]
    }

    /// WAT 871: multiply by the rounded reciprocal before adding the origin
    /// and subtracting the offset. A zero scale follows IEEE 754 arithmetic.
    #[must_use]
    pub fn inverse(self, [x, y]: [f32; 2]) -> [f32; 2] {
        let [ox, oy] = self.origin;
        let [sx, sy] = self.scale;
        let [dx, dy] = self.offset;
        [(ox + x * (1.0 / sx)) - dx, (((1.0 / sy) * y) + oy) - dy]
    }
}

/// WASM `4736` (sudut awal) dan `4738` (pusat): ubah indeks kisi byte
/// pada offset 6 dan 7 menjadi koordinat piksel untuk sel berukuran 32×32.
///
/// # Safety
/// `out` harus valid untuk 8 byte tulis dan `tile` untuk 8 byte baca,
/// dengan byte 6 dan 7 terinisialisasi. Rentang boleh tidak sejajar dan
/// bertumpang tindih, tetapi tidak boleh diakses bersamaan dari thread lain.
#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) unsafe fn tile_to_pixels<const CENTER: bool>(out: *mut f32, tile: *const u8) {
    // SAFETY: Semua offset valid. Simpan x sebelum membaca indeks y, seperti WAT.
    unsafe {
        for axis in 0..2 {
            let pixels = f32::from(tile.add(6 + axis).read()) * 32.0;
            let pixels = if CENTER { pixels + 16.0 } else { pixels };
            out.add(axis).write_unaligned(pixels);
        }
    }
}

/// WAT `1099`: isi koordinat kisi, indeks linear, dan batas tile 32×32 piksel.
/// Batas memakai koordinat `i32` asli, bukan koordinat yang dipotong ke byte.
///
/// # Safety
/// `tile` harus valid untuk 36 byte tulis; `grid` harus valid untuk 8 byte
/// baca, dengan byte 4–7 terinisialisasi. Rentang boleh tidak sejajar dan
/// bertumpang tindih, tetapi tidak boleh diakses bersamaan dari thread lain.
#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) unsafe fn tile_set_grid_bounds(tile: *mut u8, x: i32, y: i32, grid: *const u8) {
    let left = x as f32 * 32.0;
    let top = y as f32 * 32.0;
    // SAFETY: Semua offset tercakup dalam rentang yang dijamin pemanggil.
    unsafe {
        tile.add(7).write(y as u8);
        tile.add(6).write(x as u8);
        for (offset, value) in [(24, top), (20, left), (32, top + 32.0), (28, left + 32.0)] {
            tile.add(offset)
                .cast::<u32>()
                .write_unaligned(value.to_bits().to_le());
        }
        // Baca lebar setelah semua store batas: rekaman bisa bertumpang tindih.
        let width = i32::from_le(grid.add(4).cast::<i32>().read_unaligned());
        let index = width.wrapping_mul(y).wrapping_add(x) as u16;
        tile.add(8).cast::<u16>().write_unaligned(index.to_le());
    }
}

/// WAT `3239`: koreksi posisi jangkar render untuk ID item tertentu.
/// `metadata_offset` berisi offset katalog hanya jika item memiliki offset aktif.
#[must_use]
pub fn tile_adjust_render_anchor(
    [x, y]: [f32; 2],
    item: i32,
    flipped: bool,
    metadata_offset: Option<[i32; 2]>,
) -> [f32; 2] {
    let horizontal = |normal, mirrored| if flipped { mirrored } else { normal };
    match item {
        652 => [horizontal(-6.0, 6.0) + x, y],
        12060 => [horizontal(-2.5, 2.5) + x, y + 2.0],
        12058 | 12854 => [horizontal(-4.0, 6.0) + x, y + 3.0],
        218 | 4448 | 7738 | 8966 | 9128 | 10776 => [x, y + 1.0],
        4418 | 6162 | 6164 | 6206 | 11516 => [x, y + 2.0],
        10896 | 11528 => [x, y + 8.0],
        6324 => [x, y + 6.0],
        9196 => [x, y + 5.0],
        11056 => [x, y + -7.0],
        _ => match metadata_offset {
            Some([dx, dy]) => [dx as f32 * horizontal(1.0, -1.0) + x, y + dy as f32],
            None => [x, y],
        },
    }
}

/// WAT `1725`: hitung jangkar render dari batas `[kiri, atas, kanan, bawah]`,
/// posisi sel 32×32, dan faktor pergeseran horizontal.
#[must_use]
pub fn tile_render_anchor(
    [left, top, right, bottom]: [f32; 4],
    shift: f32,
    flipped: bool,
    item: i32,
    metadata_offset: Option<[i32; 2]>,
) -> [f32; 2] {
    // Konversi ini memotong ke arah nol dan menjenuhkan, bukan membulatkan ke bawah.
    let cell_origin = |a: f32, b: f32| (((a + b) * 0.5 * (1.0 / 32.0)) as i32) as f32 * 32.0;
    let y = (cell_origin(top, bottom) + (bottom - top) * 0.5).floor() + 8.0;
    let x = shift * if flipped { 2.0 } else { 10.0 }
        + ((right - left) * 0.5 + cell_origin(left, right)).floor();
    tile_adjust_render_anchor([x, y], item, flipped, metadata_offset)
}

/// Masukan jangkar opsional untuk posisi render tile.
#[derive(Clone, Copy)]
pub struct TileRenderAnchor {
    pub bounds: [f32; 4],
    pub horizontal_shift: f32,
    pub flipped: bool,
    pub item: i32,
    pub metadata_offset: Option<[i32; 2]>,
}

/// WAT `2111`: gunakan posisi dasar plus offset atau gantikan dengan jangkar.
/// Koreksi tinggi berlaku pada kedua jalur jika bit katalog 0x08 aktif.
#[must_use]
pub fn tile_render_position(
    [base_x, base_y]: [f32; 2],
    [offset_x, offset_y]: [f32; 2],
    vertical_scale: f32,
    anchor: Option<TileRenderAnchor>,
    layout_item_flags: u8,
) -> [f32; 2] {
    let [x, y] = match anchor {
        Some(anchor) => tile_render_anchor(
            anchor.bounds,
            anchor.horizontal_shift,
            anchor.flipped,
            anchor.item,
            anchor.metadata_offset,
        ),
        None => [offset_x + base_x, offset_y + base_y],
    };
    let y = if layout_item_flags & 0x08 != 0 {
        vertical_scale * -32.0 + y
    } else {
        y
    };
    [x, y]
}

/// WAT `455` (jalur umum): hitung batas atlas sprite dalam satuan piksel.
/// Hasil berurutan `[u0, v0, u1, v1]`; flip menukar ujung sumbu tanpa
/// mengurutkannya ulang. Nilai tidak dijepit atau dinormalisasi.
#[must_use]
pub fn sprite_atlas_uv_pixels(
    [width, height]: [f32; 2],
    [column, row]: [i32; 2],
    inset: i32,
    [flip_u, flip_v]: [bool; 2],
) -> [f32; 4] {
    // WAT menggandakan inset sebagai i32 sebelum konversi ke f32.
    let doubled = inset.wrapping_mul(2) as f32;
    let inset = inset as f32;
    let axis = |size: f32, cell: i32, flip: bool| {
        let start = size * cell as f32 + inset;
        // Pertahankan urutan operasi: pembulatan dapat menghilangkan lebar sel.
        let end = (size + start) - doubled;
        if flip { [end, start] } else { [start, end] }
    };
    let [u0, u1] = axis(width, column, flip_u);
    let [v0, v1] = axis(height, row, flip_v);
    [u0, v0, u1, v1]
}

#[cfg(target_arch = "wasm32")]
pub(crate) const TILE_RENDER_RECORD_SIZE: usize = 312;

/// Rekaman katalog padat WAT `2111`/`3239`, diindeks dengan ID i32 bertanda.
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) const TILE_CATALOG_ENTRY_SIZE: usize = 332;

#[cfg(any(target_arch = "wasm32", test))]
pub(crate) struct TileRenderCatalog<'a>(pub(crate) &'a [[u8; TILE_CATALOG_ENTRY_SIZE]]);

#[cfg(any(target_arch = "wasm32", test))]
impl TileRenderCatalog<'_> {
    fn entry(&self, item: i32) -> Option<&[u8; TILE_CATALOG_ENTRY_SIZE]> {
        self.0.get(usize::try_from(item).ok()?)
    }

    pub(crate) fn layout_flags(&self, item: i32) -> u8 {
        self.entry(item).map_or(0, |entry| entry[164])
    }

    pub(crate) fn anchor_offset(&self, item: i32) -> Option<[i32; 2]> {
        let entry = self.entry(item)?;
        (entry[320] == 1).then(|| {
            let load = |offset| i32::from_le_bytes(entry[offset..offset + 4].try_into().unwrap());
            [load(324), load(328)]
        })
    }
}

/// WAT `2111`: pertahankan urutan baca/tulis saat keluaran menimpa rekaman.
///
/// # Safety
/// `out` menunjuk ke 8 byte yang dapat ditulis dan `record` ke 312 byte
/// terinisialisasi yang dapat dibaca. Keduanya boleh tidak sejajar dan saling
/// bertumpang tindih, tetapi tidak boleh diakses bersamaan dari thread lain.
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) unsafe fn tile_render_position_from_record(
    out: *mut f32,
    record: *const u8,
    layout_flags: impl FnOnce() -> u8,
    anchor_offset: impl FnOnce(i32) -> Option<[i32; 2]>,
) {
    // SAFETY: Kontrak pemanggil mencakup semua offset; tidak ada referensi ke area alias.
    unsafe {
        let load = |offset| record.add(offset).cast::<f32>().read_unaligned();
        let base_x = load(56);
        let offset_x = load(88);
        let mut y = load(92) + load(60);
        out.add(1).write_unaligned(y);
        out.write_unaligned(offset_x + base_x);

        // Penulisan awal bisa mengubah mode, ID, dan masukan jangkar.
        if record.add(277).read() == 1 {
            let shift = load(304);
            let flipped = record.add(132).read() != 0;
            let item = record.add(96).cast::<i32>().read_unaligned();
            let bounds = record.add(72).cast::<[f32; 4]>().read_unaligned();
            // Scratch WAT 1725/3239 terpisah dari area alias.
            let [anchor_x, anchor_y] =
                tile_render_anchor(bounds, shift, flipped, item, anchor_offset(item));
            out.write_unaligned(anchor_x);
            y = anchor_y;
            out.add(1).write_unaligned(y);
        }

        // Skala dibaca ulang sesudah seluruh penulisan sebelumnya.
        if layout_flags() & 8 != 0 {
            out.add(1).write_unaligned(load(308) * -32.0 + y);
        }
    }
}

/// Fungsi WASM asli `846`: normalkan vektor `(x, y)` di tempat.
///
/// Kedua komponen dibaca sebelum ada penulisan. Panjang nol (termasuk `-0.0`)
/// membiarkan vektor tak berubah; `NaN` tetap diteruskan karena `NaN != 0`.
///
/// # Safety
/// `vec` menunjuk ke 8 byte yang valid untuk dibaca dan ditulis, dengan semua
/// byte masukan terinisialisasi. Alamat boleh tidak sejajar dan tidak boleh
/// diakses bersamaan dari thread lain.
#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) unsafe fn vec2_normalize_in_place(vec: *mut f32) {
    // SAFETY: Kedua offset berada dalam rentang 8 byte yang dijamin pemanggil.
    unsafe {
        let x = vec.read_unaligned();
        let y = vec.add(1).read_unaligned();
        let length_sq = x * x + y * y;
        if length_sq != 0.0 {
            let length = length_sq.sqrt();
            // Urutan store mengikuti WAT: offset 4 dulu, lalu offset 0.
            vec.add(1).write_unaligned(y / length);
            vec.write_unaligned(x / length);
        }
    }
}

/// Fungsi WASM asli `1210`: uji tumpang tindih dua persegi panjang.
///
/// Tiap persegi panjang berisi `[kiri, atas, kanan, bawah]`. Sisi yang hanya
/// bersentuhan tidak dihitung sebagai tumpang tindih, dan pengecekan awal
/// dipertahankan agar perilaku `NaN` tidak berubah.
#[must_use]
pub fn rect_overlaps(a: [f32; 4], b: [f32; 4]) -> bool {
    if b[0] >= a[2] || b[2] <= a[0] || b[1] >= a[3] {
        return false;
    }
    b[3] > a[1]
}

/// Fungsi WASM asli `3282`: geser batas persegi panjang di tempat.
///
/// # Safety
/// `rect` menunjuk ke 16 byte yang valid untuk dibaca dan ditulis, dan
/// `delta` menunjuk ke 8 byte yang valid untuk dibaca. Semua byte masukan
/// harus terinisialisasi. Kedua area boleh tumpang tindih dan tidak harus
/// sejajar, tetapi tidak boleh diakses secara bersamaan dari thread lain.
#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) unsafe fn translate_rect_in_place(rect: *mut f32, delta: *const f32) {
    // Muat ulang delta pada setiap langkah: penulisan sebelumnya bisa mengubahnya.
    for (bound, axis) in [(0, 0), (2, 0), (1, 1), (3, 1)] {
        // SAFETY: Semua offset berada dalam rentang yang dijamin pemanggil.
        unsafe {
            let shift = delta.add(axis).read_unaligned();
            let slot = rect.add(bound);
            slot.write_unaligned(shift + slot.read_unaligned());
        }
    }
}

/// Fungsi WASM asli `1503`: geser batas persegi panjang dengan `(dx, dy)`.
///
/// Urutan penulisan mengikuti WAT: `dx` ke offset 0 lalu 8, `dy` ke offset 4
/// lalu 12; setiap suku berbentuk `skalar + muatan`.
///
/// # Safety
/// `rect` menunjuk ke 16 byte yang valid untuk dibaca dan ditulis, dengan semua
/// byte masukan terinisialisasi. Alamat boleh tidak sejajar dan tidak boleh
/// diakses bersamaan dari thread lain.
#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) unsafe fn rect_translate_scalars(rect: *mut f32, dx: f32, dy: f32) {
    // SAFETY: Keempat offset berada dalam rentang 16 byte yang dijamin pemanggil.
    unsafe {
        for (index, shift) in [(0, dx), (2, dx), (1, dy), (3, dy)] {
            let slot = rect.add(index);
            slot.write_unaligned(shift + slot.read_unaligned());
        }
    }
}

/// Fungsi WASM asli `764`: ubah `[x, y, lebar, tinggi]` menjadi batas persegi panjang.
///
/// # Safety
/// `bounds` harus valid untuk ditulis dan `xywh` valid serta terinisialisasi
/// untuk dibaca, masing-masing 16 byte. Rentang boleh tidak sejajar dan
/// bertumpang tindih, tetapi tidak boleh diakses bersamaan dari thread lain.
#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) unsafe fn rect_from_xywh(bounds: *mut f32, xywh: *const f32) {
    // SAFETY: Rentang mencakup semua slot; penulisan bisa mengubah masukan berikutnya.
    unsafe {
        let x = xywh.read_unaligned();
        bounds.write_unaligned(x);
        let y = xywh.add(1).read_unaligned();
        bounds.add(1).write_unaligned(y);
        bounds
            .add(2)
            .write_unaligned(x + xywh.add(2).read_unaligned());
        bounds
            .add(3)
            .write_unaligned(y + xywh.add(3).read_unaligned());
    }
}

// SAFETY: Pemanggil menjamin 16 byte keluaran dan semua slot masukan valid.
#[cfg(any(test, target_arch = "wasm32"))]
unsafe fn rect_from_split_xywh<const XY: usize, const WH: usize>(
    bounds: *mut f32,
    record: *const f32,
) {
    // SAFETY: Semua masukan dibaca sebelum store pertama, termasuk jika beralias.
    unsafe {
        let width = record.add(WH).read_unaligned();
        let height = record.add(WH + 1).read_unaligned();
        let x = record.add(XY).read_unaligned();
        let y = record.add(XY + 1).read_unaligned();
        bounds.add(1).write_unaligned(y);
        bounds.write_unaligned(x);
        bounds.add(3).write_unaligned(y + height);
        bounds.add(2).write_unaligned(x + width);
    }
}

/// WASM `669`: posisi pada byte 4 dan 8; ukuran pada byte 44 dan 48.
///
/// # Safety
/// `bounds` valid untuk 16 byte tulis dan `record` valid serta terinisialisasi
/// untuk 52 byte baca. Alamat boleh tidak sejajar dan beralias, tanpa akses serentak.
#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) unsafe fn rect_from_record_669(bounds: *mut f32, record: *const f32) {
    // SAFETY: Slot 1, 2, 11, dan 12 tercakup dalam rentang masukan.
    unsafe { rect_from_split_xywh::<1, 11>(bounds, record) }
}

/// WASM `2719`: persegi 16×16 dari posisi pada byte 4 dan 8.
///
/// # Safety
/// `bounds` valid untuk 16 byte tulis dan `record` valid serta terinisialisasi
/// untuk 12 byte baca. Alamat boleh tidak sejajar dan beralias, tanpa akses serentak.
#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) unsafe fn rect_square16_from_record(bounds: *mut f32, record: *const f32) {
    // SAFETY: Semua slot valid. Store x dapat menimpa y sebelum dibaca.
    unsafe {
        let x = record.add(1).read_unaligned();
        bounds.write_unaligned(x);
        let y = record.add(2).read_unaligned();
        bounds.add(2).write_unaligned(x + 16.0);
        bounds.add(1).write_unaligned(y);
        bounds.add(3).write_unaligned(y + 16.0);
    }
}

/// WASM `2726`: posisi pada byte 28 dan 32; ukuran pada byte 36 dan 40.
///
/// # Safety
/// `bounds` valid untuk 16 byte tulis dan `record` valid serta terinisialisasi
/// untuk 44 byte baca. Alamat boleh tidak sejajar dan beralias, tanpa akses serentak.
#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) unsafe fn rect_from_record_2726(bounds: *mut f32, record: *const f32) {
    // SAFETY: Slot 7–10 tercakup dalam rentang masukan.
    unsafe { rect_from_split_xywh::<7, 9>(bounds, record) }
}

/// Fungsi WASM asli `1431`: kurangi batas kiri/atas dan tambah batas kanan/bawah
/// dengan margin masing-masing. Margin negatif memperkecil sisi terkait.
///
/// # Safety
/// `bounds` harus valid untuk dibaca dan ditulis, `margins` valid untuk dibaca,
/// dan kedua rentang 16 byte harus terinisialisasi. Rentang boleh tidak sejajar
/// dan bertumpang tindih, tetapi tidak boleh diakses bersamaan dari thread lain.
#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) unsafe fn rect_expand(bounds: *mut f32, margins: *const f32) {
    // SAFETY: Semua offset valid; pertahankan urutan kiri, kanan, atas, bawah.
    unsafe {
        for i in [0, 2, 1, 3] {
            let slot = bounds.add(i);
            let margin = margins.add(i);
            slot.write_unaligned(if i < 2 {
                slot.read_unaligned() - margin.read_unaligned()
            } else {
                margin.read_unaligned() + slot.read_unaligned()
            });
        }
    }
}

/// Fungsi WASM asli `6162`: tulis `[kanan - kiri, bawah - atas]`.
/// Empat batas berada setelah dua slot awal pada rekaman masukan.
///
/// # Safety
/// `size` harus valid untuk ditulis (8 byte), dan `record` harus valid untuk
/// dibaca (24 byte, dengan batas terinisialisasi). Rentang boleh tidak sejajar
/// dan bertumpang tindih, tetapi tidak boleh diakses bersamaan dari thread lain.
#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) unsafe fn rect_record_size(size: *mut f32, record: *const f32) {
    // SAFETY: Semua offset valid; WAT membaca keempat batas sebelum menulis tinggi lalu lebar.
    unsafe {
        let left = record.add(2).read_unaligned();
        let right = record.add(4).read_unaligned();
        let bottom = record.add(5).read_unaligned();
        let top = record.add(3).read_unaligned();
        size.add(1).write_unaligned(bottom - top);
        size.write_unaligned(right - left);
    }
}

/// Fungsi WASM asli `775`: ubah ukuran `[lebar, tinggi]` menjadi offset jangkar.
/// Mode di luar 1–8 menghasilkan dua nol positif.
///
/// # Safety
/// `out` harus valid untuk ditulis dan `size` valid serta terinisialisasi
/// untuk dibaca, masing-masing 8 byte. Rentang boleh tidak sejajar dan
/// bertumpang tindih, tanpa akses serentak dari thread lain.
#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) unsafe fn layout_anchor_offset(out: *mut f32, size: *const f32, mode: u32) {
    // SAFETY: Kedua rentang valid. Urutan baca/tulis mengikuti WAT untuk alias parsial.
    unsafe {
        let out_y = out.add(1);
        let height = size.add(1);
        match mode {
            1 | 3 | 5 => {
                let width = size.read_unaligned();
                out_y.write_unaligned(if mode == 1 {
                    height.read_unaligned() * 0.5
                } else {
                    0.0
                });
                out.write_unaligned(if mode == 3 { width } else { width * 0.5 });
            }
            2 | 4 | 7 => {
                out.write_unaligned(match mode {
                    2 => size.read_unaligned() * 0.5,
                    7 => size.read_unaligned(),
                    _ => 0.0,
                });
                out_y.write_unaligned(height.read_unaligned());
            }
            6 | 8 => {
                let y = height.read_unaligned();
                out.write_unaligned(if mode == 8 {
                    size.read_unaligned()
                } else {
                    0.0
                });
                out_y.write_unaligned(y * 0.5);
            }
            _ => out.cast::<[f32; 2]>().write_unaligned([0.0; 2]),
        }
    }
}

/// Fungsi WASM asli `1832`: perluas `[kiri, atas, kanan, bawah]` secara simetris.
/// Aritmetika mengikuti semantik `i32` WebAssembly, termasuk saat overflow.
#[must_use]
pub fn layout_rect_i32_expand([left, top, right, bottom]: [i32; 4], dx: i32, dy: i32) -> [i32; 4] {
    [
        left.wrapping_sub(dx),
        top.wrapping_sub(dy),
        right.wrapping_add(dx),
        bottom.wrapping_add(dy),
    ]
}

/// Fungsi WASM asli `1833`: geser `[kiri, atas, kanan, bawah]` dengan `(dx, dy)`.
#[must_use]
pub fn layout_rect_i32_translate(
    [left, top, right, bottom]: [i32; 4],
    dx: i32,
    dy: i32,
) -> [i32; 4] {
    [
        left.wrapping_add(dx),
        top.wrapping_add(dy),
        right.wrapping_add(dx),
        bottom.wrapping_add(dy),
    ]
}

// `as i32` mengikuti i32.trunc_sat_f32_s: potong ke arah nol, dengan saturasi.
fn quantized_pixels(value: f32, extent: i32) -> f32 {
    ((value * extent as f32) as i32) as f32
}

/// WASM `4043`: kuantisasi dengan lebar piksel, lalu bagi dengan 320.
#[must_use]
pub fn quantize_x_320(value: f32, width: i32) -> f32 {
    quantized_pixels(value, width) / 320.0
}

/// WASM `4044`: kuantisasi dengan tinggi piksel, lalu bagi dengan 480.
#[must_use]
pub fn quantize_y_480(value: f32, height: i32) -> f32 {
    quantized_pixels(value, height) / 480.0
}

/// WASM `4046`: kuantisasi dengan lebar piksel, lalu bagi dengan 768.
#[must_use]
pub fn quantize_x_768(value: f32, width: i32) -> f32 {
    quantized_pixels(value, width) / 768.0
}

/// WASM `4047`: kuantisasi dengan tinggi piksel, lalu kalikan dengan 2⁻¹⁰.
#[must_use]
pub fn quantize_y_1024(value: f32, height: i32) -> f32 {
    quantized_pixels(value, height) * 0.000_976_562_5
}

/// Fungsi WASM asli `4872`: memetakan `[-1, 1]` ke `[0, 1]`.
///
/// Nilai di luar rentang tidak dijepit.
#[must_use]
pub fn signed_to_unit(x: f32) -> f32 {
    (x + 1.0) * 0.5
}

/// Fungsi WASM asli `820`: kernel sinus tanpa reduksi sudut.
#[must_use]
pub fn sin_kernel(x: f64) -> f32 {
    let z = x * x;
    let w = x * z;
    let high = (w * (z * z))
        * (z * f64::from_bits(0x3ec6_cd87_8c3b_46a7) + f64::from_bits(0xbf2a_00f9_e2ca_e774));
    let low =
        w * (z * f64::from_bits(0x3f81_1110_896e_fbb2) + f64::from_bits(0xbfc5_5555_54cb_ac77)) + x;
    (high + low) as f32
}

/// Fungsi WASM asli `822`: kernel kosinus tanpa reduksi sudut.
#[must_use]
pub fn cos_kernel(x: f64) -> f32 {
    let z = x * x;
    let t = z * z;
    let high = (z * t)
        * (z * f64::from_bits(0x3ef9_9342_e0ee_5069) + f64::from_bits(0xbf56_c087_e80f_1e27));
    let low = t * f64::from_bits(0x3fa5_5553_e105_3a42)
        + (z * f64::from_bits(0xbfdf_ffff_fd0c_5e81) + 1.0);
    (high + low) as f32
}

/// Sinus dan kosinus f32 WAT 382 dan 386, termasuk reduksi argumen 2666.
#[must_use]
pub fn sin_cos_f32(x: f32) -> (f32, f32) {
    use core::f64::consts::{FRAC_PI_2, PI, TAU};
    const THREE_HALF_PI: f64 = f64::from_bits(0x4012_d97c_7f33_21d2);
    let a = x.to_bits() & F32_ABS;
    let negative = x.is_sign_negative();
    let d = f64::from(x);
    match a {
        0..964_689_920 => (x, 1.0),
        964_689_920..=1_061_752_794 => (sin_kernel(d), cos_kernel(d)),
        1_061_752_795..=1_075_235_811 => {
            if negative {
                let r = d + FRAC_PI_2;
                (-cos_kernel(r), sin_kernel(r))
            } else {
                (cos_kernel(d + -FRAC_PI_2), sin_kernel(FRAC_PI_2 - d))
            }
        }
        1_075_235_812..=1_081_824_209 => {
            let r = if negative { PI } else { -PI } + d;
            (sin_kernel(-r), -cos_kernel(r))
        }
        1_081_824_210..=1_085_271_519 => {
            if negative {
                (
                    cos_kernel(d + THREE_HALF_PI),
                    sin_kernel(-THREE_HALF_PI - d),
                )
            } else {
                let r = d + -THREE_HALF_PI;
                (-cos_kernel(r), sin_kernel(r))
            }
        }
        1_085_271_520..=1_088_565_717 => {
            let r = if negative { TAU } else { -TAU } + d;
            (sin_kernel(r), cos_kernel(r))
        }
        F32_INF.. => (f32::NAN, f32::NAN),
        _ => {
            let (n, r) = if a <= 1_305_022_426 {
                reduce_medium(d)
            } else {
                crate::trig_reduce::reduce_large(x)
            };
            match n & 3 {
                0 => (sin_kernel(r), cos_kernel(r)),
                1 => (cos_kernel(r), sin_kernel(-r)),
                2 => (sin_kernel(-r), -cos_kernel(r)),
                _ => (-cos_kernel(r), sin_kernel(r)),
            }
        }
    }
}

fn reduce_medium(x: f64) -> (i32, f64) {
    const ROUND: f64 = 6_755_399_441_055_744.0;
    const INV_HALF_PI: f64 = f64::from_bits(0x3fe4_5f30_6dc9_c883);
    const BOUND: f64 = f64::from_bits(0x3fe9_21fb_6000_0000);
    let n = (x * INV_HALF_PI + ROUND) - ROUND;
    let remainder = |q| {
        (x + q * f64::from_bits(0xbff9_21fb_5000_0000)) + q * f64::from_bits(0xbe51_10b4_611a_6263)
    };
    let r = remainder(n);
    if r < -BOUND {
        (n as i32 - 1, remainder(n - 1.0))
    } else if r > BOUND {
        (n as i32 + 1, remainder(n + 1.0))
    } else {
        (n as i32, r)
    }
}

// Empat kelompok f32 di segmen data 21, alamat 387984–388047.
const ATAN2_BOTH_INFINITE: [u32; 4] = [0x3f49_0fdb, 0xbf49_0fdb, 0x4016_cbe4, 0xc016_cbe4];
const ATAN2_X_INFINITE: [u32; 4] = [0, 0x8000_0000, 0x4049_0fdb, 0xc049_0fdb];
const ATAN_HI: [u32; 4] = [0x3eed_6338, 0x3f49_0fda, 0x3f7b_985e, 0x3fc9_0fda];
const ATAN_LO: [u32; 4] = [0x31ac_3769, 0x3322_2168, 0x3314_0fb4, 0x33a2_2168];
const F32_ABS: u32 = 0x7fff_ffff;
const F32_INF: u32 = 0x7f80_0000;

// Bit f32 asli untuk acosf (`1005`); bukan konstanta `std`.
const ACOS_PI_OVER_2: u32 = 0x3fc9_0fda;
const ACOS_PI: u32 = 0x4049_0fda;
const ACOS_C0: u32 = 0x33a2_2168; // 0x1.4442dp-24
const ACOS_C1: u32 = 0xbc0d_d36b; // -0x1.1ba6d6p-7
const ACOS_C2: u32 = 0xbd2f_13ba; // -0x1.5e2774p-5
const ACOS_C3: u32 = 0x3e2a_aa75; // 0x1.5554eap-3
const ACOS_C4: u32 = 0xbf34_e5ae; // -0x1.69cb5cp-1

// Fungsi WASM asli `2656`: reduksi argumen dan polinomial atanf dalam f32.
fn atanf(mut x: f32) -> f32 {
    let bits = x.to_bits();
    let abs = bits & F32_ABS;
    if abs >= 0x4c80_0000 {
        return if abs > F32_INF {
            x
        } else {
            f32::from_bits(ATAN_HI[3]).copysign(x)
        };
    }
    if abs < 0x3980_0000 {
        return x;
    }

    let region = if abs < 0x3ee0_0000 {
        None
    } else {
        x = x.abs();
        Some(if abs < 0x3f30_0000 {
            x = ((x + x) + -1.0) / (x + 2.0);
            0
        } else if abs < 0x3f98_0000 {
            x = (x + -1.0) / (x + 1.0);
            1
        } else if abs < 0x401c_0000 {
            x = (x + -1.5) / (x * 1.5 + 1.0);
            2
        } else {
            x = -1.0 / x;
            3
        })
    };

    let z = x * x;
    let w = z * z;
    let even = w * (w * f32::from_bits(0xbdda_1247) + f32::from_bits(0xbe4c_ca98));
    let odd = z
        * (w * (w * f32::from_bits(0x3d7c_ac25) + f32::from_bits(0x3e11_f50d))
            + f32::from_bits(0x3eaa_aaa9));
    let correction = x * (even + odd);
    match region {
        None => x - correction,
        Some(i) => {
            let angle =
                f32::from_bits(ATAN_HI[i]) - ((correction - f32::from_bits(ATAN_LO[i])) - x);
            if bits >> 31 == 0 { angle } else { -angle }
        }
    }
}

/// Fungsi WASM asli `538`: sudut `(x, y)` dalam radian, dengan argumen `(y, x)`.
#[must_use]
pub fn atan2f(y: f32, x: f32) -> f32 {
    use core::f32::consts::{FRAC_PI_2, PI};

    const RATIO_CUTOFF: u32 = 0x0d00_0000;
    const PI_CORRECTION: f32 = f32::from_bits(0x33bb_bd2e);
    let xb = x.to_bits();
    let yb = y.to_bits();
    let ax = xb & F32_ABS;
    let ay = yb & F32_ABS;
    if ax > F32_INF || ay > F32_INF {
        return y + x;
    }
    if xb == 1.0_f32.to_bits() {
        return atanf(y);
    }

    let quadrant = ((xb >> 31) * 2 + (yb >> 31)) as usize;
    if ay == 0 {
        return match quadrant {
            2 => PI,
            3 => -PI,
            _ => y,
        };
    }
    if ax == F32_INF {
        let table = if ay == F32_INF {
            ATAN2_BOTH_INFINITE
        } else {
            ATAN2_X_INFINITE
        };
        return f32::from_bits(table[quadrant]);
    }
    if ax == 0 || ay == F32_INF || ax + RATIO_CUTOFF < ay {
        return FRAC_PI_2.copysign(y);
    }
    let z = if quadrant >= 2 && ay + RATIO_CUTOFF < ax {
        0.0
    } else {
        atanf((y / x).abs())
    };
    match quadrant {
        0 => z,
        1 => -z,
        2 => PI - (z + PI_CORRECTION),
        _ => (z + PI_CORRECTION) + -PI,
    }
}

/// Fungsi WASM asli `441`: sudut dalam derajat dari titik `b` menuju `a`.
#[must_use]
pub fn vec2_angle_degrees(ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    (atan2f(ay - by, ax - bx) * 180.0) / core::f32::consts::PI
}

/// Fungsi WASM asli `1005`: `acos(x)` presisi tunggal.
///
/// Struktur cabang, penyimpanan `PI/2`/`PI` dari bit aslinya, dan urutan
/// operand polinomial dipertahankan persis seperti WAT. `|x| >= 1` khusus:
/// `x = +1` memberi `+0`, `x = -1` memberi `PI`, dan `|x| > 1` (juga `NaN`)
/// memberi `NaN` lewat `0 / (x - x)`.
#[must_use]
pub fn acosf(x: f32) -> f32 {
    let bits = x.to_bits() as i32;
    let abs = (bits as u32) & F32_ABS;
    if abs >= 0x3f80_0000 {
        if abs == 0x3f80_0000 {
            return if bits >= 0 {
                0.0
            } else {
                f32::from_bits(ACOS_PI)
            };
        }
        // WAT memakai `0.0 / (x - x)` untuk menghasilkan NaN saat `|x| > 1`.
        #[allow(clippy::eq_op)]
        {
            return 0.0 / (x - x);
        }
    }
    if abs <= 0x3eff_ffff {
        if abs < 0x3280_0001 {
            return f32::from_bits(ACOS_PI_OVER_2);
        }
        let z = x * x;
        let q = z
            * (z * (z * f32::from_bits(ACOS_C1) + f32::from_bits(ACOS_C2))
                + f32::from_bits(ACOS_C3))
            / (z * f32::from_bits(ACOS_C4) + 1.0);
        return ((f32::from_bits(ACOS_C0) - x * q) - x) + f32::from_bits(ACOS_PI_OVER_2);
    }
    if bits < 0 {
        let r = (x + 1.0) * 0.5;
        let s = r.sqrt();
        let q = r
            * (r * (r * f32::from_bits(ACOS_C1) + f32::from_bits(ACOS_C2))
                + f32::from_bits(ACOS_C3))
            / (r * f32::from_bits(ACOS_C4) + 1.0);
        let value = f32::from_bits(ACOS_PI_OVER_2) - (s + (s * q - f32::from_bits(ACOS_C0)));
        return value + value;
    }
    let r = (1.0 - x) * 0.5;
    let s = r.sqrt();
    let s_hi = f32::from_bits(s.to_bits() & 0xffff_f000);
    let q = r
        * (r * (r * f32::from_bits(ACOS_C1) + f32::from_bits(ACOS_C2)) + f32::from_bits(ACOS_C3))
        / (r * f32::from_bits(ACOS_C4) + 1.0);
    let value = (s * q + (r - s_hi * s_hi) / (s + s_hi)) + s_hi;
    value + value
}

/// WAT `390`: geser `current` menuju `target` paling jauh `max_delta`.
///
/// Struktur `select` WAT dipertahankan: bila `target < current` keluarannya
/// `max(target, current - max_delta)`, selain itu `min(target, current + max_delta)`.
#[must_use]
pub fn move_towards(current: f32, target: f32, max_delta: f32) -> f32 {
    if target < current {
        let low = current - max_delta;
        if target > low { target } else { low }
    } else {
        let high = max_delta + current;
        if target < high { target } else { high }
    }
}

/// WAT `362`: satu langkah LCG dan interpolasi `a + (b - a) * r`.
///
/// `state` adalah state 64-bit pemanggil; hasilnya `(nilai, state_baru)`.
/// Urutan operasi mengikuti WAT: `state * 6364136223846793005 + 1` (wrapping),
/// `(state >> 33) as u32` di-wrap ke `i32` lalu ke `f32`, dikali `2⁻³¹`.
#[must_use]
pub fn lerp_random(a: f32, b: f32, state: i64) -> (f32, i64) {
    let next = state
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1);
    let bits = ((next as u64) >> 33) as u32;
    let r = (bits as i32) as f32 * f32::from_bits(0x3000_0000);
    (a + (b - a) * r, next)
}

/// WAT `5631`: skala dari jumlah item.
///
/// Urutan parameter WAT: argumen pertama `kind`, kedua `count`.
/// `step = (count > 0) ? (count as u32) as f32 * 0.005 : 1.0`; keluaran
/// `(kind == 20) ? step : 1.0`. Konversi `i32 -> f32` memakai interpretasi
/// unsigned seperti `f32.convert_i32_u`, tetapi `select` memilih 1.0 saat
/// `count <= 0` sehingga nilai negatif tidak pernah dipakai.
#[must_use]
pub fn item_scale(kind: i32, count: i32) -> f32 {
    let raw = (count as u32) as f32 * f32::from_bits(0x3ba3_d70a);
    let step = if count > 0 { raw } else { 1.0 };
    if kind == 20 { step } else { 1.0 }
}

/// WAT `1324`: skala koordinat layar untuk mode resolusi tinggi.
///
/// Identitas bila `height <= 480` dan `width < 481`; selain itu
/// `trunc_sat(value * 649) / 320`. Kedua dimensi harus disediakan pemanggil
/// karena WAT membacanya dari state global.
#[must_use]
pub fn scale_high_res(value: f32, width: i32, height: i32) -> f32 {
    if height <= 480 && width < 481 {
        value
    } else {
        (((value * 649.0) as i32) as f32) / 320.0
    }
}

/// WAT `6069`: keluaran `0.0` bila `flag == 8`, selain itu `1.0`.
#[must_use]
pub fn flag_to_scale(flag: i32) -> f32 {
    if flag == 8 { 0.0 } else { 1.0 }
}

/// WAT `4792`: langkah LCG MSVC lalu sisa bagi `mod`.
///
/// `((state * 214013 + 2531011) >>u 16 & 32767) rem_s mod`.
#[must_use]
pub fn lcg_rand_range(state: i32, modulus: i32) -> i32 {
    let next = state.wrapping_mul(214_013).wrapping_add(2_531_011);
    (((next as u32) >> 16) as i32 & 32767) % modulus
}

/// WAT `5443`: `1` bila `value` genap (bit 0 nol), selain itu `0`.
#[must_use]
pub fn is_even(value: i32) -> bool {
    value & 1 == 0
}

/// WAT `5437`: `1` bila `value` nol atau pangkat dua, selain itu `0`.
#[must_use]
pub fn is_power_of_two_or_zero(value: i32) -> bool {
    (value & value.wrapping_sub(1)) == 0
}

/// WAT `5584`: indeks tabel berskala 16 byte dengan basis `334048`.
#[must_use]
pub fn scale_index_16(value: i32) -> i32 {
    value.wrapping_shl(4).wrapping_add(334_048)
}

/// WAT `5971`: offset baris grid `x + y * 300 + 580`.
#[must_use]
pub fn grid_row_offset(x: i32, y: i32) -> i32 {
    x.wrapping_add(y.wrapping_mul(300)).wrapping_add(580)
}

/// WAT `6330`: offset baris grid dengan basis `2248`.
#[must_use]
pub fn grid_row_offset_2248(x: i32, y: i32) -> i32 {
    x.wrapping_add(y.wrapping_mul(300)).wrapping_add(2248)
}

/// WAT `3655`: `fallback` bila `value < 0`, selain itu `value`.
#[must_use]
pub fn non_negative_or(value: i32, fallback: i32) -> i32 {
    if value < 0 { fallback } else { value }
}

/// WAT `3644`: `value` bila `<u 128`, selain itu `fallback`; lalu `extend8_s`.
#[must_use]
pub fn select_small_byte(value: i32, fallback: i32) -> i32 {
    let chosen = if (value as u32) < 128 {
        value
    } else {
        fallback
    };
    chosen as i8 as i32
}

/// WAT `3639`: huruf kecil ASCII diubah ke huruf besar (`& 95`).
#[must_use]
pub fn ascii_to_upper(value: i32) -> i32 {
    if value.wrapping_sub(123) as u32 >= (-26i32) as u32 {
        value & 95
    } else {
        value
    }
}

/// WAT `3641`: huruf besar ASCII diubah ke huruf kecil (`| 32`).
#[must_use]
pub fn ascii_to_lower(value: i32) -> i32 {
    if value.wrapping_sub(91) as u32 >= (-26i32) as u32 {
        value | 32
    } else {
        value
    }
}

/// WAT `3652`: varian `3639` dengan selisih di-`& 255` dan ambang `230`.
#[must_use]
pub fn ascii_to_upper_masked(value: i32) -> i32 {
    if (value.wrapping_sub(123) & 255) as u32 >= 230 {
        value & 95
    } else {
        value
    }
}

/// WAT `3654`: varian `3641` dengan selisih di-`& 255` dan ambang `230`.
#[must_use]
pub fn ascii_to_lower_masked(value: i32) -> i32 {
    if (value.wrapping_sub(91) & 255) as u32 >= 230 {
        value | 32
    } else {
        value
    }
}

/// WAT `3672`: `min` unsigned dari `right - left` dan `limit`.
#[must_use]
pub fn unsigned_span_min(left: i32, right: i32, limit: i32) -> i32 {
    let span = right.wrapping_sub(left);
    if (span as u32) < limit as u32 {
        span
    } else {
        limit
    }
}

/// WAT `2579`: tukar dua byte rendah lalu `& 0xFFFF`.
#[must_use]
pub fn swap_low_bytes(value: i32) -> i32 {
    (value.wrapping_shl(8) | ((value as u32) >> 8) as i32) & 0xffff
}

/// WAT `4048`: xor berbasis `rotr` 16/8 dengan mask `0xFF00FF00`.
#[must_use]
pub fn rotate_xor_mask(value: i32) -> i32 {
    let a = value ^ value.rotate_right(16);
    let b = (a & (-16_711_936)) >> 8;
    b ^ value.rotate_right(8)
}

/// WAT `6162`: selisih dua pasangan field record 24 byte.
///
/// `out[0] = rec[20] - rec[12]` (offset 4), `out[1] = rec[16] - rec[8]`
/// (offset 0). Urutan baca mengikuti WAT: `rec[16]` dan `rec[8]` di-`local.set`
/// lebih dulu, sehingga aman bila `out` bertumpang tindih dengan `rec`.
#[must_use]
pub fn rect_corner_delta(out: &mut [f32; 2], rec: &[f32; 6]) -> [f32; 2] {
    let high = rec[4];
    let low = rec[2];
    out[0] = rec[5] - rec[3];
    out[1] = high - low;
    *out
}

/// WAT `707`: uji keanggotaan ID pada daftar item/tile khusus engine.
///
/// Keluaran `1` bila `id` ada dalam himpunan, selain itu `0`.
#[must_use]
pub fn is_special_tile_id(id: i32) -> bool {
    matches!(
        id,
        2216 | 6298
            | 6966
            | 8898
            | 8900
            | 8902
            | 8904
            | 10066
            | 10236
            | 11168
            | 12890
            | 13058
            | 13264
            | 7100
    )
}

/// WAT `1996`: uji keanggotaan ID pada daftar tile khusus kedua.
///
/// `br_table` berpusat `10066`; lima ID di cabang benar, ID lain di bawah
/// `12890` langsung `0`, di atasnya diuji `12890`, `13058`, `13264`.
#[must_use]
pub fn is_special_tile_id_1996(id: i32) -> bool {
    matches!(id, 10066 | 10236 | 12890 | 13058 | 13264)
}

/// WAT `1371`: uji keanggotaan ID pada daftar tile khusus ketiga.
#[must_use]
pub fn is_special_tile_id_1371(id: i32) -> bool {
    matches!(id, 7102 | 7216 | 8496 | 11814)
}

/// WAT `5438`: uji keanggotaan ID pada daftar rentang `3650..=3666` plus dua ID.
#[must_use]
pub fn is_special_tile_id_5438(id: i32) -> bool {
    matches!(id, 1950 | 2230) || (3650..3650 + 17).contains(&id)
}

/// WAT `5445`: uji ID tunggal `2974`.
#[must_use]
pub fn is_id_2974(id: i32) -> bool {
    id == 2974
}

/// WAT `5447`: uji ID `3442` atau `3696`.
#[must_use]
pub fn is_id_3442_or_3696(id: i32) -> bool {
    id == 3442 || id == 3696
}

/// WAT `5448`: uji ID `2048`, `2064`, atau `3788`.
///
/// `br_table` pada `id - 2048` hanya memberi cabang benar untuk indeks `0`
/// dan `16`; indeks `17` memeriksa `3788`, sisanya langsung `0`.
#[must_use]
pub fn is_id_2048_range_or_3788(id: i32) -> bool {
    matches!(id, 2048 | 2064 | 3788)
}

/// WAT `1025`: uji keanggotaan daftar ID `1740`, `1758`, `2574`, `3230`, plus `1496`.
///
/// `br_table` pada `id - 1740` menjangkau indeks `0..=19`; entri `0` (id 1740)
/// melompat ke cabang benar, entri `18` (id 1758) ke cabang `1496`, sisanya ke
/// cabang `0` yang jatuh ke tiga `eq` terpisah. ID `1759` tidak termasuk.
#[must_use]
pub fn is_id_1025(id: i32) -> bool {
    matches!(id, 1740 | 1758 | 2574 | 3230 | 1496)
}

/// WAT `1673`: uji ID yang **bukan** anggota himpunan tabel `br_table`.
///
/// Mengembalikan `1` untuk ID `1..=255` yang bukan anggota; `0` untuk anggota
/// `8, 13, 18, 20, 27, 36, 45, 91, 92, 93, 114, 115, 164, 165, 192` dan ID di
/// luar rentang. Cabang `164..=192` memakai mask `268435459` (`0x10000003`)
/// pada `1 << (id - 164)`, jadi hanya `164`, `165`, `192`. `256` sendiri
/// ditolak karena `id - 256` bernilai `0` lalu `-255 < 0u` gagal.
#[must_use]
pub fn is_excluded_id_1673(id: i32) -> bool {
    if !(1..256).contains(&id) {
        return false;
    }
    const EXCLUDED: [i32; 15] = [
        8, 13, 18, 20, 27, 36, 45, 91, 92, 93, 114, 115, 164, 165, 192,
    ];
    !EXCLUDED.contains(&id)
}

/// WAT `2570`: uji tahun kabisat kalender proleptik.
///
/// Tahun `> 2147481747` tidak dikurangi 2000, selain itu dikurangi 2000.
/// Tahun yang bukan kelipatan 4 ditolak, lalu kelipatan 100 ditolak kecuali
/// kelipatan 400. Penambahan 1900 sebelum modulus meniru `i32` WAT tanpa wrap.
/// Contoh: `2000` → offset `0`, `1900 % 100 == 0` lalu `1900 % 400 != 0` → tolak.
#[must_use]
pub fn is_leap_year_2570(year: i32) -> bool {
    let year = if year > 2_147_481_747 {
        year
    } else {
        year.wrapping_sub(2000)
    };
    if year & 3 != 0 {
        return false;
    }
    let year = year.wrapping_add(1900);
    if year % 100 != 0 {
        return true;
    }
    year % 400 == 0
}

/// WAT `2081`: indeks tabel item untuk bendera mask `bit`.
///
/// Bila `bit & 61440 (0xF000) != 0` dan `popcnt(bit) == 1`, `bit` diganti
/// `ctz(bit) + 650` bila `(ctz(bit) & 28) == 12`, selain itu tak berubah.
/// Lalu indeks = `base + 16 * hasil - 7972`.
#[must_use]
pub fn mask_item_index_2081(base: i32, bit: i32) -> i32 {
    let mut bit = bit;
    if bit & 61440 != 0 && bit.count_ones() == 1 {
        let ctz = bit.trailing_zeros() as i32;
        if ctz & 28 == 12 {
            bit = ctz + 650;
        }
    }
    base.wrapping_add(bit.wrapping_mul(16)).wrapping_sub(7972)
}

/// WAT `3059`: petakan ID item/tile ke ID kanonik.
///
/// Tiga `br_table` berlapis plus dua rentang awal. Nilai tak dikenal
/// dikembalikan apa adanya. Pasangan diambil dari eksekusi WAT asli.
#[must_use]
pub fn canonical_item_id_3059(id: i32) -> i32 {
    let offset = id.wrapping_sub(500_019);
    if offset as u32 <= 14 {
        return id.wrapping_sub(499_907);
    }
    let offset = id.wrapping_sub(256);
    if offset as u32 <= 9 {
        return id.wrapping_sub(160);
    }
    match id {
        39 => 222,
        44 => 188,
        45 => 189,
        46 => 190,
        47 => 191,
        59 => 186,
        61 => 187,
        91 => 219,
        92 => 220,
        93 => 221,
        96 => 192,
        127 => 46,
        266 => 110,
        267 => 111,
        268 => 106,
        269 => 109,
        270 => 107,
        271 => 13,
        277 => 45,
        278 => 36,
        279 => 35,
        280 => 33,
        281 => 34,
        500000 => 27,
        500004 => 38,
        500005 => 40,
        500006 => 37,
        500007 => 39,
        500011 => 16,
        500012 => 18,
        500013 => 17,
        _ => id,
    }
}

/// WAT `532`: fungsi identitas untuk satu `i32`.
#[must_use]
pub fn identity_i32(value: i32) -> i32 {
    value
}

/// WAT `2356`: kembalikan argumen kedua.
#[must_use]
pub fn second_i32(_first: i32, second: i32) -> i32 {
    second
}

/// WAT `3704`: kembalikan argumen pertama dari tiga `i32`.
#[must_use]
pub fn first_i32(_first: i32, _second: i32, _third: i32) -> i32 {
    _first
}

/// WAT `576`, `919`, `4066`, `4520`, `6246`, `6288`: konstanta nol `i32`.
#[must_use]
pub fn constant_zero_i32() -> i32 {
    0
}

/// WAT `1146`, `4542`: konstanta satu `i32`.
#[must_use]
pub fn constant_one_i32() -> i32 {
    1
}

/// WAT `2302`: konstanta dua `i32`.
#[must_use]
pub fn constant_two_i32() -> i32 {
    2
}

/// WAT `3943`: konstanta tiga `i32`.
#[must_use]
pub fn constant_three_i32() -> i32 {
    3
}

/// WAT `1472`: konstanta empat `i32`.
#[must_use]
pub fn constant_four_i32() -> i32 {
    4
}

/// WAT `1464`: konstanta 127 `i32`.
#[must_use]
pub fn constant_127_i32() -> i32 {
    127
}

/// WAT `2334`, `2381`, `2962`: konstanta minus satu `i32`.
#[must_use]
pub fn constant_minus_one_i32() -> i32 {
    -1
}

/// WAT `4370`: konstanta nol `i64`.
#[must_use]
pub fn constant_zero_i64() -> i64 {
    0
}

/// WAT `5649`, `6161`: konstanta nol `f32`.
#[must_use]
pub fn constant_zero_f32() -> f32 {
    0.0
}

/// WAT `6142`: konstanta satu `f32`.
#[must_use]
pub fn constant_one_f32() -> f32 {
    1.0
}

/// WAT `6114`: konstanta `0.45` `f32` (`0x1.ccccccp-2`).
#[must_use]
pub fn constant_0_45_f32() -> f32 {
    f32::from_bits(0x3ee6_6666)
}

/// WAT `6327`: konstanta `-4.46` `f32` (`-0x1.1d70a4p+2`).
#[must_use]
pub fn constant_minus_4_46_f32() -> f32 {
    f32::from_bits(0xc08e_b852)
}

/// WAT `6216`: `ptr + 20`.
#[must_use]
pub fn offset_plus_20(ptr: i32) -> i32 {
    ptr.wrapping_add(20)
}

/// WAT `2624`: klasifikasi eksponen `f64` dari pola bit mentah `i64`.
///
/// Ambil `exp = (bits >> 52) & 2047`.
/// - `< 1023` → `0`
/// - `> 1075` → `2`
/// - selain itu: `n = 1 << (1075 - exp)`; bila `bits & (n - 1) != 0` → `0`,
///   bila tidak → `2` jika `bits & n == 0`, `1` jika `bits & n != 0`.
#[must_use]
pub fn classify_f64_exponent(bits: i64) -> i32 {
    let exp = ((bits as u64 >> 52) & 2047) as u32;
    if exp < 1023 {
        return 0;
    }
    if exp > 1075 {
        return 2;
    }
    let n = 1i64.wrapping_shl(1075 - exp);
    if bits & n.wrapping_sub(1) != 0 {
        return 0;
    }
    if bits & n == 0 { 2 } else { 1 }
}

/// WAT `1986`: himpunan ID `7676..=7682` (bitmask `0x55`) atau `9610`.
#[must_use]
pub fn is_id_set_1986(id: i32) -> bool {
    let off = id.wrapping_sub(7676);
    if (off as u32) <= 6 && (1u32 << off) & 85 != 0 {
        return true;
    }
    id == 9610
}

/// WAT `478`, `649`, `1019`, `1727`, `1910`, `2810`, `3275`, `4543`, `6283`:
/// fungsi kosong (tanpa hasil).
pub fn noop() {}

/// WAT `1463`: konstanta `i32::MAX`.
#[must_use]
pub fn constant_i32_max() -> i32 {
    i32::MAX
}

/// WAT `3395`: konstanta `60469` (argumen diabaikan).
#[must_use]
pub fn const_getter_3395(_a: i32) -> i32 {
    60469
}

/// WAT `3396`: konstanta `88579` (argumen diabaikan).
#[must_use]
pub fn const_getter_3396(_a: i32) -> i32 {
    88579
}

/// WAT `3397`: konstanta `23394` (argumen diabaikan).
#[must_use]
pub fn const_getter_3397(_a: i32) -> i32 {
    23394
}

/// WAT `3440`: konstanta `21621` (argumen diabaikan).
#[must_use]
pub fn const_getter_3440(_a: i32) -> i32 {
    21621
}

/// WAT `3441`: konstanta `47897` (argumen diabaikan).
#[must_use]
pub fn const_getter_3441(_a: i32) -> i32 {
    47897
}

/// WAT `3442`: konstanta `68994` (argumen diabaikan).
#[must_use]
pub fn const_getter_3442(_a: i32) -> i32 {
    68994
}

/// WAT `3741`: konstanta `34611` (argumen diabaikan).
#[must_use]
pub fn const_getter_3741(_a: i32) -> i32 {
    34611
}

/// WAT `3742`: konstanta `45304` (argumen diabaikan).
#[must_use]
pub fn const_getter_3742(_a: i32) -> i32 {
    45304
}

/// WAT `3846`: konstanta `44493` (argumen diabaikan).
#[must_use]
pub fn const_getter_3846(_a: i32) -> i32 {
    44493
}

/// WAT `3850`: konstanta `69158` (argumen diabaikan).
#[must_use]
pub fn const_getter_3850(_a: i32) -> i32 {
    69158
}

/// WAT `3852`: konstanta `54693` (argumen diabaikan).
#[must_use]
pub fn const_getter_3852(_a: i32) -> i32 {
    54693
}

/// WAT `3854`: konstanta `365572` (argumen diabaikan).
#[must_use]
pub fn const_getter_3854(_a: i32) -> i32 {
    365572
}

/// WAT `3859`: konstanta `318272` (argumen diabaikan).
#[must_use]
pub fn const_getter_3859(_a: i32) -> i32 {
    318272
}

/// WAT `3864`: konstanta `317472` (argumen diabaikan).
#[must_use]
pub fn const_getter_3864(_a: i32) -> i32 {
    317472
}

/// WAT `3869`: konstanta `320636` (argumen diabaikan).
#[must_use]
pub fn const_getter_3869(_a: i32) -> i32 {
    320636
}

/// WAT `3874`: konstanta `320312` (argumen diabaikan).
#[must_use]
pub fn const_getter_3874(_a: i32) -> i32 {
    320312
}

/// WAT `3879`: konstanta `317920` (argumen diabaikan).
#[must_use]
pub fn const_getter_3879(_a: i32) -> i32 {
    317920
}

/// WAT `3884`: konstanta `367140` (argumen diabaikan).
#[must_use]
pub fn const_getter_3884(_a: i32) -> i32 {
    367140
}

/// WAT `3889`: konstanta `366660` (argumen diabaikan).
#[must_use]
pub fn const_getter_3889(_a: i32) -> i32 {
    366660
}

/// WAT `3894`: konstanta `366320` (argumen diabaikan).
#[must_use]
pub fn const_getter_3894(_a: i32) -> i32 {
    366320
}

/// WAT `4318`: konstanta `325240` (argumen diabaikan).
#[must_use]
pub fn const_getter_4318(_a: i32) -> i32 {
    325240
}

/// WAT `4322`: konstanta `319172` (argumen diabaikan).
#[must_use]
pub fn const_getter_4322(_a: i32) -> i32 {
    319172
}

/// WAT `4326`: konstanta `329196` (argumen diabaikan).
#[must_use]
pub fn const_getter_4326(_a: i32) -> i32 {
    329196
}

/// WAT `4330`: konstanta `326232` (argumen diabaikan).
#[must_use]
pub fn const_getter_4330(_a: i32) -> i32 {
    326232
}

/// WAT `4334`: konstanta `325620` (argumen diabaikan).
#[must_use]
pub fn const_getter_4334(_a: i32) -> i32 {
    325620
}

/// WAT `5627`: konstanta `450172` (tanpa argumen).
#[must_use]
pub fn const_getter_5627() -> i32 {
    450172
}

/// WAT `5641`: konstanta `450200` (tanpa argumen).
#[must_use]
pub fn const_getter_5641() -> i32 {
    450200
}

/// WAT `5653`: konstanta `603692` (tanpa argumen).
#[must_use]
pub fn const_getter_5653() -> i32 {
    603692
}

/// WAT `5656`: konstanta `450296` (tanpa argumen).
#[must_use]
pub fn const_getter_5656() -> i32 {
    450296
}

/// WAT `5658`: konstanta `70253` (tanpa argumen).
#[must_use]
pub fn const_getter_5658() -> i32 {
    70253
}

/// WAT `1504`: pembulatan `f64` ke bilangan bulat terdekat (half-to-even).
///
/// Eksponen `<= 1021` → `x * 0.0` (nol ber-tanda). Eksponen `> 1074` → `x`.
/// Selain itu pembulatan round-half-to-even lewat trik `+2^52 - 2^52`, lalu
/// tanda asal diterapkan ulang.
#[must_use]
pub fn round_f64_half_even(x: f64) -> f64 {
    let bits = x.to_bits() as i64;
    let exp = ((bits >> 52) as i32) & 2047;
    if exp <= 1074 {
        if exp <= 1021 {
            return x * 0.0;
        }
        let a = x.abs();
        let mut r = a + 4.503_599_627_370_496e15;
        r -= 4.503_599_627_370_496e15;
        let frac = r - a;
        let rounded = if frac > 0.5 {
            a + frac - 1.0
        } else {
            let s = a + frac;
            if frac <= -0.5 { s + 1.0 } else { s }
        };
        return if bits < 0 { -rounded } else { rounded };
    }
    x
}

/// WAT `1088`: bandingkan dua bilangan `f128` yang dipecah jadi `(lo, hi)` `i64`.
///
/// Hasil `-1` bila `a < b`, `0` bila sama, `1` bila `a > b` (atau NaN → `1`).
#[must_use]
pub fn cmp_f128(a_lo: i64, a_hi: i64, b_lo: i64, b_hi: i64) -> i32 {
    let mut res = 1i32;
    'outer: {
        let ah = (a_hi & i64::MAX) as u64;
        let bh = (b_hi & i64::MAX) as u64;
        // Literal WAT `9223090561878065152` = 0x7FFF_0000_0000_0000 (bukan 2^63).
        const INF: u64 = 9223090561878065152;
        // Guard: select(cond = ah==INF) → (a_lo!=0) bila sama, selain (ah>INF).
        if ah > INF || (ah == INF && a_lo != 0) {
            break 'outer;
        }
        if bh > INF || (bh == INF && b_lo != 0) {
            break 'outer;
        }
        if a_lo | b_lo | a_hi | b_hi == 0 {
            return 0;
        }
        if a_hi & b_hi >= 0 {
            // select: (a_lo <u b_lo) bila a_hi == b_hi, selain (a_hi <s b_hi)
            let lt = if a_hi == b_hi {
                (a_lo as u64) < (b_lo as u64)
            } else {
                a_hi < b_hi
            };
            if lt {
                return -1;
            }
            return i32::from(a_lo ^ b_lo | a_hi ^ b_hi != 0);
        }
        // select: (a_lo >u b_lo) bila a_hi == b_hi, selain (a_hi >s b_hi)
        let gt = if a_hi == b_hi {
            (a_lo as u64) > (b_lo as u64)
        } else {
            a_hi > b_hi
        };
        if gt {
            return -1;
        }
        res = i32::from(a_lo ^ b_lo | a_hi ^ b_hi != 0);
    }
    res
}

/// WAT `1338`: kernel `cos(x) - y` dengan koreksi polinomial (ekspresi verbatim WAT).
#[must_use]
pub fn cos_kernel_correction_1338(x: f64, y: f64, k: i32) -> f64 {
    let a0 = x;
    let a1 = y;
    let s = a0 * a0;
    // local 5: polinomial sinus (pada s)
    let t0 = s * s; // s*s
    let t1 = s * t0; // s * s*s
    let t2 = s * f64::from_bits(0x3de5d93a5acfd57c) + f64::from_bits(0xbe5ae5e68a2b9ceb);
    let t3 = t1 * t2;
    let t4 = s * (s * f64::from_bits(0x3ec71de357b1fe7d) + f64::from_bits(0xbf2a01a019c161d5))
        + f64::from_bits(0x3f8111111110f8a6);
    let s5 = t3 + t4;
    // local 4: x * s
    let s4 = a0 * s;
    if k == 0 {
        return s4 * (s * s5 + f64::from_bits(0xbfc5555555555549)) + a0;
    }
    a0 - (s * ((a1 * 0.5) - s4 * s5) - a1 + s4 * f64::from_bits(0x3fc5555555555549))
}

/// WAT `1340`: koreksi kosinus `f64` — `cos(x)` + sisa, bentuk `(A + B) - x*y`.
///
/// Dieksekusi dengan urutan operasi persis seperti badan WAT.
#[must_use]
pub fn cos_correction_f64(x: f64, y: f64) -> f64 {
    let a0 = x;
    let a1 = y;
    ((f64::from_bits(0x3ff0000000000000) - ((a0 * a0) * f64::from_bits(0x3fe0000000000000)))
        + (((f64::from_bits(0x3ff0000000000000)
            - (f64::from_bits(0x3ff0000000000000)
                - ((a0 * a0) * f64::from_bits(0x3fe0000000000000))))
            - ((a0 * a0) * f64::from_bits(0x3fe0000000000000)))
            + (((a0 * a0)
                * (((a0 * a0)
                    * (((a0 * a0)
                        * (((a0 * a0) * f64::from_bits(0x3efa01a019cb1590))
                            + f64::from_bits(0xbf56c16c16c15177)))
                        + f64::from_bits(0x3fa555555555554c)))
                    + ((((a0 * a0) * (a0 * a0)) * ((a0 * a0) * (a0 * a0)))
                        * (((a0 * a0)
                            * (((a0 * a0) * f64::from_bits(0xbda8fae9be8838d4))
                                + f64::from_bits(0x3e21ee9ebdb4b1c4)))
                            + f64::from_bits(0xbe927e4f809c52ad)))))
                - (a0 * a1))))
}

/// WAT `1364`: aproksimasi `sin(x)` lewat rasio polinomial `x * P(x²) / Q(x²)`.
///
/// Semua konstanta persis pola bit `f64` dari WAT.
#[must_use]
pub fn sin_poly_f64(x: f64) -> f64 {
    let p = f64::from_bits(0x3f02_3de1_0dfd_f709);
    let p = p * x + f64::from_bits(0x3f49_efe0_7501_b288);
    let p = p * x + f64::from_bits(0xbfa4_8228_b568_8f3b);
    let p = p * x + f64::from_bits(0x3fc9_c155_0e88_4455);
    let p = p * x + f64::from_bits(0xbfd4_d612_03eb_6f7d);
    let p = p * x + f64::from_bits(0x3fc5_5555_5555_5555);
    let q = f64::from_bits(0x3fb3_b8c5_b12e_9282);
    let q = q * x + f64::from_bits(0xbfe6_066c_1b8d_0159);
    let q = q * x + f64::from_bits(0x4000_2ae5_9c59_8ac8);
    let q = q * x + f64::from_bits(0xc003_3a27_1c8a_2d4b);
    let q = q * x + 1.0;
    x * p / q
}

/// WAT `1640`: predikat karakter khusus (rentang CJK/punctuation tertentu).
#[must_use]
pub fn is_special_char_1640(c: i32) -> bool {
    // Index br_table = c - 10, rentang 0..=116 (c 10..=126) menuju @1 (true);
    // default (index di luar rentang) jatuh ke @5 → lanjut pemeriksaan berikut.
    const TRUE_CHARS: [i32; 15] = [
        10, 13, 33, 40, 41, 44, 46, 47, 59, 91, 92, 93, 123, 124, 125,
    ];
    if c <= 65280 {
        let idx = c - 10;
        if (idx as u32) <= 116 {
            return TRUE_CHARS.contains(&c);
        }
        let off = c - 12289;
        if (off as u32) > 12 {
            return c == 12539;
        }
        if (1i32.wrapping_shl(off as u32)) & 6147 == 0 {
            return c == 12539;
        }
        return true;
    }
    let off = c - 65281;
    // select: cond=(off <=u 26) ? ((1<<off)&67125633 != 0) : 1
    let sel = if (off as u32) <= 26 {
        (1i32.wrapping_shl(off as u32)) & 67125633 != 0
    } else {
        true
    };
    if sel {
        return true;
    }
    if ((c - 65371) as u32) < 3 {
        return true;
    }
    c == 65509
}

/// WAT `2672`: bandingkan `f128` `(lo, hi)` dengan `f64` bit-pattern `i64`.
///
/// Hasil `-1` bila lebih kecil, `0` sama, `1` lebih besar/NaN.
#[must_use]
pub fn cmp_f128_f64(a_lo: i64, a_hi: i64, b_bits: i64) -> i32 {
    let mut res = -1i32;
    'outer: {
        let ah = (a_hi & i64::MAX) as u64;
        let bh = (b_bits & i64::MAX) as u64;
        const INF: u64 = 9223090561878065152;
        if ah > INF || (ah == INF && a_lo != 0) {
            break 'outer;
        }
        if bh > INF && bh != INF {
            break 'outer;
        }
        if a_lo | a_hi | b_bits == 0 {
            return 0;
        }
        if a_hi & b_bits >= 0 {
            if a_hi != b_bits && a_hi < b_bits {
                break 'outer;
            }
            return i32::from(a_lo | a_hi ^ b_bits != 0);
        }
        let cond = if a_hi == b_bits {
            a_lo != 0
        } else {
            a_hi > b_bits
        };
        if cond {
            break 'outer;
        }
        res = i32::from(a_lo | a_hi ^ b_bits != 0);
    }
    res
}

/// WAT `2542`: geser kiri logis `i64` dengan perilaku WAT.
///
/// Bila `shift < 0` dan `<u -63` (yaitu bukan negasi kecil), hasil `0`.
/// Bila `shift < 0` tetapi `>=u -63`, hasil `value >>u -shift`.
/// Bila `shift >= 0`, hasil `value << shift` hanya bila `shift <=u 63`, selain itu `0`.
#[must_use]
pub fn shl_i64_wat(value: i64, shift: i64) -> i64 {
    if shift < 0 {
        if (shift as u64) < (-63i64 as u64) {
            return 0;
        }
        return ((value as u64) >> ((-shift) as u32 & 63)) as i64;
    }
    if (shift as u64) <= 63 {
        value.wrapping_shl(shift as u32)
    } else {
        0
    }
}

/// WAT `2623`: klasifikasi eksponen `f32` dari pola bit mentah `i32`.
///
/// Ambil byte eksponen `(bits >> 23) & 255`.
/// - `< 127` → `0`
/// - `> 150` → `2`
/// - selain itu: bit `n = 1 << (150 - exp)`; bila `bits & (n - 1) != 0` → `0`,
///   bila tidak → `1` jika `bits & n != 0`, `2` jika `bits & n == 0`.
#[must_use]
pub fn classify_f32_exponent(bits: i32) -> i32 {
    let exp = (bits as u32 >> 23) & 255;
    if exp < 127 {
        return 0;
    }
    if exp > 150 {
        return 2;
    }
    let n = 1i32.wrapping_shl(150 - exp);
    if bits & n.wrapping_sub(1) != 0 {
        return 0;
    }
    if bits & n != 0 { 1 } else { 2 }
}

/// WAT `393`: geser sudut (derajat, wrap 360) menuju `target` paling jauh
/// `max_delta`, memilih arah putar terpendek.
///
/// Langkah = `min(max_delta, |target - current|)`. Bila selisih sudut (`|delta|`,
/// sebelum pemilihan arah) kurang dari 180, gerak biasa naik/turun. Bila `|delta|`
/// minimal 180, gerak "menurun" (current - step) dibalik menjadi arah naik dan
/// hasil akhir di-wrap: loop `>= 360` dikurangi 360, dan hasil di bawah 0 ditambah 360.
#[must_use]
pub fn move_towards_angle(current: f32, target: f32, max_delta: f32) -> f32 {
    let delta_abs = (target - current).abs();
    let step = if max_delta > delta_abs {
        delta_abs
    } else {
        max_delta
    };
    if delta_abs < 180.0 {
        if target > current {
            current + step
        } else {
            current - step
        }
    } else if target < current {
        let mut angle = current + step;
        while angle >= 360.0 {
            angle += -360.0;
        }
        angle
    } else {
        let angle = current - step;
        if angle < 0.0 { angle + 360.0 } else { angle }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sprite_atlas_uv_applies_inset_and_independent_flips() {
        for (flip, expected) in [
            ([false, false], [65.0, 49.0, 95.0, 63.0]),
            ([true, false], [95.0, 49.0, 65.0, 63.0]),
            ([false, true], [65.0, 63.0, 95.0, 49.0]),
            ([true, true], [95.0, 63.0, 65.0, 49.0]),
        ] {
            assert_eq!(
                sprite_atlas_uv_pixels([32.0, 16.0], [2, 3], 1, flip),
                expected
            );
        }
        // Inset besar tidak dijepit, meskipun kedua ujungnya bersilangan.
        assert_eq!(
            sprite_atlas_uv_pixels([3.0, 2.0], [-2, 1], 4, [false; 2]),
            [-2.0, 6.0, -7.0, 0.0]
        );
    }

    #[test]
    fn sprite_atlas_uv_preserves_wrapping_and_f32_rounding() {
        assert_eq!(
            sprite_atlas_uv_pixels([32.0, 16.0], [0, 0], i32::MIN, [false; 2]),
            [-2147483648.0; 4]
        );
        assert_eq!(
            sprite_atlas_uv_pixels([1.0, 1.0], [16_777_216, 0], 1, [false; 2]),
            [16_777_216.0, 1.0, 16_777_214.0, 0.0]
        );
        assert_eq!(
            sprite_atlas_uv_pixels([-f32::from_bits(1), 1.0], [0, 0], 0, [true, false])[0]
                .to_bits(),
            0x8000_0001
        );
    }

    #[test]
    fn tile_catalog_uses_separate_ids_after_aliased_write() {
        let mut entries = [[0; TILE_CATALOG_ENTRY_SIZE]; 3];
        entries[0][164] = 8;
        entries[1][320] = 2;
        entries[2][320] = 1;
        entries[2][324..328].copy_from_slice(&3_i32.to_le_bytes());
        entries[2][328..332].copy_from_slice(&(-4_i32).to_le_bytes());
        let catalog = TileRenderCatalog(&entries);
        assert_eq!(catalog.layout_flags(-1), 0);
        assert_eq!(catalog.layout_flags(0), 8);
        assert_eq!(catalog.anchor_offset(1), None);
        assert_eq!(catalog.anchor_offset(2), Some([3, -4]));
        assert_eq!(catalog.anchor_offset(3), None);

        let mut record = [0_u8; 312];
        for (offset, value) in [(56, f32::from_bits(2)), (308, 0.25)] {
            record[offset..offset + 4].copy_from_slice(&value.to_ne_bytes());
        }
        record[96] = 1;
        record[277] = 1;
        let src = record.as_mut_ptr();
        // SAFETY: Kedua rentang berada dalam rekaman lokal yang terinisialisasi.
        unsafe {
            tile_render_position_from_record(
                src.add(96).cast(),
                src,
                || catalog.layout_flags(0),
                |item| catalog.anchor_offset(item),
            );
        }
        assert_eq!(f32::from_ne_bytes(record[96..100].try_into().unwrap()), 3.0);
        assert_eq!(
            f32::from_ne_bytes(record[100..104].try_into().unwrap()),
            -4.0
        );
    }

    #[test]
    fn tile_render_anchor_snaps_with_signed_truncation() {
        let bounds = [-31.5, 33.25, -0.5, 47.0];
        assert_eq!(
            tile_render_anchor(bounds, 1.25, false, 0, None),
            [27.5, 46.0]
        );
        assert_eq!(
            tile_render_anchor(bounds, 1.25, true, 12058, Some([99, 99])),
            [23.5, 49.0]
        );
    }

    #[test]
    fn tile_render_position_corrects_height_on_both_paths() {
        let anchor = TileRenderAnchor {
            bounds: [-31.5, 33.25, -0.5, 47.0],
            horizontal_shift: 1.25,
            flipped: true,
            item: 42,
            metadata_offset: Some([3, -4]),
        };
        let position =
            |anchor, flags| tile_render_position([8.0, 19.0], [2.0, -3.0], 0.25, anchor, flags);
        assert_eq!(position(None, 0x04), [10.0, 16.0]);
        assert_eq!(position(None, 0x0c), [10.0, 8.0]);
        assert_eq!(position(Some(anchor), 0x04), [14.5, 42.0]);
        assert_eq!(position(Some(anchor), 0x0c), [14.5, 34.0]);
        assert_eq!(
            tile_render_position([-0.0; 2], [-0.0; 2], f32::INFINITY, None, 0).map(f32::to_bits),
            [0x8000_0000; 2]
        );
    }

    #[test]
    fn tile_render_anchor_metadata_y_is_not_mirrored() {
        assert_eq!(
            tile_adjust_render_anchor([10.0, 20.0], 42, true, Some([3, -4])),
            [7.0, 16.0]
        );
        assert_eq!(
            tile_adjust_render_anchor([10.0, 20.0], 42, false, Some([3, -4])),
            [13.0, 16.0]
        );
        assert_eq!(
            tile_adjust_render_anchor([-0.0, -0.0], 42, true, None).map(f32::to_bits),
            [0x8000_0000; 2]
        );
    }

    #[test]
    fn tile_pixels_use_unsigned_indices_and_half_cell_offset() {
        let tile = [0, 0, 0, 0, 0, 0, 0, 255];
        let mut out = [0.0; 2];
        // SAFETY: Kedua array berukuran 8 byte dan tidak bertumpang tindih.
        unsafe { tile_to_pixels::<false>(out.as_mut_ptr(), tile.as_ptr()) };
        assert_eq!(out.map(f32::to_bits), [0, 8160.0_f32.to_bits()]);
        // SAFETY: Rentang sama dengan panggilan sebelumnya.
        unsafe { tile_to_pixels::<true>(out.as_mut_ptr(), tile.as_ptr()) };
        assert_eq!(out, [16.0, 8176.0]);
    }

    #[test]
    fn tile_pixels_read_y_after_aliased_x_store() {
        let mut bytes = [0_u8; 13];
        bytes[6] = 255;
        bytes[7] = 1;
        let tile = bytes.as_mut_ptr();
        // SAFETY: Keluaran byte 5–12 dan masukan byte 0–7 valid.
        let out = unsafe { tile.add(5).cast::<f32>() };
        // SAFETY: Aliasing dan alamat tidak sejajar didukung oleh helper.
        unsafe { tile_to_pixels::<true>(out, tile) };
        let stored_x = 8176.0_f32;
        let reloaded_y = f32::from(stored_x.to_ne_bytes()[2]);
        assert_eq!(bytes[5..9], stored_x.to_ne_bytes());
        assert_eq!(bytes[9..13], (reloaded_y * 32.0 + 16.0).to_ne_bytes());
    }

    #[test]
    fn tile_grid_bounds_keep_signed_coordinates_and_reload_aliased_width() {
        let mut bytes = [0_u8; 37];
        let base = bytes.as_mut_ptr();
        // SAFETY: Tile berada pada byte 1–36, rekaman kisi pada byte 3–10.
        unsafe { tile_set_grid_bounds(base.add(1), -1, 2, base.add(3)) };
        assert_eq!(&bytes[7..11], &[255, 2, 253, 5]);
        let bounds = [21, 25, 29, 33]
            .map(|offset| f32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap()));
        assert_eq!(bounds, [-32.0, 64.0, 0.0, 96.0]);
    }

    #[test]
    fn point_transform_round_trips_negative_scale_and_offsets() {
        let transform = PointTransform2d {
            origin: [2.0, 3.0],
            scale: [2.0, -4.0],
            offset: [1.0, -2.0],
        };
        assert_eq!(transform.forward([10.0, 9.0]), [18.0, -16.0]);
        assert_eq!(transform.inverse([18.0, -16.0]), [10.0, 9.0]);
    }

    #[test]
    fn point_transform_inverse_multiplies_by_rounded_reciprocal() {
        let transform = PointTransform2d {
            origin: [0.0; 2],
            scale: [3.0, -0.0],
            offset: [0.0; 2],
        };
        assert_eq!(
            transform.inverse([7.0, 1.0]),
            [2.333_333_5, f32::NEG_INFINITY]
        );
        assert!(transform.inverse([7.0, 0.0])[1].is_nan());
    }

    #[test]
    fn coordinate_quantization_truncates_before_normalization() {
        assert_eq!(quantize_x_320(0.75, 10), 7.0 / 320.0);
        assert_eq!(quantize_y_480(-0.75, 10), -7.0 / 480.0);
        assert_eq!(quantize_x_768(0.75, -10), -7.0 / 768.0);
        assert_eq!(quantize_y_1024(-0.75, -10), 7.0 / 1024.0);
    }

    #[test]
    fn coordinate_quantization_saturates_and_maps_nan_to_positive_zero() {
        assert_eq!(quantize_x_320(f32::INFINITY, 1), 2_147_483_648.0 / 320.0);
        assert_eq!(quantize_y_480(f32::MAX, -2), -2_147_483_648.0 / 480.0);
        assert_eq!(quantize_x_768(f32::NAN, 1).to_bits(), 0);
        assert_eq!(quantize_y_1024(-0.25, 1).to_bits(), 0);
    }

    #[test]
    fn split_rect_records_preserve_inputs_when_output_aliases_them() {
        for (build, xy, wh) in [
            (
                rect_from_record_669 as unsafe fn(*mut f32, *const f32),
                1,
                11,
            ),
            (rect_from_record_2726, 7, 9),
        ] {
            let mut record = [99.0_f32; 16];
            record[xy..xy + 2].copy_from_slice(&[-0.0, -2.0]);
            record[wh..wh + 2].copy_from_slice(&[5.0, -3.0]);
            let ptr = record.as_mut_ptr();
            // Keluaran menimpa slot ukuran, tetapi ukuran sudah dibaca.
            unsafe { build(ptr.add(wh), ptr) };
            assert_eq!(&record[wh..wh + 4], &[-0.0, -2.0, 5.0, -5.0]);
            assert_eq!(record[wh].to_bits(), (-0.0_f32).to_bits());
        }
    }

    #[test]
    fn square_record_reads_y_after_storing_x() {
        let mut record = [99.0, 3.0, -5.0, 0.0, 0.0, 0.0];
        let ptr = record.as_mut_ptr();
        unsafe { rect_square16_from_record(ptr.add(2), ptr) };
        assert_eq!(&record[2..], &[3.0, 3.0, 19.0, 19.0]);
    }

    #[test]
    fn translation_reloads_delta_when_it_aliases_the_rectangle() {
        let mut rect = [1.0_f32, 2.0, 7.0, 8.0];
        let ptr = rect.as_mut_ptr();
        // Kedua rentang menunjuk ke array yang sama; fungsi tidak membuat referensi.
        unsafe { translate_rect_in_place(ptr, ptr) };
        assert_eq!(rect, [2.0, 4.0, 9.0, 12.0]);
    }

    #[test]
    fn xywh_conversion_observes_partial_aliasing() {
        let mut values = [2.0_f32, 3.0, 7.0, 11.0, 0.0];
        let ptr = values.as_mut_ptr();
        // Kedua rentang berada di array; keluaran bergeser satu slot.
        unsafe { rect_from_xywh(ptr.add(1), ptr) };
        assert_eq!(values, [2.0, 2.0, 2.0, 4.0, 6.0]);
    }

    #[test]
    fn expand_reads_margins_in_wat_order() {
        let mut values = [2.0_f32, 5.0, 11.0, 17.0, 23.0];
        let ptr = values.as_mut_ptr();
        // Margin kanan membaca nilai atas sebelum nilai atas ditulis ulang.
        unsafe { rect_expand(ptr.add(1), ptr) };
        assert_eq!(values, [2.0, 3.0, 8.0, 28.0, 51.0]);
    }

    #[test]
    fn record_size_keeps_signed_extents_even_when_output_overwrites_right() {
        let mut record = [99.0_f32, 98.0, 8.0, -2.0, 3.0, 5.0];
        let ptr = record.as_mut_ptr();
        // Penulisan tinggi menimpa batas kanan yang sudah dibaca.
        unsafe { rect_record_size(ptr.add(3), ptr) };
        assert_eq!(record, [99.0, 98.0, 8.0, -5.0, 7.0, 5.0]);
    }

    #[test]
    fn anchor_mode_controls_when_aliased_height_is_read() {
        let size = [8.0, -0.0];
        let mut out = [1.0; 2];
        unsafe { layout_anchor_offset(out.as_mut_ptr(), size.as_ptr(), 1) };
        assert_eq!(
            out.map(f32::to_bits),
            [4.0_f32.to_bits(), (-0.0_f32).to_bits()]
        );

        let mut values = [8.0, 12.0, 0.0];
        let ptr = values.as_mut_ptr();
        unsafe { layout_anchor_offset(ptr.add(1), ptr, 2) };
        assert_eq!(values, [8.0, 4.0, 4.0]);

        let mut values = [8.0, 12.0, 0.0];
        let ptr = values.as_mut_ptr();
        unsafe { layout_anchor_offset(ptr.add(1), ptr, 8) };
        assert_eq!(values, [8.0, 8.0, 6.0]);
    }

    #[test]
    fn integer_layout_wraps_bounds_instead_of_clamping() {
        let bounds = [i32::MIN, 3, i32::MAX, 5];
        assert_eq!(
            layout_rect_i32_expand(bounds, 1, -2),
            [i32::MAX, 5, i32::MIN, 3]
        );
        assert_eq!(
            layout_rect_i32_translate(bounds, 1, -2),
            [i32::MIN + 1, 1, i32::MIN, 3]
        );
    }

    #[test]
    fn length_matches_pythagoras() {
        assert_eq!(vec2_length(3.0, 4.0), 5.0);
        assert_eq!(vec2_length(-3.0, -4.0), 5.0);
        assert_eq!(vec2_length(0.0, 0.0), 0.0);
    }

    #[test]
    fn distance_is_symmetric_and_zero_on_same_point() {
        assert_eq!(vec2_distance(1.0, 2.0, 4.0, 6.0), 5.0);
        assert_eq!(vec2_distance(4.0, 6.0, 1.0, 2.0), 5.0);
        assert_eq!(vec2_distance(1.0, 2.0, 1.0, 2.0), 0.0);
    }

    #[test]
    fn overflowing_square_becomes_infinity() {
        assert!(vec2_length(f32::MAX, 0.0).is_infinite());
    }

    #[test]
    fn overlapping_rectangles() {
        assert!(rect_overlaps([0.0, 0.0, 10.0, 10.0], [1.0, 1.0, 9.0, 9.0]));
        assert!(rect_overlaps(
            [0.0, 0.0, 10.0, 10.0],
            [0.0, 0.0, 10.0, 10.0]
        ));
        // Sisi yang hanya bersentuhan bukan tumpang tindih.
        assert!(!rect_overlaps(
            [0.0, 0.0, 10.0, 10.0],
            [10.0, 1.0, 11.0, 9.0]
        ));
        assert!(!rect_overlaps(
            [0.0, 10.0, 10.0, 20.0],
            [1.0, 1.0, 9.0, 10.0]
        ));
        assert!(!rect_overlaps(
            [0.0, 0.0, 10.0, 10.0],
            [1.0, 10.0, 9.0, 11.0]
        ));
    }

    #[test]
    fn atan2f_preserves_signed_zero_and_negative_axis() {
        for (y, x, bits) in [
            (0.0, 0.0, 0),
            (-0.0, 0.0, 0x8000_0000),
            (0.0, -0.0, 0x4049_0fdb),
            (-0.0, -0.0, 0xc049_0fdb),
            (-1.0, f32::INFINITY, 0x8000_0000),
            (f32::from_bits(1), -1.0, 0x4049_0fdb),
        ] {
            assert_eq!(atan2f(y, x).to_bits(), bits);
        }
    }

    #[test]
    fn atan2f_keeps_original_quadrants_and_distinct_saturation_paths() {
        for (y, x, bits) in [
            (1.0, 1.0, 0x3f49_0fdb),
            (-1.0, 1.0, 0xbf49_0fdb),
            (1.0, -1.0, 0x4016_cbe4),
            (-1.0, -1.0, 0xc016_cbe4),
            (f32::INFINITY, 1.0, 0x3fc9_0fda),
            (f32::INFINITY, 2.0, 0x3fc9_0fdb),
            (-f32::INFINITY, -f32::INFINITY, 0xc016_cbe4),
        ] {
            assert_eq!(atan2f(y, x).to_bits(), bits);
        }
        assert!(atan2f(f32::NAN, 1.0).is_nan());
        assert!(atan2f(1.0, f32::NAN).is_nan());
    }

    #[test]
    fn angle_degrees_uses_b_to_a_and_keeps_signed_zero() {
        assert_eq!(vec2_angle_degrees(3.0, 4.0, 3.0, 2.0), 90.0);
        assert_eq!(vec2_angle_degrees(3.0, 2.0, 3.0, 4.0), -90.0);
        assert_eq!(vec2_angle_degrees(3.0, 4.0, 5.0, 4.0), 180.0);
        assert_eq!(
            vec2_angle_degrees(1.0, -0.0, 0.0, 0.0).to_bits(),
            0x8000_0000
        );
    }

    #[test]
    fn signed_to_unit_endpoints_and_overflow() {
        assert_eq!(signed_to_unit(-1.0), 0.0);
        assert_eq!(signed_to_unit(1.0), 1.0);
        assert_eq!(signed_to_unit(0.0), 0.5);
        assert_eq!(signed_to_unit(3.0), 2.0);
        assert_eq!(signed_to_unit(-3.0), -1.0);
    }

    #[test]
    fn vec2_normalize_scales_and_leaves_zero_vector_untouched() {
        let mut vec = [3.0_f32, 4.0];
        unsafe { vec2_normalize_in_place(vec.as_mut_ptr()) };
        assert_eq!(vec, [0.6, 0.8]);

        // Nol bertanda tetap nol, dan `-0.0` dibutuhkan sebagai nol.
        let mut zero = [-0.0_f32, 0.0];
        unsafe { vec2_normalize_in_place(zero.as_mut_ptr()) };
        assert_eq!(zero.map(f32::to_bits), [0x8000_0000, 0]);
    }

    #[test]
    fn vec2_normalize_keeps_nan_because_it_differs_from_zero() {
        let mut vec = [f32::NAN, 1.0];
        unsafe { vec2_normalize_in_place(vec.as_mut_ptr()) };
        assert!(vec[0].is_nan());
    }

    #[test]
    fn rect_translate_scalars_matches_wat_store_order() {
        let mut rect = [-0.0_f32, 2.0, 7.0, -3.0];
        unsafe { rect_translate_scalars(rect.as_mut_ptr(), 1.0, -2.0) };
        assert_eq!(rect, [1.0, 0.0, 8.0, -5.0]);
        // Penjumlahan `skalar + muatan` menyimpan tanda `-0.0`.
        assert_eq!(rect[1].to_bits(), 0);
    }

    #[test]
    fn acosf_handles_unit_interval_endpoints_and_out_of_range() {
        assert_eq!(acosf(1.0).to_bits(), 0);
        assert_eq!(acosf(-1.0).to_bits(), ACOS_PI);
        assert_eq!(acosf(0.0).to_bits(), ACOS_PI_OVER_2);
        assert_eq!(acosf(-0.0).to_bits(), ACOS_PI_OVER_2);
        assert_eq!(acosf(f32::from_bits(1)).to_bits(), ACOS_PI_OVER_2);
        for x in [2.0, -2.0, f32::INFINITY, f32::NEG_INFINITY, f32::NAN] {
            assert!(acosf(x).is_nan(), "acosf({x}) seharusnya NaN");
        }
    }

    #[test]
    fn acosf_is_decreasing_on_positive_half() {
        // Nilai monoton turun dari PI/2 menuju 0; bandingkan urutannya saja.
        let samples = [0.0, 0.125, 0.25, 0.5, 0.75, 0.999_999];
        let values: Vec<f32> = samples.iter().map(|&x| acosf(x)).collect();
        assert!(values.windows(2).all(|w| w[0] > w[1]));
        assert!((acosf(0.5) - core::f32::consts::FRAC_PI_3).abs() < 1e-6);
    }

    #[test]
    fn move_towards_matches_wat() {
        // Referensi dari harness wasm2wat+node pada badan WAT 390.
        let cases: [(f32, f32, f32, f32); 7] = [
            (10.0, 0.0, 3.0, 7.0),
            (0.0, 10.0, 3.0, 3.0),
            (10.0, 12.0, 3.0, 12.0),
            (0.0, 0.0, 3.0, 0.0),
            (5.0, 5.0, 3.0, 5.0),
            (100.0, 0.0, 5.0, 95.0),
            (0.0, 100.0, 5.0, 5.0),
        ];
        for (current, target, max_delta, expected) in cases {
            assert_eq!(
                move_towards(current, target, max_delta).to_bits(),
                expected.to_bits(),
                "move_towards({current}, {target}, {max_delta})"
            );
        }
    }

    #[test]
    fn lerp_random_matches_wat() {
        // Referensi bit f32 dari harness wasm2wat+node pada badan WAT 362.
        let mut state: i64 = 0;
        let expected: [u32; 8] = [
            0,
            1_051_763_688,
            1_061_204_365,
            1_061_926_390,
            1_061_618_481,
            1_044_496_748,
            1_040_446_839,
            1_058_704_255,
        ];
        for want in expected {
            let (got, next) = lerp_random(0.0, 1.0, state);
            assert_eq!(got.to_bits(), want, "seed 0 bit {want}");
            state = next;
        }
        // Seed 12345 pada rentang [-10, 10].
        let mut state: i64 = 12_345;
        let expected: [u32; 5] = [
            3_239_441_964,
            1_043_458_368,
            3_239_407_573,
            3_232_538_916,
            1_082_944_032,
        ];
        for want in expected {
            let (got, next) = lerp_random(-10.0, 10.0, state);
            assert_eq!(got.to_bits(), want, "seed 12345 bit {want}");
            state = next;
        }
    }

    #[test]
    fn item_scale_matches_wat() {
        // Referensi dari harness wasm2wat+node pada badan WAT 5631.
        // Urutan: (kind, count, hasil).
        let cases: [(i32, i32, f32); 8] = [
            (0, 0, 1.0),
            (0, 5, 1.0),
            (20, 5, 0.024_999_999),
            (20, 0, 1.0),
            (1, 100, 1.0),
            (0, -3, 1.0),
            (20, -3, 1.0),
            (7, 3, 1.0),
        ];
        for (kind, count, expected) in cases {
            assert_eq!(
                item_scale(kind, count).to_bits(),
                expected.to_bits(),
                "item_scale({kind}, {count})"
            );
        }
    }

    #[test]
    fn scale_high_res_matches_wat() {
        // Referensi dari harness wasm2wat+node pada badan WAT 1324.
        // (width, height, nilai) -> bit f32.
        let cases: [(i32, i32, f32, u32); 8] = [
            (480, 480, 1.0, 1.0_f32.to_bits()),
            (480, 480, -3.0, (-3.0_f32).to_bits()),
            (481, 480, 1.0, 2.028_125_f32.to_bits()),
            (800, 600, 0.5, 1.012_5_f32.to_bits()),
            (800, 600, 320.0, 649.0_f32.to_bits()),
            (320, 240, 0.5, 0.5_f32.to_bits()),
            (1920, 1080, -3.0, (-6.084_375_f32).to_bits()),
            (480, 481, 1.0, 2.028_125_f32.to_bits()),
        ];
        for (width, height, value, want) in cases {
            assert_eq!(
                scale_high_res(value, width, height).to_bits(),
                want,
                "scale_high_res({value}, {width}, {height})"
            );
        }
    }

    #[test]
    fn flag_to_scale_matches_wat() {
        assert_eq!(flag_to_scale(8).to_bits(), 0.0_f32.to_bits());
        assert_eq!(flag_to_scale(7).to_bits(), 1.0_f32.to_bits());
        assert_eq!(flag_to_scale(0).to_bits(), 1.0_f32.to_bits());
    }

    #[test]
    fn rect_corner_delta_matches_wat() {
        // Referensi dari harness wat2wasm+node pada badan WAT 6162.
        let cases: [[f32; 10]; 3] = [
            [0.0, 0.0, 10.0, 20.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0],
            [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            [
                0.0, 0.0, 300.0, 400.0, 100.0, 200.0, 500.0, 600.0, 700.0, 800.0,
            ],
        ];
        // Harness melaporkan `[offset0, offset4]`; `out` di sini `[offset4, offset0]`.
        let want: [[f32; 2]; 3] = [[-18.0, -9.0], [0.0, 0.0], [-200.0, -200.0]];
        for (input, expected) in cases.iter().zip(want) {
            let rec = [input[0], input[1], input[2], input[3], input[4], input[5]];
            let mut out = [0.0_f32; 2];
            let got = rect_corner_delta(&mut out, &rec);
            assert_eq!(got[0].to_bits(), expected[0].to_bits(), "out0 {input:?}");
            assert_eq!(got[1].to_bits(), expected[1].to_bits(), "out1 {input:?}");
        }
    }

    #[test]
    fn small_int_helpers_match_wat() {
        // Referensi dari harness wat2wasm+node: WAT 4792, 5443, 5437, 5584, 5971.
        for (state, want) in [(0, 38), (1, 41), (12345, 584), (-7, 15)] {
            assert_eq!(lcg_rand_range(state, 1000), want, "4792({state})");
        }
        assert_eq!(lcg_rand_range(0, 7), 3);
        assert_eq!(lcg_rand_range(1, 7), 6);
        for (value, want) in [(0, true), (1, false), (2, true), (3, false), (-1, false)] {
            assert_eq!(is_even(value), want, "5443({value})");
        }
        for (value, want) in [
            (0, true),
            (1, true),
            (2, true),
            (3, false),
            (4, true),
            (8, true),
            (12, false),
        ] {
            assert_eq!(is_power_of_two_or_zero(value), want, "5437({value})");
        }
        for (value, want) in [(0, 334_048), (1, 334_064), (5, 334_128)] {
            assert_eq!(scale_index_16(value), want, "5584({value})");
        }
        for (x, y, want) in [(0, 0, 580), (1, 2, 1181), (3, 5, 2083)] {
            assert_eq!(grid_row_offset(x, y), want, "5971({x},{y})");
        }
    }

    #[test]
    fn int_select_helpers_match_wat() {
        // Referensi dari harness wat2wasm+node: WAT 3655,3644,3639,3641,3652,3654,3672,2579,4048,6330.
        assert_eq!(non_negative_or(1, 2), 1);
        assert_eq!(non_negative_or(-3, 9), 9);
        assert_eq!(non_negative_or(0, -1), 0);
        assert_eq!(select_small_byte(5, 200), 5);
        assert_eq!(select_small_byte(-1, 100), 100);
        for (value, want) in [(65, 65), (97, 65), (95, 95), (123, 123), (200, 200)] {
            assert_eq!(ascii_to_upper(value), want, "3639({value})");
            assert_eq!(ascii_to_upper_masked(value), want, "3652({value})");
        }
        for (value, want) in [(65, 97), (97, 97), (91, 91), (123, 123), (200, 200)] {
            assert_eq!(ascii_to_lower(value), want, "3641({value})");
            assert_eq!(ascii_to_lower_masked(value), want, "3654({value})");
        }
        assert_eq!(unsigned_span_min(3, 10, 7), 7);
        assert_eq!(unsigned_span_min(10, 3, 7), 7);
        assert_eq!(unsigned_span_min(5, 5, 2), 0);
        assert_eq!(unsigned_span_min(0, 4, 6), 4);
        assert_eq!(swap_low_bytes(0), 0);
        assert_eq!(swap_low_bytes(1), 256);
        assert_eq!(swap_low_bytes(258), 513);
        assert_eq!(swap_low_bytes(0x1234), 0x3412);
        assert_eq!(swap_low_bytes(0xffff), 0xffff);
        assert_eq!(rotate_xor_mask(0) as u32, 0);
        assert_eq!(rotate_xor_mask(1) as u32, 16_777_216);
        assert_eq!(rotate_xor_mask(0x1234_5678) as u32, 2_018_915_346);
        assert_eq!(rotate_xor_mask(-1) as u32, u32::MAX);
        assert_eq!(grid_row_offset_2248(0, 0), 2248);
        assert_eq!(grid_row_offset_2248(1, 2), 2849);
        assert_eq!(grid_row_offset_2248(3, 5), 3751);
    }

    #[test]
    fn is_special_tile_id_matches_wat() {
        // Referensi dari harness wat2wasm+node pada badan WAT 707.
        let member = [
            2216, 6298, 6966, 7100, 8898, 8900, 8902, 8904, 10066, 10236, 11168, 12890, 13058,
            13264,
        ];
        for id in member {
            assert!(is_special_tile_id(id), "{id} harus anggota");
        }
        for id in [8899, 8901, 8906, 8908, 0, -5, 10065, 12889] {
            assert!(!is_special_tile_id(id), "{id} harus bukan anggota");
        }
    }

    #[test]
    fn id_membership_lists_match_wat() {
        // Referensi dari harness wat2wasm+node pada badan WAT 1996, 1371, 5438,
        // 5445, 5447, 5448, 1025, dan 1673.
        for (id, want) in [
            (10066, true),
            (10236, true),
            (12890, true),
            (13058, true),
            (13264, true),
            (8898, false),
            (8900, false),
            (8902, false),
            (8904, false),
            (11168, false),
            (2216, false),
            (6298, false),
            (6966, false),
            (7100, false),
            (10065, false),
            (0, false),
            (-1, false),
        ] {
            assert_eq!(is_special_tile_id_1996(id), want, "1996({id})");
        }
        for (id, want) in [
            (7102, true),
            (7216, true),
            (8496, true),
            (11814, true),
            (7101, false),
            (7103, false),
            (8495, false),
            (8497, false),
            (-1, false),
        ] {
            assert_eq!(is_special_tile_id_1371(id), want, "1371({id})");
        }
        for (id, want) in [
            (1950, true),
            (2230, true),
            (3650, true),
            (3666, true),
            (3649, false),
            (3667, false),
            (1949, false),
            (2231, false),
        ] {
            assert_eq!(is_special_tile_id_5438(id), want, "5438({id})");
        }
        assert!(is_id_2974(2974));
        assert!(!is_id_2974(2973));
        for (id, want) in [(3442, true), (3696, true), (3443, false), (3695, false)] {
            assert_eq!(is_id_3442_or_3696(id), want, "5447({id})");
        }
        for (id, want) in [
            (2048, true),
            (2064, true),
            (3788, true),
            (2049, false),
            (2063, false),
            (2065, false),
            (3787, false),
            (3789, false),
        ] {
            assert_eq!(is_id_2048_range_or_3788(id), want, "5448({id})");
        }
        for (id, want) in [
            (1740, true),
            (1496, true),
            (1758, true),
            (2574, true),
            (3230, true),
            (1739, false),
            (1741, false),
            (1757, false),
            (1759, false),
            (2573, false),
        ] {
            assert_eq!(is_id_1025(id), want, "1025({id})");
        }
        // Tabel br_table 8..=103 dan rentang 164..=192 (mask 0x10000003).
        // `1` = bukan anggota, `0` = anggota atau di luar 1..=255.
        for (id, want) in [
            (8, false),
            (13, false),
            (18, false),
            (20, false),
            (27, false),
            (36, false),
            (45, false),
            (91, false),
            (92, false),
            (93, false),
            (114, false),
            (115, false),
            (164, false),
            (165, false),
            (192, false),
            (1, true),
            (7, true),
            (9, true),
            (12, true),
            (14, true),
            (19, true),
            (21, true),
            (26, true),
            (28, true),
            (44, true),
            (46, true),
            (90, true),
            (94, true),
            (113, true),
            (116, true),
            (163, true),
            (166, true),
            (191, true),
            (193, true),
            (255, true),
            (0, false),
            (256, false),
            (257, false),
            (-1, false),
        ] {
            assert_eq!(is_excluded_id_1673(id), want, "1673({id})");
        }
    }

    #[test]
    fn leap_year_matches_wat_2570() {
        // WAT: offset = year - 2000 (kecuali year > 2147481747), tolak `offset & 3`,
        // lalu `(offset + 1900) % 100 != 0` diterima, sisanya `% 400 == 0`.
        let want = |year: i32| {
            let offset = if year > 2_147_481_747 {
                year
            } else {
                year.wrapping_sub(2000)
            };
            if offset & 3 != 0 {
                return false;
            }
            let shifted = offset.wrapping_add(1900);
            if shifted % 100 != 0 {
                return true;
            }
            shifted % 400 == 0
        };
        for year in [
            2000, 2004, 2008, 1900, 1904, 1996, 2100, 2400, 4, 0, -4, 1901,
        ] {
            assert_eq!(is_leap_year_2570(year), want(year), "2570({year})");
        }
        // Nilai acuan dari eksekusi WAT asli.
        assert_eq!(is_leap_year_2570(2000), false);
        assert_eq!(is_leap_year_2570(2004), true);
        assert_eq!(is_leap_year_2570(1900), false);
        assert_eq!(is_leap_year_2570(2100), true);
        assert_eq!(is_leap_year_2570(i32::MAX), want(i32::MAX));
        assert_eq!(is_leap_year_2570(2_147_481_747), want(2_147_481_747));
    }

    #[test]
    fn mask_item_index_matches_wat_2081() {
        // WAT: bila `bit & 61440 != 0` dan `popcnt(bit) == 1`, `bit` diganti
        // `ctz(bit) + 650` bila `(ctz & 28) == 12`, selain itu tetap.
        let want = |base: i32, bit: i32| {
            let bit = if bit & 61440 != 0 && bit.count_ones() == 1 {
                let ctz = bit.trailing_zeros() as i32;
                if ctz & 28 == 12 { ctz + 650 } else { bit }
            } else {
                bit
            };
            base.wrapping_add(bit.wrapping_mul(16)).wrapping_sub(7972)
        };
        for base in [0, 100, -5, 7972, i32::MIN, i32::MAX] {
            for bit in [
                0,
                1,
                0x0fff,
                0x1000,
                0x2000,
                0x4000,
                0x8000,
                0xe000,
                0x3000,
                0xf000,
                0xffff,
                i32::MIN,
                i32::MAX,
            ] {
                assert_eq!(
                    mask_item_index_2081(base, bit),
                    want(base, bit),
                    "2081({base},{bit})"
                );
            }
        }
        // Nilai acuan dari eksekusi WAT asli.
        assert_eq!(mask_item_index_2081(0, 0x2000), 2636);
        assert_eq!(mask_item_index_2081(0, 0x1000), 2620);
        assert_eq!(mask_item_index_2081(0, 0x4000), 2652);
        assert_eq!(mask_item_index_2081(0, 0x8000), 2668);
        assert_eq!(mask_item_index_2081(0, 0x3000), 188636);
    }

    #[test]
    fn canonical_item_id_matches_wat_3059() {
        // Pasangan dari eksekusi WAT asli untuk seluruh `0..=500100`.
        const MAPPED: [(i32, i32); 56] = [
            (39, 222),
            (44, 188),
            (45, 189),
            (46, 190),
            (47, 191),
            (59, 186),
            (61, 187),
            (91, 219),
            (92, 220),
            (93, 221),
            (96, 192),
            (127, 46),
            (256, 96),
            (257, 97),
            (258, 98),
            (259, 99),
            (260, 100),
            (261, 101),
            (262, 102),
            (263, 103),
            (264, 104),
            (265, 105),
            (266, 110),
            (267, 111),
            (268, 106),
            (269, 109),
            (270, 107),
            (271, 13),
            (277, 45),
            (278, 36),
            (279, 35),
            (280, 33),
            (281, 34),
            (500000, 27),
            (500004, 38),
            (500005, 40),
            (500006, 37),
            (500007, 39),
            (500011, 16),
            (500012, 18),
            (500013, 17),
            (500019, 112),
            (500020, 113),
            (500021, 114),
            (500022, 115),
            (500023, 116),
            (500024, 117),
            (500025, 118),
            (500026, 119),
            (500027, 120),
            (500028, 121),
            (500029, 122),
            (500030, 123),
            (500031, 124),
            (500032, 125),
            (500033, 126),
        ];
        for (id, want) in MAPPED {
            assert_eq!(canonical_item_id_3059(id), want, "3059({id})");
        }
        // ID di luar tabel dan dua rentang awal dikembalikan apa adanya.
        for id in [
            0, 40, 49, 62, 63, 94, 128, 135, 136, 272, 282, 500001, 500014, 500034, -1,
        ] {
            assert_eq!(canonical_item_id_3059(id), id, "3059({id})");
        }
    }

    #[test]
    fn classify_f32_exponent_matches_wat_2623() {
        use crate::geom::classify_f32_exponent;
        // Acuan dari eksekusi WAT asli lewat harness.
        let cases: [(i32, i32); 16] = [
            (0x0000_0000, 0),
            (0x0080_0000, 0),
            (0x00ff_ffff, 0),
            (0x3e80_0000, 0),
            (0x3f00_0000, 0),
            (0x3eff_ffff, 0),
            (0x3f00_0001, 0),
            (0x3f7f_ffff, 0),
            (0x3f80_0000, 1),
            (0x3f80_0001, 0),
            (0x4000_0000, 2),
            (0x4aff_ffff, 0),
            (0x4b00_0000, 2),
            (0x4b00_0001, 1),
            (0x4c00_0000, 2),
            (0x7f80_0000, 2),
        ];
        for (bits, want) in cases {
            assert_eq!(classify_f32_exponent(bits), want, "2623({bits:#x})");
        }
    }

    #[test]
    fn classify_f64_exponent_matches_wat_2624() {
        use crate::geom::classify_f64_exponent;
        // Acuan dari eksekusi WAT asli lewat harness.
        let cases: [(i64, i32); 12] = [
            (0x0000_0000_0000_0000, 0),
            (0x3fe0_0000_0000_0000, 0),
            (0x3ff0_0000_0000_0000, 1),
            (0x3ff0_0000_0000_0001, 0),
            (0x4000_0000_0000_0000, 2),
            (0x432f_ffff_ffff_ffff, 0),
            (0x4330_0000_0000_0000, 2),
            (0x4330_0000_0000_0001, 1),
            (0x7ff0_0000_0000_0000, 2),
            (-0x3ff0_0000_0000_0000, 2),
            (0x0000_0000_0000_0001, 0),
            (i64::MAX, 2),
        ];
        for (bits, want) in cases {
            assert_eq!(classify_f64_exponent(bits), want, "2624({bits:#x})");
        }
    }

    #[test]
    fn is_id_set_1986_matches_wat() {
        use crate::geom::is_id_set_1986;
        // Mask `0x55` pada offset `0..=6` → ID 7676, 7678, 7680, 7682; plus 9610.
        for id in 7670..7690 {
            let want = matches!(id, 7676 | 7678 | 7680 | 7682) || id == 9610;
            assert_eq!(is_id_set_1986(id), want, "1986({id})");
        }
        assert!(is_id_set_1986(9610));
        assert!(!is_id_set_1986(9611));
        assert!(!is_id_set_1986(7677));
    }

    #[test]
    fn round_f64_half_even_matches_wat_1504() {
        use crate::geom::round_f64_half_even;
        // Acuan dari eksekusi WAT asli lewat harness.
        let cases: [(f64, f64); 21] = [
            (0.0, 0.0),
            (-0.0, -0.0),
            (0.5, 1.0),
            (-0.5, -1.0),
            (1.5, 2.0),
            (2.5, 3.0),
            (-1.5, -2.0),
            (-2.5, -3.0),
            (0.499_999_999_999_999_94, 0.0),
            (1e300, 1e300),
            (4_503_599_627_370_496.0, 4_503_599_627_370_496.0),
            (1.000_000_000_000_000_2, 1.0),
            (-3.7, -4.0),
            (3.7, 4.0),
            (4_503_599_627_370_495.5, 4_503_599_627_370_496.0),
            (f64::NAN, f64::NAN),
            (f64::INFINITY, f64::INFINITY),
            (f64::NEG_INFINITY, f64::NEG_INFINITY),
            (5e-324, 0.0),
            (2f64.powi(-1075), 0.0),
            (1e-300, 0.0),
        ];
        for (x, want) in cases {
            let got = round_f64_half_even(x);
            assert!(
                (got.is_nan() && want.is_nan()) || got.to_bits() == want.to_bits(),
                "1504({x}) = {got}, mau {want}"
            );
        }
    }

    #[test]
    fn cmp_f128_matches_wat_1088() {
        use crate::geom::cmp_f128;
        // Acuan dari eksekusi WAT asli lewat harness.
        let cases: [(i64, i64, i64, i64, i32); 12] = [
            (0, 0, 0, 0, 0),
            (1, 0, 2, 0, -1),
            (2, 0, 1, 0, 1),
            (1, 0, 1, 0, 0),
            (-1, 0, 0, 0, 1),
            (0, -1, 0, 0, 1),
            (0, 0, 0, -1, 1),
            (-5, -1, -5, -1, 1),
            (5, 1, 5, 1, 0),
            (3, 0, 3, 1, -1),
            (1, 0x7ff8_0000_0000_0000, 0, 0, 1),
            (0, 0, 1, 0x7ff8_0000_0000_0000, -1),
        ];
        for (al, ah, bl, bh, want) in cases {
            assert_eq!(cmp_f128(al, ah, bl, bh), want, "1088({al},{ah},{bl},{bh})");
        }
    }

    #[test]
    fn cos_kernel_correction_1338_matches_wat() {
        use crate::geom::cos_kernel_correction_1338;
        // Acuan dari eksekusi WAT asli lewat harness (to_bits).
        let cases: [(f64, f64, i32, u64); 6] = [
            (0.0, 0.0, 0, 0x0000_0000_0000_0000),
            (0.5, 0.0, 0, 0x3fde_aee8_744b_05f0),
            (0.5, 1.0, 0, 0x3fde_aee8_744b_05f0),
            (1.0, 0.0, 1, 0x3fea_ed54_8f09_0e5c),
            (-1.0, 0.5, 3, 0xbfe2_ed54_8f09_0e5c),
            (10.0, 2.0, -1, 0x407b_2e2d_27c5_a1b4),
        ];
        for (x, y, k, bits) in cases {
            assert_eq!(
                cos_kernel_correction_1338(x, y, k).to_bits(),
                bits,
                "1338({x},{y},{k})"
            );
        }
    }

    #[test]
    fn cos_correction_f64_matches_wat_1340() {
        use crate::geom::cos_correction_f64;
        // Acuan dari eksekusi WAT asli lewat harness (to_bits).
        let cases: [(f64, f64, u64); 7] = [
            (0.0, 0.0, 0x3ff0_0000_0000_0000),
            (0.5, 0.0, 0x3fec_1528_065b_7d50),
            (0.5, 1.0, 0x3fd8_2a50_0cb6_fa9f),
            (1.0, 0.0, 0x3fe1_4a28_0fb5_067b),
            (-1.0, 0.5, 0x3ff0_a514_07da_833e),
            (3.141_592_653_589_793, 0.0, 0xbff0_0003_6731_d21e),
            (10.0, 2.0, 0xc076_d2ff_703b_8fd0),
        ];
        for (x, y, bits) in cases {
            assert_eq!(cos_correction_f64(x, y).to_bits(), bits, "1340({x},{y})");
        }
    }

    #[test]
    fn sin_poly_f64_matches_wat_1364() {
        use crate::geom::sin_poly_f64;
        // Acuan dari eksekusi WAT asli lewat harness (to_bits).
        let cases: [(f64, u64); 8] = [
            (0.0, 0x0000_0000_0000_0000),
            (0.5, 0x3fbc_5831_ac9a_ccb2),
            (1.0, 0x3fdf_4e6a_3d37_ca5a),
            (-1.0, 0xbfbe_5e4c_6891_a7dd),
            (3.141_592_653_589_793, 0x3fc6_4893_07e0_f62d),
            (2.0, 0x4020_784b_b376_1b20),
            (10.0, 0xbfdc_7f4e_1ef9_5f99),
            (123.456, 0x4020_7842_8dbe_c1d0),
        ];
        for (x, bits) in cases {
            assert_eq!(sin_poly_f64(x).to_bits(), bits, "1364({x})");
        }
    }

    #[test]
    fn is_special_char_1640_matches_wat() {
        use crate::geom::is_special_char_1640;
        // Acuan dari eksekusi WAT asli lewat harness.
        let cases: [(i32, bool); 10] = [
            (20, false),
            (23, false),
            (43, false),
            (12289, true),
            (12539, true),
            (65281, true),
            (65371, true),
            (65509, true),
            (10, true),
            (127, false),
        ];
        for (c, want) in cases {
            assert_eq!(is_special_char_1640(c), want, "1640({c})");
        }
    }

    #[test]
    fn cmp_f128_f64_matches_wat_2672() {
        use crate::geom::cmp_f128_f64;
        // Acuan dari eksekusi WAT asli lewat harness.
        let cases: [(i64, i64, i64, i32); 6] = [
            (0, 0, 0, 0),
            (2, 0, 1, -1),
            (0, -1, 0, -1),
            (3, 0, 3, -1),
            (1, 0x7ff8_0000_0000_0000, 0, 1),
            (5, 0, 3, -1),
        ];
        for (al, ah, b, want) in cases {
            assert_eq!(cmp_f128_f64(al, ah, b), want, "2672({al},{ah},{b})");
        }
    }

    #[test]
    fn shl_i64_wat_matches_wat_2542() {
        use crate::geom::shl_i64_wat;
        // Acuan dari eksekusi WAT asli lewat harness.
        let cases: [(i64, i64, i64); 12] = [
            (1, 0, 1),
            (1, 1, 2),
            (1, 62, 4_611_686_018_427_387_904),
            (1, 63, i64::MIN),
            (1, 64, 0),
            (1, 65, 0),
            (-1, 3, -8),
            (1, -1, 0),
            (2, -63, 0),
            (i64::MIN, -1, 4_611_686_018_427_387_904),
            (1, -64, 0),
            (0, -63, 0),
        ];
        for (value, shift, want) in cases {
            assert_eq!(shl_i64_wat(value, shift), want, "2542({value},{shift})");
        }
    }

    #[test]
    fn move_towards_angle_matches_wat() {
        // Referensi dari harness wasm2wat+node pada badan WAT 393.
        let cases: [(f32, f32, f32, f32); 12] = [
            (350.0, 10.0, 30.0, 20.0),
            (10.0, 350.0, 30.0, 340.0),
            (10.0, 50.0, 30.0, 40.0),
            (50.0, 10.0, 30.0, 20.0),
            (0.0, 200.0, 30.0, 330.0),
            (200.0, 0.0, 30.0, 230.0),
            (170.0, 180.0, 30.0, 180.0),
            (180.0, 170.0, 30.0, 170.0),
            (100.0, 100.0, 30.0, 100.0),
            (300.0, 10.0, 10.0, 310.0),
            (10.0, 300.0, 10.0, 0.0),
            (359.0, 1.0, 5.0, 4.0),
        ];
        for (current, target, max_delta, expected) in cases {
            assert_eq!(
                move_towards_angle(current, target, max_delta).to_bits(),
                expected.to_bits(),
                "move_towards_angle({current}, {target}, {max_delta})"
            );
        }
    }
}
