//! The players for the sounds. What is played, and when, is decided in `logic::sounds`.

use std::collections::HashMap;

use godot::classes::{
    AudioServer, AudioStream, AudioStreamOggVorbis, AudioStreamPlayer, AudioStreamPlayer2D, Node,
    ResourceLoader,
};
use godot::obj::NewAlloc;
use godot::prelude::*;

use super::stage::Heard;
use crate::logic::settings::{Settings, decibels};
use crate::logic::sounds::{self, Chooser, Director, Group, Hush, Manifest, group, off_beat};
use crate::view::View;

/// Sounds for which the others step back have a way of their own, as loud as those of fighting.
const LEAD: &str = "Lead";
const BUSES: [(&str, Group); 5] = [
    (LEAD, Group::Effects),
    ("Effects", Group::Effects),
    ("World", Group::World),
    ("Menu", Group::Menu),
    ("Music", Group::Music),
];

struct Loop {
    node: Gd<AudioStreamPlayer>,
    db: f32,
    /// 0 to 1, and where it goes, by so much a second.
    now: f32,
    /// Of two that belong together, how much of this one (0 to 1).
    mix: f32,
    to: f32,
    by: f32,
}

pub struct Audio {
    m: Manifest,
    choose: Chooser,
    director: Director,
    near: Vec<Gd<AudioStreamPlayer2D>>,
    flat: Vec<Gd<AudioStreamPlayer>>,
    loops: HashMap<String, Loop>,
    streams: HashMap<String, Option<Gd<AudioStream>>>,
    root: Gd<Node>,
    time: f64,
    begun: bool,
    /// How long the others are quieter, by how much; and where they are now, in decibels: all, and the music.
    hush: Option<(f64, Hush)>,
    down: (f32, f32),
    /// Two pieces as long as each other that run side by side, and how much of the second is heard.
    pub pair: Option<(&'static str, &'static str, f32)>,
    /// Somebody beats time: the clock of the world, in seconds.
    pub time_of: Option<f64>,
    /// By how much the music was off his beat lately, and how many seconds it has been held to it.
    pub off: Option<(f64, f32)>,
    level: Vec<(&'static str, Group, f32)>,
    /// Something was said no to, which is felt as well as heard.
    pub refused: bool,
    /// What has been played, for the smoke run.
    pub played: HashMap<String, u32>,
    /// Asked for, and not there.
    lacks: std::collections::BTreeSet<String>,
}

impl Audio {
    pub fn new(parent: &Gd<Node>) -> Result<Self, String> {
        let text =
            godot::classes::FileAccess::get_file_as_string("res://assets/audio/manifest.json");
        let m = Manifest::parse(&text.to_string())?;
        let mut server = AudioServer::singleton();
        for (name, _) in BUSES {
            if server.get_bus_index(name) < 0 {
                server.add_bus();
                let i = server.get_bus_count() - 1;
                server.set_bus_name(i, name);
                server.set_bus_send(i, "Master");
            }
        }
        let mut root = Node::new_alloc();
        parent.clone().add_child(&root);
        let (mut near, mut flat) = (Vec::new(), Vec::new());
        for _ in 0..Chooser::voices() {
            let mut n = AudioStreamPlayer2D::new_alloc();
            n.set_attenuation(1.3);
            n.set_panning_strength(0.8);
            root.add_child(&n);
            near.push(n);
            let f = AudioStreamPlayer::new_alloc();
            root.add_child(&f);
            flat.push(f);
        }
        Ok(Self {
            m,
            choose: Chooser::default(),
            director: Director::default(),
            near,
            flat,
            loops: HashMap::new(),
            streams: HashMap::new(),
            root,
            time: 0.0,
            begun: false,
            time_of: None,
            off: None,
            hush: None,
            down: (0.0, 0.0),
            pair: None,
            level: Vec::new(),
            refused: false,
            played: HashMap::new(),
            lacks: std::collections::BTreeSet::new(),
        })
    }

    pub fn volumes(&mut self, s: &Settings) {
        let mut server = AudioServer::singleton();
        server.set_bus_volume_db(0, decibels(s.master));
        self.level.clear();
        for (name, g) in BUSES {
            let v = match g {
                Group::Effects => s.effects,
                Group::World => s.world,
                Group::Menu => s.menu,
                Group::Music => s.music,
            };
            self.level.push((name, g, decibels(v)));
        }
        self.set_levels();
    }

    fn set_levels(&self) {
        let mut server = AudioServer::singleton();
        for (name, g, db) in &self.level {
            let i = server.get_bus_index(*name);
            let less = match (*name, g) {
                (LEAD, _) => 0.0,
                (_, Group::Music) => self.down.1,
                _ => self.down.0,
            };
            if i >= 0 {
                server.set_bus_volume_db(i, db - less);
            }
        }
    }

