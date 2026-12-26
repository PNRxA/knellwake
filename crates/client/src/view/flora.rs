//! Plants: drawn cards that come with the painted squares of the ground (`painter/land.rs`) and go with them.
//! Wind and the opening over the hero happen in `foliage.gdshader`.

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::image::Format;
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::{
    Image, ImageTexture, Mesh, MultiMesh, MultiMeshInstance3D, Node3D, ShaderMaterial,
};
use godot::obj::{NewAlloc, NewGd};
use godot::prelude::*;

use super::assets::{Assets, material};
use super::ground::{Ground, Square};
use super::painter::{DEEP, OVER, Painted, WIDE};

/// Bytes of one card.
const CARD: usize = 12;
/// Bodies that crowns open for.
pub const CUTS: usize = 8;

pub struct Flora {
    rect: [f32; 4],
    beds: HashMap<Square, (Arc<Painted>, Option<Gd<MultiMeshInstance3D>>)>,
    root: Gd<Node3D>,
    mat: Gd<ShaderMaterial>,
    burnt: Gd<Image>,
    burnt_tex: Gd<ImageTexture>,
}

/// One card -> 12 numbers of its place, 4 of colour, 4 of its own, as the engine wants them.
fn unpack(c: &[u8], r: [f32; 4], out: &mut Vec<f32>) {
    let u = |i: usize| f32::from(u16::from_le_bytes([c[i], c[i + 1]])) / 65535.0;
    let (x, z, y) = (r[0] + u(0) * r[2], r[1] + u(2) * r[3], u(4) * 8.0);
    out.extend([1.0, 0.0, 0.0, x, 0.0, 1.0, 0.0, y, 0.0, 0.0, 1.0, z]);
    let (cls, sway) = (c[9] >> 3, c[9] & 7);
    let sub = f32::from(c[11] >> 1) / 128.0;
    out.extend([
        f32::from(sway) / 8.0,
        f32::from(c[10]) / 255.0,
        f32::from(c[11] & 1),
        sub,
    ]);
    let cls = if cls == 2 { 23.0 } else { 0.0 };
    out.extend([
        f32::from(c[6]),
        f32::from(c[7]),
        f32::from(c[8] as i8) / 16.0,
        cls,
    ]);
}

