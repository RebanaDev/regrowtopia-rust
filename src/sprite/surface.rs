//! Tahap emisi geometri permukaan WAT 4596: sesudah klasifikasi dan
//! penelusuran tetangga, sebelum unggah 44 byte per simpul oleh WAT 1416.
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

impl SurfaceQuad {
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
