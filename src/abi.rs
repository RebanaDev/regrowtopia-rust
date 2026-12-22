//! Antarmuka WebAssembly yang diekspor dari modul Rust.
//!
//! Ekspor panjang, jarak, dan tumpang tindih menerima koordinat langsung.
//! Translasi persegi panjang dan kernel trigonometri mempertahankan tanda
//! tangan WASM masing-masing.

use crate::geom::{
    TILE_CATALOG_ENTRY_SIZE, TILE_RENDER_RECORD_SIZE, TileRenderCatalog, acosf, ascii_to_lower,
    ascii_to_lower_masked, ascii_to_upper, ascii_to_upper_masked, atan2f, canonical_item_id_3059,
    classify_f32_exponent, classify_f64_exponent, cmp_f128, cmp_f128_f64, constant_0_45_f32,
    constant_127_i32, constant_four_i32, constant_minus_4_46_f32, constant_minus_one_i32,
    constant_one_f32, constant_one_i32, constant_three_i32, constant_two_i32, constant_zero_f32,
    constant_zero_i32, constant_zero_i64, cos_correction_f64, cos_kernel,
    cos_kernel_correction_1338, first_i32, flag_to_scale, grid_row_offset, grid_row_offset_2248,
    identity_i32, is_even, is_excluded_id_1673, is_id_1025, is_id_2048_range_or_3788, is_id_2974,
    is_id_3442_or_3696, is_id_set_1986, is_leap_year_2570, is_power_of_two_or_zero,
    is_special_char_1640, is_special_tile_id, is_special_tile_id_1371, is_special_tile_id_1996,
    is_special_tile_id_5438, item_scale, lcg_rand_range, lerp_random, mask_item_index_2081,
    move_towards, move_towards_angle, non_negative_or, offset_plus_20, rect_corner_delta,
    rect_expand, rect_from_xywh, rect_overlaps, rect_record_size, rect_translate_scalars,
    rotate_xor_mask, round_f64_half_even, scale_high_res, scale_index_16, second_i32,
    select_small_byte, shl_i64_wat, signed_to_unit, sin_kernel, sin_poly_f64, swap_low_bytes,
    tile_render_position_from_record, translate_rect_in_place, unsigned_span_min,
    vec2_angle_degrees, vec2_distance, vec2_length, vec2_normalize_in_place,
};
use crate::mat4::{self, Mat4};
use crate::uno::{COLORS, Card, Kind, Phase, Player, Uno};
use std::cell::RefCell;

#[cfg(feature = "sprite-webgl")]
mod sprite_webgl;

#[unsafe(no_mangle)]
pub extern "C" fn geom_vec2_length(x: f32, y: f32) -> f32 {
    vec2_length(x, y)
}

#[unsafe(no_mangle)]
pub extern "C" fn geom_vec2_distance(ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    vec2_distance(ax, ay, bx, by)
}

#[unsafe(no_mangle)]
pub extern "C" fn geom_atan2f(y: f32, x: f32) -> f32 {
    atan2f(y, x)
}

/// Seperti `geom_atan2f`, `acosf` meneruskan nilai f32 langsung.
#[unsafe(no_mangle)]
pub extern "C" fn geom_acosf(x: f32) -> f32 {
    acosf(x)
}

/// Seperti ekspor jarak, sudut menerima koordinat langsung, bukan penunjuk.
#[unsafe(no_mangle)]
pub extern "C" fn geom_vec2_angle_degrees(ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    vec2_angle_degrees(ax, ay, bx, by)
}

/// WAT 390: geser `current` menuju `target` paling jauh `max_delta`.
#[unsafe(no_mangle)]
pub extern "C" fn geom_move_towards(current: f32, target: f32, max_delta: f32) -> f32 {
    move_towards(current, target, max_delta)
}

/// WAT 393: geser sudut (derajat, wrap 360) menuju `target` paling jauh `max_delta`.
#[unsafe(no_mangle)]
pub extern "C" fn geom_move_towards_angle(current: f32, target: f32, max_delta: f32) -> f32 {
    move_towards_angle(current, target, max_delta)
}

/// WAT 362: satu langkah LCG + interpolasi `a + (b - a) * r`.
///
/// `state_ptr` menunjuk `i64` 8 byte di memori linear yang dibaca lalu ditulis
/// ulang dengan state baru; mengikuti pola WAT asli (state di alamat tetap).
///
/// # Safety
/// `state_ptr` harus menunjuk 8 byte yang valid dan terinisialisasi di memori
/// linear pemanggil.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn geom_lerp_random(a: f32, b: f32, state_ptr: *mut i64) -> f32 {
    // SAFETY: Pemanggil menjamin `state_ptr` valid 8 byte; alamat boleh tidak
    // sejajar dan tidak boleh diakses bersamaan dari thread lain.
    let state = unsafe { state_ptr.read_unaligned() };
    let (value, next) = lerp_random(a, b, state);
    unsafe { state_ptr.write_unaligned(next) };
    value
}

/// WAT 5631: skala dari jumlah item (`count > 0` dan `kind == 20`).
/// Argumen mengikuti WAT: `kind` dulu, lalu `count`.
#[unsafe(no_mangle)]
pub extern "C" fn geom_item_scale(kind: i32, count: i32) -> f32 {
    item_scale(kind, count)
}

/// WAT 1324: skala koordinat layar mode resolusi tinggi.
#[unsafe(no_mangle)]
pub extern "C" fn geom_scale_high_res(value: f32, width: i32, height: i32) -> f32 {
    scale_high_res(value, width, height)
}

/// WAT 6069: `0.0` bila `flag == 8`, selain itu `1.0`.
#[unsafe(no_mangle)]
pub extern "C" fn geom_flag_to_scale(flag: i32) -> f32 {
    flag_to_scale(flag)
}

/// WAT 707: uji keanggotaan ID pada daftar item/tile khusus.
#[unsafe(no_mangle)]
pub extern "C" fn geom_is_special_tile_id(id: i32) -> u32 {
    u32::from(is_special_tile_id(id))
}

/// WAT 1996: uji keanggotaan ID pada daftar tile khusus kedua.
#[unsafe(no_mangle)]
pub extern "C" fn geom_is_special_tile_id_1996(id: i32) -> u32 {
    u32::from(is_special_tile_id_1996(id))
}

/// WAT 1371: uji keanggotaan ID pada daftar tile khusus ketiga.
#[unsafe(no_mangle)]
pub extern "C" fn geom_is_special_tile_id_1371(id: i32) -> u32 {
    u32::from(is_special_tile_id_1371(id))
}

/// WAT 5438: rentang `3650..=3666` plus `1950`/`2230`.
#[unsafe(no_mangle)]
pub extern "C" fn geom_is_special_tile_id_5438(id: i32) -> u32 {
    u32::from(is_special_tile_id_5438(id))
}

/// WAT 5445: uji ID tunggal `2974`.
#[unsafe(no_mangle)]
pub extern "C" fn geom_is_id_2974(id: i32) -> u32 {
    u32::from(is_id_2974(id))
}

/// WAT 5447: uji ID `3442` atau `3696`.
#[unsafe(no_mangle)]
pub extern "C" fn geom_is_id_3442_or_3696(id: i32) -> u32 {
    u32::from(is_id_3442_or_3696(id))
}

/// WAT 5448: rentang `2048..=2063` atau `3788`.
#[unsafe(no_mangle)]
pub extern "C" fn geom_is_id_2048_range_or_3788(id: i32) -> u32 {
    u32::from(is_id_2048_range_or_3788(id))
}

/// WAT 1025: uji keanggotaan `1740`, `1496`, `1759`, `2574`, `3230`.
#[unsafe(no_mangle)]
pub extern "C" fn geom_is_id_1025(id: i32) -> u32 {
    u32::from(is_id_1025(id))
}

/// WAT 1673: uji ID yang **bukan** anggota himpunan tabel `br_table`.
#[unsafe(no_mangle)]
pub extern "C" fn geom_is_excluded_id_1673(id: i32) -> u32 {
    u32::from(is_excluded_id_1673(id))
}

/// WAT 2570: uji tahun kabisat.
#[unsafe(no_mangle)]
pub extern "C" fn geom_is_leap_year_2570(year: i32) -> u32 {
    u32::from(is_leap_year_2570(year))
}

/// WAT 2081: indeks tabel item untuk bendera mask `bit`.
#[unsafe(no_mangle)]
pub extern "C" fn geom_mask_item_index_2081(base: i32, bit: i32) -> i32 {
    mask_item_index_2081(base, bit)
}

/// WAT 3059: petakan ID item/tile ke ID kanonik.
#[unsafe(no_mangle)]
pub extern "C" fn geom_canonical_item_id_3059(id: i32) -> i32 {
    canonical_item_id_3059(id)
}

/// WAT 532: fungsi identitas `i32`.
#[unsafe(no_mangle)]
pub extern "C" fn geom_identity_i32(value: i32) -> i32 {
    identity_i32(value)
}

/// WAT 2356: kembalikan argumen kedua.
#[unsafe(no_mangle)]
pub extern "C" fn geom_second_i32(_first: i32, second: i32) -> i32 {
    second_i32(_first, second)
}

/// WAT 3704: kembalikan argumen pertama dari tiga `i32`.
#[unsafe(no_mangle)]
pub extern "C" fn geom_first_i32(first: i32, second: i32, third: i32) -> i32 {
    first_i32(first, second, third)
}

/// WAT 576/919/4066/4520/6246/6288: konstanta nol `i32`.
#[unsafe(no_mangle)]
pub extern "C" fn geom_constant_zero_i32() -> i32 {
    constant_zero_i32()
}

/// WAT 1146/4542: konstanta satu `i32`.
#[unsafe(no_mangle)]
pub extern "C" fn geom_constant_one_i32() -> i32 {
    constant_one_i32()
}

/// WAT 2302: konstanta dua `i32`.
#[unsafe(no_mangle)]
pub extern "C" fn geom_constant_two_i32() -> i32 {
    constant_two_i32()
}

/// WAT 3943: konstanta tiga `i32`.
#[unsafe(no_mangle)]
pub extern "C" fn geom_constant_three_i32() -> i32 {
    constant_three_i32()
}

/// WAT 1472: konstanta empat `i32`.
#[unsafe(no_mangle)]
pub extern "C" fn geom_constant_four_i32() -> i32 {
    constant_four_i32()
}

