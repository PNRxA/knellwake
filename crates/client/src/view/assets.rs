//! Loads what `tools/artgen` made. Files are read raw: nothing here goes through Godot's import step.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::{
    ArrayMesh, FileAccess, Image, ImageTexture, Mesh, MeshInstance3D, MultiMesh,
    MultiMeshInstance3D, PlaneMesh, QuadMesh, ResourceLoader, Shader, ShaderMaterial,
};
use godot::obj::{EngineEnum, NewAlloc, NewGd};
use godot::prelude::*;
use serde::Deserialize;

use super::clips::{Library, bone_by_name};

pub const GEN: &str = "res://assets/gen/";

pub fn bytes(path: &str) -> Vec<u8> {
    let b = FileAccess::get_file_as_bytes(path).to_vec();
    if b.is_empty() {
        godot_error!("cannot read {path}: run tools/artgen/build.sh");
    }
    b
}

macro_rules! ramps {
    ($($name:ident),*) => {
        /// Numbers of the colour ramps, by the names of `palette.py`.
        #[derive(Deserialize, Clone, Copy, Debug)]
        pub struct Ramps { $(pub $name: u8),* }
    };
}
ramps!(
    sky, sand, weed, foam, shell, drown, red, gore, steel, white, ink, dust, fire, soul, slash,
    slashb, ember, gold, ice, bone, skin, skind, moss, wheat, wood, leather, cape, capeb, wax,
    rain, shroud, bronze, stone, water, glassb, leafred, leafgold, straw, stubble, wicker, apple,
    must, char, rook, earth, grass
);

macro_rules! sheet {
    ($($name:ident),*) => {
        /// Cells of the sprite sheet, by the names of `sprites.py`.
        #[derive(Deserialize, Clone, Debug)]
        #[allow(non_snake_case)]
        pub struct Sheet { $(pub $name: Vec<u16>),* }
    };
}
sheet!(
    dust, dustS, dot1, dot2, dot3, twinkle, hit, splash, ripple, splat, shard, leaf, glow2, rook,
    perch, straw, apple, smoke
);

#[derive(Deserialize)]
struct MeshHead {
    nv: usize,
    ni: usize,
    lo: [f32; 3],
    size: [f32; 3],
    bones: Vec<String>,
    parts: Vec<(String, String, usize, usize)>,
}

/// One mesh file, unpacked.
pub struct Raw {
    pub v: Vec<Vector3>,
    pub n: Vec<Vector3>,
    /// ramp, level offset
    pub u: Vec<Vector2>,
    pub b: Vec<i32>,
    pub w: Vec<f32>,
    pub i: Vec<i32>,
    /// part, bone, first index, count
    parts: Vec<(String, usize, usize, usize)>,
}

