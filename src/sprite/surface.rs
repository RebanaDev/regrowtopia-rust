//! Klasifikasi untuk pass permukaan WAT 4596 dan emisi geometri sebelum
//! unggah 44 byte per simpul oleh WAT 1416.
//! WAT 5702 memanggil builder lewat slot 3851, lalu mengirim buffer yang sama
//! lewat slot 3824 (WAT 3168 → 1416), bersama rentang gambar per tekstur.

/// Empat sudut dalam urutan rekaman 4596: kiri atas, kanan atas, kanan bawah,
/// kiri bawah. Urutan ini tidak berubah untuk mask yang dibalik atau quad miring.
#[derive(Clone, Copy, Debug)]
pub struct SurfaceQuad {
    /// Posisi dalam piksel sebelum pembagian dengan ukuran layar logis.
    pub positions: [[f32; 2]; 4],
    /// UV mask per sudut, sudah dihitung oleh pemanggil (bukan UV lokal 0–1).
    pub mask_uv: [[f32; 2]; 4],
    /// Nilai dasar atribut material Y, sebelum penambahan per sudut.
    pub material_base: f32,
    pub material_offsets: [f32; 4],
    pub material_z: f32,
    pub material_w: f32,
    pub edge_flags: u32,
    pub kind: SurfaceKind,
}

/// Hanya material yang ditangani oleh pass permukaan WebGL saat ini.
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SurfaceKind {
    Ice = 2,
    Reflective = 3,
    Mirror = 4,
    WetFilm = 6,
}

/// Kelas lookup WAT 809; kode ini bukan atribut `kind` simpul.
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReflectionClass {
    None = 0,
    Flagged = 1,
    Ice = 2,
    Reflective = 3,
    Mirror = 4,
    Special = 11,
}

/// Metadata definisi item yang dibaca pass permukaan.
#[derive(Clone, Copy, Debug)]
pub struct SurfaceItem {
    pub id: u32,
    pub item_type: u8,
    pub byte_5: u8,
    pub byte_52: u8,
}

impl SurfaceItem {
    #[must_use]
    pub fn reflection_class(self) -> ReflectionClass {
        use ReflectionClass::{Ice, Mirror, None, Reflective, Special};

        if self.item_type == 29 || self.id == 5602 {
            Ice
        } else if matches!(self.item_type, 3 | 80)
            || matches!(
                self.id,
                // Daftar WAT 880.
                242 | 1796
                    | 2408
                    | 2950
                    | 4428
                    | 4802
                    | 5260
                    | 5814
                    | 5980
                    | 7188
                    | 9640
                    | 10410
                    | 11550
                    | 11586
                    | 11902
                    | 12654
            )
        {
            Special
        } else if matches!(self.id, 262 | 548 | 1610 | 1612) {
            Reflective
        } else if matches!(self.id, 1872 | 1926 | 5468 | 7740) {
            Mirror
        } else if self.byte_5 == 1 {
            Reflective
        } else {
            None
        }
    }
}

/// Masukan lokal untuk lookup tetangga, tanpa membawa penyimpanan dunia.
#[derive(Clone, Copy, Debug)]
pub struct SurfaceTile {
    pub foreground: u16,
    pub background: u16,
    pub flags: u16,
    pub extra_kind: u32,
}

impl SurfaceTile {
    /// WAT 809 memilih definisi foreground, atau background hanya jika foreground nol.
    #[must_use]
    pub fn reflection_class(
        self,
        item_at: impl FnOnce(u16) -> Option<SurfaceItem>,
    ) -> ReflectionClass {
        if self.flags & 0x0400 != 0 {
            return ReflectionClass::Flagged;
        }
        let slot = if self.foreground != 0 {
            self.foreground
        } else {
            self.background
        };
        item_at(slot).map_or(ReflectionClass::None, SurfaceItem::reflection_class)
    }
}

/// Parameter untuk satu baris dalam pemindaian kolom penghalang WAT 1732.
#[derive(Clone, Copy, Debug)]
pub struct ObstacleRow {
    pub foreground: u16,
    pub flags: u16,
    pub extra_kind: u32,
}

