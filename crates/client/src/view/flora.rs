//! Plants: a few hundred thousand drawn cards that never change. They lie in squares of 6 m; a square is put together when the picture first comes near it,
//! and the engine leaves out those outside the picture. Wind and the opening over the hero happen in `foliage.gdshader`.

use std::rc::Rc;

use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::image::Format;
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::{
    Image, ImageTexture, Mesh, MultiMesh, MultiMeshInstance3D, Node3D, ShaderMaterial,
};
use godot::obj::{NewAlloc, NewGd};
use godot::prelude::*;

use super::assets::{Assets, material};

/// Bytes of one card in `flora.bin`.
const CARD: usize = 12;
const SIDE: f32 = 6.0;
/// Bodies that crowns open for.
pub const CUTS: usize = 8;

pub struct Flora {
    data: Vec<u8>,
    rect: [f32; 4],
    /// corner x z, first card, number of cards, built
    squares: Vec<(f32, f32, usize, usize, bool)>,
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
    pub fn new(
        a: &Rc<Assets>,
        data: Vec<u8>,
        rect: [f32; 4],
        squares: &[(f32, f32, usize, usize)],
        root: &Gd<Node3D>,
    ) -> Self {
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
        let squares = squares
            .iter()
            .filter(|s| (s.2 + s.3) * CARD <= data.len())
            .map(|s| (s.0, s.1, s.2, s.3, false))
            .collect();
        Self {
            data,
            rect,
            squares,
            root: root.clone(),
            mat,
            burnt,
            burnt_tex,
        }
    }
    /// Build what comes near the picture.
    pub fn near(&mut self, a: &Assets, centre: Vector3, half: (f32, f32)) {
        for s in &mut self.squares {
            // crowns reach up to 5 m, that is 6 m further south than what they hide
            let dx = (s.0 + SIDE * 0.5 - centre.x).abs();
            let dz = s.1 + SIDE * 0.5 - centre.z;
            if s.4
                || dx > half.0 + SIDE
                || dz < -half.1 - SIDE
                || dz > half.1 + SIDE + 7.0
                || s.3 == 0
            {
                continue;
            }
            s.4 = true;
            let mut buf = Vec::with_capacity(s.3 * 20);
            for c in self.data[s.2 * CARD..(s.2 + s.3) * CARD].chunks_exact(CARD) {
                unpack(c, self.rect, &mut buf);
            }
            let mut mm = MultiMesh::new_gd();
            mm.set_transform_format(TransformFormat::TRANSFORM_3D);
            mm.set_use_colors(true);
            mm.set_use_custom_data(true);
            mm.set_mesh(&a.quad.clone().upcast::<Mesh>());
            mm.set_instance_count(s.3 as i32);
            mm.set_buffer(&PackedFloat32Array::from(&buf[..]));
            let mut n = MultiMeshInstance3D::new_alloc();
            n.set_multimesh(&mm);
            n.set_material_override(&self.mat);
            n.set_cast_shadows_setting(ShadowCastingSetting::OFF);
            n.set_custom_aabb(Aabb::new(
                Vector3::new(s.0 - 0.5, 0.0, s.1 - 0.7),
                Vector3::new(SIDE + 1.0, 6.5, SIDE + 1.4),
            ));
            self.root.add_child(&n);
        }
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
