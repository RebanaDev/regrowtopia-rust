//! Pengelola banyak [`LuaSandbox`]: satu skrip per sandbox, tick serentak,
//! dan penyebaran event host ke semua skrip.

use std::cell::RefCell;
use std::rc::Rc;

use crate::lua::{DispatchArg, LuaError, LuaHost, LuaSandbox, LuaSandboxConfig, LuaStatus};

/// Satu entri skrip di dalam [`LuaManager`].
struct Entry {
    sandbox: LuaSandbox,
}

/// Mengelola kumpulan skrip Lua yang berjalan bersama.
pub struct LuaManager {
    host: Rc<RefCell<dyn LuaHost>>,
    entries: Vec<Entry>,
    frame: u64,
}

impl LuaManager {
    /// Buat pengelola kosong untuk host tertentu.
    pub fn new(host: Rc<RefCell<dyn LuaHost>>) -> Self {
        Self {
            host,
            entries: Vec::new(),
            frame: 0,
        }
    }

    /// Tambahkan skrip baru; langsung dimuat dan dijalankan.
    pub fn add_script(&mut self, config: LuaSandboxConfig) -> Result<usize, LuaError> {
        let mut sandbox = LuaSandbox::new(config, Rc::clone(&self.host))?;
        sandbox.load_script()?;
        self.entries.push(Entry { sandbox });
        Ok(self.entries.len())
    }

    /// Jumlah skrip terdaftar.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Apakah tidak ada skrip.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Nomor frame yang sudah dijalankan.
    pub fn frame(&self) -> u64 {
        self.frame
    }

    /// Jalankan satu tick untuk semua skrip.
    ///
    /// Error dari satu skrip tidak menghentikan skrip lain; error pertama
    /// dikembalikan setelah semua skrip diproses.
    pub fn update(&mut self, dt_ms: f64) -> Result<(), LuaError> {
        self.frame += 1;
        let mut first_error = None;
        for entry in &mut self.entries {
            if entry.sandbox.status() == LuaStatus::Running
                && let Err(err) = entry.sandbox.update(dt_ms)
                && first_error.is_none()
            {
                first_error = Some(err);
            }
        }
        match first_error {
            Some(err) => Err(err),
            None => Ok(()),
        }
    }

    /// Sebar event ke semua skrip.
    ///
    /// Mengembalikan `true` bila ada skrip yang menangani event.
    pub fn dispatch(&mut self, event: &str, args: &[DispatchArg]) -> Result<bool, LuaError> {
        let mut handled = false;
        for entry in &mut self.entries {
            if entry.sandbox.status() == LuaStatus::Running
                && entry.sandbox.dispatch(event, args)?
            {
                handled = true;
            }
        }
        Ok(handled)
    }

    /// Sebar varian (tabel 0-indeks) ke semua skrip.
    ///
    /// Mengembalikan `true` bila ada skrip yang menangani event.
    pub fn dispatch_variants(
        &mut self,
        event: &str,
        variants: &[DispatchArg],
    ) -> Result<bool, LuaError> {
        let mut handled = false;
        for entry in &mut self.entries {
            if entry.sandbox.status() == LuaStatus::Running
                && entry.sandbox.dispatch_variants(event, variants)?
            {
                handled = true;
            }
        }
        Ok(handled)
    }