/// WAT 1464: konstanta 127 `i32`.
#[unsafe(no_mangle)]
pub extern "C" fn geom_constant_127_i32() -> i32 {
    constant_127_i32()
}

/// WAT 2334/2381/2962: konstanta minus satu `i32`.
#[unsafe(no_mangle)]
pub extern "C" fn geom_constant_minus_one_i32() -> i32 {
    constant_minus_one_i32()
}

/// WAT 4370: konstanta nol `i64` (tiga argumen diabaikan).
#[unsafe(no_mangle)]
pub extern "C" fn geom_constant_zero_i64(_a: i32, _b: i64, _c: i32) -> i64 {
    constant_zero_i64()
}

/// WAT 5649/6161: konstanta nol `f32`.
#[unsafe(no_mangle)]
pub extern "C" fn geom_constant_zero_f32() -> f32 {
    constant_zero_f32()
}

/// WAT 6142: konstanta satu `f32`.
#[unsafe(no_mangle)]
pub extern "C" fn geom_constant_one_f32() -> f32 {
    constant_one_f32()
}

/// WAT 6114: konstanta `0.45` `f32`.
#[unsafe(no_mangle)]
pub extern "C" fn geom_constant_0_45_f32() -> f32 {
    constant_0_45_f32()
}

/// WAT 6327: konstanta `-4.46` `f32`.
#[unsafe(no_mangle)]
pub extern "C" fn geom_constant_minus_4_46_f32() -> f32 {
    constant_minus_4_46_f32()
}

/// WAT 6216: `ptr + 20`.
#[unsafe(no_mangle)]
pub extern "C" fn geom_offset_plus_20(ptr: i32) -> i32 {
    offset_plus_20(ptr)
}

/// WAT 2623: klasifikasi eksponen `f32` dari pola bit mentah.
#[unsafe(no_mangle)]
pub extern "C" fn geom_classify_f32_exponent(bits: i32) -> i32 {
    classify_f32_exponent(bits)
}

/// WAT 2624: klasifikasi eksponen `f64` dari pola bit mentah.
#[unsafe(no_mangle)]
pub extern "C" fn geom_classify_f64_exponent(bits: i64) -> i32 {
    classify_f64_exponent(bits)
}

/// WAT 1986: himpunan ID `7676..=7682` (mask 0x55) atau `9610`.
#[unsafe(no_mangle)]
pub extern "C" fn geom_is_id_set_1986(id: i32) -> u32 {
    u32::from(is_id_set_1986(id))
}

/// WAT 1338: kernel cos(x)-y dengan koreksi polinomial.
#[unsafe(no_mangle)]
pub extern "C" fn geom_cos_kernel_correction_1338(x: f64, y: f64, k: i32) -> f64 {
    cos_kernel_correction_1338(x, y, k)
}

/// WAT 1340: koreksi kosinus f64.
#[unsafe(no_mangle)]
pub extern "C" fn geom_cos_correction_f64(x: f64, y: f64) -> f64 {
    cos_correction_f64(x, y)
}

/// WAT 1364: aproksimasi sin(x) via rasio polinomial.
#[unsafe(no_mangle)]
pub extern "C" fn geom_sin_poly_f64(x: f64) -> f64 {
    sin_poly_f64(x)
}

/// WAT 1640: predikat karakter khusus.
#[unsafe(no_mangle)]
pub extern "C" fn geom_is_special_char_1640(c: i32) -> u32 {
    u32::from(is_special_char_1640(c))
}

/// WAT 2672: banding f128 (lo, hi) vs f64 bit-pattern.
#[unsafe(no_mangle)]
pub extern "C" fn geom_cmp_f128_f64(a_lo: i64, a_hi: i64, b_bits: i64) -> i32 {
    cmp_f128_f64(a_lo, a_hi, b_bits)
}

/// WAT 1504: pembulatan `f64` ke bilangan bulat terdekat (half-to-even).
#[unsafe(no_mangle)]
pub extern "C" fn geom_round_f64_half_even(x: f64) -> f64 {
    round_f64_half_even(x)
}

/// WAT 1088: bandingkan dua bilangan `f128` (lo, hi).
#[unsafe(no_mangle)]
pub extern "C" fn geom_cmp_f128(a_lo: i64, a_hi: i64, b_lo: i64, b_hi: i64) -> i32 {
    cmp_f128(a_lo, a_hi, b_lo, b_hi)
}

/// WAT 2542: geser kiri logis `i64` dengan perilaku WAT.
#[unsafe(no_mangle)]
pub extern "C" fn geom_shl_i64_wat(value: i64, shift: i64) -> i64 {
    shl_i64_wat(value, shift)
}

// --- translasi literal (src/wat_literal.rs), terverifikasi bit-exact ---

/// WAT 536: `x * y / (x * y)` dengan normalisasi eksponen (hasil f32 verbatim).
#[unsafe(no_mangle)]
pub extern "C" fn wat_literal_536(x: f32, y: f32) -> f32 {
    crate::wat_literal::wat_536(x, y)
}

/// WAT 707: predikat rentang ID.
#[unsafe(no_mangle)]
pub extern "C" fn wat_literal_707(id: i32) -> i32 {
    crate::wat_literal::wat_707(id)
}

/// WAT 982: klasifikasi pasangan karakter (br_table 27 cabang).
#[unsafe(no_mangle)]
pub extern "C" fn wat_literal_982(a: i32, b: i32) -> i32 {
    crate::wat_literal::wat_982(a, b)
}

/// WAT 1533: kernel f64 dua argumen.
#[unsafe(no_mangle)]
pub extern "C" fn wat_literal_1533(x: f64, y: f64) -> f64 {
    crate::wat_literal::wat_1533(x, y)
}

/// WAT 1635: predikat rentang ID (memanggil 707).
#[unsafe(no_mangle)]
pub extern "C" fn wat_literal_1635(id: i32) -> i32 {
    crate::wat_literal::wat_1635(id)
}

/// WAT 2664: kernel trigonometri f64 dengan cabang `k` (sin/cos + reduksi).
#[unsafe(no_mangle)]
pub extern "C" fn wat_literal_2664(x: f64, y: f64, k: i32) -> f64 {
    crate::wat_literal::wat_2664(x, y, k)
}

/// WAT 424: baur warna ARGB `(warna, warna_lain, faktor)` — selisih per kanal + skala f32.
#[unsafe(no_mangle)]
pub extern "C" fn wat_literal_424(color: i32, other: i32, factor: f32) -> i32 {
    crate::wat_literal::wat_424(color, other, factor)
}

/// WAT 820: aproksimasi f64 -> f32.
#[unsafe(no_mangle)]
pub extern "C" fn wat_literal_820(x: f64) -> f32 {
    crate::wat_literal::wat_820(x)
}

/// WAT 822: aproksimasi f64 -> f32 (varian kedua).
#[unsafe(no_mangle)]
pub extern "C" fn wat_literal_822(x: f64) -> f32 {
    crate::wat_literal::wat_822(x)
}

/// WAT 857: penskalaan f64 berdasarkan `k`.
#[unsafe(no_mangle)]
pub extern "C" fn wat_literal_857(x: f64, k: i32) -> f64 {
    crate::wat_literal::wat_857(x, k)
}

/// WAT 880: uji keanggotaan himpunan ID (16 nilai).
#[unsafe(no_mangle)]
pub extern "C" fn wat_literal_880(id: i32) -> i32 {
    crate::wat_literal::wat_880(id)
}

/// WAT 895: campuran ARGB `(a, b, faktor)`.
#[unsafe(no_mangle)]
pub extern "C" fn wat_literal_895(a: i32, b: i32, factor: f32) -> i32 {
    crate::wat_literal::wat_895(a, b, factor)
}

/// WAT 1005: aproksimasi f32.
#[unsafe(no_mangle)]
pub extern "C" fn wat_literal_1005(x: f32) -> f32 {
    crate::wat_literal::wat_1005(x)
}

/// WAT 1025: uji keanggotaan himpunan ID (br_table).
#[unsafe(no_mangle)]
pub extern "C" fn wat_literal_1025(id: i32) -> i32 {
    crate::wat_literal::wat_1025(id)
}

/// WAT 1338: kernel f64 `(x, y, k)`.
#[unsafe(no_mangle)]
pub extern "C" fn wat_literal_1338(x: f64, y: f64, k: i32) -> f64 {
    crate::wat_literal::wat_1338(x, y, k)
}

/// WAT 1340: kernel f64 dua argumen.
#[unsafe(no_mangle)]
pub extern "C" fn wat_literal_1340(x: f64, y: f64) -> f64 {
    crate::wat_literal::wat_1340(x, y)
}

/// WAT 1364: kernel f64 satu argumen.
#[unsafe(no_mangle)]
pub extern "C" fn wat_literal_1364(x: f64) -> f64 {
    crate::wat_literal::wat_1364(x)
}

/// WAT 1371: uji keanggotaan himpunan ID (4 nilai).
#[unsafe(no_mangle)]
pub extern "C" fn wat_literal_1371(id: i32) -> i32 {
    crate::wat_literal::wat_1371(id)
}

/// WAT 4792: langkah LCG MSVC lalu sisa bagi `modulus`.
#[unsafe(no_mangle)]
pub extern "C" fn geom_lcg_rand_range(state: i32, modulus: i32) -> i32 {
    lcg_rand_range(state, modulus)
}

/// WAT 5443: `1` bila genap.
#[unsafe(no_mangle)]
pub extern "C" fn geom_is_even(value: i32) -> u32 {
    u32::from(is_even(value))
}

/// WAT 5437: `1` bila nol atau pangkat dua.
#[unsafe(no_mangle)]
pub extern "C" fn geom_is_power_of_two_or_zero(value: i32) -> u32 {
    u32::from(is_power_of_two_or_zero(value))
}

/// WAT 5584: indeks tabel 16 byte dengan basis 334048.
#[unsafe(no_mangle)]
pub extern "C" fn geom_scale_index_16(value: i32) -> i32 {
    scale_index_16(value)
}

/// WAT 5971: offset baris grid `x + y * 300 + 580`.
#[unsafe(no_mangle)]
pub extern "C" fn geom_grid_row_offset(x: i32, y: i32) -> i32 {
    grid_row_offset(x, y)
}

