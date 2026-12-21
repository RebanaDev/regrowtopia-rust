//! Runtime Lua untuk skrip ReGrowtopia.
//!
//! Setiap skrip dijalankan di dalam sandbox `rlua` sendiri dengan API Proton,
//! Client, UI, Render, Script, Input, dan GetLocal. Sandbox memuat skrip satu
//! kali, menyediakan timer/hook, dan mengekspos fungsi eksekusi untuk host.
//! `Sleep(-1)` di akhir skrip diimplementasi sebagai "tunggu selamanya" agar
//! host dapat memicu update/render secara eksternal.
//!
//! Catatan implementasi: referensi Lua (Table, Function) tidak disimpan langsung
//! di dalam struct Rust karena borrow-checker melarang self-referential struct
//! (Lua memiliki Table, struct juga memiliki Lua). Sebaliknya, semua referensi
//! disimpan sebagai tabel global di dalam state Lua itu sendiri, dan Rust hanya
//! menyimpan ID/primitif untuk mengaksesnya.

pub use rlua::Error as LuaError;
use rlua::{Function, Lua, Value};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

/// Hasil eksekusi satu tik runtime.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LuaStatus {
    /// Skrip masih aktif (tidak pernah Sleep selesai).
    Running,
    /// Skrip selesai (Sleep selesai atau error fatal).
    Finished,
}

/// Konfigurasi sandbox untuk satu skrip.
#[derive(Debug, Clone)]
pub struct LuaSandboxConfig {
    /// Nama skrip (untuk debug).
    pub name: String,
    /// Isi skrip Lua.
    pub source: String,
    /// Waktu awal dalam milidetik.
    pub start_time_ms: f64,
}

/// Representasi layar dari `Client.GetScreen`.
#[derive(Debug, Clone)]
pub struct Screen {
    pub width: f64,
    pub height: f64,
}

/// Pengaturan klien dari `Client.GetSettings`.
#[derive(Debug, Clone, Default)]
pub struct ClientSettings {
    pub music_volume: f64,
}

/// Pemain dari `Client.GetPlayers`.
#[derive(Debug, Clone)]
pub struct PlayerInfo {
    pub netid: i64,
    pub name: String,
    pub pos: PlayerPos,
}

/// Posisi pemain.
#[derive(Debug, Clone)]
pub struct PlayerPos {
    pub x: f64,
    pub y: f64,
}

/// Pemain lokal dari `GetLocal`.
#[derive(Debug, Clone)]
pub struct LocalPlayer {
    pub netid: i64,
    pub name: String,
    pub pos: PlayerPos,
}

/// Jenis input dari `Input.GetTypes`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputType {
    PointerDown = 0,
    PointerUp = 1,
    PointerMove = 2,
    PointerDrag = 3,
}

/// Satu argumen event host untuk [`LuaSandbox::dispatch`].
#[derive(Debug, Clone, Copy)]
pub enum DispatchArg<'a> {
    Str(&'a str),
    Int(i64),
    Num(f64),
    Bool(bool),
}

/// Nilai skalar milik Rust yang bisa dikonversi ke Lua (untuk data host).
#[derive(Debug, Clone, PartialEq)]
pub enum LuaScalar {
    Nil,
    Bool(bool),
    Int(i64),
    Num(f64),
    Str(String),
}

impl LuaScalar {
    /// Tulis nilai ke tabel Lua.
    fn write(&self, table: &rlua::Table, key: &str) -> Result<(), LuaError> {
        match self {
            LuaScalar::Nil => table.set(key, Value::Nil),
            LuaScalar::Bool(b) => table.set(key, *b),
            LuaScalar::Int(i) => table.set(key, *i),
            LuaScalar::Num(n) => table.set(key, *n),
            LuaScalar::Str(s) => table.set(key, s.clone()),
        }
    }
}

/// Satu pasangan kunci-nilai data host.
pub type LuaField = (String, LuaScalar);

/// State internal timer (hanya primitif, referensi Lua disimpan di state Lua).
#[allow(dead_code)]
struct TimerInfo {
    due: f64,
    interval: Option<f64>,
    timer_id: u32,
}

/// State internal komponen (hanya primitif, referensi Lua disimpan di state Lua).
#[allow(dead_code)]
struct ComponentInfo {
    id: String,
    name: String,
    token: u32,
    enabled: bool,
    attached: bool,
    stopping: bool,
    failed: bool,
    last: f64,
    interval: f64,
    def_id: u32,
    inst_id: u32,
}

/// Satu sandbox Lua yang menjalankan sebuah skrip.
#[allow(dead_code)]
pub struct LuaSandbox {
    lua: Lua,
    config: LuaSandboxConfig,
    started: Instant,
    timers: Vec<Option<TimerInfo>>,
    next_timer: u32,
    timer_count: usize,
    timer_hook_installed: bool,
    components: Vec<Option<ComponentInfo>>,
    next_component: u32,
    component_count: usize,
    status: LuaStatus,
    /// Sleep deadline yang diatur oleh fungsi `Sleep` dari dalam skrip Lua.
    sleep_until: Rc<RefCell<Option<f64>>>,
    /// Waktu frame Lua yang dibaca `Script.GetTime`.
    frame_time: Rc<RefCell<f64>>,
    /// Callback host untuk event eksternal (OnProtonEvent, OnProtonResult, dll).
    host: Rc<RefCell<dyn LuaHost>>,
}

/// Antarmuka host yang diimplementasi oleh pemakai sandbox.
pub trait LuaHost: std::fmt::Debug {
    /// Waktu saat ini dalam milidetik.
    fn now_ms(&self) -> f64;
    /// Panggil event Proton (id, event, value).
    fn on_proton_event(&self, id: &str, event: &str, value: f64) -> bool;
    /// Panggil hasil Proton (id, operation, success, reason).
    fn on_proton_result(&self, _id: &str, _operation: &str, _success: bool, _reason: &str) {}
    /// Panggil animasi Proton (id, property).
    fn on_proton_animation(&self, _id: &str, _property: &str) {}
    /// Panggil event UI (id, event, value).
    fn on_ui_event(&self, id: &str, event: &str, value: f64) -> bool;
    /// Panggil hasil dialog (text).
    fn on_dialog_result(&self, _text: &str) {}
    /// Panggil pengiriman paket (kind, text) -> blokir?.
    fn on_send_packet(&self, _kind: i64, _text: &str) -> bool {
        false
    }
    /// Panggir varian masuk (v).
    fn on_variant(&self, _v: &[Value]) -> bool {
        false
    }
    /// Kirim daftar varian ke server.
    fn on_send_variant_list(&self, _variants: &rlua::Table) {}
    /// Data dunia saat ini sebagai pasangan kunci-nilai.
    fn get_world(&self) -> Vec<LuaField> {
        Vec::new()
    }
    /// Snapshot satu tile (x, y) atau nil.
    fn get_tile(&self, _x: i64, _y: i64) -> Option<Vec<LuaField>> {
        None
    }
    /// Kirim permintaan HTTP; kembalikan (sukses, isi).
    fn make_request(
        &self,
        _url: &str,
        _method: &str,
        _headers: &rlua::Table,
        _content: &str,
        _timeout_ms: f64,
    ) -> (bool, String) {
        (false, String::new())
    }
    /// Panggil input (kind, x, y).
    fn on_input(&self, kind: InputType, x: f64, y: f64) -> bool;
    /// Status tombol papan ketik (kode tombol).
    fn is_key_down(&self, _code: i64) -> bool {
        false
    }
    /// Ambil layar.
    fn get_screen(&self) -> Screen;
    /// Ambil pengaturan.
    fn get_settings(&self) -> ClientSettings;
    /// Set pengaturan.
    fn set_setting(&self, _key: &str, _value: f64) {}
    /// Ambil daftar pemain.
    fn get_players(&self) -> Vec<PlayerInfo>;
    /// Emit partikel.
    fn emit_particle(&self, _kind: &str, _x: f64, _y: f64) {}
    /// Tampilkan dialog.
    fn show_dialog(&self, _dialog: &str) {}
    /// Ambil pemain lokal.
    fn get_local(&self) -> LocalPlayer;
    /// Render: Begin.
    fn render_begin(&self) {}
    /// Render: Line.
    #[allow(clippy::too_many_arguments)]
    fn render_line(
        &self,
        _x: f64,
        _y: f64,
        _x2: f64,
        _y2: f64,
        _r: f64,
        _g: f64,
        _b: f64,
        _a: f64,
        _thickness: f64,
    ) {
    }
    /// Render: Circle.
    #[allow(clippy::too_many_arguments)]
    fn render_circle(
        &self,
        _x: f64,
        _y: f64,
        _radius: f64,
        _r: f64,
        _g: f64,
        _b: f64,
        _a: f64,
        _filled: bool,
        _thickness: f64,
    ) {
    }
    /// Render: Text.
    #[allow(clippy::too_many_arguments)]
    fn render_text(&self, _x: f64, _y: f64, _text: &str, _r: f64, _g: f64, _b: f64, _a: f64) {}
    /// Render: Rect.
    #[allow(clippy::too_many_arguments)]
    fn render_rect(
        &self,
        _x: f64,
        _y: f64,
        _width: f64,
        _height: f64,
        _r: f64,
        _g: f64,
        _b: f64,
        _a: f64,
        _filled: bool,
        _thickness: f64,
    ) {
    }
    /// Render: Image.
    fn render_image(&self, _x: f64, _y: f64, _width: f64, _height: f64, _texture: &str) {}
    /// Render: Submit(kumpulan bentuk, layer, sample time, generation).
    fn render_submit(
        &self,
        _shapes: &rlua::Table,
        _layer: Option<&str>,
        _sample_time_ms: Option<f64>,
        _view_generation: Option<i64>,
    ) {
    }
    /// Render: Present.
    fn render_present(&self) {}
    /// Render: Clear.
    fn render_clear(&self) {}
    /// Log pesan.
    fn log(&self, _message: &str) {}
}

