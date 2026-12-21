//! Operasi warna render dari WAT asli, tanpa ketergantungan pada state mesin.

/// WAT 945: hue dalam putaran, tanpa menormalisasi hue negatif ke [0, 1).
pub fn hsv_to_rgb(hue: f32, saturation: f32, value: f32) -> [f32; 3] {
    if saturation == 0.0 {
        return [value; 3];
    }

    let sector = (hue - hue.trunc()).copysign(hue) / (1.0_f32 / 6.0);
    let index = sector as i32;
    let fraction = sector - index as f32;
    let q = value * (1.0 - saturation * fraction);
    let t = value * (1.0 - saturation * (1.0 - fraction));
    let p = value * (1.0 - saturation);
    match index {
        0 => [value, t, p],
        1 => [q, value, p],
        2 => [p, value, t],
        3 => [p, q, value],
        4 => [t, p, value],
        _ => [value, p, q],
    }
}

fn channel_to_byte(channel: f32) -> u8 {
    // Batasi ke [0, 1], biarkan NaN menjadi 0 saat konversi saturasi.
    (channel.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
}

/// WAT 946: kuantisasi RGBA ke bit `0xAABBGGRR`.
pub fn pack_rgba(rgba: [f32; 4]) -> u32 {
    u32::from_le_bytes(rgba.map(channel_to_byte))
}

/// WAT 3056: alpha sumber ditrunkasi setelah dibagi 255, bukan blend linear.
pub fn blend_opaque(destination: u32, source: u32) -> u32 {
    let rgb = if source >> 24 == 255 {
        source
    } else {
        destination
    };
    rgb | 0xff00_0000
}

/// WAT 1031: kalikan alpha sebelum kuantisasi RGBA.
pub fn pack_rgba_scaled([r, g, b, a]: [f32; 4], alpha_scale: f32) -> u32 {
    pack_rgba([r, g, b, a * alpha_scale])
}

/// WAT 3034: pertahankan warna jika skala >= 1; jika tidak, trunkasi alpha.
pub fn scale_packed_alpha(packed: u32, alpha_scale: f32) -> u32 {
    if alpha_scale >= 1.0 {
        packed
    } else {
        let alpha = (alpha_scale * (packed >> 24) as f32) as u32;
        (packed & 0x00ff_ffff) | (alpha << 24)
    }
}

/// WAT 454: masukan `rgba` adalah entri palet yang telah dipilih pemanggil.
pub fn pack_palette_color(rgba: [f32; 4], opacity: f32, alpha_scale: f32) -> u32 {
    pack_rgba_scaled(rgba, opacity * alpha_scale)
}

/// WAT 895: interpolasi per kanal `from -> to` pada warna packed `0xAABBGGRR`.
///
/// Kanal dihitung `trunc_sat(base + (target - base) * t)`; `from` adalah
/// basis (channel di-`convert_i32_u`), `to` target. Nilai kanal yang dihasilkan
/// tidak di-mask, sama seperti WAT (penambahan lewat `i32.add`).
pub fn lerp_packed_color(from: u32, to: u32, t: f32) -> u32 {
    let channel = |shift: u32, mask: u32| -> i32 {
        let base = (from >> shift) & mask;
        let target = (to >> shift) & mask;
        let mixed = (target as i32 - base as i32) as f32 * t + base as f32;
        (mixed as i32) << shift
    };
    (channel(0, 255) + channel(24, 255) + channel(16, 255) + channel(8, 255)) as u32
}

/// WAT 424: gabungkan warna `from` dengan `to` yang ditafsirkan sebagai mask
/// terbalik, lalu skala kanal merah dengan `t`.
///
/// Bila `to != -1`, tiap kanal = `max(from_ch - (!to_ch & 255), 0)`. Bila
/// `to == -1` dan `t != 1`, kanal diambil langsung dari `from`. Kanal merah
/// (byte rendah) dikalikan `t` dengan `trunc_sat` ke u32 sebelum digabung.
#[must_use]
pub fn blend_inverted_mask(from: u32, to: u32, t: f32) -> u32 {
    let (red, green, blue, alpha) = if to != u32::MAX {
        let inv = !to;
        let sub = |shift: u32, mask: u32| {
            let diff = ((from >> shift) & mask) as i32 - ((inv >> shift) & mask) as i32;
            if diff > 0 { diff } else { 0 }
        };
        (sub(0, 255), sub(8, 255), sub(16, 255), sub(24, 255))
    } else if t == 1.0 {
        return from;
    } else {
        (
            (from & 255) as i32,
            ((from >> 8) & 255) as i32,
            ((from >> 16) & 255) as i32,
            (from >> 24) as i32,
        )
    };
    let scaled_red = (t * red as f32) as u32;
    scaled_red | ((blue as u32) << 16) | ((green as u32) << 8) | ((alpha as u32) << 24)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lerp_packed_color_matches_wat() {
        // Referensi dari harness wat2wasm+node pada badan WAT 895.
        let cases: [(u32, u32, f32, u32); 6] = [
            (0x0000_0000, 0xffff_ffff, 0.5, 0x7f7f_7f7f),
            (0xff00_00ff, 0x00ff_0000, 0.25, 0xbf3f_00bf),
            (0x1122_3344, 0x5566_7788, 1.0, 0x5566_7788),
            (0x1122_3344, 0x5566_7788, 0.0, 0x1122_3344),
            (0x0000_0000, 0xffff_ffff, 2.0, 0xffff_fffe),
            (0x0000_0000, 0xffff_ffff, -1.0, 0x0000_0001),
        ];
        for (from, to, t, want) in cases {
            assert_eq!(
                lerp_packed_color(from, to, t),
                want,
                "lerp({from:#010x}, {to:#010x}, {t})"
            );
        }
    }

    #[test]
    fn blend_inverted_mask_matches_wat() {
        // Referensi dari harness wat2wasm+node pada badan WAT 424.
        let cases: [(u32, u32, f32, u32); 6] = [
            (0xffff_ffff, 0x0f0f_0f0f, 0.5, 0x0f0f_0f07),
            (0xffff_ffff, 0xffff_ffff, 0.5, 0xffff_ff7f),
            (0xffff_ffff, 0xffff_ffff, 1.0, 0xffff_ffff),
            (0x1234_5678, 0x8765_4321, 0.5, 0x0000_0000),
            (0x80ff_80ff, 0x0000_0000, 1.0, 0x0000_0000),
            (0x80ff_80ff, 0x0000_0000, 0.25, 0x0000_0000),
        ];
        for (from, to, t, want) in cases {
            assert_eq!(
                blend_inverted_mask(from, to, t),
                want,
                "blend({from:#010x}, {to:#010x}, {t})"
            );
        }
    }

    #[test]
    fn hsv_sectors_and_grayscale() {
        for (hue, rgb) in [
            (0.0, [1.0, 0.0, 0.0]),
            (1.0 / 6.0, [1.0, 1.0, 0.0]),
            (2.0 / 6.0, [0.0, 1.0, 0.0]),
            (3.0 / 6.0, [0.0, 1.0, 1.0]),
            (4.0 / 6.0, [0.0, 0.0, 1.0]),
            (5.0 / 6.0, [1.0 - 4.0 * f32::EPSILON, 0.0, 1.0]),
            (1.0, [1.0, 0.0, 0.0]),
            (-0.5, [1.0, 0.0, 1.0]),
            (-0.125, [1.0, -0.75, 0.0]),
        ] {
            assert_eq!(hsv_to_rgb(hue, 1.0, 1.0), rgb, "hue={hue}");
        }
        assert_eq!(
            hsv_to_rgb(f32::NAN, -0.0, -0.0).map(f32::to_bits),
            [0x8000_0000; 3]
        );
    }

    #[test]
    fn rgba_rounds_and_saturates_in_byte_order() {
        assert_eq!(pack_rgba([0.5, 0.25, 0.75, 1.0]), 0xffbf_4080);
        assert_eq!(
            pack_rgba([f32::NAN, f32::INFINITY, -0.1, f32::NEG_INFINITY]),
            0x0000_ff00
        );
    }

    #[test]
    fn packed_blend_is_binary_and_forces_opaque_alpha() {
        assert_eq!(blend_opaque(0x1234_5678, 0xfeab_cdef), 0xff34_5678);
        assert_eq!(blend_opaque(0x1234_5678, 0xffab_cdef), 0xffab_cdef);
    }

    #[test]
    fn alpha_scaling_distinguishes_rounding_truncation_and_product_order() {
        let rgba = [0.125, 0.25, 0.75, 1.0];
        assert_eq!(pack_rgba_scaled(rgba, 0.5), 0x80bf_4020);
        assert_eq!(scale_packed_alpha(0xffbf_4020, 0.5), 0x7fbf_4020);
        assert_eq!(scale_packed_alpha(0x7fbf_4020, f32::INFINITY), 0x7fbf_4020);
        assert_eq!(scale_packed_alpha(0xffbf_4020, f32::NAN), 0x00bf_4020);
        assert_eq!(pack_palette_color(rgba, 0.5, 0.5), 0x40bf_4020);
        assert_eq!(
            pack_palette_color(
                [0.125, 0.25, 0.75, f32::from_bits(0x0008_0000)],
                f32::MAX,
                2.0
            ),
            0xffbf_4020
        );
    }
}