/// WAT 6330: offset baris grid dengan basis 2248.
#[unsafe(no_mangle)]
pub extern "C" fn geom_grid_row_offset_2248(x: i32, y: i32) -> i32 {
    grid_row_offset_2248(x, y)
}

/// WAT 3655: `fallback` bila `value < 0`, selain itu `value`.
#[unsafe(no_mangle)]
pub extern "C" fn geom_non_negative_or(value: i32, fallback: i32) -> i32 {
    non_negative_or(value, fallback)
}

/// WAT 3644: pilih `value` bila `<u 128`, lalu `extend8_s`.
#[unsafe(no_mangle)]
pub extern "C" fn geom_select_small_byte(value: i32, fallback: i32) -> i32 {
    select_small_byte(value, fallback)
}

/// WAT 3639: ASCII ke huruf besar.
#[unsafe(no_mangle)]
pub extern "C" fn geom_ascii_to_upper(value: i32) -> i32 {
    ascii_to_upper(value)
}

/// WAT 3641: ASCII ke huruf kecil.
#[unsafe(no_mangle)]
pub extern "C" fn geom_ascii_to_lower(value: i32) -> i32 {
    ascii_to_lower(value)
}

/// WAT 3652: ASCII ke huruf besar (varian `& 255`).
#[unsafe(no_mangle)]
pub extern "C" fn geom_ascii_to_upper_masked(value: i32) -> i32 {
    ascii_to_upper_masked(value)
}

/// WAT 3654: ASCII ke huruf kecil (varian `& 255`).
#[unsafe(no_mangle)]
pub extern "C" fn geom_ascii_to_lower_masked(value: i32) -> i32 {
    ascii_to_lower_masked(value)
}

/// WAT 3672: `min` unsigned dari `right - left` dan `limit`.
#[unsafe(no_mangle)]
pub extern "C" fn geom_unsigned_span_min(left: i32, right: i32, limit: i32) -> i32 {
    unsigned_span_min(left, right, limit)
}

/// WAT 2579: tukar dua byte rendah lalu `& 0xFFFF`.
#[unsafe(no_mangle)]
pub extern "C" fn geom_swap_low_bytes(value: i32) -> i32 {
    swap_low_bytes(value)
}

/// WAT 4048: xor berbasis `rotr` 16/8 dengan mask `0xFF00FF00`.
#[unsafe(no_mangle)]
pub extern "C" fn geom_rotate_xor_mask(value: i32) -> i32 {
    rotate_xor_mask(value)
}

/// WAT 6162: `out[0] = rec[16] - rec[8]`, `out[1] = rec[20] - rec[12]`.
/// `out` (8 byte) dan `rec` (24 byte) berada di area kerja
/// `geom_rect_translate_buffer` dan boleh bertumpang tindih.
#[unsafe(no_mangle)]
pub extern "C" fn geom_rect_corner_delta(out: usize, rec: usize) {
    let out = rect_workspace_ptr(out, 8);
    let rec = rect_workspace_ptr(rec, 24);
    // SAFETY: Kedua rentang sudah diperiksa di dalam area kerja terinisialisasi.
    let (out, rec) = unsafe { (&mut *out.cast::<[f32; 2]>(), &*rec.cast::<[f32; 6]>()) };
    let delta = rect_corner_delta(out, rec);
    // SAFETY: Hasil mungkin tidak selaras; tulis ulang dengan write_unaligned.
    unsafe { (out.as_mut_ptr() as *mut [f32; 2]).write_unaligned(delta) }
}

#[unsafe(no_mangle)]
pub extern "C" fn geom_rect_overlaps(
    a_left: f32,
    a_top: f32,
    a_right: f32,
    a_bottom: f32,
    b_left: f32,
    b_top: f32,
    b_right: f32,
    b_bottom: f32,
) -> u32 {
    u32::from(rect_overlaps(
        [a_left, a_top, a_right, a_bottom],
        [b_left, b_top, b_right, b_bottom],
    ))
}

const TRANSLATE_CAPACITY: usize = 32;
static mut TRANSLATE_BUFFER: [u8; TRANSLATE_CAPACITY] = [0; TRANSLATE_CAPACITY];

/// Alamat awal 32 byte area kerja bersama untuk operasi persegi panjang.
#[unsafe(no_mangle)]
pub extern "C" fn geom_rect_translate_buffer() -> usize {
    (&raw mut TRANSLATE_BUFFER).addr()
}

fn rect_workspace_ptr(address: usize, len: usize) -> *mut f32 {
    rect_buffer_ptr(&raw mut TRANSLATE_BUFFER, address, len)
}

fn rect_buffer_ptr<const N: usize>(buffer: *mut [u8; N], address: usize, len: usize) -> *mut f32 {
    let buffer = buffer.cast::<u8>();
    match address.checked_sub(buffer.addr()) {
        Some(offset) if offset <= N - len => buffer.wrapping_add(offset).cast(),
        _ => core::arch::wasm32::unreachable(),
    }
}

/// Tulis batas UV piksel WAT `455` ke 16 byte di `geom_rect_translate_buffer`.
/// Ukuran sel diteruskan langsung; setiap flag flip nonnol membalik satu sumbu.
#[unsafe(no_mangle)]
pub extern "C" fn geom_sprite_atlas_uv_pixels(
    out: usize,
    width: f32,
    height: f32,
    column: i32,
    row: i32,
    inset: i32,
    flip_u: i32,
    flip_v: i32,
) {
    let out = rect_workspace_ptr(out, 16).cast::<[f32; 4]>();
    let bounds = crate::geom::sprite_atlas_uv_pixels(
        [width, height],
        [column, row],
        inset,
        [flip_u != 0, flip_v != 0],
    );
    // SAFETY: Keempat f32 muat dalam rentang yang sudah diperiksa, termasuk alamat tak sejajar.
    unsafe { out.write_unaligned(bounds) }
}

// Masukan 20 f32 (XY, UV mask, offset Y), diikuti keluaran 66 f32.
static mut SURFACE_WORKSPACE: [f32; 86] = [0.0; 86];

/// Alamat area kerja sinkron quad permukaan (344 byte).
#[unsafe(no_mangle)]
pub extern "C" fn geom_surface_workspace() -> usize {
    (&raw mut SURFACE_WORKSPACE).addr()
}

/// Baca 4 XY, 4 UV mask, dan 4 offset Y dari awal area kerja.
/// Jika berhasil, tulis 6 simpul mulai byte 80 dan kembalikan 6;
/// kembalikan 0 tanpa menulis untuk jenis atau ukuran layar yang tidak sesuai.
#[unsafe(no_mangle)]
pub extern "C" fn geom_surface_vertices(
    kind: u32,
    width: f32,
    height: f32,
    material_base: f32,
    material_z: f32,
    material_w: f32,
    edge_flags: u32,
) -> u32 {
    use crate::sprite::surface::SurfaceKind;

    let kind = match kind {
        2 => SurfaceKind::Ice,
        3 => SurfaceKind::Reflective,
        4 => SurfaceKind::Mirror,
        6 => SurfaceKind::WetFilm,
        _ => return 0,
    };
    write_surface(
        [width, height],
        kind,
        [material_base, material_z, material_w],
        edge_flags,
        None,
    )
}

/// Jalur geometri cermin; XY dan UV mask memakai area kerja yang sama.
#[unsafe(no_mangle)]
pub extern "C" fn geom_surface_mirror_vertices(
    width: f32,
    height: f32,
    observer_x: f32,
    material_z: f32,
) -> u32 {
    write_surface(
        [width, height],
        crate::sprite::surface::SurfaceKind::Mirror,
        [0.0, material_z, 0.0],
        0,
        Some(observer_x),
    )
}

// Tiga byte atribut item dipadatkan agar ABI pengujian tetap kecil.
fn surface_item(id: u32, attributes: u32) -> crate::sprite::surface::SurfaceItem {
    crate::sprite::surface::SurfaceItem {
        id,
        item_type: attributes as u8,
        byte_5: (attributes >> 8) as u8,
        byte_52: (attributes >> 16) as u8,
    }
}

fn surface_tile(ids: u32, flags: u16, extra_kind: u32) -> crate::sprite::surface::SurfaceTile {
    crate::sprite::surface::SurfaceTile {
        foreground: ids as u16,
        background: (ids >> 16) as u16,
        flags,
        extra_kind,
    }
}

/// Kelas WAT 809. `ids` memuat foreground pada 16 bit rendah dan background
/// pada 16 bit tinggi. Hanya `item_slot` yang memiliki definisi dalam lookup ini.
#[unsafe(no_mangle)]
pub extern "C" fn geom_surface_tile_class(
    ids: u32,
    flags: u16,
    item_slot: u32,
    item_id: u32,
    attributes: u32,
) -> u32 {
    surface_tile(ids, flags, 0).reflection_class(|slot| {
        (u32::from(slot) == item_slot).then(|| surface_item(item_id, attributes))
    }) as u32
}

/// Predikat WAT 2717 setelah baris penghalang pertama diketahui.
/// `has_item` menunjukkan ketersediaan definisi foreground.
#[unsafe(no_mangle)]
pub extern "C" fn geom_surface_wet_neighbor(
    foreground: u16,
    flags: u16,
    extra_kind: u32,
    at_first_blocking_row: u32,
    has_item: u32,
    item_id: u32,
    attributes: u32,
) -> u32 {
    u32::from(
        surface_tile(u32::from(foreground), flags, extra_kind)
            .blocks_wet_film_edge(at_first_blocking_row != 0, |_| {
                (has_item != 0).then(|| surface_item(item_id, attributes))
            }),
    )
}

/// Pemindaian kolom penghalang WAT 1732 untuk tegel yang menunjuk tile.
/// `rows` adalah slice data baris yang dimulai di `rows_ptr` dengan panjang
/// `rows_len` elemen (tiap elemen 8 byte: foreground u16, flags u16,
/// extra_kind u32). `start_row` adalah baris awal pemindaian. `item_slot`,
/// `item_id`, `attributes` digunakan untuk menentukan definisi foreground.
/// Kembalikan indeks baris blokir pertama, atau `rows_len` jika tidak ada.
#[unsafe(no_mangle)]
pub extern "C" fn geom_surface_first_blocking_row(
    rows_ptr: usize,
    rows_len: u32,
    start_row: u16,
    item_slot: u32,
    item_id: u32,
    attributes: u32,
) -> u16 {
    use crate::sprite::surface::ObstacleRow;
    let len = rows_len as usize;
    let slice = unsafe { std::slice::from_raw_parts(rows_ptr as *const ObstacleRow, len) };
    crate::sprite::surface::first_blocking_row(slice, start_row, move |slot| {
        (u32::from(slot) == item_slot).then(|| surface_item(item_id, attributes))
    })
}