impl LuaSandbox {
    /// Buat sandbox baru untuk skrip.
    pub fn new(config: LuaSandboxConfig, host: Rc<RefCell<dyn LuaHost>>) -> Result<Self, LuaError> {
        let lua = Lua::new();
        let globals = lua.globals();
        let sleep_until = Rc::new(RefCell::new(None));
        // Waktu frame Lua: diatur di update(), dibaca Script.GetTime.
        let frame_time = Rc::new(RefCell::new(config.start_time_ms));

        // Inisialisasi tabel penyimpanan referensi Lua di state Lua.
        globals.set("__timer_callbacks", lua.create_table()?)?;
        globals.set("__component_defs", lua.create_table()?)?;
        globals.set("__component_instances", lua.create_table()?)?;
        globals.set("__hooks", lua.create_table()?)?;
        globals.set("__ui_elements", lua.create_table()?)?;
        globals.set("__proton_elements", lua.create_table()?)?;
        globals.set("__timer_next", 1u32)?;

        // ===== Host API =====
        let host_table = lua.create_table()?;
        let host_h1 = Rc::clone(&host);
        host_table.set(
            "get_screen",
            lua.create_function(move |ctx, ()| {
                let h = host_h1.borrow();
                let screen = h.get_screen();
                let screen_table = ctx.create_table()?;
                screen_table.set("width", screen.width)?;
                screen_table.set("height", screen.height)?;
                Ok(screen_table)
            })?,
        )?;
        let host_h2 = Rc::clone(&host);
        host_table.set(
            "get_settings",
            lua.create_function(move |ctx, ()| {
                let h = host_h2.borrow();
                let settings = h.get_settings();
                let settings_table = ctx.create_table()?;
                settings_table.set("musicVolume", settings.music_volume)?;
                Ok(settings_table)
            })?,
        )?;
        let host_h3 = Rc::clone(&host);
        host_table.set(
            "set_setting",
            lua.create_function(move |_, (key, value): (String, f64)| {
                let h = host_h3.borrow();
                h.set_setting(&key, value);
                Ok(())
            })?,
        )?;
        let host_h4 = Rc::clone(&host);
        host_table.set(
            "get_players",
            lua.create_function(move |ctx, ()| {
                let h = host_h4.borrow();
                let players = h.get_players();
                let players_table = ctx.create_table()?;
                for (i, player) in players.iter().enumerate() {
                    let player_table = ctx.create_table()?;
                    player_table.set("netid", player.netid)?;
                    player_table.set("name", &*player.name)?;
                    let pos_table = ctx.create_table()?;
                    pos_table.set("x", player.pos.x)?;
                    pos_table.set("y", player.pos.y)?;
                    player_table.set("pos", pos_table)?;
                    players_table.set(i + 1, player_table)?;
                }
                Ok(players_table)
            })?,
        )?;
        let host_h5 = Rc::clone(&host);
        host_table.set(
            "emit_particle",
            lua.create_function(move |_, (kind, x, y): (String, f64, f64)| {
                let h = host_h5.borrow();
                h.emit_particle(&kind, x, y);
                Ok(())
            })?,
        )?;
        let host_h6 = Rc::clone(&host);
        host_table.set(
            "show_dialog",
            lua.create_function(move |_, dialog: String| {
                let h = host_h6.borrow();
                h.show_dialog(&dialog);
                Ok(())
            })?,
        )?;
        let _host_h7 = Rc::clone(&host);
        let _sleep_h7 = sleep_until.clone();
        host_table.set(
            "get_local",
            lua.create_function(move |ctx, ()| {
                let h = _host_h7.borrow();
                let local = h.get_local();
                let local_table = ctx.create_table()?;
                local_table.set("netid", local.netid)?;
                local_table.set("name", &*local.name)?;
                let pos_table = ctx.create_table()?;
                pos_table.set("x", local.pos.x)?;
                pos_table.set("y", local.pos.y)?;
                local_table.set("pos", pos_table)?;
                Ok(local_table)
            })?,
        )?;
        globals.set("Host", host_table)?;

        // ===== Client API =====
        let client_table = lua.create_table()?;
        let host_c1 = Rc::clone(&host);
        client_table.set(
            "GetScreen",
            lua.create_function(move |ctx, ()| {
                let h = host_c1.borrow();
                let screen = h.get_screen();
                let screen_table = ctx.create_table()?;
                screen_table.set("width", screen.width)?;
                screen_table.set("height", screen.height)?;
                Ok(screen_table)
            })?,
        )?;
        let host_c2 = Rc::clone(&host);
        client_table.set(
            "GetSettings",
            lua.create_function(move |ctx, ()| {
                let h = host_c2.borrow();
                let settings = h.get_settings();
                let settings_table = ctx.create_table()?;
                settings_table.set("musicVolume", settings.music_volume)?;
                Ok(settings_table)
            })?,
        )?;
        let host_c3 = Rc::clone(&host);
        client_table.set(
            "SetSetting",
            lua.create_function(move |_, (key, value): (String, f64)| {
                let h = host_c3.borrow();
                h.set_setting(&key, value);
                Ok(())
            })?,
        )?;
        let host_c4 = Rc::clone(&host);
        client_table.set(
            "GetPlayers",
            lua.create_function(move |ctx, ()| {
                let h = host_c4.borrow();
                let players = h.get_players();
                let players_table = ctx.create_table()?;
                for (i, player) in players.iter().enumerate() {
                    let player_table = ctx.create_table()?;
                    player_table.set("netid", player.netid)?;
                    player_table.set("name", &*player.name)?;
                    let pos_table = ctx.create_table()?;
                    pos_table.set("x", player.pos.x)?;
                    pos_table.set("y", player.pos.y)?;
                    player_table.set("pos", pos_table)?;
                    players_table.set(i + 1, player_table)?;
                }
                Ok(players_table)
            })?,
        )?;
        let host_c5 = Rc::clone(&host);
        client_table.set(
            "EmitParticle",
            lua.create_function(move |_, (kind, x, y): (String, f64, f64)| {
                let h = host_c5.borrow();
                h.emit_particle(&kind, x, y);
                Ok(())
            })?,
        )?;
        let host_c6 = Rc::clone(&host);
        client_table.set(
            "ShowDialog",
            lua.create_function(move |_, dialog: String| {
                let h = host_c6.borrow();
                h.show_dialog(&dialog);
                Ok(())
            })?,
        )?;
        let host_c7 = Rc::clone(&host);
        client_table.set(
            "SendPacket",
            lua.create_function(move |_, (kind, text): (i64, String)| {
                let h = host_c7.borrow();
                h.on_send_packet(kind, &text);
                Ok(())
            })?,
        )?;
        globals.set("Client", client_table)?;

        // ===== GetLocal =====
        let host_gl = Rc::clone(&host);
        globals.set(
            "GetLocal",
            lua.create_function(move |ctx, ()| {
                let h = host_gl.borrow();
                let local = h.get_local();
                let local_table = ctx.create_table()?;
                local_table.set("netid", local.netid)?;
                local_table.set("name", &*local.name)?;
                let pos_table = ctx.create_table()?;
                pos_table.set("x", local.pos.x)?;
                pos_table.set("y", local.pos.y)?;
                local_table.set("pos", pos_table)?;
                Ok(local_table)
            })?,
        )?;

        // ===== Log =====
        let host_log = Rc::clone(&host);
        globals.set(
            "Log",
            lua.create_function(move |_, message: String| {
                let h = host_log.borrow();
                h.log(&message);
                Ok(())
            })?,
        )?;

        // ===== Input =====
        let input_table = lua.create_table()?;
        input_table.set("PointerDown", InputType::PointerDown as i64)?;
        input_table.set("PointerUp", InputType::PointerUp as i64)?;
        input_table.set("PointerMove", InputType::PointerMove as i64)?;
        input_table.set("PointerDrag", InputType::PointerDrag as i64)?;
        input_table.set(
            "GetTypes",
            lua.create_function(move |ctx, _: ()| {
                let types = ctx.create_table()?;
                types.set(1, "PointerDown")?;
                types.set(2, "PointerUp")?;
                types.set(3, "PointerMove")?;
                types.set(4, "PointerDrag")?;
                Ok(types)
            })?,
        )?;
        // Input.IsKeyDown(code) membaca status tombol dari host.
        let host_key = Rc::clone(&host);
        input_table.set(
            "IsKeyDown",
            lua.create_function(move |_, code: i64| {
                let h = host_key.borrow();
                Ok(h.is_key_down(code))
            })?,
        )?;
        globals.set("Input", input_table)?;

        // ===== Render API =====
        let render_table = lua.create_table()?;
        let host_r1 = Rc::clone(&host);
        render_table.set(
            "Begin",
            lua.create_function(move |_, ()| {
                let h = host_r1.borrow();
                h.render_begin();
                Ok(())
            })?,
        )?;
        let host_r2 = Rc::clone(&host);
        render_table.set(
            "Line",
            lua.create_function(move |_, props: rlua::Table| {
                let h = host_r2.borrow();
                let x: f64 = props.get("x")?;
                let y: f64 = props.get("y")?;
                let x2: f64 = props.get("x2")?;
                let y2: f64 = props.get("y2")?;
                let r: f64 = props.get("r")?;
                let g: f64 = props.get("g")?;
                let b: f64 = props.get("b")?;
                let a: f64 = props.get("a")?;
                let thickness: f64 = props.get("thickness").unwrap_or(1.0);
                h.render_line(x, y, x2, y2, r, g, b, a, thickness);
                Ok(())
            })?,
        )?;
        let host_r3 = Rc::clone(&host);
        render_table.set(
            "Circle",
            lua.create_function(move |_, props: rlua::Table| {
                let h = host_r3.borrow();
                let x: f64 = props.get("x")?;
                let y: f64 = props.get("y")?;
                let radius: f64 = props.get("radius")?;
                let r: f64 = props.get("r")?;
                let g: f64 = props.get("g")?;
                let b: f64 = props.get("b")?;
                let a: f64 = props.get("a")?;
                let filled: bool = props.get("filled").unwrap_or(false);
                let thickness: f64 = props.get("thickness").unwrap_or(1.0);
                h.render_circle(x, y, radius, r, g, b, a, filled, thickness);
                Ok(())
            })?,
        )?;
        let host_r4 = Rc::clone(&host);
        render_table.set(
            "Text",
            lua.create_function(move |_, props: rlua::Table| {
                let h = host_r4.borrow();
                let x: f64 = props.get("x")?;
                let y: f64 = props.get("y")?;
                let text: String = props.get("text")?;
                let r: f64 = props.get("r")?;
                let g: f64 = props.get("g")?;
                let b: f64 = props.get("b")?;
                let a: f64 = props.get("a")?;
                h.render_text(x, y, &text, r, g, b, a);
                Ok(())
            })?,
        )?;
        let host_r5 = Rc::clone(&host);
        render_table.set(
            "Rect",
            lua.create_function(move |_, props: rlua::Table| {
                let h = host_r5.borrow();
                let x: f64 = props.get("x")?;
                let y: f64 = props.get("y")?;
                let width: f64 = props.get("width")?;
                let height: f64 = props.get("height")?;
                let r: f64 = props.get("r")?;
                let g: f64 = props.get("g")?;
                let b: f64 = props.get("b")?;
                let a: f64 = props.get("a")?;
                let filled: bool = props.get("filled").unwrap_or(false);
                let thickness: f64 = props.get("thickness").unwrap_or(1.0);
                h.render_rect(x, y, width, height, r, g, b, a, filled, thickness);
                Ok(())
            })?,
        )?;
        let host_r7 = Rc::clone(&host);
        render_table.set(
            "Image",
            lua.create_function(move |_, props: rlua::Table| {
                let h = host_r7.borrow();
                let x: f64 = props.get("x")?;
                let y: f64 = props.get("y")?;
                let width: f64 = props.get("width")?;
                let height: f64 = props.get("height")?;
                let texture: String = props.get("texture")?;
                h.render_image(x, y, width, height, &texture);
                Ok(())
            })?,
        )?;
        let host_r8 = Rc::clone(&host);
        render_table.set(
            "Submit",
            lua.create_function(
                move |_,
                      (shapes, layer, sample, generation): (
                    rlua::Table,
                    Option<String>,
                    Option<f64>,
                    Option<i64>,
                )| {
                    let h = host_r8.borrow();
                    h.render_submit(&shapes, layer.as_deref(), sample, generation);
                    Ok(())
                },
            )?,
        )?;
        let host_r9 = Rc::clone(&host);
        render_table.set(
            "Present",
            lua.create_function(move |_, ()| {
                let h = host_r9.borrow();
                h.render_present();
                Ok(())
            })?,
        )?;
        let host_r10 = Rc::clone(&host);
        render_table.set(
            "Clear",
            lua.create_function(move |_, ()| {
                let h = host_r10.borrow();
                h.render_clear();
                Ok(())
            })?,
        )?;
        globals.set("Render", render_table)?;

        // ===== UI API (placeholder) =====
        let ui_table = lua.create_table()?;
        let host_u1 = Rc::clone(&host);
        ui_table.set(
            "Window",
            lua.create_function(move |ctx, (id, props): (String, rlua::Table)| {
                let h = host_u1.borrow();
                let _ = h;
                let globals = ctx.globals();
                let elements: rlua::Table = globals.get("__ui_elements")?;
                elements.set(id.clone(), props)?;
                Ok(())
            })?,
        )?;
        let host_u2 = Rc::clone(&host);
        ui_table.set(
            "Text",
            lua.create_function(move |ctx, (id, props): (String, rlua::Table)| {
                let h = host_u2.borrow();
                let _ = h;
                let globals = ctx.globals();
                let elements: rlua::Table = globals.get("__ui_elements")?;
                elements.set(id.clone(), props)?;
                Ok(())
            })?,
        )?;
        let host_u3 = Rc::clone(&host);
        ui_table.set(
            "Checkbox",
            lua.create_function(move |ctx, (id, props): (String, rlua::Table)| {
                let h = host_u3.borrow();
                let _ = h;
                let globals = ctx.globals();
                let elements: rlua::Table = globals.get("__ui_elements")?;
                elements.set(id.clone(), props)?;
                Ok(())
            })?,
        )?;
        let host_u4 = Rc::clone(&host);
        ui_table.set(
            "Slider",
            lua.create_function(move |ctx, (id, props): (String, rlua::Table)| {
                let h = host_u4.borrow();
                let _ = h;
                let globals = ctx.globals();
                let elements: rlua::Table = globals.get("__ui_elements")?;
                elements.set(id.clone(), props)?;
                Ok(())
            })?,
        )?;
        let host_u5 = Rc::clone(&host);
        ui_table.set(
            "Button",
            lua.create_function(move |ctx, (id, props): (String, rlua::Table)| {
                let h = host_u5.borrow();
                let _ = h;
                let globals = ctx.globals();
                let elements: rlua::Table = globals.get("__ui_elements")?;
                elements.set(id.clone(), props)?;
                Ok(())
            })?,
        )?;
        // Elemen tambahan yang tersedia di runtime asli: semuanya disimpan ke
        // `__ui_elements`; tab mengembalikan true agar blok `if` skrip berjalan.
        for kind in [
            "BeginTabBar",
            "BeginTabItem",
            "EndTabItem",
            "EndTabBar",
            "Combo",
            "Input",
            "Progress",
        ] {
            ui_table.set(
                kind,
                lua.create_function(move |ctx, (id, props): (String, Option<rlua::Table>)| {
                    let globals = ctx.globals();
                    let elements: rlua::Table = globals.get("__ui_elements")?;
                    let props = props.unwrap_or(ctx.create_table()?);
                    elements.set(id.clone(), props)?;
                    Ok(true)
                })?,
            )?;
        }
        let host_u6 = Rc::clone(&host);
        ui_table.set(
            "Get",
            lua.create_function(move |ctx, id: String| {
                let h = host_u6.borrow();
                let _ = h;
                let globals = ctx.globals();
                let elements: rlua::Table = globals.get("__ui_elements")?;
                elements.get::<_, Value>(id)
            })?,
        )?;
        let host_u7 = Rc::clone(&host);
        let host_u_create = Rc::clone(&host);
        ui_table.set(
            "Set",
            lua.create_function(move |ctx, (_id, props): (String, rlua::Table)| {
                let h = host_u7.borrow();
                let _ = h;
                let globals = ctx.globals();
                let elements: rlua::Table = globals.get("__ui_elements")?;
                // Gabungkan properti agar state elemen lain (mis. checkbox) tetap ada.
                let target: rlua::Table =
                    match elements.get::<_, Option<rlua::Table>>(_id.clone())? {
                        Some(t) => t,
                        None => {
                            let t = ctx.create_table()?;
                            elements.set(_id, t.clone())?;
                            t
                        }
                    };
                for pair in props.pairs::<Value, Value>() {
                    let (k, v) = pair?;
                    target.set(k, v)?;
                }
                Ok(())
            })?,
        )?;
        let host_u8 = Rc::clone(&host);
        ui_table.set(
            "Remove",
            lua.create_function(move |ctx, id: String| {
                let h = host_u8.borrow();
                let _ = h;
                let globals = ctx.globals();
                let elements: rlua::Table = globals.get("__ui_elements")?;
                elements.set(id, Value::Nil)?;
                Ok(true)
            })?,
        )?;
        ui_table.set(
            "Clear",
            lua.create_function(move |ctx, ()| {
                let globals = ctx.globals();
                globals.set("__ui_elements", ctx.create_table()?)?;
                Ok(())
            })?,
        )?;
        ui_table.set(
            "Create",
            lua.create_function(
                move |ctx, (_kind, id, props): (String, String, rlua::Table)| {
                    let h = host_u_create.clone();
                    let h = h.borrow();
                    let _ = h;
                    let globals = ctx.globals();
                    let elements: rlua::Table = globals.get("__ui_elements")?;
                    elements.set(id.clone(), props)?;
                    Ok(())
                },
            )?,
        )?;
        globals.set("UI", ui_table)?;

        // ===== Proton API =====
        let proton_table = lua.create_table()?;
        let host_p1 = Rc::clone(&host);
        proton_table.set(
            "Panel",
            lua.create_function(move |ctx, (_id, props): (String, rlua::Table)| {
                let h = host_p1.borrow();
                let _ = h;
                let globals = ctx.globals();
                let elements: rlua::Table = globals.get("__proton_elements")?;
                elements.set(_id.clone(), props)?;
                Ok(0u32)
            })?,
        )?;
        let host_p2 = Rc::clone(&host);
        proton_table.set(
            "Text",
            lua.create_function(move |ctx, (_id, props): (String, rlua::Table)| {
                let h = host_p2.borrow();
                let _ = h;
                let globals = ctx.globals();
                let elements: rlua::Table = globals.get("__proton_elements")?;
                elements.set(_id.clone(), props)?;
                Ok(0u32)
            })?,
        )?;
        let host_p3 = Rc::clone(&host);
        proton_table.set(
            "Button",
            lua.create_function(move |ctx, (_id, props): (String, rlua::Table)| {
                let h = host_p3.borrow();
                let _ = h;
                let globals = ctx.globals();
                let elements: rlua::Table = globals.get("__proton_elements")?;
                elements.set(_id.clone(), props)?;
                Ok(0u32)
            })?,
        )?;
        let host_p4 = Rc::clone(&host);
        proton_table.set(
            "Item",
            lua.create_function(move |ctx, (_id, props): (String, rlua::Table)| {
                let h = host_p4.borrow();
                let _ = h;
                let globals = ctx.globals();
                let elements: rlua::Table = globals.get("__proton_elements")?;
                elements.set(_id.clone(), props)?;
                Ok(0u32)
            })?,
        )?;
        let host_p5 = Rc::clone(&host);
        proton_table.set(
            "Progress",
            lua.create_function(move |ctx, (_id, props): (String, rlua::Table)| {
                let h = host_p5.borrow();
                let _ = h;
                let globals = ctx.globals();
                let elements: rlua::Table = globals.get("__proton_elements")?;
                elements.set(_id.clone(), props)?;
                Ok(0u32)
            })?,
        )?;
        let host_p9 = Rc::clone(&host);
        let sleep_p9 = sleep_until.clone();
        proton_table.set(
            "AddComponent",
            lua.create_function(
                move |ctx, (_target, _def_name, _props): (String, String, Option<rlua::Table>)| {
                    let _h = host_p9.borrow();
                    let _sleep = sleep_p9.clone();
                    let globals = ctx.globals();
                    let instances: rlua::Table = globals.get("__component_instances")?;
                    let id: u32 = instances.raw_len() as u32 + 1;
                    let props = match _props {
                        Some(t) => t,
                        None => ctx.create_table()?,
                    };
                    instances.set(id, props)?;
                    Ok(id)
                },
            )?,
        )?;
        let host_p10 = Rc::clone(&host);
        proton_table.set(
            "Checkbox",
            lua.create_function(move |ctx, (_id, props): (String, rlua::Table)| {
                let h = host_p10.borrow();
                let _ = h;
                let globals = ctx.globals();
                let elements: rlua::Table = globals.get("__proton_elements")?;
                elements.set(_id.clone(), props)?;
                Ok(0u32)
            })?,
        )?;
        let host_p11 = Rc::clone(&host);
        proton_table.set(
            "Container",
            lua.create_function(move |ctx, (_id, props): (String, rlua::Table)| {
                let h = host_p11.borrow();
                let _ = h;
                let globals = ctx.globals();
                let elements: rlua::Table = globals.get("__proton_elements")?;
                elements.set(_id.clone(), props)?;
                Ok(0u32)
            })?,
        )?;
        let host_p12 = Rc::clone(&host);
        proton_table.set(
            "RemoveComponent",
            lua.create_function(move |ctx, (_id, _name): (Value, Value)| {
                let _h = host_p12.borrow();
                let globals = ctx.globals();
                let instances: rlua::Table = globals.get("__component_instances")?;
                match _id {
                    Value::Integer(n) => {
                        let _ = instances.raw_set(n as u32, Value::Nil);
                    }
                    Value::String(s) => {
                        let _ = instances.raw_set(s.to_string_lossy().to_string(), Value::Nil);
                    }
                    _ => {}
                }
                Ok(())
            })?,
        )?;
        let host_p13 = Rc::clone(&host);
        proton_table.set(
            "Set",
            lua.create_function(move |ctx, (_id, props): (Value, rlua::Table)| {
                let _h = host_p13.borrow();
                let globals = ctx.globals();
                let elements: rlua::Table = globals.get("__proton_elements")?;
                match _id {
                    Value::Integer(n) => {
                        elements.set(n as u32, props)?;
                    }
                    Value::String(s) => {
                        elements.set(s.to_string_lossy().to_string(), props)?;
                    }
                    _ => {}
                }
                Ok(true)
            })?,
        )?;
        let host_p14 = Rc::clone(&host);
        proton_table.set(
            "Animate",
            lua.create_function(move |ctx, (_id, props): (Value, rlua::Table)| {
                let _h = host_p14.borrow();
                let globals = ctx.globals();
                let instances: rlua::Table = globals.get("__proton_elements")?;
                match _id {
                    Value::Integer(n) => {
                        instances.set(n as u32, props)?;
                    }
                    Value::String(s) => {
                        instances.set(s.to_string_lossy().to_string(), props)?;
                    }
                    _ => {}
                }
                Ok(0u32)
            })?,
        )?;
        let host_p15 = Rc::clone(&host);
        let host_p_create = Rc::clone(&host);
        proton_table.set(
            "StopAnimation",
            lua.create_function(move |_, _id: Value| {
                let _h = host_p15.borrow();
                let _ = _id;
                Ok(())
            })?,
        )?;
        proton_table.set(
            "Create",
            lua.create_function(
                move |ctx, (_kind, id, props): (String, String, rlua::Table)| {
                    let h = host_p_create.borrow();
                    let _ = h;
                    let globals = ctx.globals();
                    let elements: rlua::Table = globals.get("__proton_elements")?;
                    elements.set(id.clone(), props)?;
                    Ok(0u32)
                },
            )?,
        )?;
        let host_p16 = Rc::clone(&host);
        proton_table.set(
            "DefineComponent",
            lua.create_function(move |ctx, (_name, definition): (String, rlua::Table)| {
                let _h = host_p16.borrow();
                let globals = ctx.globals();
                let defs: rlua::Table = globals.get("__component_defs")?;
                let id: u32 = defs.raw_len() as u32 + 1;
                defs.set(id, definition)?;
                Ok(id)
            })?,
        )?;
        let host_p17 = Rc::clone(&host);
        proton_table.set(
            "Get",
            lua.create_function(move |ctx, id: Value| {
                let h = host_p17.borrow();
                let _ = h;
                let id_str = match id {
                    Value::String(s) => s.to_string_lossy().to_string(),
                    Value::Integer(n) => n.to_string(),
                    _ => return Ok(Value::Nil),
                };
                let globals = ctx.globals();
                let elements: rlua::Table = globals.get("__proton_elements")?;
                elements.get::<_, Value>(id_str)
            })?,
        )?;
        let host_p18 = Rc::clone(&host);
        proton_table.set(
            "GetComponent",
            lua.create_function(move |_, (_id, _name): (Value, Value)| {
                let _h = host_p18.borrow();
                Ok(Value::Nil)
            })?,
        )?;
        let host_p19 = Rc::clone(&host);
        proton_table.set(
            "SetComponent",
            lua.create_function(
                move |_, (_id, _kind, _props): (Value, String, rlua::Table)| {
                    let _h = host_p19.borrow();
                    Ok(())
                },
            )?,
        )?;
        let host_p20 = Rc::clone(&host);
        proton_table.set(
            "GetTypes",
            lua.create_function(move |_, _: ()| {
                let _h = host_p20.borrow();
                Ok(Value::Nil)
            })?,
        )?;
        globals.set("Proton", proton_table)?;

        // ===== Hook API =====
        let hook_table = lua.create_table()?;
        let host_hk1 = Rc::clone(&host);
        hook_table.set(
            "AddHook",
            lua.create_function(
                move |ctx, (_event, _name, _callback): (String, String, Function)| {
                    let _h = host_hk1.borrow();
                    let globals = ctx.globals();
                    let hooks: rlua::Table = globals.get("__hooks")?;
                    let event_table: rlua::Table =
                        match hooks.get::<_, Option<rlua::Table>>(_event.clone())? {
                            Some(t) => t,
                            None => {
                                let t = ctx.create_table()?;
                                hooks.set(_event.clone(), t.clone())?;
                                t
                            }
                        };
                    event_table.set(_name, _callback)?;
                    Ok(())
                },
            )?,
        )?;
        let host_hk2 = Rc::clone(&host);
        hook_table.set(
            "RemoveHook",
            lua.create_function(move |ctx, (_event, _name): (String, String)| {
                let _h = host_hk2.borrow();
                let globals = ctx.globals();
                let hooks: rlua::Table = globals.get("__hooks")?;
                if let Ok(Some(event_table)) = hooks.get::<_, Option<rlua::Table>>(_event.clone()) {
                    let _ = event_table.raw_set(_name, Value::Nil);
                }
                Ok(())
            })?,
        )?;
        let host_hk3 = Rc::clone(&host);
        hook_table.set(
            "RunHook",
            lua.create_function(move |ctx, (_event, _args): (String, rlua::Table)| {
                let _h = host_hk3.borrow();
                let globals = ctx.globals();
                let hooks: rlua::Table = globals.get("__hooks")?;
                if let Ok(Some(event_table)) = hooks.get::<_, Option<rlua::Table>>(_event.clone()) {
                    for pair in event_table.pairs::<String, Function>() {
                        let (_k, cb) = pair?;
                        cb.call::<_, ()>((_args.clone(),))?;
                    }
                }
                Ok(())
            })?,
        )?;
        globals.set("Hook", hook_table.clone())?;
        globals.set("AddHook", hook_table.get::<_, Function>("AddHook")?)?;
        globals.set("RemoveHook", hook_table.get::<_, Function>("RemoveHook")?)?;
        globals.set("RunHook", hook_table.get::<_, Function>("RunHook")?)?;
        drop(hook_table);

        // ===== Script API =====
        let script_table = lua.create_table()?;
        let host_s1 = Rc::clone(&host);
        script_table.set(
            "On",
            lua.create_function(
                move |ctx, (_event, _name, _callback): (String, String, Function)| {
                    let _h = host_s1.borrow();
                    let globals = ctx.globals();
                    let hooks: rlua::Table = globals.get("__hooks")?;
                    let event_table: rlua::Table =
                        match hooks.get::<_, Option<rlua::Table>>(_event.clone())? {
                            Some(t) => t,
                            None => {
                                let t = ctx.create_table()?;
                                hooks.set(_event.clone(), t.clone())?;
                                t
                            }
                        };
                    event_table.set(_name, _callback)?;
                    Ok(())
                },
            )?,
        )?;
        let host_s2 = Rc::clone(&host);
        script_table.set(
            "Off",
            lua.create_function(move |ctx, (_event, _name): (String, String)| {
                let _h = host_s2.borrow();
                let globals = ctx.globals();
                let hooks: rlua::Table = globals.get("__hooks")?;
                if let Ok(Some(event_table)) = hooks.get::<_, Option<rlua::Table>>(_event.clone()) {
                    let _ = event_table.raw_set(_name, Value::Nil);
                }
                Ok(())
            })?,
        )?;
        let host_s_every = Rc::clone(&host);
        let sleep_every = sleep_until.clone();
        script_table.set(
            "Every",
            lua.create_function(move |ctx, (ms, callback): (f64, Function)| {
                let _sleep = sleep_every.clone();
                let now = host_s_every.borrow().now_ms();
                let timer = ctx.create_table()?;
                timer.set("callback", callback)?;
                timer.set("due", now + ms)?;
                timer.set("interval", ms)?;
                let globals = ctx.globals();
                let callbacks: rlua::Table = globals.get("__timer_callbacks")?;
                let timer_id: u32 = globals.get::<_, u32>("__timer_next")?;
                globals.set("__timer_next", timer_id + 1)?;
                callbacks.set(timer_id, timer)?;
                Ok(timer_id)
            })?,
        )?;
        let host_s_after = Rc::clone(&host);
        let sleep_after = sleep_until.clone();
        script_table.set(
            "After",
            lua.create_function(move |ctx, (ms, callback): (f64, Function)| {
                let _sleep = sleep_after.clone();
                let now = host_s_after.borrow().now_ms();
                let timer = ctx.create_table()?;
                timer.set("callback", callback)?;
                timer.set("due", now + ms)?;
                let globals = ctx.globals();
                let callbacks: rlua::Table = globals.get("__timer_callbacks")?;
                let timer_id: u32 = globals.get::<_, u32>("__timer_next")?;
                globals.set("__timer_next", timer_id + 1)?;
                callbacks.set(timer_id, timer)?;
                Ok(timer_id)
            })?,
        )?;
        let host_s5 = Rc::clone(&host);
        script_table.set(
            "CancelTimer",
            lua.create_function(move |ctx, id: u32| {
                let _h = host_s5.borrow();
                let globals = ctx.globals();
                let callbacks: rlua::Table = globals.get("__timer_callbacks")?;
                let _ = callbacks.raw_set(id, Value::Nil);
                Ok(true)
            })?,
        )?;
        let time_ms = Rc::clone(&frame_time);
        script_table.set(
            "GetTime",
            lua.create_function(move |_, ()| Ok(*time_ms.borrow()))?,
        )?;
        // Script.Emit(event, ...) memanggil hook event dari dalam skrip.
        script_table.set(
            "Emit",
            lua.create_function(move |ctx, (event, args): (String, rlua::Variadic<Value>)| {
                let globals = ctx.globals();
                let hooks: rlua::Table = globals.get("__hooks")?;
                if let Ok(Some(event_table)) = hooks.get::<_, Option<rlua::Table>>(event) {
                    for pair in event_table.pairs::<String, Function>() {
                        let (_name, callback) = pair?;
                        let values: Vec<Value> = args.iter().cloned().collect();
                        callback.call::<_, ()>(rlua::MultiValue::from_vec(values))?;
                    }
                }
                Ok(())
            })?,
        )?;
        // Script.GetID() mengembalikan nama skrip sebagai ID.
        let script_id = config.name.clone();
        script_table.set(
            "GetID",
            lua.create_function(move |_, ()| Ok(script_id.clone()))?,
        )?;
        globals.set("Script", script_table)?;

        // ===== Sleep =====
        let sleep_sleep = sleep_until.clone();
        let host_sleep = Rc::clone(&host);
        globals.set(
            "Sleep",
            lua.create_function(move |_, ms: f64| {
                let mut sl = sleep_sleep.borrow_mut();
                if ms < 0.0 {
                    *sl = None; // tunggu selamanya
                } else {
                    *sl = Some(host_sleep.borrow().now_ms() + ms);
                }
                Ok(())
            })?,
        )?;

        // ===== Global asli: alias langsung ke API =====
        let host_gt = Rc::clone(&host);
        globals.set(
            "GetTime",
            lua.create_function(move |_, ()| {
                let h = host_gt.borrow();
                Ok(h.now_ms())
            })?,
        )?;
        let host_gs = Rc::clone(&host);
        globals.set(
            "GetScreen",
            lua.create_function(move |ctx, ()| {
                let h = host_gs.borrow();
                let screen = h.get_screen();
                let screen_table = ctx.create_table()?;
                screen_table.set("width", screen.width)?;
                screen_table.set("height", screen.height)?;
                Ok(screen_table)
            })?,
        )?;
        let host_ik = Rc::clone(&host);
        globals.set(
            "IsKeyDown",
            lua.create_function(move |_, code: i64| {
                let h = host_ik.borrow();
                Ok(h.is_key_down(code))
            })?,
        )?;
        let host_sp = Rc::clone(&host);
        globals.set(
            "SendPacket",
            lua.create_function(move |_, (kind, text): (i64, String)| {
                let h = host_sp.borrow();
                h.on_send_packet(kind, &text);
                Ok(())
            })?,
        )?;
        let host_sv = Rc::clone(&host);
        globals.set(
            "SendVariantList",
            lua.create_function(
                move |ctx, (variants, netid, delay): (rlua::Table, Option<i64>, Option<f64>)| {
                    let _ = netid;
                    let _ = delay;
                    let _ = ctx;
                    let h = host_sv.borrow();
                    h.on_send_variant_list(&variants);
                    Ok(())
                },
            )?,
        )?;
        let host_gw = Rc::clone(&host);
        globals.set(
            "GetWorld",
            lua.create_function(move |ctx, ()| {
                let h = host_gw.borrow();
                let t = ctx.create_table()?;
                for (k, v) in h.get_world() {
                    v.write(&t, &k)?;
                }
                Ok(t)
            })?,
        )?;
        let host_gti = Rc::clone(&host);
        globals.set(
            "GetTile",
            lua.create_function(move |ctx, (x, y): (i64, i64)| {
                let h = host_gti.borrow();
                match h.get_tile(x, y) {
                    Some(fields) => {
                        let t = ctx.create_table()?;
                        for (k, v) in fields {
                            v.write(&t, &k)?;
                        }
                        Ok(Value::Table(t))
                    }
                    None => Ok(Value::Nil),
                }
            })?,
        )?;
        let host_mr = Rc::clone(&host);
        globals.set(
            "MakeRequest",
            lua.create_function(
                move |ctx,
                      (url, method, headers, content, timeout): (
                    String,
                    Option<String>,
                    Option<rlua::Table>,
                    Option<String>,
                    Option<f64>,
                )| {
                    let h = host_mr.borrow();
                    let headers = headers.unwrap_or(ctx.create_table()?);
                    let (ok, body) = h.make_request(
                        &url,
                        method.as_deref().unwrap_or("GET"),
                        &headers,
                        content.as_deref().unwrap_or(""),
                        timeout.unwrap_or(10000.0),
                    );
                    Ok((ok, body))
                },
            )?,
        )?;
        drop(globals);

        Ok(Self {
            lua,
            config,
            started: Instant::now(),
            timers: Vec::new(),
            next_timer: 0,
            timer_count: 0,
            timer_hook_installed: false,
            components: Vec::new(),
            next_component: 0,
            component_count: 0,
            status: LuaStatus::Running,
            sleep_until,
            frame_time,
            host,
        })
    }

