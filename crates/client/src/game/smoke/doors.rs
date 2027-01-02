//! `--doors=1`: windows by the pad, with real events of the engine, long and short frames; a shut way that says why and never makes the
//! screen dark; then a picture of every door and gate of act 1, shut and open. `scripts/smoke.sh doors <outdir>`.

use godot::classes::{Input as Engine, InputEventJoypadButton, RenderingServer};
use godot::global::JoyButton;
use godot::prelude::*;
use knell_sim::{V2, v2};

use super::super::Game;
use super::super::menus::{Do, Screen};
use super::Smoke;
use crate::view::ways::Door;

/// Frames between press and release, and how long each of them is made, in ms.
const HANDS: [(u32, u64); 5] = [(1, 0), (2, 120), (4, 40), (12, 0), (0, 0)];

#[derive(Default)]
pub struct Doors {
    /// what is being looked at
    n: usize,
    frame: u32,
    hand: usize,
    held: bool,
    stood: Option<V2>,
    /// the map whose shut way is pressed: whoever is in another one has been let through
    before: Option<u8>,
    windows: u32,
    news: Option<String>,
}

/// Smith and stash are in the gatehouse once the almonry's gate has its key; and where one begins, the way out that waits for something is
/// still shut, while all else is done.
pub fn with_friends_at_home(g: &Game, begin: &str) -> Result<(), String> {
    let crate::logic::saves::Place::Taken(mut w) = g.saves.load(0) else {
        return Err("nobody there".into());
    };
    w.save.story.insert("almonry/iron".into(), 1);
    let a = g.content.area_by_key(begin).ok_or("where?")?;
    let after: Vec<_> = a.def.exits.iter().flat_map(|e| &e.after).collect();
    let (steps, guards): (Vec<_>, Vec<_>) =
        after.into_iter().partition(|k| a.def.event(k).is_some());
    for k in &steps {
        w.save.story.remove(&format!("{begin}/{k}"));
    }
    // (Where it waits for nothing but its guards, they are there again.)
    for i in guards.iter().filter(|_| steps.is_empty()) {
        let bit = a.def.groups.iter().position(|g| g.key == **i);
        let here = w.save.quiet.iter_mut().filter(|q| q.1 == a.def.id);
        here.for_each(|q| q.2 &= !bit.map_or(0, |b| 1 << b));
    }
    g.saves.store(0, &w)
}

fn press(down: bool) {
    let mut e = InputEventJoypadButton::new_gd();
    e.set_button_index(JoyButton::B);
    e.set_pressed(down);
    Engine::singleton().parse_input_event(&e);
}

/// Where one stands for a picture, its name, the area, and the gate (not: the exit).
fn all(g: &Game) -> Vec<(u8, String, V2, Option<usize>)> {
    let mut out = vec![];
    for a in g.content.areas.iter().filter(|a| a.def.act == 1) {
        for (i, w) in a.def.gates.iter().enumerate() {
            let w = w.wall;
            let at = v2((w[0] + w[2]) / 2.0, (w[1] + w[3]) / 2.0 + 1.6);
            out.push((
                a.def.id,
                format!("{}-{}", a.def.key, a.def.gates[i].key),
                at,
                Some(i),
            ));
        }
        for e in &a.def.exits {
            out.push((
                a.def.id,
                format!("{}-{}", a.def.key, e.to),
                v2(e.at[0], e.at[1]),
                None,
            ));
        }
    }
    out
}

impl Smoke {
    pub(super) fn doors(&mut self, g: &mut Game) {
        let Some(mut x) = self.doors.take() else {
            return;
        };
        self.by_hand = true;
        let how = self.look_at_doors(g, &mut x);
        self.doors = Some(x);
        match how {
            Ok(None) => {}
            Ok(Some(s)) => self.end(g, Ok(s)),
            Err(e) => self.end(g, Err(e)),
        }
    }

    fn look_at_doors(&mut self, g: &mut Game, x: &mut Doors) -> Result<Option<String>, String> {
        let c = g.content.clone();
        x.frame += 1;
        let f = x.frame;
        // (Without a graphics card a frame takes a third of a second: only what is looked at is drawn.)
        let seen = if x.n < 1000 {
            x.n == 3 && f > 45
        } else {
            (48..=56).contains(&(f % 60))
        };
        RenderingServer::singleton().set_render_loop_enabled(seen);
        if x.n < 1000 {
            return self.windows(g, x);
        }
        let list = all(g);
        let Some((area, name, at, gate)) = list.get(x.n - 1000) else {
            let s = format!(
                "{} windows by the pad, {} doors and gates",
                x.windows,
                list.len()
            );
            return Ok(Some(s));
        };
        let Some(r) = &mut g.run else {
            return Err("the game is over".into());
        };
        r.hero.hp = r.hero.stats.hp;
        if r.session.mirror.area.area != *area {
            if f > 900 {
                return Err(format!("{name}: does not get there"));
            }
            // (Away from the guards of a gate: with enemies near one can't go on.)
            let here = c.area(r.session.mirror.area.area);
            if let Some(w) = here.and_then(|a| a.def.waypoints.first()) {
                r.hero.pos = w.at;
            }
            if g.going.is_none() && g.hud.dark <= 0.0 && f % 60 == 1 {
                g.act(Do::Travel(*area, 0));
            }
            x.stood = None;
            return Ok(None);
        }
        if x.stood.is_none() {
            (x.stood, x.frame) = (Some(*at), 0);
            return Ok(None);
        }
        r.hero.pos = c
            .area(*area)
            .map_or(*at, |a| a.ground.free(*at, 0.45, u32::MAX));
        if f == 1 {
            g.view.cut_to(super::super::stage::v3(*at));
        }
        let mut set = |open: bool| {
            g.stage.doors_are = Some(if open { Door::Open } else { Door::Barred });
            if gate.is_some() {
                g.view.gates(if open { u32::MAX } else { 0 }, true);
            }
        };
        match f {
            1..=53 => set(false),
            54 => self.shot(&format!("{:02}_{name}_shut", x.n - 1000)),
            60..=113 => set(true),
            114 => self.shot(&format!("{:02}_{name}_open", x.n - 1000)),
            118 => {
                g.stage.doors_are = None;
                (x.n, x.frame, x.stood) = (x.n + 1, 0, None);
            }
            _ => {}
        }
        Ok(None)
    }

