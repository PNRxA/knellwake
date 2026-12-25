//! An area as `tools/artgen/area.py` built it: floor map, wall modules, props, lights, candles, rain. Any size; only what the picture shows costs anything.

use std::rc::Rc;

use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::{Image, MeshInstance3D, Node3D, ShaderMaterial};
use godot::obj::NewAlloc;
use godot::prelude::*;
use serde::Deserialize;

use super::assets::{Assets, GEN, bytes, json, material, param, texture};
use super::flora::Flora;
use super::fx::{Fx, Rng, snap};
use super::lights::{Hue, PPM, SP};

type V3 = Vector3;

#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(default)]
pub struct Palette {
    pub moon_tint: [f32; 3],
    pub fog_color: [f32; 3],
    pub shaft_color: [f32; 3],
}
impl Default for Palette {
    fn default() -> Self {
        Self {
            moon_tint: [0.66, 0.92, 1.08],
            fog_color: [0.150, 0.205, 0.290],
            shaft_color: [0.028, 0.050, 0.068],
        }
    }
}
#[derive(Deserialize, Clone, Copy, Debug, Default)]
#[serde(default)]
pub struct Weather {
    /// strokes in the picture
    pub rain: u32,
    /// leaves in the air
    pub leaves: u32,
}
/// mesh, x, z, yaw in degrees, scale x y z, height that can hide a figure (0 = never fades)
type Place = (String, f32, f32, f32, f32, f32, f32, f32);
#[derive(Deserialize, Clone, Debug)]
struct Lamp {
    p: [f32; 3],
    r: f32,
    s: f32,
    k: u8,
    #[serde(default)]
    cast: u8,
    #[serde(default)]
    flick: u8,
    #[serde(default)]
    flame: Option<[f32; 3]>,
}
#[derive(Deserialize, Clone, Debug)]
pub struct Spawn {
    pub id: String,
    pub x: f32,
    pub z: f32,
}
/// The built description. The gameplay part (`walk`, `walls`, `spawns`) is carried through unchanged for whoever needs it.
#[derive(Deserialize, Clone, Debug)]
pub struct Desc {
    pub name: String,
    pub title: String,
    /// x0 z0 width depth of the floor map, metres
    pub rect: [f32; 4],
    pub moon: [f32; 3],
    #[serde(default)]
    pub look: Palette,
    /// 1 = sunlight: shade is cool and light is warm
    #[serde(default)]
    day: f32,
    #[serde(default)]
    palette: Option<String>,
    /// squares of plants: corner x z, first card, number of cards
    #[serde(default)]
    flora: Vec<(f32, f32, usize, usize)>,
    #[serde(default)]
    pub weather: Weather,
    place: Vec<Place>,
    lights: Vec<Lamp>,
    /// x, base height, z, size 0..2, phase
    wicks: Vec<(f32, f32, f32, u8, f32)>,
    #[serde(default)]
    pub walk: Vec<Vec<[f32; 2]>>,
    #[serde(default)]
    pub walls: Vec<[f32; 4]>,
    #[serde(default)]
    pub spawns: Vec<Spawn>,
}

struct Cover {
    node: Gd<MeshInstance3D>,
    x: (f32, f32),
    z: f32,
    h: f32,
    on: bool,
}

pub struct Area {
    pub desc: Desc,
    root: Gd<Node3D>,
    floor: Gd<Image>,
    covers: Vec<Cover>,
    flora: Option<Flora>,
    assets: Rc<Assets>,
    ground: Gd<ShaderMaterial>,
    /// direction, strength now, where its front is
    pub gust: Vector4,
}

