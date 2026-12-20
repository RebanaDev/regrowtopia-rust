//! Reimplementasi klien ReGrowtopia (Growtopia) dalam Rust.
//!
//! Proyek ini memindahkan bagian-bagian modul WebAssembly asli ke Rust. Yang
//! sudah dipindahkan adalah fungsi geometri murni dan aturan permainan kartu
//! UNO yang diambil dari skrip Lua di `lua/proton_uno.lua`.
//!
//! Lihat `README.md` untuk status dan batasannya.

pub mod geom;
pub mod uno;

#[cfg(target_arch = "wasm32")]
pub mod abi;

pub use geom::{rect_overlaps, signed_to_unit, vec2_distance, vec2_length};
pub use uno::{COLORS, Card, Color, Kind, Phase, Player, Uno};
