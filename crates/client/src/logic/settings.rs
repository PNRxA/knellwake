//! What the player has set. One file for the computer, not for each character.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::buttons::Bindings;
use super::files;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// 0 to 1
    pub master: f32,
    pub music: f32,
    pub effects: f32,
    pub world: f32,
    pub menu: f32,
    pub reduced_flash: bool,
    pub shake: f32,
    /// 0 low, 1 medium, 2 high
    pub quality: u8,
    pub fullscreen: bool,
    pub vsync: bool,
    pub outline: bool,
    pub numbers: bool,
    /// -1 smaller, 0, 1 larger
    pub ui: i8,
    /// Nobody in our world sees anybody's internet address.
    pub hide_hosting: bool,
    pub hide_joining: bool,
    /// Instead of the one the game was built with.
    pub lilypad: String,
    pub keys: Bindings,
    /// The character played last.
    pub last: Option<usize>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            master: 0.8,
            music: 0.7,
            effects: 0.9,
            world: 0.7,
            menu: 0.7,
            reduced_flash: false,
            shake: 0.8,
            quality: 2,
            fullscreen: false,
            vsync: true,
            outline: false,
            numbers: true,
            ui: 0,
            hide_hosting: false,
            hide_joining: false,
            lilypad: String::new(),
            keys: Bindings::default(),
            last: None,
        }
    }
}

fn path(dir: &Path) -> PathBuf {
    dir.join("settings.json")
}

impl Settings {
    /// Never fails: what can't be read is as it was at first.
    pub fn load(dir: &Path) -> Self {
        let p = path(dir);
        let read = |p: &Path| {
            let text = std::fs::read_to_string(p).ok()?;
            serde_json::from_str::<Self>(&text).ok()
        };
        let mut s = read(&p)
            .or_else(|| read(&files::older(&p)))
            .unwrap_or_default();
        s.tidy();
        s
    }

    fn tidy(&mut self) {
        for v in [
            &mut self.master,
            &mut self.music,
            &mut self.effects,
            &mut self.world,
            &mut self.menu,
            &mut self.shake,
        ] {
            *v = if v.is_finite() {
                v.clamp(0.0, 1.0)
            } else {
                0.8
            };
        }
        self.quality = self.quality.min(2);
        self.ui = self.ui.clamp(-1, 1);
        self.keys.complete();
    }

    pub fn store(&self, dir: &Path) -> Result<(), String> {
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        files::write(&path(dir), &text).map_err(|e| e.to_string())
    }

    /// Size of a pixel of texts and gauges in a window where the world's are `world` large.
    /// The menus need 480 x 270.
    pub fn ui_pixel(&self, window: (i32, i32), world: i32) -> i32 {
        let most = (window.0 / 480).min(window.1 / 270).max(1);
        (world + i32::from(self.ui)).clamp(1, most)
    }
}

/// A volume slider in decibels: half way sounds like half.
pub fn decibels(v: f32) -> f32 {
    if v <= 0.001 {
        -80.0
    } else {
        20.0 * (v * v).log10()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_set_stays_and_nonsense_is_mended() {
        let dir = files::scratch("settings");
        assert_eq!(Settings::load(&dir), Settings::default());
        let s = Settings {
            music: 0.25,
            ui: 1,
            ..Default::default()
        };
        s.store(&dir).unwrap();
        assert_eq!(Settings::load(&dir), s);
        std::fs::write(path(&dir), r#"{"music": 7, "quality": 9, "new_thing": 1}"#).unwrap();
        let m = Settings::load(&dir);
        assert!(m.music == 1.0 && m.quality == 2);
        std::fs::write(path(&dir), "oh").unwrap();
        assert_eq!(Settings::load(&dir), Settings::default());
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn texts_grow_only_where_there_is_room() {
        let s = |ui| Settings {
            ui,
            ..Default::default()
        };
        assert_eq!(s(1).ui_pixel((1280, 720), 2), 2);
        assert_eq!(s(1).ui_pixel((1920, 1080), 3), 4);
        assert_eq!(s(-1).ui_pixel((1920, 1080), 3), 2);
        assert_eq!(s(-1).ui_pixel((640, 360), 1), 1);
        assert!(decibels(1.0) == 0.0 && (decibels(0.5) + 12.0).abs() < 0.1);
    }
}