/// Lookup tegel WAT 406 di grid render melalui parameter skalar.
/// `gx`, `gy`, `gw`, `gh` adalah batas grid; `col`, `row` koordinat kisi;
/// `grid_width` lebar array grid. `tile_fg`, `tile_flags`, `tile_extra`
/// adalah data cell yang dilempar pemanggil. Mengembalikan 0 jika di luar
/// batas atau cell kosong, selain itu memuat foreground di 16 bit rendah
/// dan flags di 16 bit tinggi.
#[unsafe(no_mangle)]
pub extern "C" fn geom_surface_tile_lookup(
    gx: i32,
    gy: i32,
    gw: i32,
    gh: i32,
    col: i32,
    row: i32,
    grid_width: i32,
    tile_fg: u16,
    tile_flags: u16,
    _tile_extra: u32,
) -> u32 {
    use crate::sprite::surface::{ObstacleRow, tile_lookup};
    tile_lookup([gx, gy, gw, gh], col, row, grid_width, move |_| {
        Some(ObstacleRow {
            foreground: tile_fg,
            flags: tile_flags,
            extra_kind: 0,
        })
    })
    .map_or(0, |(fg, flags, _)| u32::from(fg) | (u32::from(flags) << 16))
}

/// Klasifikasikan item dan tulis simpul rekaman yang menunjuk tile ke area kerja.
/// `grid_bounds` memuat [gx, gy, gw, gh]; `col`, `row` koordinat kisi;
/// `grid_width` lebar array grid. `tile_fg`, `tile_flags`, `tile_extra` adalah
/// data cell tegel. `item_at` dipilih melalui slot: `item_slot` cocok dengan
/// foreground tegel. Mengembalikan 0 jika tidak ada geometri yang ditulis.
#[unsafe(no_mangle)]
pub extern "C" fn geom_surface_tile_vertices(
    item_id: u32,
    attributes: u32,
    width: f32,
    height: f32,
    observer_x: f32,
    wet_strength: f32,
    right_blocked: u32,
    gx: i32,
    gy: i32,
    gw: i32,
    gh: i32,
    col: i32,
    row: i32,
    grid_width: i32,
    tile_fg: u16,
    tile_flags: u16,
    tile_extra: u32,
    item_slot: u32,
) -> u32 {
    use crate::sprite::surface::{ObstacleRow, SurfaceItem, SurfaceQuad, WetFilm};

    let (positions, mask_uv, _) = read_surface_inputs();
    let screen = [width, height];
    let wet = WetFilm {
        strength: wet_strength,
        right_blocked: right_blocked != 0,
    };
    let item = SurfaceItem {
        id: item_id,
        item_type: attributes as u8,
        byte_5: (attributes >> 8) as u8,
        byte_52: (attributes >> 16) as u8,
    };
    let Some(quad) = SurfaceQuad::from_item_with_tile(
        positions,
        mask_uv,
        item,
        screen,
        observer_x,
        wet,
        [gx, gy, gw, gh],
        col,
        row,
        grid_width,
        move |_| {
            Some(ObstacleRow {
                foreground: tile_fg,
                flags: tile_flags,
                extra_kind: tile_extra,
            })
        },
        move |slot| (u32::from(slot) == item_slot).then_some(item),
    ) else {
        return 0;
    };
    write_surface_quad(quad, screen)
}

/// Klasifikasikan item dan tulis simpul rekaman tanpa tile ke area kerja.
/// `attributes` memuat tipe item, byte 5, lalu byte 52 dari bit rendah.
#[unsafe(no_mangle)]
pub extern "C" fn geom_surface_item_vertices(
    item_id: u32,
    attributes: u32,
    width: f32,
    height: f32,
    observer_x: f32,
    wet_strength: f32,
    right_blocked: u32,
) -> u32 {
    use crate::sprite::surface::{SurfaceQuad, WetFilm};

    let (positions, mask_uv, _) = read_surface_inputs();
    let screen = [width, height];
    let wet = WetFilm {
        strength: wet_strength,
        right_blocked: right_blocked != 0,
    };
    let Some(quad) = SurfaceQuad::from_item_without_tile(
        positions,
        mask_uv,
        surface_item(item_id, attributes),
        screen,
        observer_x,
        wet,
    ) else {
        return 0;
    };
    write_surface_quad(quad, screen)
}

fn write_surface(
    screen: [f32; 2],
    kind: crate::sprite::surface::SurfaceKind,
    [material_base, material_z, material_w]: [f32; 3],
    edge_flags: u32,
    mirror_observer_x: Option<f32>,
) -> u32 {
    use crate::sprite::surface::SurfaceQuad;

    let (positions, mask_uv, material_offsets) = read_surface_inputs();
    let quad = SurfaceQuad {
        positions,
        mask_uv,
        material_base,
        material_offsets,
        material_z,
        material_w,
        edge_flags,
        kind,
    };
    let quad = match mirror_observer_x {
        Some(observer_x) => quad.with_mirror_axis(screen[0], observer_x),
        None => quad,
    };
    write_surface_quad(quad, screen)
}

type SurfaceCorners = [[f32; 2]; 4];

fn read_surface_inputs() -> (SurfaceCorners, SurfaceCorners, [f32; 4]) {
    let ptr = (&raw mut SURFACE_WORKSPACE).cast::<f32>();
    // SAFETY: Area kerja tetap dan sejajar; tidak ada panggilan host/reentransi.
    unsafe {
        (
            ptr.cast::<SurfaceCorners>().read(),
            ptr.add(8).cast::<SurfaceCorners>().read(),
            ptr.add(16).cast::<[f32; 4]>().read(),
        )
    }
}

fn write_surface_quad(quad: crate::sprite::surface::SurfaceQuad, screen: [f32; 2]) -> u32 {
    let Some(vertices) = quad.vertices(screen) else {
        return 0;
    };
    let ptr = (&raw mut SURFACE_WORKSPACE).cast::<f32>();
    // SAFETY: Keluaran mengisi tepat 66 f32 setelah 20 f32 masukan.
    unsafe { ptr.add(20).cast::<[[f32; 11]; 6]>().write(vertices) };
    6
}

const SPRITE_QUAD_CAPACITY: usize = 80;
static mut SPRITE_QUAD_BUFFER: [u8; SPRITE_QUAD_CAPACITY] = [0; SPRITE_QUAD_CAPACITY];

/// Alamat awal area kerja quad atlas (80 byte).
#[unsafe(no_mangle)]
pub extern "C" fn geom_sprite_atlas_quad_buffer() -> usize {
    (&raw mut SPRITE_QUAD_BUFFER).addr()
}

/// Tulis 64 byte berisi empat simpul `[x, y, u, v]` untuk jalur atlas umum
/// tanpa rotasi dan tanpa penjajaran ke kisi layar. Flag bit 0 membalik U,
/// bit 1 membalik V.
/// Kembalikan 1 jika ditulis, atau 0 tanpa menulis jika geometri dilewati.
/// Alamat keluaran di luar area kerja memicu trap, termasuk saat hasil kosong.
#[unsafe(no_mangle)]
pub extern "C" fn geom_sprite_atlas_unrotated_quad(
    out: usize,
    x: f32,
    y: f32,
    scale_x: f32,
    scale_y: f32,
    cell_width: f32,
    cell_height: f32,
    column: i32,
    row: i32,
    inset: i32,
    flips: u32,
    image_width: i32,
    image_height: i32,
    texture_width: i32,
    texture_height: i32,
    anchor: i32,
) -> u32 {
    write_sprite_quad(
        out,
        sprite_input(
            [x, y],
            [scale_x, scale_y],
            [cell_width, cell_height],
            [column, row],
            [inset, anchor],
            flips,
            [[image_width, image_height], [texture_width, texture_height]],
        ),
        None,
        None,
    )
}

/// Seperti `geom_sprite_atlas_unrotated_quad`, tetapi penjajaran WAT 1217
/// selalu aktif. Empat argumen tambahan adalah pembilang X/Y dan penyebut X/Y
/// WAT 1245; pasangan nonpositif memakai faktor 1 pada sumbu terkait.
#[unsafe(no_mangle)]
pub extern "C" fn geom_sprite_atlas_unrotated_snapped_quad(
    out: usize,
    x: f32,
    y: f32,
    scale_x: f32,
    scale_y: f32,
    cell_width: f32,
    cell_height: f32,
    column: i32,
    row: i32,
    inset: i32,
    flips: u32,
    image_width: i32,
    image_height: i32,
    texture_width: i32,
    texture_height: i32,
    anchor: i32,
    pixels_x: i32,
    pixels_y: i32,
    units_x: i32,
    units_y: i32,
) -> u32 {
    write_sprite_quad(
        out,
        sprite_input(
            [x, y],
            [scale_x, scale_y],
            [cell_width, cell_height],
            [column, row],
            [inset, anchor],
            flips,
            [[image_width, image_height], [texture_width, texture_height]],
        ),
        Some([[pixels_x, pixels_y], [units_x, units_y]]),
        None,
    )
}

/// Tulis quad atlas pada cabang rotasi WAT 1217. Pemanggil menyediakan pivot
/// dan koefisien sinus/kosinus. `snap != 0` membulatkan tepi sebelum rotasi.
/// Kontrak penulisan dan pemeriksaan alamat sama dengan jalur tanpa rotasi.
#[unsafe(no_mangle)]
pub extern "C" fn geom_sprite_atlas_rotated_quad(
    out: usize,
    x: f32,
    y: f32,
    scale_x: f32,
    scale_y: f32,
    cell_width: f32,
    cell_height: f32,
    column: i32,
    row: i32,
    inset: i32,
    flips: u32,
    image_width: i32,
    image_height: i32,
    texture_width: i32,
    texture_height: i32,
    anchor: i32,
    pivot_x: f32,
    pivot_y: f32,
    sin: f32,
    cos: f32,
    snap: u32,
    pixels_x: i32,
    pixels_y: i32,
    units_x: i32,
    units_y: i32,
) -> u32 {
    write_sprite_quad(
        out,
        sprite_input(
            [x, y],
            [scale_x, scale_y],
            [cell_width, cell_height],
            [column, row],
            [inset, anchor],
            flips,
            [[image_width, image_height], [texture_width, texture_height]],
        ),
        (snap != 0).then_some([[pixels_x, pixels_y], [units_x, units_y]]),
        Some(crate::sprite::SpriteRotation {
            pivot: [pivot_x, pivot_y],
            sin,
            cos,
        }),
    )
}

