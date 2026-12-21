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
        let mut horizontal = axis_bounds(x, w, sx, ax, self.anchor == 0);
        let mut vertical = axis_bounds(y, h, sy, ay, self.anchor == 0);
        if let Some([[px, py], [ux, uy]]) = grid {
            let gx = screen_grid_factor(px, ux);
            let gy = screen_grid_factor(py, uy);
            horizontal = horizontal.map(|edge| snap_edge(edge, gx));
            vertical = vertical.map(|edge| snap_edge(edge, gy));
        }
        let [left, right] = horizontal;
        let [top, bottom] = vertical;
        let mut corners = [[left, top], [right, top], [right, bottom], [left, bottom]];
        if let Some(SpriteRotation {
            pivot: [px, py],
            sin,
            cos,
        }) = rotation
        {
            corners = corners.map(|[x, y]| {
                let dx = x - px;
                let dy = y - py;
                // Ikuti pengelompokan f32 WAT: pivot + (produk + produk).
                // Negasi sinus terjadi sebelum perkalian; jangan gunakan FMA.
                [px + (dx * cos + dy * -sin), py + (dx * sin + cos * dy)]
            });
        }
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
        let uv = [[u0, v0], [u1, v0], [u1, v1], [u0, v1]];
        Some(core::array::from_fn(|i| {
            let [x, y] = corners[i];
            let [u, v] = uv[i];
            [x, y, u, v]
        }))
    }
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
