//! Reimplementasi klien ReGrowtopia (Growtopia) dalam Rust.
//!
//! Proyek ini memindahkan bagian-bagian modul WebAssembly asli ke Rust. Yang
//! sudah dipindahkan mencakup fungsi geometri, warna render, dan aturan
//! permainan kartu UNO dari skrip Lua di `lua/proton_uno.lua`.
//!
//! Lihat `README.md` untuk status dan batasannya.

pub mod color;
pub mod geom;
#[cfg(not(target_arch = "wasm32"))]
pub mod lua;
#[cfg(not(target_arch = "wasm32"))]
pub mod lua_manager;
pub mod mat4;
pub mod sprite;
mod trig_reduce;
pub mod uno;
pub mod wat_literal;

#[cfg(target_arch = "wasm32")]
pub mod abi;

pub use geom::{
    ascii_to_lower, ascii_to_lower_masked, ascii_to_upper, ascii_to_upper_masked, flag_to_scale,
    grid_row_offset, grid_row_offset_2248, is_even, is_power_of_two_or_zero, is_special_tile_id,
    item_scale, lcg_rand_range, lerp_random, move_towards, move_towards_angle, non_negative_or,
    rect_corner_delta, rect_overlaps, rotate_xor_mask, scale_high_res, scale_index_16,
    select_small_byte, signed_to_unit, swap_low_bytes, unsigned_span_min, vec2_distance,
    vec2_length,
};
pub use uno::{COLORS, Card, Color, Kind, Phase, Player, Uno};
