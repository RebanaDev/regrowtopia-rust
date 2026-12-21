# regrowtopia-rust

Reimplementasi klien **ReGrowtopia** (Growtopia, v1.54 WebAssembly) dalam Rust,
ditargetkan ke `wasm32-unknown-unknown`.

Proyek ini memindahkan bagian-bagian modul WASM asli ke Rust sedikit demi
sedikit. Fokusnya bukan membangun ulang seluruh gim sekaligus, melainkan
memindahkan satu bagian, lalu membuktikan hasilnya sama dengan aslinya.

## Status

| Bagian | Keadaan |
|---|---|
| Aturan permainan kartu UNO (`lua/proton_uno.lua`) | Selesai dipindahkan, ada unit test |
| Fungsi geometri 2D dan sprite | Dipindahkan, diuji bit demi bit terhadap WAT asli |
| ABI warna render | Dipindahkan, diuji terhadap WAT asli |
| 10 skrip Lua | Ditahan utuh di dalam modul WASM; dijalankan di build native |
| Runtime Lua (`src/lua.rs`, `src/lua_manager.rs`) | Berjalan native: API skrip, timer, hook, dispatch event |
| Mesin, UI, jaringan, mini-game lain | Belum dipindahkan |

Yang sudah setara secara pasti adalah **isi 10 skrip Lua**, **hasil hitung
fungsi geometri/sprite/warna** terhadap WAT asli, dan **perilaku UNO** untuk
aturan yang sudah diuji. Runtime Lua berjalan native; di WASM skrip hanya data.

## Struktur

```
.
├── .github/workflows/ci.yml   # format, clippy, test, build WASM, verifikasi
├── lua/                       # 10 skrip Lua asli, ditanam ke modul lewat include_bytes!
├── scripts/verify-wasm.mjs    # pemeriksa modul WASM hasil build
└── src/
    ├── lib.rs                 # deklarasi modul dan re-ekspor
    ├── geom.rs                # fungsi geometri dari WASM asli
    ├── sprite.rs              # emisi quad sprite dari WAT asli
    ├── mat4.rs                # matriks 4×4
    ├── color.rs               # packing/blending warna
    ├── trig_reduce.rs         # reduksi trigonometri tabel WAT
    ├── lua.rs                 # runtime Lua: API skrip, timer, hook, dispatch
    ├── lua_manager.rs         # banyak skrip: tick serentak, sebar event
    ├── uno.rs                 # aturan permainan UNO, bebas dari mesin Proton
    └── abi.rs                 # ekspor WebAssembly
```

## Membangun

Butuh Rust stabil dan target `wasm32-unknown-unknown`.

```bash
rustup target add wasm32-unknown-unknown

cargo test
cargo build --release --target wasm32-unknown-unknown
node scripts/verify-wasm.mjs
```

Hasil build ada di
`target/wasm32-unknown-unknown/release/regrowtopia_rust.wasm`.

## Ekspor WebAssembly

Fungsi geometri menerima nilai langsung, bukan alamat memori linear seperti
modul asli. Jadi hasil komputasinya setara, tetapi bentuk pemanggilannya beda.

| Ekspor | Arti |
|---|---|
| `geom_vec2_length(x, y)` | panjang vektor (fungsi asli `5946`) |
| `geom_vec2_distance(ax, ay, bx, by)` | jarak dua titik (fungsi asli `5947`) |
| `geom_rect_overlaps(...)` | uji tumpang tindih dua persegi panjang (fungsi asli `1210`) |
| `geom_signed_to_unit(x)` | petakan `[-1, 1]` ke `[0, 1]` (fungsi asli `4872`) |
| `lua_script_count()` | jumlah skrip Lua yang ditanam |
| `lua_script_ptr(index, 0\|1)` | penunjuk ke nama atau isi skrip |
| `lua_script_len(index, 0\|1)` | panjang nama atau isi skrip |
| `uno_init(seed)` | mulai permainan UNO baru dengan benih tertentu |
| `uno_action(action, index, color, announced)` | jalankan satu aksi |
| `uno_read(field, index)` | baca keadaan permainan |

### ABI warna render

Semua kanal dan faktor skala bertipe `f32`. Warna terkemas bertipe `i32`
(bit `0xAABBGGRR`, tanpa tanda di Rust; gunakan `>>> 0` di JavaScript).