/// Tulis quad WAT 1217 dari sudut derajat, dengan snap opsional.
#[unsafe(no_mangle)]
pub extern "C" fn geom_sprite_atlas_angle_quad(
    out: usize,
    x: f32,
    y: f32,
    scale_x: f32,
    scale_y: f32,
    cell_width: f32,
    cell_height: f32,
    column: i32,
    row: i32,
    inset: i32,
    flips: u32,
    image_width: i32,
    image_height: i32,
    texture_width: i32,
    texture_height: i32,
    anchor: i32,
    pivot_x: f32,
    pivot_y: f32,
    degrees: f32,
    snap: u32,
    pixels_x: i32,
    pixels_y: i32,
    units_x: i32,
    units_y: i32,
) -> u32 {
    write_sprite_quad(
        out,
        sprite_input(
            [x, y],
            [scale_x, scale_y],
            [cell_width, cell_height],
            [column, row],
            [inset, anchor],
            flips,
            [[image_width, image_height], [texture_width, texture_height]],
        ),
        (snap != 0).then_some([[pixels_x, pixels_y], [units_x, units_y]]),
        crate::sprite::SpriteRotation::from_degrees([pivot_x, pivot_y], degrees),
    )
}

fn sprite_input(
    position: [f32; 2],
    scale: [f32; 2],
    cell_size: [f32; 2],
    cell: [i32; 2],
    [inset, anchor]: [i32; 2],
    flips: u32,
    [image_size, texture_size]: [[i32; 2]; 2],
) -> crate::sprite::AtlasSprite {
    crate::sprite::AtlasSprite {
        position,
        scale,
        cell_size,
        cell,
        inset,
        flip: [flips & 1 != 0, flips & 2 != 0],
        image_size,
        texture_size,
        anchor,
    }
}

fn write_sprite_quad(
    out: usize,
    sprite: crate::sprite::AtlasSprite,
    grid: Option<[[i32; 2]; 2]>,
    rotation: Option<crate::sprite::SpriteRotation>,
) -> u32 {
    let out = rect_buffer_ptr(&raw mut SPRITE_QUAD_BUFFER, out, 64).cast::<[[f32; 4]; 4]>();
    let quad = match (rotation, grid) {
        (Some(rotation), grid) => sprite.rotated_quad(rotation, grid),
        (None, Some([pixels, units])) => sprite.unrotated_snapped_quad(pixels, units),
        (None, None) => sprite.unrotated_quad(),
    };
    let Some(quad) = quad else {
        return 0;
    };
    // SAFETY: Rentang 64 byte sudah diperiksa; alamat tidak harus sejajar.
    unsafe { out.write_unaligned(quad) };
    1
}

const FAST_ATLAS_CAPACITY: usize = 96;
static mut FAST_ATLAS_BUFFER: [u8; FAST_ATLAS_CAPACITY] = [0; FAST_ATLAS_CAPACITY];

/// Area kerja 96 byte untuk keluaran jalur gambar penuh dan dispatch atlas.
#[unsafe(no_mangle)]
pub extern "C" fn geom_sprite_atlas_fast_buffer() -> usize {
    (&raw mut FAST_ATLAS_BUFFER).addr()
}

/// Tulis 80 byte. Jika `batch != 0`, layout-nya empat simpul `[x,y,u,v,warna u32]`.
/// Jika `batch == 0`, layout-nya empat simpul `[x,y,u,v]`, diikuti empat u32
/// RGBA 16.16 (nol jika warna diwarisi). Sudut nonnol menghasilkan posisi
/// relatif pivot pada jalur langsung, tanpa menerapkan matriks GPU.
/// Hasil: 0 tanpa penulisan, 1 ditulis, atau 2 ditulis dengan RGBA langsung.
/// Seperti ABI quad lain, alamat di luar area kerja memicu trap.
#[unsafe(no_mangle)]
pub extern "C" fn geom_sprite_atlas_fast_quad(
    out: usize,
    x: f32,
    y: f32,
    scale_x: f32,
    scale_y: f32,
    image_width: i32,
    image_height: i32,
    texture_width: i32,
    texture_height: i32,
    anchor: i32,
    pivot_x: f32,
    pivot_y: f32,
    degrees: f32,
    color: u32,
    batch: u32,
    texture_id: i32,
    texture_name_len: i32,
    max_y: f32,
    blend_mode: i32,
    texture_flags: u32,
    snap_gate: u32,
    batch_snap_gate: u32,
    pixels_x: i32,
    pixels_y: i32,
    units_x: i32,
    units_y: i32,
) -> u32 {
    use crate::sprite::{FastAtlasContext, FastAtlasSprite, FastAtlasTarget};

    let out = rect_buffer_ptr(&raw mut FAST_ATLAS_BUFFER, out, 80).cast::<[u32; 20]>();
    let sprite = FastAtlasSprite {
        position: [x, y],
        scale: [scale_x, scale_y],
        image_size: [image_width, image_height],
        texture_size: [texture_width, texture_height],
        anchor,
        pivot: [pivot_x, pivot_y],
        degrees,
        color,
    };
    let context = FastAtlasContext {
        texture_id,
        texture_name_len,
        max_y,
        blend_mode,
        texture_flags: texture_flags as u8,
        snap_gate: snap_gate as u8,
        grid: [[pixels_x, pixels_y], [units_x, units_y]],
    };
    let target = if batch == 0 {
        FastAtlasTarget::Immediate
    } else {
        FastAtlasTarget::Batch {
            snap_gate: batch_snap_gate as u8,
        }
    };
    let Some(quad) = sprite.quad(context, target) else {
        return 0;
    };
    write_fast_atlas_quad(out, quad)
}

/// Dispatch WAT 455, memakai area kerja `geom_sprite_atlas_fast_buffer`.
/// Hasil: 0 dilewati, 1 batch cepat, 2 langsung cepat dengan RGBA, 3 langsung
/// cepat dengan warna warisan, 4 batch atlas umum, 5 virtual cepat yang tidak
/// dikenal, 6 virtual atlas umum, 7 diagnostik jangkar atlas umum.
/// Kode 1–4 menulis 80 byte seperti `geom_sprite_atlas_fast_quad` (4 memakai
/// layout batch); kode 6 hanya menulis 32 byte: batas XY lalu batas UV piksel,
/// masing-masing dalam urutan `[kiri, atas, kanan, bawah]`. Kode lain tidak
/// menulis. Semua kode mensyaratkan tujuan dengan ruang 80 byte yang sah.
#[unsafe(no_mangle)]
pub extern "C" fn geom_sprite_atlas_dispatch(
    out: usize,
    x: f32,
    y: f32,
    scale_x: f32,
    scale_y: f32,
    cell_width: f32,
    cell_height: f32,
    column: i32,
    row: i32,
    inset: i32,
    flips: u32,
    image_width: i32,
    image_height: i32,
    texture_width: i32,
    texture_height: i32,
    anchor: i32,
    pivot_x: f32,
    pivot_y: f32,
    degrees: f32,
    color: u32,
    explicit_batch: u32,
    default_batch: u32,
    immediate_is_4789: u32,
    texture_id: i32,
    texture_name_len: i32,
    max_y: f32,
    blend_mode: i32,
    texture_flags: u32,
    snap_gate: u32,
    explicit_snap_gate: u32,
    default_snap_gate: u32,
    pixels_x: i32,
    pixels_y: i32,
    units_x: i32,
    units_y: i32,
) -> u32 {
    use crate::sprite::{
        FastAtlasColor, FastAtlasContext, SpriteDispatch, SpriteDispatchTarget, SpriteDraw,
    };

    let out = rect_buffer_ptr(&raw mut FAST_ATLAS_BUFFER, out, 80).cast::<[u32; 20]>();
    let draw = SpriteDraw {
        atlas: sprite_input(
            [x, y],
            [scale_x, scale_y],
            [cell_width, cell_height],
            [column, row],
            [inset, anchor],
            flips,
            [[image_width, image_height], [texture_width, texture_height]],
        ),
        pivot: [pivot_x, pivot_y],
        degrees,
        color,
    };
    let context = FastAtlasContext {
        texture_id,
        texture_name_len,
        max_y,
        blend_mode,
        texture_flags: texture_flags as u8,
        snap_gate: snap_gate as u8,
        grid: [[pixels_x, pixels_y], [units_x, units_y]],
    };
    let target = SpriteDispatchTarget {
        explicit_batch: (explicit_batch, explicit_snap_gate as u8),
        default_batch: (default_batch, default_snap_gate as u8),
        immediate_is_4789: immediate_is_4789 != 0,
    };
    match draw.dispatch(context, target) {
        SpriteDispatch::Skipped => 0,
        SpriteDispatch::Fast(quad) => {
            let immediate = matches!(quad.color, FastAtlasColor::Immediate(_));
            let status = write_fast_atlas_quad(out, quad);
            if immediate && status == 1 { 3 } else { status }
        }
        SpriteDispatch::AtlasBatch { vertices, color } => {
            write_sprite_batch(out, vertices, color);
            4
        }
        SpriteDispatch::DeferFastVirtual => 5,
        SpriteDispatch::DeferAtlasVirtual { bounds, uv_pixels } => {
            // SAFETY: Rentang 32 byte termasuk dalam 80 byte yang diperiksa.
            unsafe {
                out.cast::<[[f32; 4]; 2]>()
                    .write_unaligned([bounds, uv_pixels])
            };
            6
        }
        SpriteDispatch::DeferAnchorDiagnostic => 7,
    }
}

fn write_sprite_batch(out: *mut [u32; 20], vertices: [[f32; 4]; 4], rgba: u32) {
    let mut words = [0; 20];
    for (vertex, words) in vertices.into_iter().zip(words.as_chunks_mut::<5>().0) {
        words[..4].copy_from_slice(&vertex.map(f32::to_bits));
        words[4] = rgba;
    }
    // SAFETY: Pemanggil memeriksa rentang 80 byte di area kerja.
    unsafe { out.write_unaligned(words) };
}