impl Area {
    pub fn load(
        a: &Rc<Assets>,
        name: &str,
        stage: &mut Gd<Node3D>,
        resolve: &mut Gd<ShaderMaterial>,
        marks: &mut Gd<ShaderMaterial>,
    ) -> Result<Self, String> {
        let dir = format!("{GEN}area/{name}/");
        let desc: Desc = json(&format!("{dir}area.json"))?;
        let mut root = Node3D::new_alloc();
        stage.add_child(&root);
        let map = texture(&format!("{dir}floor.kpng"));
        let floor = map.get_image().ok_or("no floor map")?;
        let r = desc.rect;
        let rect = Vector4::new(r[0], r[1], r[2], r[3]).to_variant();
        let mat = material(
            "ground",
            &[
                ("map", map.to_variant()),
                ("rect", rect.clone()),
                ("flow", desc.day.to_variant()),
            ],
        );
        for m in [&mut *marks, resolve] {
            m.set_shader_parameter("rect", &rect);
        }
        marks.set_shader_parameter("map", &map.to_variant());
        let mut g = MeshInstance3D::new_alloc();
        g.set_mesh(&a.plane);
        g.set_material_override(&mat);
        g.set_cast_shadows_setting(ShadowCastingSetting::OFF);
        root.add_child(&g);
        g.set_transform(Transform3D::new(
            Basis::from_scale(V3::new(r[2], 1.0, r[3])),
            V3::new(r[0] + r[2] * 0.5, 0.0, r[1] + r[3] * 0.5),
        ));
        let v = |c: [f32; 3]| V3::new(c[0], c[1], c[2]).to_variant();
        for (k, x) in [
            ("moon_dir", desc.moon),
            ("moon_tint", desc.look.moon_tint),
            ("fog_color", desc.look.fog_color),
            ("shaft_color", desc.look.shaft_color),
        ] {
            resolve.set_shader_parameter(k, &v(x));
        }
        resolve.set_shader_parameter(
            "window_map",
            &texture(&format!("{dir}window.kpng")).to_variant(),
        );
        resolve.set_shader_parameter("air", &texture(&format!("{dir}air.kpng")).to_variant());
        resolve.set_shader_parameter("day", &desc.day.to_variant());
        let ramps = desc.palette.as_ref().map_or(a.ramps_tex.clone(), |p| {
            texture(&format!("{GEN}tex/{p}.kpng"))
        });
        resolve.set_shader_parameter("ramps", &ramps.to_variant());
        if let Some(mut sun) = stage.try_get_node_as::<Node3D>("Sun") {
            let m = desc.moon;
            sun.look_at_from_position(V3::new(m[0], m[1], m[2]), V3::ZERO);
        }
        let flora = (!desc.flora.is_empty()).then(|| {
            let data = bytes(&format!("{dir}flora.bin"));
            Flora::new(a, data, r, &desc.flora, &root)
        });
        let mut covers = Vec::new();
        for (i, (mesh, x, z, yaw, sx, sy, sz, h)) in desc.place.iter().enumerate() {
            let mut n = a.named(mesh, 13.0, i);
            root.add_child(&n);
            let b = Basis::from_axis_angle(V3::UP, yaw.to_radians())
                * Basis::from_scale(V3::new(*sx, *sy, *sz));
            n.set_transform(Transform3D::new(b, snap(V3::new(*x, 0.0, *z))));
            if *h > 0.0 {
                let bx = a.mesh(mesh).get_aabb();
                let half = bx.size.x * 0.5 * sx;
                covers.push(Cover {
                    node: n,
                    x: (x - half, x + half),
                    z: *z,
                    h: *h,
                    on: false,
                });
            }
        }
        for size in 0..3u8 {
            let of: Vec<_> = desc.wicks.iter().filter(|w| w.3 == size).collect();
            if of.is_empty() {
                continue;
            }
            let (mut node, mut mm) = a.batch(
                &a.mesh(&format!("candle{size}")),
                &a.figure_material(),
                of.len(),
            );
            node.set_instance_shader_parameter("sub", &120.0f32.to_variant());
            root.add_child(&node);
            for (i, w) in of.iter().enumerate() {
                mm.set_instance_transform(
                    i as i32,
                    Transform3D::new(Basis::IDENTITY, snap(V3::new(w.0, w.1, w.2))),
                );
            }
            mm.set_visible_instance_count(of.len() as i32);
        }
        Ok(Self {
            desc,
            root,
            floor,
            covers,
            flora,
            assets: a.clone(),
            ground: mat,
            gust: Vector4::ZERO,
        })
    }
    pub fn free(mut self) {
        self.root.queue_free();
    }