    /// Status tiap skrip.
    pub fn statuses(&self) -> Vec<LuaStatus> {
        self.entries.iter().map(|e| e.sandbox.status()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lua::{ClientSettings, InputType, LocalPlayer, PlayerInfo, Screen};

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
                netid: -1,
                name: "me".into(),
                pos: crate::lua::PlayerPos { x: 0.0, y: 0.0 },
            }
        }
    }

    fn host() -> Rc<RefCell<dyn LuaHost>> {
        Rc::new(RefCell::new(TestHost))
    }

    fn config(name: &str, source: &str) -> LuaSandboxConfig {
        LuaSandboxConfig {
            name: name.into(),
            source: source.into(),
            start_time_ms: 0.0,
        }
    }

    #[test]
    fn kelola_banyak_skrip() {
        let mut manager = LuaManager::new(host());
        assert!(manager.is_empty());
        manager.add_script(config("a", "x = 1")).unwrap();
        manager.add_script(config("b", "y = 2")).unwrap();
        assert_eq!(manager.len(), 2);
        manager.update(16.0).unwrap();
        assert_eq!(manager.frame(), 1);
        assert_eq!(
            manager.statuses(),
            vec![LuaStatus::Running, LuaStatus::Running]
        );
    }

    #[test]
    fn dispatch_ke_semua_skrip() {
        let mut manager = LuaManager::new(host());
        manager
            .add_script(config(
                "a",
                "Script.On('Ev', 'a', function(v) got_a = v end)",
            ))
            .unwrap();
        manager
            .add_script(config(
                "b",
                "Script.On('Ev', 'b', function(v) return true end)",
            ))
            .unwrap();
        let handled = manager.dispatch("Ev", &[DispatchArg::Num(7.0)]).unwrap();
        assert!(handled, "skrip b menangani event");
    }

    #[test]
    fn dispatch_variants_ke_semua_skrip() {
        let mut manager = LuaManager::new(host());
        manager
            .add_script(config(
                "var_a",
                "Script.On('OnVariant', 'a', function(v) got = v[0] end)",
            ))
            .unwrap();
        manager
            .add_script(config(
                "var_b",
                "Script.On('OnVariant', 'b', function(v) return true end)",
            ))
            .unwrap();
        let variants = [DispatchArg::Str("Console"), DispatchArg::Num(42.0)];
        let handled = manager.dispatch_variants("OnVariant", &variants).unwrap();
        assert!(handled, "skrip var_b menangani varian");
    }

    #[test]
    fn dispatch_on_proton_event() {
        let mut manager = LuaManager::new(host());
        manager
            .add_script(config(
                "pe",
                "Script.On('OnProtonEvent', 'w', function(id, event, value) got = id..':'..event..':'..value end)",
            ))
            .unwrap();
        let args = [
            DispatchArg::Str("btn"),
            DispatchArg::Str("click"),
            DispatchArg::Num(1.0),
        ];
        let _ = manager.dispatch("OnProtonEvent", &args).unwrap();
    }

    #[test]
    fn dispatch_on_ui() {
        let mut manager = LuaManager::new(host());
        manager
            .add_script(config(
                "ui_h",
                "Script.On('OnUI', 'h', function(id, event, value) got = id..':'..event end)",
            ))
            .unwrap();
        let args = [
            DispatchArg::Str("slider"),
            DispatchArg::Str("change"),
            DispatchArg::Num(0.5),
        ];
        let _ = manager.dispatch("OnUI", &args).unwrap();
    }

    #[test]
    fn dispatch_on_input() {
        let mut manager = LuaManager::new(host());
        manager
            .add_script(config(
                "inp",
                "Script.On('OnInput', 'h', function(kind, x, y) got = kind..':'..x..':'..y end)",
            ))
            .unwrap();
        let args = [
            DispatchArg::Num(0.0), // PointerDown
            DispatchArg::Num(100.0),
            DispatchArg::Num(200.0),
        ];
        let _ = manager.dispatch("OnInput", &args).unwrap();
    }

    #[test]
    fn dispatch_on_proton_result() {
        let mut manager = LuaManager::new(host());
        manager
            .add_script(config(
                "pr",
                "Script.On('OnProtonResult', 'e', function(id, op, ok, reason) got = id..':'..op end)",
            ))
            .unwrap();
        let args = [
            DispatchArg::Str("reactor"),
            DispatchArg::Str("spin"),
            DispatchArg::Bool(true),
            DispatchArg::Str("ok"),
        ];
        let _ = manager.dispatch("OnProtonResult", &args).unwrap();
    }

    #[test]
    fn error_satu_skrip_tidak_menghentikan_lain() {
        let mut manager = LuaManager::new(host());
        manager
            .add_script(config(
                "boom",
                "Script.Every(1, function() error('rusak') end)",
            ))
            .unwrap();
        manager.add_script(config("ok", "v = 1")).unwrap();
        let dt = 16.0;
        let _ = manager.update(dt); // timer jatuh tempo memanggil error
        assert_eq!(manager.len(), 2);
    }
}