fn write_fast_atlas_quad(out: *mut [u32; 20], quad: crate::sprite::FastAtlasQuad) -> u32 {
    use crate::sprite::FastAtlasColor;

    let mut words = [0; 20];
    let status = match quad.color {
        FastAtlasColor::Batch(rgba) => {
            write_sprite_batch(out, quad.vertices, rgba);
            return 1;
        }
        FastAtlasColor::Immediate(fixed) => {
            for (vertex, words) in quad
                .vertices
                .into_iter()
                .zip(words[..16].as_chunks_mut::<4>().0)
            {
                words.copy_from_slice(&vertex.map(f32::to_bits));
            }
            if let Some(fixed) = fixed {
                words[16..].copy_from_slice(&fixed);
                2
            } else {
                1
            }
        }
    };
    // SAFETY: Rentang 80 byte sudah diperiksa; alamat tidak harus sejajar.
    unsafe { out.write_unaligned(words) };
    status
}

const RECT_RECORD_CAPACITY: usize = 80;
static mut RECT_RECORD_BUFFER: [u8; RECT_RECORD_CAPACITY] = [0; RECT_RECORD_CAPACITY];

/// Area kerja 80 byte untuk pembentuk batas dari rekaman; terpisah dari area translasi.
#[unsafe(no_mangle)]
pub extern "C" fn geom_rect_record_buffer() -> usize {
    (&raw mut RECT_RECORD_BUFFER).addr()
}

fn rect_record_ptr(address: usize, len: usize) -> *mut f32 {
    rect_buffer_ptr(&raw mut RECT_RECORD_BUFFER, address, len)
}

#[unsafe(no_mangle)]
pub extern "C" fn geom_rect_from_record_669(bounds: usize, record: usize) {
    let bounds = rect_record_ptr(bounds, 16);
    let record = rect_record_ptr(record, 52);
    // SAFETY: Kedua rentang diperiksa sebelum ada penulisan.
    unsafe { crate::geom::rect_from_record_669(bounds, record) }
}

#[unsafe(no_mangle)]
pub extern "C" fn geom_rect_square16_from_record(bounds: usize, record: usize) {
    let bounds = rect_record_ptr(bounds, 16);
    let record = rect_record_ptr(record, 12);
    // SAFETY: Kedua rentang diperiksa sebelum ada penulisan.
    unsafe { crate::geom::rect_square16_from_record(bounds, record) }
}

#[unsafe(no_mangle)]
pub extern "C" fn geom_rect_from_record_2726(bounds: usize, record: usize) {
    let bounds = rect_record_ptr(bounds, 16);
    let record = rect_record_ptr(record, 44);
    // SAFETY: Kedua rentang diperiksa sebelum ada penulisan.
    unsafe { crate::geom::rect_from_record_2726(bounds, record) }
}

/// Geser persegi panjang di tempat. Kedua alamat boleh bertumpang tindih
/// di dalam area kerja; alamat di luar area tersebut memicu trap.
#[unsafe(no_mangle)]
pub extern "C" fn geom_rect_translate(rect: usize, delta: usize) {
    let rect = rect_workspace_ptr(rect, 16);
    let delta = rect_workspace_ptr(delta, 8);
    // SAFETY: Kedua rentang sudah diperiksa dan area kerja terinisialisasi.
    unsafe { translate_rect_in_place(rect, delta) }
}

/// Geser batas persegi panjang dengan dua skalar `(dx, dy)` di tempat.
#[unsafe(no_mangle)]
pub extern "C" fn geom_rect_translate_scalars(rect: usize, dx: f32, dy: f32) {
    let rect = rect_workspace_ptr(rect, 16);
    // SAFETY: Rentang sudah diperiksa dan area kerja terinisialisasi.
    unsafe { rect_translate_scalars(rect, dx, dy) }
}

/// WAT 410: point and transform inputs are scalar; `out` is an unaligned
/// two-float result in the workspace returned by `geom_rect_translate_buffer`.
#[unsafe(no_mangle)]
pub extern "C" fn geom_point_transform_forward(
    out: usize,
    x: f32,
    y: f32,
    ox: f32,
    oy: f32,
    sx: f32,
    sy: f32,
    dx: f32,
    dy: f32,
) {
    let out = rect_workspace_ptr(out, 8).cast::<[f32; 2]>();
    let transform = crate::geom::PointTransform2d {
        origin: [ox, oy],
        scale: [sx, sy],
        offset: [dx, dy],
    };
    // SAFETY: The checked workspace range holds two possibly unaligned floats.
    unsafe { out.write_unaligned(transform.forward([x, y])) }
}

/// WAT 871: same scalar-input and workspace-output ABI as the forward transform.
#[unsafe(no_mangle)]
pub extern "C" fn geom_point_transform_inverse(
    out: usize,
    x: f32,
    y: f32,
    ox: f32,
    oy: f32,
    sx: f32,
    sy: f32,
    dx: f32,
    dy: f32,
) {
    let out = rect_workspace_ptr(out, 8).cast::<[f32; 2]>();
    let transform = crate::geom::PointTransform2d {
        origin: [ox, oy],
        scale: [sx, sy],
        offset: [dx, dy],
    };
    // SAFETY: The checked workspace range holds two possibly unaligned floats.
    unsafe { out.write_unaligned(transform.inverse([x, y])) }
}

/// WAT `4736`: tulis sudut awal sel; kedua alamat memakai area kerja persegi panjang.
#[unsafe(no_mangle)]
pub extern "C" fn geom_tile_origin_pixels(out: usize, tile: usize) {
    let out = rect_workspace_ptr(out, 8);
    let tile = rect_workspace_ptr(tile, 8).cast::<u8>();
    // SAFETY: Kedua rentang sudah diperiksa dan area kerja terinisialisasi.
    unsafe { crate::geom::tile_to_pixels::<false>(out, tile) }
}

/// WAT `4738`: tulis pusat sel; ABI sama dengan `geom_tile_origin_pixels`.
#[unsafe(no_mangle)]
pub extern "C" fn geom_tile_center_pixels(out: usize, tile: usize) {
    let out = rect_workspace_ptr(out, 8);
    let tile = rect_workspace_ptr(tile, 8).cast::<u8>();
    // SAFETY: Kedua rentang sudah diperiksa dan area kerja terinisialisasi.
    unsafe { crate::geom::tile_to_pixels::<true>(out, tile) }
}

/// WAT `3239`: koreksi jangkar di area kerja translasi. Jika `active` bukan nol,
/// `(dx, dy)` adalah offset katalog aktif untuk item yang sedang diproses.
#[unsafe(no_mangle)]
pub extern "C" fn geom_tile_adjust_render_anchor(
    out: usize,
    item: i32,
    flipped: i32,
    active: i32,
    dx: i32,
    dy: i32,
) {
    let out = rect_workspace_ptr(out, 8).cast::<[f32; 2]>();
    // SAFETY: Area kerja terinisialisasi; kedua komponen berada dalam rentang terperiksa.
    unsafe {
        let result = crate::geom::tile_adjust_render_anchor(
            out.read_unaligned(),
            item,
            flipped != 0,
            (active != 0).then_some([dx, dy]),
        );
        out.write_unaligned(result);
    }
}

/// WAT `1725`: hitung jangkar dari batas dan faktor geser di area kerja translasi.
/// Offset katalog diberikan seperti pada `geom_tile_adjust_render_anchor`.
#[unsafe(no_mangle)]
pub extern "C" fn geom_tile_render_anchor(
    out: usize,
    bounds: usize,
    shift: usize,
    flipped: i32,
    item: i32,
    active: i32,
    dx: i32,
    dy: i32,
) {
    let out = rect_workspace_ptr(out, 8).cast::<[f32; 2]>();
    let bounds = rect_workspace_ptr(bounds, 16).cast::<[f32; 4]>();
    let shift = rect_workspace_ptr(shift, 4);
    // SAFETY: Semua rentang sudah diperiksa. Baca seluruh masukan sebelum menulis.
    unsafe {
        let result = crate::geom::tile_render_anchor(
            bounds.read_unaligned(),
            shift.read_unaligned(),
            flipped != 0,
            item,
            (active != 0).then_some([dx, dy]),
        );
        out.write_unaligned(result);
    }
}

/// WAT `2111`: tulis dua f32 ke area `geom_rect_record_buffer` dari rekaman ringkas 46 byte.
/// Tata letak: dasar (0), offset (8), batas (16), faktor geser X (32), skala Y (36),
/// ID jangkar i32 (40), mode u8 (44, jangkar jika tepat 1), cermin u8 (45, jika bukan nol).
/// Berikan flag item layout (nol jika tidak ada) serta offset katalog untuk ID jangkar
/// (`active` bukan nol jika offset aktif).
/// Rekaman dibaca sebelum penulisan, sehingga keluaran boleh menimpanya.
#[unsafe(no_mangle)]
pub extern "C" fn geom_tile_render_position(
    out: usize,
    record: usize,
    layout_item_flags: u32,
    active: i32,
    dx: i32,
    dy: i32,
) {
    let out = rect_record_ptr(out, 8).cast::<[f32; 2]>();
    let record = rect_record_ptr(record, 46).cast::<u8>();
    // SAFETY: Semua rentang terperiksa dan area kerja terinisialisasi.
    unsafe {
        let anchor = (record.add(44).read() == 1).then(|| crate::geom::TileRenderAnchor {
            bounds: record.add(16).cast::<[f32; 4]>().read_unaligned(),
            horizontal_shift: record.add(32).cast::<f32>().read_unaligned(),
            flipped: record.add(45).read() != 0,
            item: record.add(40).cast::<i32>().read_unaligned(),
            metadata_offset: (active != 0).then_some([dx, dy]),
        });
        let result = crate::geom::tile_render_position(
            record.cast::<[f32; 2]>().read_unaligned(),
            record.add(8).cast::<[f32; 2]>().read_unaligned(),
            record.add(36).cast::<f32>().read_unaligned(),
            anchor,
            layout_item_flags as u8,
        );
        out.write_unaligned(result);
    }
}

const TILE_RENDER_CAPACITY: usize = 336;
const TILE_CATALOG_CAPACITY: usize = 1024;
type TileCatalogEntry = [u8; TILE_CATALOG_ENTRY_SIZE];
static mut TILE_CATALOG_BUFFER: [TileCatalogEntry; TILE_CATALOG_CAPACITY] =
    [[0; TILE_CATALOG_ENTRY_SIZE]; TILE_CATALOG_CAPACITY];