    /// Muat dan jalankan sumber skrip.
    pub fn load_script(&mut self) -> Result<(), LuaError> {
        self.lua.load(&self.config.source).exec()?;
        Ok(())
    }

    /// Jalankan satu tik update (timer + komponen).
    pub fn update(&mut self, _dt_ms: f64) -> Result<LuaStatus, LuaError> {
        let now = self.host.borrow().now_ms();
        *self.frame_time.borrow_mut() = now;

        // Cek sleep deadline: skrip selesai bila tenggat terlampaui.
        if let Some(deadline) = *self.sleep_until.borrow()
            && now >= deadline
        {
            self.status = LuaStatus::Finished;
        }

        // Proses timer yang sudah jatuh tempo (callback, due, interval).
        let globals = self.lua.globals();
        let callbacks: rlua::Table = globals.get("__timer_callbacks")?;
        let mut expired: Vec<(u32, Function, Option<f64>)> = Vec::new();
        for pair in callbacks.clone().pairs::<u32, rlua::Table>() {
            let (id, timer) = pair?;
            let due: f64 = timer.get("due")?;
            if due <= now {
                let callback: Function = timer.get("callback")?;
                let interval: Option<f64> = timer.get("interval")?;
                expired.push((id, callback, interval));
            }
        }
        expired.sort_by_key(|(id, _, _)| *id);
        for (id, callback, interval) in expired {
            match callback.call::<_, ()>((id,)) {
                Ok(()) => {
                    if let Some(ms) = interval {
                        let timer: rlua::Table = callbacks.get(id)?;
                        timer.set("due", now + ms)?;
                    } else {
                        let _ = callbacks.raw_set(id, Value::Nil);
                    }
                }
                Err(err) => {
                    // Timer error menghapus timer dan dilaporkan, seperti runtime asli.
                    let _ = callbacks.raw_set(id, Value::Nil);
                    let log: Function = globals.get("Log")?;
                    let _ = log.call::<_, ()>((format!("Timer error: {err}"),));
                }
            }
        }

        // Panggil hook OnUpdate yang terdaftar dari skrip Lua (komponen).
        let run_hook: Function = globals.get("RunHook")?;
        let args = self.lua.create_table()?;
        run_hook.call::<_, ()>(("OnUpdate", args))?;

        Ok(self.status)
    }