/// Pemindaian kolom penghalang WAT 1732.
/// Memindai baris `start_row` hingga `row_count` dalam kolom, mencari
/// baris pertama yang memuat tegel penghalang. Mengembalikan baris
/// blokir, atau `row_count` jika tidak ada yang ditemukan.
///
/// `rows` berisi data tiap baris dalam kolom. `item_at` menyelesaikan ID
/// foreground menjadi definisi item.
#[must_use]
pub fn first_blocking_row(
    rows: &[ObstacleRow],
    start_row: u16,
    item_at: impl Fn(u16) -> Option<SurfaceItem>,
) -> u16 {
    let mut row = start_row;
    let total = rows.len() as u16;
    while row < total {
        let Some(r) = rows.get(row as usize) else {
            return total;
        };
        if r.foreground == 0 {
            row += 1;
            continue;
        }
        let Some(item) = item_at(r.foreground) else {
            row += 1;
            continue;
        };
        if item.byte_52 == 1 {
            return row;
        }
        match r.flags.wrapping_sub(4) {
            0 | 5 => return row,
            _ => {}
        }
        row += 1;
    }
    total
}

/// Lookup tegel WAT 406 di grid render. `grid` adalah pointer ke catatan
/// batas grid (x, y, lebar, tinggi), `col` dan `row` adalah koordinat
/// kisi. Mengembalikan `(foreground, flags, extra_kind)` atau nol jika
/// koordinat di luar batas atau cell kosong.
///
/// `tile_at` menyelesaikan entri tegel dalam grid berdasarkan indeks
/// linear `row * grid_width + col`.
#[must_use]
pub fn tile_lookup(
    grid_bounds: [i32; 4],
    col: i32,
    row: i32,
    grid_width: i32,
    tile_at: impl Fn(i32) -> Option<ObstacleRow>,
) -> Option<(u16, u16, u32)> {
    let [gx, gy, gw, gh] = grid_bounds;
    if col < gx || col >= gx + gw || row < gy || row >= gy + gh {
        return None;
    }
    let index = (row - gy) * grid_width + (col - gx);
    let r = tile_at(index)?;
    if r.foreground == 0 {
        return None;
    }
    Some((r.foreground, r.flags, r.extra_kind))
}

impl SurfaceTile {
    /// Predikat tetangga film basah WAT 2717. Pemanggil memasok baris penghalang
    /// pertama yang biasanya dicari dan disimpan oleh WAT 1732.
    #[must_use]
    pub fn blocks_wet_film_edge(
        self,
        at_first_blocking_row: bool,
        item_at: impl FnOnce(u16) -> Option<SurfaceItem>,
    ) -> bool {
        if !at_first_blocking_row || self.foreground == 0 || self.flags & 0x0400 != 0 {
            return false;
        }
        let Some(item) = item_at(self.foreground) else {
            return false;
        };
        let bit_6 = self.flags & 64 != 0;
        item.reflection_class() == ReflectionClass::None
            && item.item_type != 16
            && (item.byte_52 == 1 || matches!((self.extra_kind, bit_6), (4, false) | (9, true)))
    }
}

/// Kekuatan film dan hasil lookup WAT 2717 di kanan rekaman tanpa tile.
/// WAT memakai koordinat (0, 0) untuk rekaman ini, jadi sisi kiri di luar grid.
#[derive(Clone, Copy, Debug)]
pub struct WetFilm {
    pub strength: f32,
    pub right_blocked: bool,
}