    /// 0 dry, 1 damp, 2 standing water
    pub fn wetness(&self, p: V3) -> u8 {
        let r = self.desc.rect;
        let x = ((p.x - r[0]) * PPM) as i32;
        let y = ((p.z - r[1]) * PPM * SP) as i32;
        if x < 0 || y < 0 || x >= self.floor.get_width() || y >= self.floor.get_height() {
            return 0;
        }
        (self.floor.get_pixel(x, y).b * 2.0).round() as u8
    }

    /// Candles, lamps and rain round the centre of the picture. half = half its width and depth in metres.
    pub fn tick(&mut self, fx: &mut Fx, t: f32, centre: V3, half: (f32, f32), hero: Option<V3>) {
        let still = fx.soft;
        let tk = if still { 0.0 } else { (t * 12.0).floor() };
        let near = |x: f32, z: f32, m: f32| {
            (x - centre.x).abs() < half.0 + m && (z - centre.z).abs() < half.1 + m
        };
        let fire = fx.ramp_fire();
        let flames = (t * 12.0).floor();
        for (i, w) in self.desc.wicks.iter().enumerate() {
            if near(w.0, w.2, 1.0) {
                let y = w.1 + [0.16, 0.27, 0.40][usize::from(w.3.min(2))];
                fx.flame(
                    V3::new(w.0, y - 0.02, w.2),
                    8.0 + 2.0 * (flames * 1.3 + i as f32 * 2.1).sin(),
                    1.9,
                    w.4,
                    fire,
                    0.6,
                );
            }
        }
        for (i, l) in self.desc.lights.iter().enumerate() {
            if !near(l.p[0], l.p[2], l.r + 1.0) {
                continue;
            }
            let p = V3::new(l.p[0], l.p[1], l.p[2]);
            let hue = match l.k {
                2 => Hue::Soul,
                3 => Hue::Crimson,
                4 => Hue::White,
                5 => Hue::Glass,
                _ => Hue::Candle,
            };
            let breath = if l.flick > 0 && ((tk / 3.0) as usize + i).is_multiple_of(3) {
                0.07
            } else {
                0.0
            };
            fx.light(p, l.r + breath, l.s, hue, l.cast > 0);
            if let Some(f) = l.flame {
                for k in 0..5 {
                    let k = k as f32;
                    let q = V3::new(
                        f[0] + (k - 2.0) * 0.10,
                        f[1] - 0.06 + 0.03 * (k * 2.0).sin(),
                        f[2] + 0.05 * (k * 1.7).cos(),
                    );
                    fx.flame(
                        q,
                        26.0 - 5.0 * (k - 2.0).abs() + 4.0 * (flames * 0.9 + k * 1.9).sin(),
                        5.0,
                        k * 0.23,
                        fire,
                        0.2,
                    );
                }
            }
        }
        // long slanted strokes, thinner over the middle where the fight is
        let mut r = Rng::new(1000 + (t * 24.0) as u64);
        for _ in 0..self.desc.weather.rain {
            let p = V3::new(
                centre.x + r.range(-half.0, half.0),
                r.range(0.2, 4.0),
                centre.z + r.range(-half.1, half.1),
            );
            let l = r.range(0.5, 2.4);
            if (p.x - centre.x).hypot((p.z - p.y - centre.z) * 1.3) < 3.3 {
                continue;
            }
            fx.stroke(p, p + V3::new(-0.10, -0.62, 0.0), 1.0, fx.ramp_rain(), l);
        }
        self.ground
            .set_shader_parameter("tick", &(t * 12.0).floor().to_variant());
        self.leaves(fx, t, centre, half);
        if let Some(f) = &mut self.flora {
            f.near(&self.assets, centre, half);
            f.char(&fx.take_burnt());
            f.tick(if still { (tk / 4.0).floor() * 4.0 } else { tk }, self.gust);
        }
        // what stands between the camera and the hero turns to a grid
        for c in &mut self.covers {
            let hide = hero.is_some_and(|h| {
                h.x > c.x.0 - 0.25
                    && h.x < c.x.1 + 0.25
                    && h.z < c.z - 0.15
                    && h.z > c.z - c.h * 1.44 + 0.35
            });
            if hide != c.on {
                c.on = hide;
                param(&mut c.node, "fade", if hide { 2.0 } else { 0.0 });
            }
        }
    }