    /// The others step back within a fifth of a second and come back slowly.
    fn step_back(&mut self, dt: f32) {
        let now = self.hush.filter(|h| h.0 > self.time).map(|h| h.1);
        let to = now.map_or((0.0, 0.0), |h| {
            (if h.music_only { 0.0 } else { h.db }, h.db)
        });
        let go = |x: f32, to: f32| {
            let by = if to > x { 40.0 } else { 6.0 } * dt;
            x + (to - x).clamp(-by, by)
        };
        let new = (go(self.down.0, to.0), go(self.down.1, to.1));
        if new != self.down {
            self.down = new;
            self.set_levels();
        }
    }

    fn stream(&mut self, file: &str) -> Option<Gd<AudioStream>> {
        let load = || {
            if ResourceLoader::singleton().exists(file) {
                return try_load::<AudioStream>(file).ok();
            }
            // (Not imported yet: a fresh checkout.)
            AudioStreamOggVorbis::load_from_file(file).map(Gd::upcast)
        };
        self.streams
            .entry(file.to_owned())
            .or_insert_with(load)
            .clone()
    }

    fn bus(name: &str) -> &'static str {
        if sounds::hush(name).is_some() {
            return LEAD;
        }
        let g = group(name);
        BUSES
            .iter()
            .find(|b| b.1 == g && b.0 != LEAD)
            .map_or("Master", |b| b.0)
    }

    /// `centre`: the point of the world in the middle of the picture.
    pub fn play(&mut self, view: &View, h: &Heard, centre: Vector3) {
        self.refused |= h.name == "ui/error";
        if sounds::find(&self.m, &h.name).is_none() {
            return self.missing(&h.name);
        }
        let far = h.at.map_or(0.0, |p| (p - centre).length());
        let Some(p) = self.choose.pick(&self.m, &h.name, self.time, far, h.pitch) else {
            return;
        };
        *self.played.entry(h.name.clone()).or_default() += 1;
        let Some(stream) = self.stream(&p.file) else {
            return self.missing(&p.file);
        };
        let bus = Self::bus(&h.name);
        if let Some(q) = sounds::hush(&h.name) {
            self.hush = Some((self.time + stream.get_length(), q));
        }
        self.near[p.slot].stop();
        self.flat[p.slot].stop();
        if let Some(at) = h.at {
            let n = &mut self.near[p.slot];
            n.set_position(view.to_window(at));
            // (About 17 m, whatever the size of the window.)
            n.set_max_distance(17.0 * 46.0 * view.magnified());
            n.set_stream(&stream);
            n.set_bus(bus);
            n.set_volume_db(p.db);
            n.set_pitch_scale(p.pitch);
            n.play();
        } else {
            let n = &mut self.flat[p.slot];
            n.set_stream(&stream);
            n.set_bus(bus);
            n.set_volume_db(p.db);
            n.set_pitch_scale(p.pitch);
            n.play();
        }
    }

    pub fn say(&mut self, view: &View, name: &str) {
        let h = Heard {
            name: name.into(),
            pitch: 1.0,
            at: None,
        };
        self.play(view, &h, Vector3::ZERO);
    }

    /// A loop that swells to `to` (0 to 1) and is stopped at 0.
    pub fn hold(&mut self, name: &str, to: f32, over: f32) {
        if !self.loops.contains_key(name) {
            if to <= 0.0 {
                return;
            }
            self.start(name, 0.0);
        }
        if let Some(l) = self.loops.get_mut(name)
            && l.to != to
        {
            (l.to, l.by) = (to, 1.0 / over.max(0.02));
        }
    }

    /// Never passed over in silence: once for each name, and every run of scripts/smoke.sh fails on it.
    fn missing(&mut self, name: &str) {
        if self.lacks.insert(name.to_owned()) {
            godot_warn!("no sound: {name}");
        }
    }

    /// The loops that are to be heard now: music, and what belongs to the place.
    pub fn loops(&self) -> impl Iterator<Item = &str> {
        self.loops
            .iter()
            .filter(|(_, l)| l.to > 0.0 && l.now * l.mix > 0.1)
            .map(|(n, _)| n.as_str())
    }