| WAT asli | Ekspor Rust/WASM | Perbedaan ABI dan perilaku |
|---|---|---|
| `945` (166077–166204) | `color_hsv_to_rgb(h, s, v, r_ptr, g_ptr, b_ptr)` | Tiga alamat keluaran tetap terpisah. Setiap rentang 4 byte harus berada dalam area kerja 16 byte dari `color_hsv_buffer()`. Alamat tak sejajar dan alias didukung; dengan `s == ±0` urutan tulis B, G, R, selain itu R, G, B. Alamat tidak valid memicu trap sebelum penulisan apa pun. |
| `946` (166205–166287) | `color_pack_rgba(r, g, b, a)` | Empat kanal langsung menggantikan penunjuk RGBA. Kanal dibatasi ke [0, 1], lalu dikuantisasi dengan `× 255 + 0.5` dan trunkasi; NaN menjadi 0. |
| `3056` (859742–859798) | `color_blend_opaque(destination, source)` | ABI tetap dua warna terkemas. RGB sumber dipakai hanya saat alpha sumber 255; selain itu RGB tujuan dipakai. Alpha keluaran selalu 255. |
| `1031` (194249–194335) | `color_pack_rgba_scaled(r, g, b, a, alpha_scale)` | Penunjuk diganti kanal langsung. Skala alpha diberikan eksplisit dan diterapkan sebelum kuantisasi. |
| `3034` (850978–851004) | `color_scale_packed_alpha(packed, alpha_scale)` | Skala alpha eksplisit. Skala ≥ 1 mempertahankan warna; selain itu alpha dikalikan dan ditrunkasi tanpa pembulatan. |
| `454` (34604–34706) | `color_pack_palette_color(r, g, b, a, opacity, alpha_scale)` | Pemanggil memilih entri palet dan mengirim kanal RGBA langsung. Alpha dikalikan dengan hasil `opacity * alpha_scale` sebelum kuantisasi. |

`alpha_scale` menggantikan `f32` di `state + 2956` (WAT membaca penunjuk
state dari alamat `441888`). Untuk `454`, entri yang dipilih WAT berada di
`state + 3196 + 16 * index`. ABI Rust tidak membaca layout state itu atau
melakukan pengindeksan palet. Logika warna murni tersedia di `src/color.rs`.

Untuk uji diferensial yang mengeksekusi keenam badan fungsi dari WAT asli
(diperlukan `wat2wasm` dari WABT), jalankan setelah build WASM:

```bash
node scripts/verify-wasm.mjs --original-wat ../decompiled/regrowtopia.wat
```

## Prinsip pengerjaan

- **Sedikit demi sedikit.** Satu bagian selesai, diuji, baru lanjut.
- **Bukti, bukan klaim.** Tiap bagian dipindahkan disertai pembanding terhadap
  sumber aslinya: bit hasil `f32` untuk geometri, dan byte mentah untuk skrip Lua.
- **Jujur soal batas.** Bagian yang belum diuji atau belum setara dicatat
  sebagai belum selesai.

## Batasan

- Nama fungsi dan tipe di hasil dekompilasi asli sudah diminifikasi, jadi tidak
  ada nama asli yang bisa dipulihkan.
- Hasil dekompilasi ke pseudocode C bersifat lossy dan **tidak** bisa
  dikompilasi ulang. Karena itu pemindahan dilakukan dari WAT, bukan dari C.
- Skrip Lua dijalankan oleh runtime `rlua` (Lua 5.4) pada build native; pada
  build WASM skrip tetap ditanam sebagai data karena `rlua` butuh C.
- Antarmuka ekspor belum 1:1 dengan modul asli (lihat bagian di atas).

## Lisensi

[GPL-3.0-only](LICENSE).

### Catatan tentang bahan dari gim

Repo ini memuat hasil rekayasa balik dari gim Growtopia:

- 10 skrip Lua di `lua/`, berasal dari modul gim.
- Fungsi geometri di `src/geom.rs` dipindahkan dari WAT hasil dekompilasi.

Berkas-berkas itu disertakan demi kelengkapan teknis dan untuk membuktikan
kesetaraan hasil. Hak cipta atas materi asli tetap milik pemegang haknya.
**Growtopia** dan **ReGrowtopia** adalah merek milik pemiliknya masing-masing.
Proyek ini tidak berafiliasi dengan, tidak didukung, dan tidak disponsori oleh
mereka. Jika kamu pemegang hak dan ingin materinya dihapus, silakan buka issue.
