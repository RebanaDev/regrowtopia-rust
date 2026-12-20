//! Antarmuka WebAssembly yang diekspor dari modul Rust.
//!
//! Ekspor vektor dan persegi panjang menerima koordinat langsung, bukan
//! alamat memori seperti fungsi asli. Kernel trigonometri mempertahankan
//! tanda tangan asli `(f64) -> f32`.

use crate::geom::{
    cos_kernel, rect_overlaps, signed_to_unit, sin_kernel, vec2_distance, vec2_length,
};
use crate::uno::{COLORS, Card, Kind, Phase, Player, Uno};
use std::cell::RefCell;

#[unsafe(no_mangle)]
pub extern "C" fn geom_vec2_length(x: f32, y: f32) -> f32 {
    vec2_length(x, y)
}

#[unsafe(no_mangle)]
pub extern "C" fn geom_vec2_distance(ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    vec2_distance(ax, ay, bx, by)
}

#[unsafe(no_mangle)]
pub extern "C" fn geom_rect_overlaps(
    a_left: f32,
    a_top: f32,
    a_right: f32,
    a_bottom: f32,
    b_left: f32,
    b_top: f32,
    b_right: f32,
    b_bottom: f32,
) -> u32 {
    u32::from(rect_overlaps(
        [a_left, a_top, a_right, a_bottom],
        [b_left, b_top, b_right, b_bottom],
    ))
}

#[unsafe(no_mangle)]
pub extern "C" fn geom_signed_to_unit(x: f32) -> f32 {
    signed_to_unit(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn geom_sin_kernel(x: f64) -> f32 {
    sin_kernel(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn geom_cos_kernel(x: f64) -> f32 {
    cos_kernel(x)
}

/// Skrip Lua yang ditanam di dalam modul WASM.
///
/// Berkasnya disalin dari `reconstructed/lua/` dan disimpan di `lua/` supaya
/// repositori ini bisa dibangun sendiri tanpa bahan dari luar.
macro_rules! lua_scripts {
    ($($name:literal),+ $(,)?) => {
        &[$(($name, include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/lua/", $name)))),+]
    };
}

static LUA_SCRIPTS: &[(&str, &[u8])] = lua_scripts![
    "client_tools.lua",
    "packet_inspector.lua",
    "proton_custom_components.lua",
    "proton_dirt_department.lua",
    "proton_dirt_reactor.lua",
    "proton_hud.lua",
    "proton_modern_dialog.lua",
    "proton_pocket_universe.lua",
    "proton_uno.lua",
    "sandbox_runtime.lua",
];

#[unsafe(no_mangle)]
pub extern "C" fn lua_script_count() -> usize {
    LUA_SCRIPTS.len()
}

/// Bidang `0` memilih nama UTF-8, bidang `1` memilih isi skrip.
fn lua_script_bytes(index: usize, field: u32) -> Option<&'static [u8]> {
    let &(name, source) = LUA_SCRIPTS.get(index)?;
    match field {
        0 => Some(name.as_bytes()),
        1 => Some(source),
        _ => None,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn lua_script_ptr(index: usize, field: u32) -> *const u8 {
    lua_script_bytes(index, field).map_or(std::ptr::null(), <[u8]>::as_ptr)
}

#[unsafe(no_mangle)]
pub extern "C" fn lua_script_len(index: usize, field: u32) -> usize {
    lua_script_bytes(index, field).map_or(0, <[u8]>::len)
}

type Game = Uno<Box<dyn FnMut(usize) -> usize>>;

thread_local! {
    static GAME: RefCell<Option<Game>> = const { RefCell::new(None) };
}

#[unsafe(no_mangle)]
pub extern "C" fn uno_init(seed: u32) {
    let mut state = seed;
    GAME.with_borrow_mut(|slot| {
        *slot = Some(Uno::new(Box::new(move |limit| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            ((u64::from(state) * limit as u64) >> 32) as usize
        })))
    });
}

/// Aksi `0`–`8`: pilih warna pembuka, main, ambil, lewat, terima `+4`,
/// tantang `+4`, panggil UNO, tangkap, lalu langkah bot. Aksi `9` memulai
/// ronde berikutnya. Indeks kartu dan warna mulai dari 0.
#[unsafe(no_mangle)]
pub extern "C" fn uno_action(action: u32, index: u32, color: u32, announced: u32) -> u32 {
    GAME.with_borrow_mut(|slot| {
        let Some(g) = slot else { return 0 };
        let p = Player::Human;
        let color = COLORS.get(color as usize).copied();
        u32::from(match action {
            0 => color.is_some_and(|c| g.choose_start(p, c)),
            1 => g.play(p, index as usize, color, announced != 0),
            2 => g.draw(p),
            3 => g.pass(p),
            4 => g.resolve(p, false),
            5 => g.resolve(p, true),
            6 => g.call_uno(p),
            7 => g.catch(p),
            8 => g.ai(Player::Bot),
            9 if g.phase() == Phase::RoundOver => {
                g.new_round();
                true
            }
            _ => false,
        })
    })
}

/// Bidang `0`–`13`: fase, giliran, warna, ronde, revisi, skor pemain, skor bot,
/// jumlah kartu pemain, jumlah kartu bot, pemenang, pemain yang lupa UNO,
/// kartu teratas, kartu pemain pada indeks, dan boleh-tidaknya kartu dimainkan.
#[unsafe(no_mangle)]
pub extern "C" fn uno_read(field: u32, index: u32) -> i32 {
    GAME.with_borrow(|slot| {
        let Some(g) = slot else { return -1 };
        match field {
            0 => g.phase() as i32,
            1 => g.turn() as i32,
            2 => g.color().map_or(-1, |c| c as i32),
            3 => g.round() as i32,
            4 => g.revision() as i32,
            5 => g.score(Player::Human) as i32,
            6 => g.score(Player::Bot) as i32,
            7 => g.hand(Player::Human).len() as i32,
            8 => g.hand(Player::Bot).len() as i32,
            9 => g.winner().map_or(-1, |p| p as i32),
            10 => g.uno_risk().map_or(-1, |p| p as i32),
            11 => encode(g.top()),
            12 => g
                .hand(Player::Human)
                .get(index as usize)
                .copied()
                .map_or(-1, encode),
            13 => i32::from(g.can_play(Player::Human, index as usize)),
            _ => -1,
        }
    })
}

/// Pemadatan kartu jadi satu bilangan: `id` di bit 8 ke atas, warna di bit 4–7,
/// dan jenis di bit 0–3. Warna `4` berarti tanpa warna.
fn encode(card: Card) -> i32 {
    let kind = match card.kind {
        Kind::Number(n) => i32::from(n),
        Kind::Skip => 10,
        Kind::Reverse => 11,
        Kind::DrawTwo => 12,
        Kind::Wild => 13,
        Kind::DrawFour => 14,
    };
    (i32::from(card.id) << 8) | (card.color.map_or(4, |color| color as i32) << 4) | kind
}