    /// Ambil status saat ini.
    pub fn status(&self) -> LuaStatus {
        self.status
    }

    /// Kirim event host ke hook Lua yang terdaftar (mis. `OnProtonEvent`).
    ///
    /// Argumen Lua diberikan berurutan. Nilai balik `true` dari salah satu
    /// callback menandakan event ditangani (mis. paket diblokir).
    pub fn dispatch(&mut self, event: &str, args: &[DispatchArg]) -> Result<bool, LuaError> {
        let globals = self.lua.globals();
        let hooks: rlua::Table = globals.get("__hooks")?;
        let Some(event_table) = hooks.get::<_, Option<rlua::Table>>(event)? else {
            return Ok(false);
        };
        let values: Vec<Value> = args
            .iter()
            .map(|arg| match arg {
                DispatchArg::Str(s) => Ok(Value::String(self.lua.create_string(s)?)),
                DispatchArg::Int(i) => Ok(Value::Integer(*i)),
                DispatchArg::Num(n) => Ok(Value::Number(*n)),
                DispatchArg::Bool(b) => Ok(Value::Boolean(*b)),
            })
            .collect::<Result<_, LuaError>>()?;
        let mut handled = false;
        for pair in event_table.pairs::<String, Function>() {
            let (_name, callback) = pair?;
            let result: Option<bool> = callback.call(rlua::MultiValue::from_vec(values.clone()))?;
            handled |= result == Some(true);
        }
        Ok(handled)
    }