    fn start(&mut self, name: &str, from: f64) {
        let Some(s) = self.m.sounds.get(name).cloned() else {
            return self.missing(name);
        };
        // (Whoever beats time leads: the piece begins where his next stroke is its strong beat.)
        let from = match (self.time_of, s.count_first_s, s.count_every_s) {
            (Some(now), Some(first), Some(every)) => {
                from + first + now.rem_euclid(every) + Self::late()
            }
            _ => from,
        };
        let Some(stream) = s.files.first().and_then(|f| self.stream(f)) else {
            return self.missing(name);
        };
        if let Ok(mut ogg) = stream.clone().try_cast::<AudioStreamOggVorbis>() {
            ogg.set_loop(s.loops);
            ogg.set_loop_offset(s.loop_start_s);
        }
        let mut node = AudioStreamPlayer::new_alloc();
        node.set_stream(&stream);
        node.set_bus(Self::bus(name));
        node.set_volume_db(-80.0);
        self.root.add_child(&node);
        node.play_ex().from_position(from as f32).done();
        *self.played.entry(name.to_owned()).or_default() += 1;
        let l = Loop {
            node,
            db: s.volume_db,
            now: 0.0,
            mix: 1.0,
            to: 0.0,
            by: 1.0,
        };
        if let Some(mut old) = self.loops.insert(name.to_owned(), l) {
            old.node.queue_free();
        }
    }

    /// So long after it is played something is heard.
    fn late() -> f64 {
        AudioServer::singleton().get_output_latency()
    }

    /// Keeps the piece on the beat of whoever beats time. Clocks run apart a little, and a guest's is set anew now and then: the
    /// piece goes a hundredth faster or slower until they are together again, which nobody hears.
    fn keep_time(&mut self, dt: f32) {
        let held = self.off.take();
        let Some(now) = self.time_of else { return };
        let since = AudioServer::singleton().get_time_since_last_mix();
        for (name, l) in self.loops.iter_mut().filter(|(_, l)| l.to > 0.0) {
            let Some(s) = self.m.sounds.get(name) else {
                continue;
            };
            let (Some(first), Some(every)) = (s.count_first_s, s.count_every_s) else {
                continue;
            };
            let heard = f64::from(l.node.get_playback_position()) + since - Self::late();
            let off = off_beat(heard, first, every, now);
            let pace = if off.abs() < 0.012 {
                0.0
            } else {
                (off * 0.2).clamp(-0.012, 0.012)
            };
            l.node.set_pitch_scale(1.0 + pace as f32);
            self.off = Some((off, held.map_or(0.0, |h| h.1 + dt)));
        }
    }

    /// The piece that is played now.
    pub fn now(&self) -> &str {
        &self.director.now
    }

    /// Seconds that one round of a piece takes.
    pub fn round_of(&self, name: &str) -> f32 {
        let s = self.m.sounds.get(name);
        s.and_then(|s| s.seconds.first().copied()).unwrap_or(0.0)
    }

    pub fn step(&mut self, dt: f32, want: &str) {
        self.keep_time(dt);
        self.time += f64::from(dt);
        self.step_back(dt);
        if !self.begun {
            self.begun = true;
            self.start(want, 0.0);
            self.hold(want, 1.0, 1.0);
            self.director.now = want.to_owned();
        }
        let now = self.director.now.clone();
        let pos = self
            .loops
            .get(&now)
            .map_or(0.0, |l| f64::from(l.node.get_playback_position()));
        if let Some(c) = self.director.step(dt, want, &self.m, pos) {
            self.hold(&now, 0.0, c.over);
            self.start(&c.to, c.from);
            self.hold(&c.to, 1.0, c.over);
        }
        if let Some((one, two, part)) = self.pair
            && self.loops.get(one).is_some_and(|l| l.to > 0.0)
        {
            if !self.loops.contains_key(two) {
                let at = self.loops[one].node.get_playback_position();
                let now = self.loops[one].now;
                self.start(two, f64::from(at));
                if let Some(l) = self.loops.get_mut(two) {
                    l.now = now;
                }
            }
            self.hold(two, 1.0, 1.0);
            for (name, part) in [(one, 1.0 - part), (two, part)] {
                if let Some(l) = self.loops.get_mut(name) {
                    l.mix = part.clamp(0.0, 1.0);
                }
            }
        } else {
            self.hold("music/tidewife_high", 0.0, 1.0);
        }
        self.loops.retain(|_, l| {
            l.now += (l.to - l.now).clamp(-l.by * dt, l.by * dt);
            if l.now <= 0.0 && l.to <= 0.0 {
                l.node.queue_free();
                return false;
            }
            // (Equal power: no hole in the middle of a change.)
            let v = (l.now * std::f32::consts::FRAC_PI_2).sin()
                * (l.mix * std::f32::consts::FRAC_PI_2).sin();
            l.node.set_volume_db(l.db + 20.0 * v.max(1e-4).log10());
            true
        });
    }
}
