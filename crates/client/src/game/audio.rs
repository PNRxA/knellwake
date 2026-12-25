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
use crate::logic::sounds::{Chooser, Director, Group, Manifest, Mood, group};
use crate::view::View;

const BUSES: [(&str, Group); 4] = [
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
    /// What has been played, for the smoke run.
    pub played: HashMap<String, u32>,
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
            played: HashMap::new(),
        })
    }

    pub fn volumes(&self, s: &Settings) {
        let mut server = AudioServer::singleton();
        server.set_bus_volume_db(0, decibels(s.master));
        for (name, g) in BUSES {
            let v = match g {
                Group::Effects => s.effects,
                Group::World => s.world,
                Group::Menu => s.menu,
                Group::Music => s.music,
            };
            let i = server.get_bus_index(name);
            if i >= 0 {
                server.set_bus_volume_db(i, decibels(v));
            }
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
        let g = group(name);
        BUSES.iter().find(|b| b.1 == g).map_or("Master", |b| b.0)
    }

    /// `centre`: the point of the world in the middle of the picture.
    pub fn play(&mut self, view: &View, h: &Heard, centre: Vector3) {
        let far = h.at.map_or(0.0, |p| (p - centre).length());
        let Some(p) = self.choose.pick(&self.m, &h.name, self.time, far, h.pitch) else {
            return;
        };
        *self.played.entry(h.name.clone()).or_default() += 1;
        let Some(stream) = self.stream(&p.file) else {
            godot_warn!("no sound: {}", p.file);
            return;
        };
        let bus = Self::bus(&h.name);
        self.near[p.slot].stop();
        self.flat[p.slot].stop();
        if let Some(at) = h.at {
            let (_, _, k) = view.grid();
            let n = &mut self.near[p.slot];
            n.set_position(view.to_window(at));
            // (About 17 m, whatever the size of the window.)
            n.set_max_distance(17.0 * 46.0 * k as f32);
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

    fn start(&mut self, name: &str, from: f64) {
        let Some(s) = self.m.sounds.get(name).cloned() else {
            return;
        };
        let Some(stream) = s.files.first().and_then(|f| self.stream(f)) else {
            return;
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
            to: 0.0,
            by: 1.0,
        };
        if let Some(mut old) = self.loops.insert(name.to_owned(), l) {
            old.node.queue_free();
        }
    }

    pub fn step(&mut self, dt: f32, want: Mood) {
        self.time += f64::from(dt);
        if !self.begun {
            self.begun = true;
            self.start(want.sound(), 0.0);
            self.hold(want.sound(), 1.0, 1.0);
            self.director.now = want;
        }
        let now = self.director.now.sound();
        let pos = self
            .loops
            .get(now)
            .map_or(0.0, |l| f64::from(l.node.get_playback_position()));
        if let Some(c) = self.director.step(dt, want, &self.m, pos) {
            self.hold(now, 0.0, c.over);
            let new = c.to.sound();
            self.start(new, c.from);
            self.hold(new, 1.0, c.over);
        }
        self.loops.retain(|_, l| {
            l.now += (l.to - l.now).clamp(-l.by * dt, l.by * dt);
            if l.now <= 0.0 && l.to <= 0.0 {
                l.node.queue_free();
                return false;
            }
            // (Equal power: no hole in the middle of a change.)
            let v = (l.now * std::f32::consts::FRAC_PI_2).sin();
            l.node.set_volume_db(l.db + 20.0 * v.max(1e-4).log10());
            true
        });
    }
}