    /// Kirim daftar varian (tabel 0-indeks, seperti `OnVariant` asli).
    ///
    /// Elemen ke-0 adalah nama event, elemen berikutnya datanya. Nilai balik
    /// `true` menandakan varian ditangani (mis. diblokir).
    pub fn dispatch_variants(
        &mut self,
        event: &str,
        variants: &[DispatchArg],
    ) -> Result<bool, LuaError> {
        let globals = self.lua.globals();
        let hooks: rlua::Table = globals.get("__hooks")?;
        let Some(event_table) = hooks.get::<_, Option<rlua::Table>>(event)? else {
            return Ok(false);
        };
        let list = self.lua.create_table()?;
        for (index, arg) in variants.iter().enumerate() {
            let value = match arg {
                DispatchArg::Str(s) => Value::String(self.lua.create_string(s)?),
                DispatchArg::Int(i) => Value::Integer(*i),
                DispatchArg::Num(n) => Value::Number(*n),
                DispatchArg::Bool(b) => Value::Boolean(*b),
            };
            list.raw_set(index, value)?;
        }
        let mut handled = false;
        for pair in event_table.pairs::<String, Function>() {
            let (_name, callback) = pair?;
            let result: Option<bool> = callback.call(list.clone())?;
            handled |= result == Some(true);
        }
        Ok(handled)
    }