impl Flora {
    pub fn new(a: &Rc<Assets>, rect: [f32; 4], root: &Gd<Node3D>) -> Self {
        let mut mat = material("foliage", &[("atlas", a.atlas.to_variant())]);
        mat.set_shader_parameter("box", &a.boxes().to_variant());
        let (w, h) = (rect[2].ceil() as i32, rect[3].ceil() as i32);
        let blank = PackedByteArray::from(vec![0u8; (w * h) as usize]);
        let burnt =
            Image::create_from_data(w, h, false, Format::L8, &blank).unwrap_or_else(Image::new_gd);
        let burnt_tex =
            ImageTexture::create_from_image(&burnt).unwrap_or_else(ImageTexture::new_gd);
        for (k, v) in [
            ("burnt", burnt_tex.to_variant()),
            (
                "rect",
                Vector4::new(rect[0], rect[1], rect[2], rect[3]).to_variant(),
            ),
            ("char_ramp", f32::from(a.ramp.char).to_variant()),
        ] {
            mat.set_shader_parameter(k, &v);
        }
        Self {
            rect,
            beds: HashMap::new(),
            root: root.clone(),
            mat,
            burnt,
            burnt_tex,
        }
    }
    /// Plants what the painted ground brings with it and clears away what is far. One bed in a frame, or all of them if `all`.
    pub fn near(&mut self, a: &Assets, ground: &Ground, all: bool) {
        let now: Vec<(Square, &Arc<Painted>)> = ground.painted().collect();
        self.beds.retain(|s, (was, node)| {
            let there = now.iter().any(|(q, b)| q == s && Arc::ptr_eq(b, was));
            if let Some(n) = node.as_mut().filter(|_| !there) {
                n.queue_free();
            }
            there
        });
        for (s, b) in now {
            if self.beds.contains_key(&s) {
                continue;
            }
            let node = (!b.cards.is_empty()).then(|| self.bed(a, s, &b.cards));
            self.beds.insert(s, (b.clone(), node));
            if !all {
                return;
            }
        }
    }
    fn bed(&mut self, a: &Assets, s: Square, cards: &[u8]) -> Gd<MultiMeshInstance3D> {
        let (x, z) = (s.0 as f32 * WIDE - OVER, s.1 as f32 * DEEP - OVER);
        let (w, d) = (WIDE + 2.0 * OVER, DEEP + 2.0 * OVER);
        let many = cards.len() / CARD;
        let mut buf = Vec::with_capacity(many * 20);
        for c in cards.chunks_exact(CARD) {
            unpack(c, [x, z, w, d], &mut buf);
        }
        let mut mm = MultiMesh::new_gd();
        mm.set_transform_format(TransformFormat::TRANSFORM_3D);
        mm.set_use_colors(true);
        mm.set_use_custom_data(true);
        mm.set_mesh(&a.quad.clone().upcast::<Mesh>());
        mm.set_instance_count(many as i32);
        mm.set_buffer(&PackedFloat32Array::from(&buf[..]));
        let mut n = MultiMeshInstance3D::new_alloc();
        n.set_multimesh(&mm);
        n.set_material_override(&self.mat);
        n.set_cast_shadows_setting(ShadowCastingSetting::OFF);
        n.set_custom_aabb(Aabb::new(Vector3::new(x, 0.0, z), Vector3::new(w, 6.5, d)));
        self.root.add_child(&n);
        n
    }
    /// What stood here is charred.
    pub fn char(&mut self, at: &[Vector3], black: bool) {
        for p in at {
            let (x, y) = ((p.x - self.rect[0]) as i32, (p.z - self.rect[1]) as i32);
            if x >= 0 && y >= 0 && x < self.burnt.get_width() && y < self.burnt.get_height() {
                let c = if black { Color::WHITE } else { Color::BLACK };
                self.burnt.set_pixel(x, y, c);
            }
        }
        if !at.is_empty() {
            self.burnt_tex.update(&self.burnt);
        }
    }
    pub fn tick(&mut self, tick: f32, gust: Vector4) {
        self.mat.set_shader_parameter("tick", &tick.to_variant());
        self.mat.set_shader_parameter("gust", &gust.to_variant());
    }
    /// Grass leaves the rims of warnings free (`Fx::free_rims`).
    pub fn material(&mut self) -> &mut Gd<ShaderMaterial> {
        &mut self.mat
    }
    /// Crowns open over these: x, z, radius, height of the middle.
    pub fn open(&mut self, at: &[Vector4]) {
        let mut v = [Vector4::ZERO; CUTS];
        let n = at.len().min(CUTS);
        v[..n].copy_from_slice(&at[..n]);
        self.mat
            .set_shader_parameter("cut", &PackedVector4Array::from(&v[..]).to_variant());
        self.mat
            .set_shader_parameter("cuts", &(n as i32).to_variant());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_card_unpacks_to_where_it_was_planted() {
        let mut c = Vec::new();
        for u in [32768u16, 0, 65535] {
            c.extend(u.to_le_bytes());
        }
        c.extend([7, 42, (-16i8) as u8, 2 * 8 + 3, 255, 20 * 2 + 1]);
        let mut o = Vec::new();
        unpack(&c, [-10.0, 5.0, 20.0, 8.0], &mut o);
        assert_eq!(o.len(), 20);
        assert!(o[3].abs() < 0.01 && (o[7] - 8.0).abs() < 1e-3 && (o[11] - 5.0).abs() < 1e-3);
        assert_eq!(
            &o[12..],
            &[0.375, 1.0, 1.0, 20.0 / 128.0, 7.0, 42.0, -1.0, 23.0]
        );
    }
}