/// Alamat awal area katalog sintetis, terpisah dari area rekaman dan keluaran.
#[unsafe(no_mangle)]
pub extern "C" fn geom_tile_render_catalog_buffer() -> usize {
    (&raw mut TILE_CATALOG_BUFFER).addr()
}

/// Kapasitas area katalog dalam jumlah entri 332 byte.
#[unsafe(no_mangle)]
pub extern "C" fn geom_tile_render_catalog_capacity() -> usize {
    TILE_CATALOG_CAPACITY
}
static mut TILE_RENDER_BUFFER: [u8; TILE_RENDER_CAPACITY] = [0; TILE_RENDER_CAPACITY];

/// Alamat awal area kerja 336 byte untuk tata letak render asli.
#[unsafe(no_mangle)]
pub extern "C" fn geom_tile_render_buffer() -> usize {
    (&raw mut TILE_RENDER_BUFFER).addr()
}

/// WAT `2111`: `out` (8 byte) dan `record` (312 byte) boleh bertumpang tindih
/// dan tidak sejajar di area kerja render. Rentang tidak valid memicu trap sebelum penulisan.
/// Flag layout sudah diresolusikan pemanggil; offset katalog tunggal hanya berlaku
/// bila `active` bukan nol dan ID jangkar yang dibaca cocok dengan `metadata_item`.
#[unsafe(no_mangle)]
pub extern "C" fn geom_tile_render_position_from_record(
    out: usize,
    record: usize,
    layout_item_flags: u32,
    metadata_item: i32,
    active: i32,
    dx: i32,
    dy: i32,
) {
    let buffer = &raw mut TILE_RENDER_BUFFER;
    let out = rect_buffer_ptr(buffer, out, 8);
    let record = rect_buffer_ptr(buffer, record, TILE_RENDER_RECORD_SIZE).cast::<u8>();
    // SAFETY: Kedua rentang terinisialisasi dan sudah diperiksa.
    unsafe {
        tile_render_position_from_record(
            out,
            record,
            || layout_item_flags as u8,
            |item| (active != 0 && item == metadata_item).then_some([dx, dy]),
        );
    }
}

/// WAT `2111`/`3239`: cari ID layout dan ID jangkar secara terpisah dalam
/// `catalog_count` entri pertama dari `geom_tile_render_catalog_buffer`.
/// ID negatif atau di luar jumlah entri dianggap tidak ada. Jumlah melebihi
/// kapasitas memicu trap sebelum penulisan. `out` dan `record` boleh beralias.
#[unsafe(no_mangle)]
pub extern "C" fn geom_tile_render_position_from_catalog(
    out: usize,
    record: usize,
    layout_item: i32,
    catalog_count: usize,
) {
    if catalog_count > TILE_CATALOG_CAPACITY {
        core::arch::wasm32::unreachable();
    }
    let buffer = &raw mut TILE_RENDER_BUFFER;
    let out = rect_buffer_ptr(buffer, out, 8);
    let record = rect_buffer_ptr(buffer, record, TILE_RENDER_RECORD_SIZE).cast::<u8>();
    // SAFETY: Jumlah entri terperiksa; katalog terinisialisasi dan tidak
    // beririsan dengan rekaman atau keluaran. Panggilan WASM berjalan sinkron.
    unsafe {
        let entries = core::slice::from_raw_parts(
            (&raw const TILE_CATALOG_BUFFER).cast::<TileCatalogEntry>(),
            catalog_count,
        );
        let catalog = TileRenderCatalog(entries);
        tile_render_position_from_record(
            out,
            record,
            || catalog.layout_flags(layout_item),
            |item| catalog.anchor_offset(item),
        );
    }
}

/// WAT `1099`: isi rekaman tile; kedua alamat memakai `geom_rect_record_buffer`.
#[unsafe(no_mangle)]
pub extern "C" fn geom_tile_set_grid_bounds(tile: usize, x: i32, y: i32, grid: usize) {
    let tile = rect_record_ptr(tile, 36).cast::<u8>();
    let grid = rect_record_ptr(grid, 8).cast::<u8>();
    // SAFETY: Kedua rentang sudah diperiksa dan area kerja terinisialisasi.
    unsafe { crate::geom::tile_set_grid_bounds(tile, x, y, grid) }
}

/// Normalkan vektor `(x, y)` di tempat; memakai area kerja persegi panjang.
#[unsafe(no_mangle)]
pub extern "C" fn geom_vec2_normalize(vec: usize) {
    let vec = rect_workspace_ptr(vec, 8);
    // SAFETY: Rentang sudah diperiksa dan area kerja terinisialisasi.
    unsafe { vec2_normalize_in_place(vec) }
}

/// Tulis batas dari `[x, y, lebar, tinggi]`; kedua alamat menggunakan area kerja.
#[unsafe(no_mangle)]
pub extern "C" fn geom_rect_from_xywh(bounds: usize, xywh: usize) {
    let bounds = rect_workspace_ptr(bounds, 16);
    let xywh = rect_workspace_ptr(xywh, 16);
    // SAFETY: Kedua rentang sudah diperiksa dan area kerja terinisialisasi.
    unsafe { rect_from_xywh(bounds, xywh) }
}

/// Perluas batas di tempat; kedua alamat menggunakan area kerja.
#[unsafe(no_mangle)]
pub extern "C" fn geom_rect_expand(bounds: usize, margins: usize) {
    let bounds = rect_workspace_ptr(bounds, 16);
    let margins = rect_workspace_ptr(margins, 16);
    // SAFETY: Kedua rentang sudah diperiksa dan area kerja terinisialisasi.
    unsafe { rect_expand(bounds, margins) }
}

/// Tulis lebar dan tinggi dari rekaman enam slot; kedua alamat menggunakan area kerja.
#[unsafe(no_mangle)]
pub extern "C" fn geom_rect_record_size(size: usize, record: usize) {
    let size = rect_workspace_ptr(size, 8);
    let record = rect_workspace_ptr(record, 24);
    // SAFETY: Kedua rentang sudah diperiksa dan area kerja terinisialisasi.
    unsafe { rect_record_size(size, record) }
}

/// Tulis offset jangkar; ukuran dan keluaran memakai area kerja persegi panjang.
#[unsafe(no_mangle)]
pub extern "C" fn geom_layout_anchor_offset(out: usize, size: usize, mode: u32) {
    let out = rect_workspace_ptr(out, 8);
    let size = rect_workspace_ptr(size, 8);
    // SAFETY: Kedua rentang sudah diperiksa dan area kerja terinisialisasi.
    unsafe { crate::geom::layout_anchor_offset(out, size, mode) }
}