    /// Kirim `OnProtonEvent(id, event, value)`.
    pub fn dispatch_proton_event(
        &mut self,
        id: &str,
        event: &str,
        value: f64,
    ) -> Result<bool, LuaError> {
        self.dispatch(
            "OnProtonEvent",
            &[
                DispatchArg::Str(id),
                DispatchArg::Str(event),
                DispatchArg::Num(value),
            ],
        )
    }

    /// Kirim `OnProtonResult(id, operation, success, reason)`.
    pub fn dispatch_proton_result(
        &mut self,
        id: &str,
        operation: &str,
        success: bool,
        reason: &str,
    ) -> Result<bool, LuaError> {
        self.dispatch(
            "OnProtonResult",
            &[
                DispatchArg::Str(id),
                DispatchArg::Str(operation),
                DispatchArg::Bool(success),
                DispatchArg::Str(reason),
            ],
        )
    }

    /// Kirim `OnProtonAnimation(id, property)`.
    pub fn dispatch_proton_animation(
        &mut self,
        id: &str,
        property: &str,
    ) -> Result<bool, LuaError> {
        self.dispatch(
            "OnProtonAnimation",
            &[DispatchArg::Str(id), DispatchArg::Str(property)],
        )
    }

    /// Kirim `OnUI(id, event, value)`.
    pub fn dispatch_ui(&mut self, id: &str, event: &str, value: f64) -> Result<bool, LuaError> {
        self.dispatch(
            "OnUI",
            &[
                DispatchArg::Str(id),
                DispatchArg::Str(event),
                DispatchArg::Num(value),
            ],
        )
    }