    /// The waystone, the stash and the smith, opened and closed by B; the gate of the lane that is shut.
    fn windows(&mut self, g: &mut Game, x: &mut Doors) -> Result<Option<String>, String> {
        let c = g.content.clone();
        let (hold, long) = HANDS[x.hand];
        std::thread::sleep(std::time::Duration::from_millis(long));
        let Some(r) = &mut g.run else {
            return Err("the game is over".into());
        };
        r.hero.hp = r.hero.stats.hp;
        let a = c.area(r.session.mirror.area.area).ok_or("where?")?;
        let person = |does: &str| {
            let p = a.def.people.iter().find(|p| p.does == does);
            p.map(|p| p.at)
        };
        let gate = a.def.exits.iter().position(|e| !e.after.is_empty());
        let (name, at) = match x.n {
            0 => ("waystone", a.def.waypoints.first().map(|w| w.at)),
            1 => ("stash", person("stash")),
            2 => ("smith", person("smith")),
            // (Shut in the lane and wherever else one begins; where no way out waits for anything there is none.)
            _ => (
                "gate",
                gate.map(|i| v2(a.def.exits[i].at[0], a.def.exits[i].at[1])),
            ),
        };
        if x.frame == 30 {
            godot_print!("SMOKE: {name}, B held for {hold} frames of {long} ms");
        }
        let done = |x: &mut Doors| {
            (x.n, x.hand, x.frame, x.stood) = (x.n + 1, 0, 0, None);
            if x.n > 3 {
                x.n = 1000;
            }
        };
        let Some(at) = at else {
            if x.n == 3 && x.news.is_none() && a.def.key == "lych_lane" {
                return Err("no gate to press".into());
            }
            done(x);
            return Ok(None);
        };
        if x.stood.is_none() {
            let to = a.ground.free(at + v2(0.0, 1.0), 0.45, 0);
            (x.stood, x.frame) = (Some(to), 0);
        }
        if let Some(p) = x.stood {
            r.hero.pos = p;
        }
        // One press: down at 30, up `hold` frames later (0: within the same frame), and the next at 60.
        let f = x.frame;
        let open = g.screen != Screen::None;
        for start in [30, 60] {
            if f == start {
                press(true);
                x.held = true;
                // (What is still being said to one is heard first: only a window counts.)
                x.windows += u32::from(start == 60);
            }
            if x.held && f == start + hold {
                press(false);
                x.held = false;
            }
        }
        // (Let go in any case: they may have stopped speaking by now, and a button that is still held is no press at 30.)
        if x.n != 0 && x.n != 3 && f == 22 {
            press(false);
        }
        if x.n == 3 {
            if g.hud.dark > 0.0 && f > 30 {
                return Err("dark before a shut gate".into());
            }
            if *x.before.get_or_insert(a.def.id) != a.def.id {
                return Err("a shut gate has let one through".into());
            }
            if let Some(s) = g.hud.news.iter().find(|n| n.0.contains("Shut")) {
                x.news = Some(s.0.clone());
            }
            if f == 55 {
                self.shot("shut_line");
                match &x.news {
                    Some(s) => godot_print!("SMOKE: the shut gate says: {s}"),
                    None => return Err("a shut gate says nothing".into()),
                }
            }
        } else if x.n != 0 && !open && g.talk.open.is_some() && f < 30 {
            // Somebody has something to say: that is for them first.
            if f == 20 {
                press(true);
            } else if f == 29 {
                x.frame = 0;
            }
        } else if (35..60).contains(&f) && !open {
            return Err(format!(
                "{name}, held {hold} frames of {long} ms: gone at frame {f}"
            ));
        } else if f > 66 && open {
            return Err(format!(
                "{name}, held {hold}: B does not close it, or opens it again"
            ));
        }
        if f == 90 {
            (x.hand, x.frame) = (x.hand + 1, 0);
            if x.hand == HANDS.len() {
                done(x);
            }
        }
        Ok(None)
    }
}
