//! What the player has set. One file for the computer, not for each character.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::buttons::Bindings;
use super::files;
use super::shelf::Sorting;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// 0 to 1
    pub master: f32,
    pub music: f32,
    pub effects: f32,
    pub world: f32,
    pub menu: f32,
    /// How strongly the pad shakes: 0 not at all, 1 lightly, 2 as meant
    pub vibration: u8,
    /// How kind one's own world is: 0 gentle, 1 as meant, 2 hard.
    pub ease: u8,
    /// Whose voice one's own warden has: 0 = goes with the body, 1 = the first, 2 = the second.
    pub voice: u8,
    pub reduced_flash: bool,
    pub shake: f32,
    /// 0 low, 1 medium, 2 high
    pub quality: u8,
    /// How much of the world one sees: 0 near, 1 middle, 2 far
    pub camera: u8,
    pub fullscreen: bool,
    pub vsync: bool,
    pub outline: bool,
    pub numbers: bool,
    /// The small map in the corner.
    pub corner_map: bool,
    /// The arrow to the next step, and the mark over its place.
    pub arrow: bool,
    /// -1 smaller, 0, 1 larger
    pub ui: i8,
    /// Nobody in our world sees anybody's internet address.
    pub hide_hosting: bool,
    pub hide_joining: bool,
    /// Whoever asks to trade is refused without asking.
    pub no_trades: bool,
    /// Instead of the one the game was built with.
    pub lilypad: String,
    /// In which order the things of the bag and of the stash stand.
    pub bag_order: Sorting,
    pub stash_order: Sorting,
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
            vibration: 2,
            ease: 1,
            voice: 0,
            reduced_flash: false,
            shake: 0.8,
            quality: 2,
            camera: 2,
            fullscreen: false,
            vsync: true,
            outline: false,
            numbers: true,
            corner_map: true,
            arrow: true,
            ui: 0,
            hide_hosting: false,
            hide_joining: false,
            no_trades: false,
            lilypad: String::new(),
            bag_order: Sorting::default(),
            stash_order: Sorting::default(),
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
            Self::parse(&text)
        };
        let mut s = read(&p)
            .or_else(|| read(&files::older(&p)))
            .unwrap_or_default();
        s.tidy();
        s
    }

    /// Field by field: one that another version has written differently costs only itself.
    fn parse(text: &str) -> Option<Self> {
        if let Ok(s) = serde_json::from_str(text) {
            return Some(s);
        }
        let serde_json::Value::Object(all) = serde_json::from_str(text).ok()? else {
            return None;
        };
        let mut good = serde_json::to_value(Self::default()).ok()?;
        for (k, v) in all {
            let mut next = good.clone();
            next[&k] = v;
            if serde_json::from_value::<Self>(next.clone()).is_ok() {
                good = next;
            }
        }
        serde_json::from_value(good).ok()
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
        self.camera = self.camera.min(2);
        self.vibration = self.vibration.min(2);
        self.voice = self.voice.min(2);
        self.ease = self.ease.min(2);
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
        std::fs::write(
            path(&dir),
            r#"{"music": 7, "quality": 9, "camera": 7, "vibration": 9, "new_thing": 1}"#,
        )
        .unwrap();
        let m = Settings::load(&dir);
        assert!(m.music == 1.0 && m.quality == 2 && m.camera == 2 && m.vibration == 2);
        std::fs::write(path(&dir), "oh").unwrap();
        assert_eq!(Settings::load(&dir), Settings::default());
        std::fs::remove_dir_all(dir).ok();
    }

    /// The file is from the first release and never changes; later versions have to understand it.
    #[test]
    fn the_first_settings_are_still_read() {
        use super::super::buttons::{Action, Button};
        let dir = files::scratch("settings-first");
        let text = include_str!("../../tests/saves/settings-v1.json");
        std::fs::write(path(&dir), text).unwrap();
        let s = Settings::load(&dir);
        assert_eq!((s.master, s.music, s.voice, s.ui), (0.55, 0.15, 1, 1));
        assert!(s.reduced_flash && s.fullscreen && !s.vsync && !s.numbers);
        assert!(s.hide_hosting && s.hide_joining && s.outline);
        assert_eq!((s.quality, s.last, s.ease), (1, Some(2), 0));
        // (Nobody had a choice then.)
        assert_eq!((s.camera, s.vibration), (2, 2));
        assert_eq!(s.keys.desk[&Action::Dodge], Button::Key(86));
        // One field that a later version has changed beyond recognition.
        let odd = text.replacen("\"quality\": 1", "\"quality\": \"ultra\"", 1);
        assert_ne!(odd, text);
        std::fs::write(path(&dir), odd).unwrap();
        let s = Settings::load(&dir);
        assert_eq!((s.quality, s.music, s.last), (2, 0.15, Some(2)));
        std::fs::remove_dir_all(dir).ok();
    }

    /// The button that empties the bowl had another name once. Whoever had set it finds it where it was, and with its new name afterwards.
    #[test]
    fn the_button_of_the_bowl_is_kept_under_its_old_name() {
        use super::super::buttons::{Action, Button};
        let dir = files::scratch("settings-pour");
        let mut old = serde_json::from_str::<serde_json::Value>(include_str!(
            "../../tests/saves/settings-v1.json"
        ))
        .unwrap();
        old["keys"]["desk"]["toll"] = serde_json::json!({ "key": 82 });
        old["keys"]["pad"]["toll"] = serde_json::json!({ "pad": 14 });
        std::fs::write(path(&dir), old.to_string()).unwrap();
        for _ in 0..2 {
            let s = Settings::load(&dir);
            assert_eq!(s.keys.of(Action::Pour, false), Some(Button::Key(82)));
            assert_eq!(s.keys.of(Action::Pour, true), Some(Button::Pad(14)));
            // (And nothing else is lost by it.)
            assert_eq!((s.master, s.quality), (0.55, 1));
            s.store(&dir).unwrap();
        }
        let now = std::fs::read_to_string(path(&dir)).unwrap();
        assert!(now.contains("\"pour\"") && !now.contains("\"toll\""));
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