    /// Kirim `OnInput(kind, x, y)`.
    pub fn dispatch_input(&mut self, kind: InputType, x: f64, y: f64) -> Result<bool, LuaError> {
        self.dispatch(
            "OnInput",
            &[
                DispatchArg::Int(kind as i64),
                DispatchArg::Num(x),
                DispatchArg::Num(y),
            ],
        )
    }

    /// Kirim `OnSendPacket(kind, text)`.
    pub fn dispatch_send_packet(&mut self, kind: i64, text: &str) -> Result<bool, LuaError> {
        self.dispatch(
            "OnSendPacket",
            &[DispatchArg::Int(kind), DispatchArg::Str(text)],
        )
    }

    /// Kirim `OnDialogResult(text)`.
    pub fn dispatch_dialog_result(&mut self, text: &str) -> Result<bool, LuaError> {
        self.dispatch("OnDialogResult", &[DispatchArg::Str(text)])
    }

    /// Kirim `OnVariant(variants)` dengan tabel 0-indeks.
    pub fn dispatch_variant(&mut self, variants: &[DispatchArg]) -> Result<bool, LuaError> {
        self.dispatch_variants("OnVariant", variants)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    struct TestHost;

    impl std::fmt::Debug for TestHost {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("TestHost")
        }
    }

    impl LuaHost for TestHost {
        fn now_ms(&self) -> f64 {
            0.0
        }
        fn on_proton_event(&self, _id: &str, _event: &str, _value: f64) -> bool {
            false
        }
        fn on_ui_event(&self, _id: &str, _event: &str, _value: f64) -> bool {
            false
        }
        fn on_input(&self, _kind: InputType, _x: f64, _y: f64) -> bool {
            false
        }
        fn get_screen(&self) -> Screen {
            Screen {
                width: 800.0,
                height: 600.0,
            }
        }
        fn get_settings(&self) -> ClientSettings {
            ClientSettings::default()
        }
        fn get_players(&self) -> Vec<PlayerInfo> {
            Vec::new()
        }
        fn get_local(&self) -> LocalPlayer {
            LocalPlayer {
                netid: 1,
                name: "test".into(),
                pos: PlayerPos { x: 0.0, y: 0.0 },
            }
        }
        fn log(&self, _message: &str) {}
    }

    #[test]
    fn load_all_lua_scripts() {
        let scripts = [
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
        let host: Rc<RefCell<dyn LuaHost>> = Rc::new(RefCell::new(TestHost));
        for name in scripts {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("lua")
                .join(name);
            let source = std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("baca {}", name));
            let config = LuaSandboxConfig {
                name: name.into(),
                source,
                start_time_ms: 0.0,
            };
            let mut sandbox = LuaSandbox::new(config, Rc::clone(&host)).unwrap();
            sandbox
                .load_script()
                .unwrap_or_else(|e| panic!("gagal load {}: {}", name, e));
            assert_eq!(
                sandbox.status(),
                LuaStatus::Running,
                "{} harus Running",
                name
            );
        }
    }

    #[test]
    fn update_all_lua_scripts_tidak_panic() {
        let scripts = [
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
        let host: Rc<RefCell<dyn LuaHost>> = Rc::new(RefCell::new(TestHost));
        for name in scripts {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("lua")
                .join(name);
            let source = std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("baca {}", name));
            let config = LuaSandboxConfig {
                name: name.into(),
                source,
                start_time_ms: 0.0,
            };
            let mut sandbox = LuaSandbox::new(config, Rc::clone(&host)).unwrap();
            sandbox
                .load_script()
                .unwrap_or_else(|e| panic!("gagal load {}: {}", name, e));
            // Beberapa tik update untuk memastikan timer dan komponen tidak panic.
            for _ in 0..5 {
                sandbox
                    .update(16.0)
                    .unwrap_or_else(|e| panic!("gagal update {}: {}", name, e));
            }
            assert_eq!(
                sandbox.status(),
                LuaStatus::Running,
                "{} harus Running setelah update",
                name
            );
        }
    }

    /// Host dengan waktu berjalan untuk menguji timer.
    #[derive(Debug)]
    struct ClockHost {
        now: RefCell<f64>,
    }

    impl LuaHost for ClockHost {
        fn now_ms(&self) -> f64 {
            *self.now.borrow()
        }
        fn on_proton_event(&self, _id: &str, _event: &str, _value: f64) -> bool {
            false
        }
        fn on_ui_event(&self, _id: &str, _event: &str, _value: f64) -> bool {
            false
        }
        fn on_input(&self, _kind: InputType, _x: f64, _y: f64) -> bool {
            false
        }
        fn get_screen(&self) -> Screen {
            Screen {
                width: 800.0,
                height: 600.0,
            }
        }
        fn get_settings(&self) -> ClientSettings {
            ClientSettings::default()
        }
        fn get_players(&self) -> Vec<PlayerInfo> {
            Vec::new()
        }
        fn get_local(&self) -> LocalPlayer {
            LocalPlayer {
                netid: 0,
                name: String::new(),
                pos: PlayerPos { x: 0.0, y: 0.0 },
            }
        }
        fn log(&self, _message: &str) {}
    }

    #[test]
    fn timer_every_dijalankan_update() {
        let host = Rc::new(RefCell::new(ClockHost {
            now: RefCell::new(0.0),
        }));
        let config = LuaSandboxConfig {
            name: "timer".into(),
            source: r#"
                hits = 0
                Script.Every(10, function() hits = hits + 1 end)
            "#
            .into(),
            start_time_ms: 0.0,
        };
        let mut sandbox = LuaSandbox::new(config, host.clone()).unwrap();
        sandbox.load_script().unwrap();
        // 3 tik x 25 ms, timer 10 ms: satu kali per tik yang jatuh tempo.
        for _ in 0..3 {
            *host.borrow().now.borrow_mut() += 25.0;
            sandbox.update(25.0).unwrap();
        }
        let hits: i64 = sandbox.lua.globals().get("hits").unwrap();
        assert_eq!(hits, 3, "timer harus berjalan tiap tik, hits={hits}");
    }

    #[test]
    fn timer_after_hanya_sekali() {
        let host = Rc::new(RefCell::new(ClockHost {
            now: RefCell::new(0.0),
        }));
        let config = LuaSandboxConfig {
            name: "after".into(),
            source: r#"
                hits = 0
                Script.After(10, function() hits = hits + 1 end)
            "#
            .into(),
            start_time_ms: 0.0,
        };
        let mut sandbox = LuaSandbox::new(config, host.clone()).unwrap();
        sandbox.load_script().unwrap();
        for _ in 0..4 {
            *host.borrow().now.borrow_mut() += 25.0;
            sandbox.update(25.0).unwrap();
        }
        let hits: i64 = sandbox.lua.globals().get("hits").unwrap();
        assert_eq!(hits, 1, "Script.After harus sekali saja, hits={hits}");
    }

