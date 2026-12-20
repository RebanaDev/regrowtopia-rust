//! Matematika quad sprite atlas untuk jalur umum WAT 455 → 1217.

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
        if self.scale == [0.0; 2]
            || self.image_size.into_iter().any(|size| size <= 0)
            || self.texture_size.into_iter().any(|size| size <= 0)
        {
            return None;
        }
        // Posisi acuan tiap sumbu: 0 di awal, 1 di tengah, 2 di akhir.
        let [ax, ay] = match self.anchor {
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
        };
        let [x, y] = self.position;
        let [sx, sy] = self.scale;
        let [w, h] = self.cell_size;
        let [left, right] = axis_bounds(x, w, sx, ax, self.anchor == 0);
        let [top, bottom] = axis_bounds(y, h, sy, ay, self.anchor == 0);
        let [u0, v0, u1, v1] =
            crate::geom::sprite_atlas_uv_pixels(self.cell_size, self.cell, self.inset, self.flip);
        let [iw, ih] = self.image_size.map(|n| n as f32);
        let [tw, th] = self.texture_size.map(|n| n as f32);
        let u_ratio = iw / tw;
        let v_ratio = ih / th;
        // WAT 1217 memakai rasio gambar/tekstur dan membalik sumbu V.
        // Jangan sederhanakan ke pembagian langsung: hasil f32 bisa berbeda.
        let u0 = u_ratio * (u0 / iw);
        let u1 = u_ratio * (u1 / iw);
        let v0 = v_ratio * ((ih - v0) / ih) + (1.0 - v_ratio);
        let v1 = 1.0 - v_ratio * (v1 / ih);
        Some([
            [left, top, u0, v0],
            [right, top, u1, v0],
            [right, bottom, u1, v1],
            [left, bottom, u0, v1],
        ])
    }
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

#[cfg(test)]
mod tests {
    use super::*;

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