impl Raw {
    pub fn parse(d: &[u8]) -> Result<Self, String> {
        let short = || "short mesh file".to_string();
        if d.get(..4) != Some(b"KMSH") {
            return Err("not a mesh file".into());
        }
        let hl = u32::from_le_bytes([d[4], d[5], d[6], d[7]]) as usize;
        let h: MeshHead = serde_json::from_slice(d.get(8..8 + hl).ok_or_else(short)?)
            .map_err(|e| e.to_string())?;
        let mut at = 8 + hl;
        let mut take = |n: usize| {
            let s = d.get(at..at + n).ok_or_else(short);
            at += n;
            s
        };
        let v = take(h.nv * 6)?
            .as_chunks::<6>()
            .0
            .iter()
            .map(|c| {
                let q = |i: usize| {
                    f32::from(u16::from_le_bytes([c[i * 2], c[i * 2 + 1]])) / 65535.0 * h.size[i]
                        + h.lo[i]
                };
                Vector3::new(q(0), q(1), q(2))
            })
            .collect();
        let n = take(h.nv * 3)?
            .as_chunks::<3>()
            .0
            .iter()
            .map(|c| {
                let q = |i: usize| f32::from(c[i] as i8) / 127.0;
                Vector3::new(q(0), q(1), q(2)).normalized_or_zero()
            })
            .collect();
        let ramp = take(h.nv)?.to_vec();
        let u = take(h.nv)?
            .iter()
            .zip(ramp)
            .map(|(b, r)| Vector2::new(f32::from(r), f32::from(*b as i8) / 16.0))
            .collect();
        let map: Vec<i32> = h
            .bones
            .iter()
            .map(|b| bone_by_name(b).unwrap_or(0) as i32)
            .collect();
        let (mut b, mut w) = (Vec::new(), Vec::new());
        if !map.is_empty() {
            b = take(h.nv * 4)?
                .iter()
                .map(|i| {
                    map.get(*i as usize)
                        .copied()
                        .ok_or("a vertex names a bone that is not there".to_string())
                })
                .collect::<Result<_, _>>()?;
            w = take(h.nv * 4)?
                .iter()
                .map(|x| f32::from(*x) / 255.0)
                .collect();
        }
        let i: Vec<i32> = if h.nv < 65536 {
            take(h.ni * 2)?
                .as_chunks::<2>()
                .0
                .iter()
                .map(|c| i32::from(u16::from_le_bytes([c[0], c[1]])))
                .collect()
        } else {
            take(h.ni * 4)?
                .as_chunks::<4>()
                .0
                .iter()
                .map(|c| i32::from_le_bytes([c[0], c[1], c[2], c[3]]))
                .collect()
        };
        if i.iter().any(|x| *x < 0 || *x as usize >= h.nv) {
            return Err("an index points past the vertices".into());
        }
        let parts = h
            .parts
            .into_iter()
            .map(|(p, b, a, n)| (p, bone_by_name(&b).unwrap_or(0), a, n))
            .collect();
        Ok(Self {
            v,
            n,
            u,
            b,
            w,
            i,
            parts,
        })
    }

    fn arrays(
        v: &[Vector3],
        n: &[Vector3],
        u: &[Vector2],
        i: &[i32],
        skin: Option<(&[i32], &[f32])>,
    ) -> Gd<ArrayMesh> {
        let mut a = VarArray::new();
        a.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
        a.set(
            ArrayType::VERTEX.ord() as usize,
            &PackedVector3Array::from(v).to_variant(),
        );
        a.set(
            ArrayType::NORMAL.ord() as usize,
            &PackedVector3Array::from(n).to_variant(),
        );
        a.set(
            ArrayType::TEX_UV.ord() as usize,
            &PackedVector2Array::from(u).to_variant(),
        );
        a.set(
            ArrayType::INDEX.ord() as usize,
            &PackedInt32Array::from(i).to_variant(),
        );
        if let Some((b, w)) = skin {
            a.set(
                ArrayType::BONES.ord() as usize,
                &PackedInt32Array::from(b).to_variant(),
            );
            a.set(
                ArrayType::WEIGHTS.ord() as usize,
                &PackedFloat32Array::from(w).to_variant(),
            );
        }
        let mut m = ArrayMesh::new_gd();
        m.add_surface_from_arrays(PrimitiveType::TRIANGLES, &a);
        m
    }
    fn mesh(&self) -> Gd<ArrayMesh> {
        let skin = (!self.b.is_empty()).then_some((&self.b[..], &self.w[..]));
        Self::arrays(&self.v, &self.n, &self.u, &self.i, skin)
    }
}

/// A body part as a loose mesh around its own centre.
#[derive(Clone)]
pub struct Piece {
    pub mesh: Gd<ArrayMesh>,
    pub bone: usize,
    /// centre in the rest pose
    pub at: Vector3,
    pub r: f32,
}

pub struct Assets {
    pub lib: Library,
    pub ramp: Ramps,
    pub sheet: Sheet,
    pub quad: Gd<QuadMesh>,
    pub plane: Gd<PlaneMesh>,
    pub atlas: Gd<ImageTexture>,
    pub ramps_tex: Gd<ImageTexture>,
    pub wicks: Vec<[f32; 3]>,
    /// used part of each cell of the sprite sheet: x0 y0 x1 y1
    boxes: Vec<[f32; 4]>,
    pub figure: Gd<ShaderMaterial>,
    raw: RefCell<HashMap<String, Rc<Raw>>>,
    meshes: RefCell<HashMap<String, Gd<ArrayMesh>>>,
    pieces: RefCell<HashMap<String, Rc<Vec<Piece>>>>,
}

