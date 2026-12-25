//! One player who does what the test says, and the client's picture beside the world's.

use knell_protocol::*;
use knell_sim::*;

/// A world with one player in one area, wherever the test puts them.
pub struct Field {
    pub area: u8,
    pub w: World,
    pub me: PlayerId,
    pub m: Mirror,
    pub heard: Vec<ServerMsg>,
}

impl Field {
    pub fn new(area: u8, pos: V2) -> Self {
        let c = Content::game().unwrap();
        let mut w = World::new(c, 5);
        let me = w.join(Sheet::default(), true, None).unwrap();
        w.open_ways(&[(area, 7)]);
        w.handle(me, ClientMsg::Travel { area, way: 0 });
        let mut f = Self {
            area,
            w,
            me,
            m: Mirror::default(),
            heard: vec![],
        };
        f.stand(pos);
        f.run(0.0);
        f
    }

    pub fn stand(&mut self, pos: V2) {
        let s = PlayerState {
            pos: pos.into(),
            hp: 100,
            hp_max: 100,
            ..Default::default()
        };
        self.w.handle(self.me, ClientMsg::State(s));
    }

    pub fn run(&mut self, secs: f32) {
        for _ in 0..=(secs * 30.0) as u32 {
            for (_, m) in self.w.drain() {
                self.m.take(&self.w.content().clone(), &m);
                self.heard.push(m);
            }
            if secs > 0.0 {
                self.w.step(1.0 / 30.0);
                self.m.step(&self.w.content().clone(), 1.0 / 30.0);
            }
        }
    }

    pub fn foe(&self, id: EnemyId) -> Option<&Foe> {
        self.w.foes(self.area).iter().find(|f| f.id == id)
    }

    pub fn until(&mut self, secs: f32, f: impl Fn(&Self) -> bool) -> bool {
        // (Each of these is two steps.)
        (0..(secs * 15.0) as u32).any(|_| {
            self.run(0.04);
            f(self)
        })
    }

    pub fn told(&self, f: impl Fn(&ServerMsg) -> bool) -> usize {
        self.heard.iter().filter(|m| f(m)).count()
    }

    pub fn hit(&mut self, enemy: EnemyId, damage: u16, stagger: u8) {
        let m = ClientMsg::Hit {
            enemy,
            source: 0,
            damage,
            stagger,
            crit: false,
            dir: Angle(0),
            push: 0,
        };
        self.w.handle(self.me, m);
    }
}
