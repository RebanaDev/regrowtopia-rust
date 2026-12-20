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

#[cfg(test)]
mod tests {
    use super::*;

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
    fn signed_to_unit_endpoints_and_overflow() {
        assert_eq!(signed_to_unit(-1.0), 0.0);
        assert_eq!(signed_to_unit(1.0), 1.0);
        assert_eq!(signed_to_unit(0.0), 0.5);
        assert_eq!(signed_to_unit(3.0), 2.0);
        assert_eq!(signed_to_unit(-3.0), -1.0);
    }
}