    #[test]
    fn sleep_selesai_setelah_tenggat() {
        let host = Rc::new(RefCell::new(ClockHost {
            now: RefCell::new(0.0),
        }));
        let config = LuaSandboxConfig {
            name: "sleep".into(),
            source: "Sleep(50)".into(),
            start_time_ms: 0.0,
        };
        let mut sandbox = LuaSandbox::new(config, host.clone()).unwrap();
        sandbox.load_script().unwrap();
        *host.borrow().now.borrow_mut() += 10.0;
        assert_eq!(sandbox.update(10.0).unwrap(), LuaStatus::Running);
        *host.borrow().now.borrow_mut() += 50.0;
        assert_eq!(sandbox.update(50.0).unwrap(), LuaStatus::Finished);
    }

    #[test]
    fn error_callback_diteruskan_update() {
        let host: Rc<RefCell<dyn LuaHost>> = Rc::new(RefCell::new(TestHost));
        let config = LuaSandboxConfig {
            name: "err".into(),
            source: r#"
                AddHook('OnUpdate', 'boom', function() error('meledak') end)
            "#
            .into(),
            start_time_ms: 0.0,
        };
        let mut sandbox = LuaSandbox::new(config, host).unwrap();
        sandbox.load_script().unwrap();
        let result = sandbox.update(16.0);
        assert!(
            result.is_err(),
            "error callback harus diteruskan, bukan dibungkam"
        );
    }

    #[test]
    fn proton_set_get_konsisten() {
        let host: Rc<RefCell<dyn LuaHost>> = Rc::new(RefCell::new(TestHost));
        let config = LuaSandboxConfig {
            name: "setget".into(),
            source: r#"
                Proton.Panel("meter", {value=0})
                assert(Proton.Set("meter", {value=7}) == true)
                local el = Proton.Get("meter")
                assert(el and el.value == 7, "Proton.Set harus terbaca via Proton.Get")
            "#
            .into(),
            start_time_ms: 0.0,
        };
        let mut sandbox = LuaSandbox::new(config, host).unwrap();
        sandbox
            .load_script()
            .expect("Proton.Set/Get harus konsisten");
    }

    #[test]
    fn dispatch_mengirim_event_ke_hook_lua() {
        let host: Rc<RefCell<dyn LuaHost>> = Rc::new(RefCell::new(TestHost));
        let config = LuaSandboxConfig {
            name: "dispatch".into(),
            source: r#"
                received = nil
                Script.On("OnProtonEvent", "watch", function(id, event, value)
                    received = id .. ':' .. event .. ':' .. value
                    return true
                end)
            "#
            .into(),
            start_time_ms: 0.0,
        };
        let mut sandbox = LuaSandbox::new(config, host).unwrap();
        sandbox.load_script().unwrap();
        let args = [
            DispatchArg::Str("btn"),
            DispatchArg::Str("click"),
            DispatchArg::Num(1.0),
        ];
        let handled = sandbox.dispatch("OnProtonEvent", &args).unwrap();
        assert!(handled, "nilai balik true harus diteruskan");
        let received: String = sandbox.lua.globals().get("received").unwrap();
        assert_eq!(received, "btn:click:1.0");
    }

    #[test]
    fn dispatch_variants_mengirim_tabel_nol_indeks() {
        let host: Rc<RefCell<dyn LuaHost>> = Rc::new(RefCell::new(TestHost));
        let config = LuaSandboxConfig {
            name: "variants".into(),
            source: r#"
                seen = nil
                Script.On("OnVariant", "watch", function(v)
                    seen = v[0] .. ':' .. tostring(v[1])
                    return true
                end)
            "#
            .into(),
            start_time_ms: 0.0,
        };
        let mut sandbox = LuaSandbox::new(config, host).unwrap();
        sandbox.load_script().unwrap();
        let variants = [DispatchArg::Str("Console"), DispatchArg::Str("halo")];
        let handled = sandbox.dispatch_variants("OnVariant", &variants).unwrap();
        assert!(handled);
        let seen: String = sandbox.lua.globals().get("seen").unwrap();
        assert_eq!(seen, "Console:halo");
    }

    #[test]
    fn script_emit_memanggil_hook() {
        let host: Rc<RefCell<dyn LuaHost>> = Rc::new(RefCell::new(TestHost));
        let config = LuaSandboxConfig {
            name: "emit".into(),
            source: r#"
                hits = 0
                Script.On("MyEvent", "watch", function(v) hits = hits + 1 end)
                Script.Emit("MyEvent", "hello")
            "#
            .into(),
            start_time_ms: 0.0,
        };
        let mut sandbox = LuaSandbox::new(config, host).unwrap();
        sandbox.load_script().unwrap();
        let hits: i64 = sandbox.lua.globals().get("hits").unwrap();
        assert_eq!(hits, 1);
    }

    #[test]
    fn script_get_id_mengembalikan_nama() {
        let host: Rc<RefCell<dyn LuaHost>> = Rc::new(RefCell::new(TestHost));
        let config = LuaSandboxConfig {
            name: "my-script".into(),
            source: "id = Script.GetID()".into(),
            start_time_ms: 0.0,
        };
        let mut sandbox = LuaSandbox::new(config, host).unwrap();
        sandbox.load_script().unwrap();
        let id: String = sandbox.lua.globals().get("id").unwrap();
        assert_eq!(id, "my-script");
    }

    #[test]
    fn input_table_memiliki_konstanta_dan_tipe() {
        let host: Rc<RefCell<dyn LuaHost>> = Rc::new(RefCell::new(TestHost));
        let config = LuaSandboxConfig {
            name: "input".into(),
            source: r#"
                down = Input.PointerDown
                types = Input.GetTypes()
            "#
            .into(),
            start_time_ms: 0.0,
        };
        let mut sandbox = LuaSandbox::new(config, host).unwrap();
        sandbox.load_script().unwrap();
        let globals = sandbox.lua.globals();
        assert_eq!(globals.get::<_, i64>("down").unwrap(), 0);
        let types: rlua::Table = globals.get("types").unwrap();
        assert_eq!(types.get::<_, String>(1).unwrap(), "PointerDown");
    }

    #[test]
    fn halaman_tile_dan_dunia_dikirim_ke_lua() {
        struct WorldHost;
        impl std::fmt::Debug for WorldHost {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("WorldHost")
            }
        }
        impl LuaHost for WorldHost {
            fn now_ms(&self) -> f64 {
                0.0
            }
            fn on_proton_event(&self, _id: &str, _event: &str, _value: f64) -> bool {
                false
            }
            fn on_ui_event(&self, _id: &str, _event: &str, _value: f64) -> bool {
                false
            }
            fn on_input(&self, _kind: InputType, _x: f64, _y: f64) -> bool {
                false
            }
            fn get_screen(&self) -> Screen {
                Screen {
                    width: 800.0,
                    height: 600.0,
                }
            }
            fn get_settings(&self) -> ClientSettings {
                ClientSettings::default()
            }
            fn get_players(&self) -> Vec<PlayerInfo> {
                Vec::new()
            }
            fn get_local(&self) -> LocalPlayer {
                LocalPlayer {
                    netid: -1,
                    name: "me".into(),
                    pos: PlayerPos { x: 0.0, y: 0.0 },
                }
            }
            fn get_world(&self) -> Vec<LuaField> {
                vec![("name".into(), LuaScalar::Str("START".into()))]
            }
            fn get_tile(&self, x: i64, y: i64) -> Option<Vec<LuaField>> {
                (x == 1 && y == 2).then(|| vec![("fg".into(), LuaScalar::Int(42))])
            }
        }
        let host: Rc<RefCell<dyn LuaHost>> = Rc::new(RefCell::new(WorldHost));
        let config = LuaSandboxConfig {
            name: "world".into(),
            source: r#"
                wn = GetWorld().name
                t = GetTile(1, 2)
                fg = t and t.fg
                missing = GetTile(9, 9) == nil
            "#
            .into(),
            start_time_ms: 0.0,
        };
        let mut sandbox = LuaSandbox::new(config, host).unwrap();
        sandbox.load_script().unwrap();
        let globals = sandbox.lua.globals();
        assert_eq!(globals.get::<_, String>("wn").unwrap(), "START");
        assert_eq!(globals.get::<_, i64>("fg").unwrap(), 42);
        assert!(globals.get::<_, bool>("missing").unwrap());
    }
}
