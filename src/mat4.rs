//! Matriks 4×4 dari WASM asli, disimpan per kolom: indeks `kolom * 4 + baris`.

pub type Mat4 = [f32; 16];

/// WASM `1418`: matriks nol, termasuk nol positif pada diagonal.
#[must_use]
pub const fn zero() -> Mat4 {
    [0.0; 16]
}

/// WASM `2168`: translasi pada sumbu X dan Y, tanpa translasi Z.
#[must_use]
pub fn translation_2d(x: f32, y: f32) -> Mat4 {
    let mut matrix = zero();
    for i in [0, 5, 10, 15] {
        matrix[i] = 1.0;
    }
    matrix[12] = x;
    matrix[13] = y;
    matrix
}

/// WASM `1708`: hasil `lhs × rhs`. WAT menghitung semua elemen sebelum
/// menimpa `lhs`. Pertahankan pengelompokan penjumlahan, tanpa `mul_add`.
#[must_use]
pub fn multiply(lhs: Mat4, rhs: Mat4) -> Mat4 {
    core::array::from_fn(|i| {
        let row = i % 4;
        let col = i - row;
        lhs[row + 12] * rhs[col + 3]
            + (lhs[row + 8] * rhs[col + 2] + (lhs[row] * rhs[col] + lhs[row + 4] * rhs[col + 1]))
    })
}

/// WASM `3179`: transformasi titik homogen `(x, y, z, 1)`, lalu bagi
/// dengan `w` kecuali bila `w` adalah `+0` atau `-0`.
///
/// # Safety
/// `out` harus valid untuk ditulis (12 byte); `matrix` dan `point` harus
/// valid dan terinisialisasi untuk dibaca (64 dan 12 byte). Rentang boleh
/// tidak sejajar dan bertumpang tindih, tanpa akses thread lain.
#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) unsafe fn project_point(out: *mut f32, matrix: *const f32, point: *const f32) {
    // SAFETY: Semua offset berada dalam rentang yang dijamin pemanggil.
    unsafe {
        let [x, y, z] = point.cast::<[f32; 3]>().read_unaligned();
        let row = |i| {
            let translation = matrix.add(12 + i).read_unaligned();
            let linear = z * matrix.add(8 + i).read_unaligned()
                + (x * matrix.add(i).read_unaligned() + y * matrix.add(4 + i).read_unaligned());
            // Pertahankan urutan operand f32 dari WAT, termasuk untuk NaN.
            let (lhs, rhs) = if i == 0 {
                (linear, translation)
            } else {
                (translation, linear)
            };
            lhs + rhs
        };
        let mut xyz = [0.0; 3];
        // WAT menyimpan tiap komponen sebelum membaca baris berikutnya.
        for (i, value) in xyz.iter_mut().enumerate() {
            *value = row(i);
            out.add(i).write_unaligned(*value);
        }
        let w = row(3);
        if w != 0.0 {
            for i in (0..3).rev() {
                out.add(i).write_unaligned(xyz[i] / w);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_and_translation_preserve_zero_signs() {
        assert_eq!(zero().map(f32::to_bits), [0; 16]);
        let matrix = translation_2d(-0.0, 3.0);
        assert_eq!(matrix[12].to_bits(), (-0.0_f32).to_bits());
        assert_eq!(matrix[13], 3.0);
        assert_eq!(
            multiply(matrix, translation_2d(2.0, -1.0)),
            translation_2d(2.0, 2.0)
        );
    }

    #[test]
    fn multiply_is_column_major_and_not_commutative() {
        let mut scale = translation_2d(0.0, 0.0);
        scale[0] = 2.0;
        scale[5] = 3.0;
        let shift = translation_2d(5.0, -7.0);
        assert_eq!(&multiply(scale, shift)[12..14], &[10.0, -21.0]);
        assert_eq!(&multiply(shift, scale)[12..14], &[5.0, -7.0]);
    }

    #[test]
    fn project_divides_only_for_nonzero_w() {
        let point = [2.0, -1.0, 6.0];
        let mut matrix = translation_2d(4.0, 5.0);
        let mut out = [0.0; 3];
        for (w, expected) in [(2.0, [3.0, 2.0, 3.0]), (0.0, [6.0, 4.0, 6.0])] {
            matrix[15] = w;
            unsafe { project_point(out.as_mut_ptr(), matrix.as_ptr(), point.as_ptr()) };
            assert_eq!(out, expected);
        }
    }

    #[test]
    fn project_reloads_matrix_after_writing_aliased_output() {
        let mut matrix = translation_2d(0.0, 0.0);
        let ptr = matrix.as_mut_ptr();
        let point = [2.0, 3.0, 4.0];
        // x menimpa koefisien X pada baris Y; y lalu menimpa baris Z.
        unsafe { project_point(ptr.add(1), ptr, point.as_ptr()) };
        assert_eq!(&matrix[1..4], &[2.0 / 37.0, 7.0 / 37.0, 18.0 / 37.0]);
    }
}