#[unsafe(no_mangle)]
pub extern "C" fn geom_layout_rect_i32_expand(bounds: usize, dx: i32, dy: i32) {
    let bounds = rect_workspace_ptr(bounds, 16).cast::<[i32; 4]>();
    // SAFETY: Rentang valid dan terinisialisasi, tetapi alamat boleh tidak sejajar.
    unsafe {
        bounds.write_unaligned(crate::geom::layout_rect_i32_expand(
            bounds.read_unaligned(),
            dx,
            dy,
        ));
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn geom_layout_rect_i32_translate(bounds: usize, dx: i32, dy: i32) {
    let bounds = rect_workspace_ptr(bounds, 16).cast::<[i32; 4]>();
    // SAFETY: Rentang valid dan terinisialisasi, tetapi alamat boleh tidak sejajar.
    unsafe {
        bounds.write_unaligned(crate::geom::layout_rect_i32_translate(
            bounds.read_unaligned(),
            dx,
            dy,
        ));
    }
}

const MAT4_CAPACITY: usize = 128;
static mut MAT4_BUFFER: [u8; MAT4_CAPACITY] = [0; MAT4_CAPACITY];

/// Alamat awal area kerja 128 byte untuk operasi matriks dan titik.
/// Semua alamat pada ekspor `geom_mat4_*` harus berada di area ini.
#[unsafe(no_mangle)]
pub extern "C" fn geom_mat4_buffer() -> usize {
    (&raw mut MAT4_BUFFER).addr()
}

fn mat4_workspace_ptr<T>(address: usize) -> *mut T {
    let buffer = (&raw mut MAT4_BUFFER).cast::<u8>();
    match address.checked_sub(buffer.addr()) {
        Some(offset) if offset <= MAT4_CAPACITY - size_of::<T>() => {
            buffer.wrapping_add(offset).cast()
        }
        _ => core::arch::wasm32::unreachable(),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn geom_mat4_zero(out: usize) {
    let out = mat4_workspace_ptr::<Mat4>(out);
    // SAFETY: Rentang sudah diperiksa; alamat tidak harus sejajar.
    unsafe { out.write_unaligned(mat4::zero()) }
}

#[unsafe(no_mangle)]
pub extern "C" fn geom_mat4_translation_2d(out: usize, x: f32, y: f32) {
    let out = mat4_workspace_ptr::<Mat4>(out);
    // SAFETY: Rentang sudah diperiksa; alamat tidak harus sejajar.
    unsafe { out.write_unaligned(mat4::translation_2d(x, y)) }
}

/// Tulis `lhs × rhs` ke `lhs`; kedua rentang 64 byte boleh bertumpang tindih.
#[unsafe(no_mangle)]
pub extern "C" fn geom_mat4_multiply(lhs: usize, rhs: usize) {
    let lhs = mat4_workspace_ptr::<Mat4>(lhs);
    let rhs = mat4_workspace_ptr::<Mat4>(rhs);
    // SAFETY: Kedua rentang diperiksa dan terinisialisasi. Salin masukan
    // sebelum menulis agar alias total maupun parsial tetap didukung.
    unsafe { lhs.write_unaligned(mat4::multiply(lhs.read_unaligned(), rhs.read_unaligned())) }
}

/// Kalikan di tempat `a = a × b`; kedua rentang 64 byte boleh bertumpang tindih.
#[unsafe(no_mangle)]
pub extern "C" fn geom_mat4_multiply_in_place(lhs: usize, rhs: usize) {
    let lhs = mat4_workspace_ptr::<Mat4>(lhs);
    let rhs = mat4_workspace_ptr::<Mat4>(rhs);
    // SAFETY: Kedua rentang diperiksa. Fungsi menyalin masukan sebelum menulis.
    unsafe { mat4::multiply_in_place(lhs.cast(), rhs.cast()) }
}

/// Proyeksikan titik 3D; ketiga rentang boleh bertumpang tindih.
#[unsafe(no_mangle)]
pub extern "C" fn geom_mat4_project_point(out: usize, matrix: usize, point: usize) {
    let out = mat4_workspace_ptr::<[f32; 3]>(out);
    let matrix = mat4_workspace_ptr::<Mat4>(matrix);
    let point = mat4_workspace_ptr::<[f32; 3]>(point);
    // SAFETY: Ketiga rentang sudah diperiksa dan area kerja terinisialisasi.
    unsafe { mat4::project_point(out.cast(), matrix.cast(), point.cast()) }
}

// Dimensi diteruskan sebagai argumen, bukan dibaca dari memori global klien asli.
#[unsafe(no_mangle)]
pub extern "C" fn geom_quantize_x_320(value: f32, width: i32) -> f32 {
    crate::geom::quantize_x_320(value, width)
}

#[unsafe(no_mangle)]
pub extern "C" fn geom_quantize_y_480(value: f32, height: i32) -> f32 {
    crate::geom::quantize_y_480(value, height)
}

#[unsafe(no_mangle)]
pub extern "C" fn geom_quantize_x_768(value: f32, width: i32) -> f32 {
    crate::geom::quantize_x_768(value, width)
}

#[unsafe(no_mangle)]
pub extern "C" fn geom_quantize_y_1024(value: f32, height: i32) -> f32 {
    crate::geom::quantize_y_1024(value, height)
}

#[unsafe(no_mangle)]
pub extern "C" fn geom_signed_to_unit(x: f32) -> f32 {
    signed_to_unit(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn geom_sin_kernel(x: f64) -> f32 {
    sin_kernel(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn geom_cos_kernel(x: f64) -> f32 {
    cos_kernel(x)
}

const COLOR_CAPACITY: usize = 16;
static mut COLOR_BUFFER: [u8; COLOR_CAPACITY] = [0; COLOR_CAPACITY];

/// Alamat awal area kerja untuk tiga alamat keluaran HSV.
#[unsafe(no_mangle)]
pub extern "C" fn color_hsv_buffer() -> usize {
    (&raw mut COLOR_BUFFER).addr()
}

fn color_output_ptr(address: usize) -> *mut f32 {
    let buffer = (&raw mut COLOR_BUFFER).cast::<u8>();
    match address.checked_sub(buffer.addr()) {
        Some(offset) if offset <= COLOR_CAPACITY - size_of::<f32>() => {
            buffer.wrapping_add(offset).cast()
        }
        _ => core::arch::wasm32::unreachable(),
    }
}

/// Ketiga keluaran boleh tak sejajar atau bertumpang tindih di area kerja.
#[unsafe(no_mangle)]
pub extern "C" fn color_hsv_to_rgb(h: f32, s: f32, v: f32, r: usize, g: usize, b: usize) {
    let [r, g, b] = [r, g, b].map(color_output_ptr);
    let [red, green, blue] = crate::color::hsv_to_rgb(h, s, v);
    // SAFETY: Semua rentang telah diperiksa. Ikuti urutan store asli untuk alias.
    unsafe {
        if s == 0.0 {
            b.write_unaligned(blue);
            g.write_unaligned(green);
            r.write_unaligned(red);
        } else {
            r.write_unaligned(red);
            g.write_unaligned(green);
            b.write_unaligned(blue);
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn color_pack_rgba(r: f32, g: f32, b: f32, a: f32) -> u32 {
    crate::color::pack_rgba([r, g, b, a])
}

#[unsafe(no_mangle)]
pub extern "C" fn color_blend_opaque(destination: u32, source: u32) -> u32 {
    crate::color::blend_opaque(destination, source)
}

#[unsafe(no_mangle)]
pub extern "C" fn color_pack_rgba_scaled(r: f32, g: f32, b: f32, a: f32, alpha_scale: f32) -> u32 {
    crate::color::pack_rgba_scaled([r, g, b, a], alpha_scale)
}

#[unsafe(no_mangle)]
pub extern "C" fn color_scale_packed_alpha(packed: u32, alpha_scale: f32) -> u32 {
    crate::color::scale_packed_alpha(packed, alpha_scale)
}

#[unsafe(no_mangle)]
pub extern "C" fn color_pack_palette_color(
    r: f32,
    g: f32,
    b: f32,
    a: f32,
    opacity: f32,
    alpha_scale: f32,
) -> u32 {
    crate::color::pack_palette_color([r, g, b, a], opacity, alpha_scale)
}

/// WAT 895: interpolasi per kanal warna packed `0xAABBGGRR`.
#[unsafe(no_mangle)]
pub extern "C" fn color_lerp_packed_color(from: u32, to: u32, t: f32) -> u32 {
    crate::color::lerp_packed_color(from, to, t)
}

/// WAT 424: gabung warna dengan mask terbalik lalu skala kanal merah.
#[unsafe(no_mangle)]
pub extern "C" fn color_blend_inverted_mask(from: u32, to: u32, t: f32) -> u32 {
    crate::color::blend_inverted_mask(from, to, t)
}

/// Skrip Lua yang ditanam di dalam modul WASM.
///
/// Berkasnya disalin dari `reconstructed/lua/` dan disimpan di `lua/` supaya
/// repositori ini bisa dibangun sendiri tanpa bahan dari luar.
macro_rules! lua_scripts {
    ($($name:literal),+ $(,)?) => {
        &[$(($name, include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/lua/", $name)))),+]
    };
}

static LUA_SCRIPTS: &[(&str, &[u8])] = lua_scripts![
    "client_tools.lua",
    "packet_inspector.lua",
    "proton_custom_components.lua",
    "proton_dirt_department.lua",
    "proton_dirt_reactor.lua",
    "proton_hud.lua",
    "proton_modern_dialog.lua",
    "proton_pocket_universe.lua",
    "proton_uno.lua",
    "sandbox_runtime.lua",
];

#[unsafe(no_mangle)]
pub extern "C" fn lua_script_count() -> usize {
    LUA_SCRIPTS.len()
}

/// Bidang `0` memilih nama UTF-8, bidang `1` memilih isi skrip.
fn lua_script_bytes(index: usize, field: u32) -> Option<&'static [u8]> {
    let &(name, source) = LUA_SCRIPTS.get(index)?;
    match field {
        0 => Some(name.as_bytes()),
        1 => Some(source),
        _ => None,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn lua_script_ptr(index: usize, field: u32) -> *const u8 {
    lua_script_bytes(index, field).map_or(std::ptr::null(), <[u8]>::as_ptr)
}

#[unsafe(no_mangle)]
pub extern "C" fn lua_script_len(index: usize, field: u32) -> usize {
    lua_script_bytes(index, field).map_or(0, <[u8]>::len)
}

type Game = Uno<Box<dyn FnMut(usize) -> usize>>;

thread_local! {
    static GAME: RefCell<Option<Game>> = const { RefCell::new(None) };
}

#[unsafe(no_mangle)]
pub extern "C" fn uno_init(seed: u32) {
    let mut state = seed;
    GAME.with_borrow_mut(|slot| {
        *slot = Some(Uno::new(Box::new(move |limit| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            ((u64::from(state) * limit as u64) >> 32) as usize
        })))
    });
}

/// Aksi `0`–`8`: pilih warna pembuka, main, ambil, lewat, terima `+4`,
/// tantang `+4`, panggil UNO, tangkap, lalu langkah bot. Aksi `9` memulai
/// ronde berikutnya. Indeks kartu dan warna mulai dari 0.
#[unsafe(no_mangle)]
pub extern "C" fn uno_action(action: u32, index: u32, color: u32, announced: u32) -> u32 {
    GAME.with_borrow_mut(|slot| {
        let Some(g) = slot else { return 0 };
        let p = Player::Human;
        let color = COLORS.get(color as usize).copied();
        u32::from(match action {
            0 => color.is_some_and(|c| g.choose_start(p, c)),
            1 => g.play(p, index as usize, color, announced != 0),
            2 => g.draw(p),
            3 => g.pass(p),
            4 => g.resolve(p, false),
            5 => g.resolve(p, true),
            6 => g.call_uno(p),
            7 => g.catch(p),
            8 => g.ai(Player::Bot),
            9 if g.phase() == Phase::RoundOver => {
                g.new_round();
                true
            }
            _ => false,
        })
    })
}

/// Bidang `0`–`13`: fase, giliran, warna, ronde, revisi, skor pemain, skor bot,
/// jumlah kartu pemain, jumlah kartu bot, pemenang, pemain yang lupa UNO,
/// kartu teratas, kartu pemain pada indeks, dan boleh-tidaknya kartu dimainkan.
#[unsafe(no_mangle)]
pub extern "C" fn uno_read(field: u32, index: u32) -> i32 {
    GAME.with_borrow(|slot| {
        let Some(g) = slot else { return -1 };
        match field {
            0 => g.phase() as i32,
            1 => g.turn() as i32,
            2 => g.color().map_or(-1, |c| c as i32),
            3 => g.round() as i32,
            4 => g.revision() as i32,
            5 => g.score(Player::Human) as i32,
            6 => g.score(Player::Bot) as i32,
            7 => g.hand(Player::Human).len() as i32,
            8 => g.hand(Player::Bot).len() as i32,
            9 => g.winner().map_or(-1, |p| p as i32),
            10 => g.uno_risk().map_or(-1, |p| p as i32),
            11 => encode(g.top()),
            12 => g
                .hand(Player::Human)
                .get(index as usize)
                .copied()
                .map_or(-1, encode),
            13 => i32::from(g.can_play(Player::Human, index as usize)),
            _ => -1,
        }
    })
}

/// Pemadatan kartu jadi satu bilangan: `id` di bit 8 ke atas, warna di bit 4–7,
/// dan jenis di bit 0–3. Warna `4` berarti tanpa warna.
fn encode(card: Card) -> i32 {
    let kind = match card.kind {
        Kind::Number(n) => i32::from(n),
        Kind::Skip => 10,
        Kind::Reverse => 11,
        Kind::DrawTwo => 12,
        Kind::Wild => 13,
        Kind::DrawFour => 14,
    };
    (i32::from(card.id) << 8) | (card.color.map_or(4, |color| color as i32) << 4) | kind
}