impl SurfaceQuad {
    /// Klasifikasi dan geometri WAT 4596 untuk rekaman yang tidak menunjuk tile.
    /// Rekaman dengan tile terpasang memakai jalur ketinggian dan tetangga lain.
    #[must_use]
    pub fn from_item_without_tile(
        positions: [[f32; 2]; 4],
        mask_uv: [[f32; 2]; 4],
        item: SurfaceItem,
        screen: [f32; 2],
        observer_x: f32,
        wet: WetFilm,
    ) -> Option<Self> {
        let [width, height] = screen;
        if !(width > 0.0 && height > 0.0) {
            return None;
        }
        let [y0, y1, y2, y3] = positions.map(|p| p[1]);
        let material_base = (if y0 > y1 { y1 } else { y0 }) / height;
        let material_z = (if y3 > y2 { y3 } else { y2 }) / height - material_base;
        if material_z <= 0.0 {
            return None;
        }
        let (kind, material_w, edge_flags) = match item.reflection_class() {
            ReflectionClass::Ice => (SurfaceKind::Ice, 15.0, 15),
            ReflectionClass::Special => (SurfaceKind::Reflective, 3.0, 0),
            ReflectionClass::Reflective => {
                let w = match item.id {
                    1610 => 1.0,
                    1612 => 2.0,
                    _ => 0.0,
                };
                (SurfaceKind::Reflective, w, 0)
            }
            ReflectionClass::Mirror => (SurfaceKind::Mirror, 0.0, 0),
            ReflectionClass::None if wet.strength <= 0.0 => return None,
            ReflectionClass::None => (
                SurfaceKind::WetFilm,
                wet.strength,
                1 | (u32::from(!wet.right_blocked) << 1),
            ),
            // Kelas 1 hanya berasal dari flag tile, bukan definisi item.
            ReflectionClass::Flagged => unreachable!(),
        };
        let quad = Self {
            positions,
            mask_uv,
            material_base,
            material_offsets: [0.0; 4],
            material_z,
            material_w,
            edge_flags,
            kind,
        };
        Some(if kind == SurfaceKind::Mirror {
            quad.with_mirror_axis(width, observer_x)
        } else {
            quad
        })
    }

    /// Klasifikasi dan geometri WAT 4596 untuk rekaman yang menunjuk tile.
    /// Menggunakan lookup tegel melalui `tile_at` dan pemindaian kolom
    /// penghalang `first_blocking_row` untuk menentukan flag film basah.
    ///
    /// `tile_at` menyelesaikan entri tegel dalam grid berdasarkan indeks
    /// linear `row * grid_width + col`. `item_at` menyelesaikan ID foreground
    /// tegel menjadi definisi item (untuk membaca `byte_52` sebagai flag
    /// pemblokir film basah kanan).
    #[must_use]
    #[allow(clippy::too_many_arguments)]
    pub fn from_item_with_tile(
        positions: [[f32; 2]; 4],
        mask_uv: [[f32; 2]; 4],
        item: SurfaceItem,
        screen: [f32; 2],
        observer_x: f32,
        wet: WetFilm,
        grid_bounds: [i32; 4],
        col: i32,
        row: i32,
        grid_width: i32,
        tile_at: impl Fn(i32) -> Option<ObstacleRow>,
        item_at: impl Fn(u16) -> Option<SurfaceItem>,
    ) -> Option<Self> {
        let [width, height] = screen;
        if !(width > 0.0 && height > 0.0) {
            return None;
        }
        let [y0, y1, y2, y3] = positions.map(|p| p[1]);
        let material_base = (if y0 > y1 { y1 } else { y0 }) / height;
        let material_z = (if y3 > y2 { y3 } else { y2 }) / height - material_base;
        if material_z <= 0.0 {
            return None;
        }
        let (kind, material_w, edge_flags) = match item.reflection_class() {
            ReflectionClass::Ice => (SurfaceKind::Ice, 15.0, 15),
            ReflectionClass::Special => (SurfaceKind::Reflective, 3.0, 0),
            ReflectionClass::Reflective => {
                let w = match item.id {
                    1610 => 1.0,
                    1612 => 2.0,
                    _ => 0.0,
                };
                (SurfaceKind::Reflective, w, 0)
            }
            ReflectionClass::Mirror => (SurfaceKind::Mirror, 0.0, 0),
            ReflectionClass::None => {
                // Rekaman yang menunjuk tile: cek apakah foreground tegel
                // cocok dengan ID item rekaman. Jika cocok, film basah aktif
                // dengan right_blocked dari byte_52 tegel (WAT 4596).
                let mut wet_film = wet;
                if let Some((fg, _, _)) = tile_lookup(grid_bounds, col, row, grid_width, &tile_at)
                    && fg != 0
                    && u32::from(fg) == item.id
                    && let Some(tile_item) = item_at(fg)
                {
                    wet_film.right_blocked = tile_item.byte_52 == 1;
                }
                if wet_film.strength <= 0.0 {
                    return None;
                }
                (
                    SurfaceKind::WetFilm,
                    wet_film.strength,
                    1 | (u32::from(!wet_film.right_blocked) << 1),
                )
            }
            ReflectionClass::Flagged => unreachable!(),
        };
        let quad = Self {
            positions,
            mask_uv,
            material_base,
            material_offsets: [0.0; 4],
            material_z,
            material_w,
            edge_flags,
            kind,
        };
        Some(if kind == SurfaceKind::Mirror {
            quad.with_mirror_axis(width, observer_x)
        } else {
            quad
        })
    }