pub fn texture(path: &str) -> Gd<ImageTexture> {
    texture_and_image(path).0
}

/// (Asking a texture for its picture would fetch it back from the graphics card.)
pub fn texture_and_image(path: &str) -> (Gd<ImageTexture>, Gd<Image>) {
    let mut img = Image::new_gd();
    let err = img.load_png_from_buffer(&PackedByteArray::from(bytes(path)));
    if err != godot::global::Error::OK {
        godot_error!("{path} is not a picture");
        img = Image::create(4, 4, false, godot::classes::image::Format::RGBA8).unwrap_or(img);
    }
    let t = ImageTexture::create_from_image(&img).unwrap_or_else(ImageTexture::new_gd);
    (t, img)
}

pub fn json<T: for<'a> Deserialize<'a>>(path: &str) -> Result<T, String> {
    serde_json::from_slice(&bytes(path)).map_err(|e| format!("{path}: {e}"))
}

/// Mockups only (`looks.rs`): 0 = the game as it is, 1..3 = the shaders in `shaders/look`, lit by the engine.
pub static LOOK: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
pub static LOOK_DAY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
thread_local!(static LOOK_RAMPS: RefCell<Option<Gd<ImageTexture>>> = const { RefCell::new(None) });
pub fn look_ramps() -> Gd<ImageTexture> {
    let day = LOOK_DAY.load(std::sync::atomic::Ordering::Relaxed);
    let name = if day { "ramps_day" } else { "ramps" };
    LOOK_RAMPS.with_borrow_mut(|t| {
        t.get_or_insert_with(|| texture(&format!("{GEN}tex/{name}.kpng")))
            .clone()
    })
}

/// A material with one of our shaders.
pub fn material(shader: &str, params: &[(&str, Variant)]) -> Gd<ShaderMaterial> {
    let mut m = ShaderMaterial::new_gd();
    let look = LOOK.load(std::sync::atomic::Ordering::Relaxed);
    let dir = if look > 0 { "look/" } else { "" };
    let path = format!("res://shaders/{dir}{shader}.gdshader");
    if look > 0 {
        m.set_shader_parameter("look_ramps", &look_ramps().to_variant());
        m.set_shader_parameter("look", &i32::from(look).to_variant());
    }
    match ResourceLoader::singleton()
        .load(&path)
        .and_then(|r| r.try_cast::<Shader>().ok())
    {
        Some(s) => m.set_shader(&s),
        None => godot_error!("no shader {path}"),
    }
    for (k, v) in params {
        m.set_shader_parameter(*k, v);
    }
    m
}

impl Assets {
    pub fn load() -> Result<Rc<Self>, String> {
        let ramp: Ramps = json(&format!("{GEN}ramps.json"))?;
        let mut quad = QuadMesh::new_gd();
        quad.set_size(Vector2::ONE);
        let mut plane = PlaneMesh::new_gd();
        plane.set_size(Vector2::ONE);
        let f = |r: u8| Variant::from(f32::from(r));
        Ok(Rc::new(Self {
            lib: Library::parse(&bytes(&format!("{GEN}clips.kanm")))?,
            sheet: json(&format!("{GEN}sprites.json"))?,
            quad,
            plane,
            atlas: texture(&format!("{GEN}tex/atlas.kpng")),
            ramps_tex: texture(&format!("{GEN}tex/ramps.kpng")),
            wicks: json(&format!("{GEN}candler_wicks.json"))?,
            boxes: json(&format!("{GEN}boxes.json"))?,
            figure: material(
                "figure",
                &[
                    ("flash_ramp", f(ramp.white)),
                    ("ember_ramp", f(ramp.ember)),
                    ("fire_ramp", f(ramp.fire)),
                    ("soul_ramp", f(ramp.soul)),
                    ("red_ramp", f(ramp.red)),
                    ("gore_ramp", f(ramp.gore)),
                    ("capeb_ramp", f(ramp.capeb)),
                    ("gold_ramp", f(ramp.gold)),
                    ("hair_mark", f(ramp.straw)),
                    ("skin_mark", f(ramp.skin)),
                ],
            ),
            ramp,
            raw: RefCell::default(),
            meshes: RefCell::default(),
            pieces: RefCell::default(),
        }))
    }