    /// Leaves come down slanting and turning over. Each has its own place in a box that goes along with the picture, so none pops up inside it.
    fn leaves(&self, fx: &mut Fx, t: f32, centre: V3, half: (f32, f32)) {
        let (w, d) = (half.0 * 2.0 + 3.0, half.1 * 2.0 + 6.0);
        let r = self.assets.ramp;
        let sheet = &self.assets.sheet.leaf;
        let t = (t * 24.0).floor() / 24.0;
        let blow = self.gust.z;
        for i in 0..self.desc.weather.leaves {
            let mut g = Rng::new(u64::from(i) * 7919 + 13);
            let (a, b, p) = (g.unit(), g.unit(), g.unit());
            let fall = g.range(0.45, 0.85);
            let h = 4.6 * (1.0 - (t * fall / 4.6 + p).fract());
            let turn = t * g.range(1.6, 3.0) + p * 6.0;
            let x = a * w + t * g.range(0.35, 0.9) + turn.sin() * 0.35 + self.gust.x * blow * 3.0;
            let z = b * d + t * 0.12 + (turn * 0.7).cos() * 0.2;
            let q = V3::new(
                centre.x - w * 0.5 + (x - centre.x).rem_euclid(w),
                h,
                centre.z - d * 0.5 + (z - centre.z).rem_euclid(d),
            );
            let cell = sheet[((turn * 1.3).rem_euclid(4.0) as usize).min(sheet.len() - 1)];
            let ramp = if i % 3 == 0 { r.leafred } else { r.leafgold };
            fx.leaf(q, cell, ramp, 0.2 + 1.2 * turn.sin(), i % 2 == 0);
        }
    }
    pub fn open_land(&self) -> bool {
        self.desc.day > 0.5
    }
    /// Crowns open over these: x, z, radius, height of the middle.
    pub fn open(&mut self, at: &[Vector4]) {
        if let Some(f) = &mut self.flora {
            f.open(at);
        }
    }

    pub fn spawn(&self, id: &str) -> Option<V3> {
        self.desc
            .spawns
            .iter()
            .find(|s| s.id == id)
            .map(|s| V3::new(s.x, 0.0, s.z))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_built_area_reads_back_and_names_known_meshes() {
        let gen_ = concat!(env!("CARGO_MANIFEST_DIR"), "/../../godot/assets/gen/");
        let read = |n: &str| -> Desc {
            serde_json::from_slice(&std::fs::read(format!("{gen_}area/{n}/area.json")).unwrap())
                .unwrap()
        };
        let (d, open) = (read("cloister"), read("rowanfall"));
        assert!(d.spawns.len() >= 5 && d.walk.len() >= 5 && d.lights.len() > 40);
        assert!(open.day > 0.5 && !open.flora.is_empty());
        for p in d.place.iter().chain(&open.place) {
            assert!(
                std::path::Path::new(&format!("{gen_}mesh/{}.kmsh", p.0)).exists(),
                "{}",
                p.0
            );
        }
    }
}