    /// Cabang cermin WAT 4596: sumbu X pusat quad di layar dan pilihan
    /// arah relatif terhadap X pengamat yang sudah dinormalisasi.
    #[must_use]
    pub fn with_mirror_axis(mut self, screen_width: f32, observer_x: f32) -> Self {
        let center = ((self.positions[0][0] + self.positions[2][0]) * 0.5) / screen_width;
        self.kind = SurfaceKind::Mirror;
        self.material_base = center;
        self.material_offsets = [0.0; 4];
        self.material_w = if observer_x < center { -1.0 } else { 1.0 };
        self.edge_flags = 0;
        self
    }

    /// Layout asli `[x, y, u, v, kind, material_y, z, w, mask_u, mask_v, flags]`.
    /// Gerbang ukuran layar adalah `width > 0 && height > 0`, seperti WAT 4596.
    /// Tidak melakukan culling, sorting, atau perhitungan tetangga.
    #[must_use]
    pub fn vertices(self, screen: [f32; 2]) -> Option<[[f32; 11]; 6]> {
        let [width, height] = screen;
        if !(width > 0.0 && height > 0.0) {
            return None;
        }
        let corners = std::array::from_fn::<_, 4, _>(|i| {
            let [x, y] = self.positions[i];
            let [mask_u, mask_v] = self.mask_uv[i];
            [
                x / width,
                y / height,
                f32::from(i == 1 || i == 2),
                f32::from(i > 1),
                self.kind as u32 as f32,
                self.material_base + self.material_offsets[i],
                self.material_z,
                self.material_w,
                mask_u,
                mask_v,
                self.edge_flags as f32,
            ]
        });
        // Enam indeks di alamat 365240, dibaca oleh loop akhir WAT 4596.
        Some([0, 3, 2, 0, 2, 1].map(|i| corners[i]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(byte_52: u8) -> SurfaceItem {
        SurfaceItem {
            id: 1,
            item_type: 0,
            byte_5: 0,
            byte_52,
        }
    }

    #[test]
    fn first_blocking_row_ditemukan_di_byte_52() {
        let rows = [
            ObstacleRow {
                foreground: 0,
                flags: 0,
                extra_kind: 0,
            },
            ObstacleRow {
                foreground: 1,
                flags: 0,
                extra_kind: 0,
            },
            ObstacleRow {
                foreground: 1,
                flags: 0,
                extra_kind: 0,
            },
        ];
        let found = first_blocking_row(&rows, 0, |id| (id == 1).then(|| item(0)));
        assert_eq!(found, rows.len() as u16);
        let rows = [
            ObstacleRow {
                foreground: 0,
                flags: 0,
                extra_kind: 0,
            },
            ObstacleRow {
                foreground: 1,
                flags: 0,
                extra_kind: 0,
            },
            ObstacleRow {
                foreground: 1,
                flags: 0,
                extra_kind: 0,
            },
        ];
        let found = first_blocking_row(&rows, 0, |id| (id == 1).then(|| item(1)));
        assert_eq!(found, 1);
    }

    #[test]
    fn first_blocking_row_ditemukan_via_flags() {
        let rows = [
            ObstacleRow {
                foreground: 1,
                flags: 4,
                extra_kind: 0,
            },
            ObstacleRow {
                foreground: 1,
                flags: 9,
                extra_kind: 0,
            },
        ];
        let found = first_blocking_row(&rows, 0, |id| (id == 1).then(|| item(0)));
        assert_eq!(found, 0);
        let found = first_blocking_row(&rows, 1, |id| (id == 1).then(|| item(0)));
        assert_eq!(found, 1);
    }

    #[test]
    fn first_blocking_row_lewati_foreground_nol() {
        let rows = [
            ObstacleRow {
                foreground: 0,
                flags: 4,
                extra_kind: 0,
            },
            ObstacleRow {
                foreground: 0,
                flags: 9,
                extra_kind: 0,
            },
            ObstacleRow {
                foreground: 1,
                flags: 0,
                extra_kind: 0,
            },
        ];
        let found = first_blocking_row(&rows, 0, |id| (id == 1).then(|| item(0)));
        assert_eq!(found, 3);
    }

    #[test]
    fn first_blocking_row_dari_start_row() {
        let rows = [
            ObstacleRow {
                foreground: 1,
                flags: 4,
                extra_kind: 0,
            },
            ObstacleRow {
                foreground: 1,
                flags: 0,
                extra_kind: 0,
            },
        ];
        let found = first_blocking_row(&rows, 1, |id| (id == 1).then(|| item(0)));
        assert_eq!(found, 2);
    }

    #[test]
    fn from_item_with_tile_cocok_tetap_wet_film() {
        let positions = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
        let mask = [[0.0, 0.0]; 4];
        let item = SurfaceItem {
            id: 7,
            item_type: 0,
            byte_5: 0,
            byte_52: 0,
        };
        let screen = [100.0, 100.0];
        let wet = WetFilm {
            strength: 0.5,
            right_blocked: false,
        };
        let grid = [0, 0, 2, 2];
        let col = 1;
        let row = 0;
        let grid_width = 2;

        // Foreground tegel cocok dengan id item, byte_52 == 1 -> right_blocked.
        let tile_at = |idx| {
            (idx == row * grid_width + col).then_some(ObstacleRow {
                foreground: 7,
                flags: 0,
                extra_kind: 0,
            })
        };
        let item_at = |id| {
            (id == 7).then_some(SurfaceItem {
                id: 7,
                item_type: 0,
                byte_5: 0,
                byte_52: 1,
            })
        };
        let quad = SurfaceQuad::from_item_with_tile(
            positions, mask, item, screen, 0.0, wet, grid, col, row, grid_width, tile_at, item_at,
        )
        .unwrap();
        assert_eq!(quad.kind, SurfaceKind::WetFilm);
        assert_eq!(quad.edge_flags, 1);
    }

    #[test]
    fn from_item_with_tile_tidak_cocok_tetap_wet_film() {
        let positions = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
        let mask = [[0.0, 0.0]; 4];
        let item = SurfaceItem {
            id: 7,
            item_type: 0,
            byte_5: 0,
            byte_52: 0,
        };
        let screen = [100.0, 100.0];
        let wet = WetFilm {
            strength: 0.5,
            right_blocked: false,
        };
        let grid = [0, 0, 2, 2];
        let col = 1;
        let row = 0;
        let grid_width = 2;

        // Foreground tegel berbeda dari id item -> tidak ada perubahan right_blocked.
        let tile_at = |idx| {
            (idx == row * grid_width + col).then_some(ObstacleRow {
                foreground: 8,
                flags: 0,
                extra_kind: 0,
            })
        };
        let item_at = |id| {
            (id == 8).then_some(SurfaceItem {
                id: 8,
                item_type: 0,
                byte_5: 0,
                byte_52: 1,
            })
        };
        let quad = SurfaceQuad::from_item_with_tile(
            positions, mask, item, screen, 0.0, wet, grid, col, row, grid_width, tile_at, item_at,
        )
        .unwrap();
        assert_eq!(quad.kind, SurfaceKind::WetFilm);
        assert_eq!(quad.edge_flags, 3);
    }
}