    pub fn raw(&self, name: &str) -> Rc<Raw> {
        if let Some(r) = self.raw.borrow().get(name) {
            return r.clone();
        }
        let r = Rc::new(
            Raw::parse(&bytes(&format!("{GEN}mesh/{name}.kmsh"))).unwrap_or_else(|e| {
                godot_error!("mesh {name}: {e}");
                Raw {
                    v: vec![Vector3::ZERO],
                    n: vec![Vector3::UP],
                    u: vec![Vector2::ZERO],
                    b: vec![],
                    w: vec![],
                    i: vec![0, 0, 0],
                    parts: vec![],
                }
            }),
        );
        self.raw.borrow_mut().insert(name.into(), r.clone());
        r
    }
    /// Forgets what nobody uses any more: after another map has been loaded.
    pub fn sweep(&self) {
        self.pieces
            .borrow_mut()
            .retain(|_, p| Rc::strong_count(p) > 1);
        self.meshes
            .borrow_mut()
            .retain(|_, m| m.get_reference_count() > 1);
        self.raw.borrow_mut().retain(|_, r| Rc::strong_count(r) > 1);
    }
    pub fn mesh(&self, name: &str) -> Gd<ArrayMesh> {
        if let Some(m) = self.meshes.borrow().get(name) {
            return m.clone();
        }
        let m = self.raw(name).mesh();
        self.meshes.borrow_mut().insert(name.into(), m.clone());
        m
    }

    /// A whole mesh round its own middle.
    pub fn whole(&self, name: &str) -> Piece {
        let key = format!("{name}+");
        if let Some(p) = self.pieces.borrow().get(&key).and_then(|p| p.first()) {
            return p.clone();
        }
        let raw = self.raw(name);
        let (mut lo, mut hi) = (Vector3::splat(1e9), Vector3::splat(-1e9));
        for q in &raw.v {
            lo = lo.coord_min(*q);
            hi = hi.coord_max(*q);
        }
        let at = (lo + hi) * 0.5;
        let v: Vec<_> = raw.v.iter().map(|q| *q - at).collect();
        let s = hi - lo;
        let p = Piece {
            mesh: Raw::arrays(&v, &raw.n, &raw.u, &raw.i, None),
            bone: 0,
            at,
            r: s.x.min(s.y).min(s.z) * 0.5,
        };
        self.pieces
            .borrow_mut()
            .insert(key, Rc::new(vec![p.clone()]));
        p
    }

    /// The loose parts of a figure; made once per kind.
    pub fn pieces(&self, name: &str) -> Rc<Vec<Piece>> {
        if let Some(p) = self.pieces.borrow().get(name) {
            return p.clone();
        }
        let raw = self.raw(name);
        let mut names: Vec<&str> = Vec::new();
        for p in &raw.parts {
            if !names.contains(&p.0.as_str()) {
                names.push(&p.0);
            }
        }
        let mut out = Vec::new();
        for name in names {
            let mut re: HashMap<i32, i32> = HashMap::new();
            let (mut v, mut n, mut u, mut idx) = (vec![], vec![], vec![], vec![]);
            let mut bone = 0;
            for p in raw.parts.iter().filter(|p| p.0 == name) {
                if idx.is_empty() {
                    bone = p.1;
                }
                for i in raw.i.get(p.2..p.2 + p.3).unwrap_or(&[]) {
                    let k = *re.entry(*i).or_insert_with(|| {
                        let q = *i as usize;
                        v.push(raw.v[q]);
                        n.push(raw.n[q]);
                        u.push(raw.u[q]);
                        v.len() as i32 - 1
                    });
                    idx.push(k);
                }
            }
            if v.is_empty() {
                continue;
            }
            let at = v.iter().fold(Vector3::ZERO, |a, b| a + *b) / v.len() as f32;
            let (mut lo, mut hi) = (Vector3::splat(1e9), Vector3::splat(-1e9));
            for q in &mut v {
                *q -= at;
                lo = lo.coord_min(*q);
                hi = hi.coord_max(*q);
            }
            let s = hi - lo;
            out.push(Piece {
                mesh: Raw::arrays(&v, &n, &u, &idx, None),
                bone,
                at,
                r: s.x.min(s.y).min(s.z) * 0.5,
            });
        }
        let out = Rc::new(out);
        self.pieces.borrow_mut().insert(name.into(), out.clone());
        out
    }

