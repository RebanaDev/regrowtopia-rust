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
| Fungsi geometri 2D | 4 fungsi dipindahkan, hasil diuji terhadap WAT asli |
| 10 skrip Lua | Ditahan utuh di dalam modul WASM |
| Mesin, UI, jaringan, mini-game lain | Belum dipindahkan |

Yang sudah setara secara pasti adalah **isi 10 skrip Lua** dan **hasil hitung 4
fungsi geometri**. Aturan UNO setara secara perilaku untuk aturan yang sudah
diuji, tetapi belum dijalankan berdampingan dengan versi Lua aslinya.

## Struktur

```
.
├── .github/workflows/ci.yml   # format, clippy, test, build WASM, verifikasi
├── lua/                       # 10 skrip Lua asli, ditanam ke modul lewat include_bytes!
├── scripts/verify-wasm.mjs    # pemeriksa modul WASM hasil build
└── src/
    ├── lib.rs                 # deklarasi modul dan re-ekspor
    ├── geom.rs                # fungsi geometri dari WASM asli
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
- Skrip Lua ditahan sebagai data dan **belum dijalankan**. Menjalankannya butuh
  runtime Lua dan API Proton.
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