    /// A node that draws a mesh with the figure shader.
    pub fn thing(&self, mesh: &Gd<ArrayMesh>, cls: f32, sub: usize) -> Gd<MeshInstance3D> {
        let mut m = MeshInstance3D::new_alloc();
        m.set_mesh(mesh);
        m.set_material_override(&self.figure);
        param(&mut m, "cls", cls);
        param(&mut m, "sub", (sub % 128) as f32);
        m
    }
    pub fn named(&self, name: &str, cls: f32, sub: usize) -> Gd<MeshInstance3D> {
        self.thing(&self.mesh(name), cls, sub)
    }

    /// Room for `n` cards or strokes, filled anew each frame.
    pub fn batch(
        &self,
        mesh: &Gd<impl Inherits<Mesh>>,
        mat: &Gd<ShaderMaterial>,
        n: usize,
    ) -> (Gd<MultiMeshInstance3D>, Gd<MultiMesh>) {
        let mut mm = MultiMesh::new_gd();
        mm.set_transform_format(TransformFormat::TRANSFORM_3D);
        mm.set_use_colors(true);
        mm.set_use_custom_data(true);
        mm.set_mesh(&mesh.clone().upcast::<Mesh>());
        mm.set_instance_count(n as i32);
        mm.set_visible_instance_count(0);
        let mut mi = MultiMeshInstance3D::new_alloc();
        mi.set_multimesh(&mm);
        mi.set_material_override(mat);
        mi.set_cast_shadows_setting(ShadowCastingSetting::OFF);
        mi.set_custom_aabb(Aabb::new(
            Vector3::new(-500.0, -20.0, -500.0),
            Vector3::new(1000.0, 60.0, 1000.0),
        ));
        (mi, mm)
    }
    /// For the foliage shader, always 128 of them.
    pub fn boxes(&self) -> PackedVector4Array {
        (0..128)
            .map(|i| {
                let b = self.boxes.get(i).copied().unwrap_or_default();
                Vector4::new(b[0], b[1], b[2], b[3])
            })
            .collect()
    }
    pub fn figure_material(&self) -> Gd<ShaderMaterial> {
        self.figure.clone()
    }
}

pub fn param(m: &mut Gd<MeshInstance3D>, name: &str, v: f32) {
    m.set_instance_shader_parameter(name, &v.to_variant());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_generated_meshes_read_back() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../godot/assets/gen/mesh");
        let mut n = 0;
        for f in std::fs::read_dir(dir).unwrap() {
            let p = f.unwrap().path();
            let r =
                Raw::parse(&std::fs::read(&p).unwrap()).unwrap_or_else(|e| panic!("{p:?}: {e}"));
            assert!(!r.v.is_empty() && r.i.len().is_multiple_of(3), "{p:?}");
            assert!(r.b.is_empty() || r.b.len() == r.v.len() * 4);
            n += 1;
        }
        assert!(n > 40);
    }

    #[test]
    fn damaged_meshes_are_refused() {
        assert!(Raw::parse(b"KMS").is_err());
        assert!(Raw::parse(b"KMSH\x02\0\0\0{}").is_err());
    }
}
