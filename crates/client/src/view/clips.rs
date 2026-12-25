//! The clip library baked by `tools/artgen/anim.py`: 30 frames per second, 23 bones. Engine-free.

use std::collections::HashMap;

use godot::builtin::{Basis, Quaternion, Transform3D, Vector3};
use serde::Deserialize;

/// Names for the bones that code talks about, in the order of the file.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(usize)]
pub enum Bone {
    Root,
    Hips,
    Spine,
    Belly,
    Chest,
    Neck,
    Head,
    ClavL,
    UpperL,
    LowerL,
    HandL,
    ClavR,
    UpperR,
    LowerR,
    HandR,
    ThighL,
    CalfL,
    FootL,
    ToeL,
    ThighR,
    CalfR,
    FootR,
    ToeR,
}

pub const BONES: usize = 23;

const FILE_NAMES: [&str; BONES] = [
    "root",
    "pelvis",
    "spine_01",
    "spine_02",
    "spine_03",
    "neck_01",
    "Head",
    "clavicle_l",
    "upperarm_l",
    "lowerarm_l",
    "hand_l",
    "clavicle_r",
    "upperarm_r",
    "lowerarm_r",
    "hand_r",
    "thigh_l",
    "calf_l",
    "foot_l",
    "ball_l",
    "thigh_r",
    "calf_r",
    "foot_r",
    "ball_r",
];

/// Index of a bone by its name in the source files (meshes store names).
pub fn bone_by_name(name: &str) -> Option<usize> {
    FILE_NAMES.iter().position(|n| *n == name)
}

#[derive(Deserialize)]
struct HeadBone {
    name: String,
    parent: i32,
    q: [f32; 4],
    p: [f32; 3],
}
#[derive(Deserialize)]
struct HeadClip {
    name: String,
    frames: usize,
    #[serde(rename = "loop")]
    looped: bool,
    length: f32,
    at: usize,
}
#[derive(Deserialize)]
struct Head {
    fps: f32,
    bones: Vec<HeadBone>,
    clips: Vec<HeadClip>,
}

pub struct Clip {
    pub name: String,
    pub looped: bool,
    pub length: f32,
    frames: usize,
    rot: Vec<Quaternion>,
    hip: Vec<Vector3>,
}

pub struct Library {
    pub clips: Vec<Clip>,
    by_name: HashMap<String, usize>,
    fps: f32,
    pub parent: [usize; BONES],
    pub rest_q: [Quaternion; BONES],
    pub rest_p: [Vector3; BONES],
    /// Rest pose in model space (feet at y = 0, facing +z).
    pub rest_g: [Transform3D; BONES],
}

impl Library {
    pub fn parse(data: &[u8]) -> Result<Self, String> {
        let word = |at: usize| -> Result<usize, String> {
            let b = data.get(at..at + 4).ok_or("short clip file")?;
            Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
        };
        if data.get(..4) != Some(b"KANM") {
            return Err("not a clip file".into());
        }
        let n = word(4)?;
        let head: Head = serde_json::from_slice(data.get(8..8 + n).ok_or("short clip file")?)
            .map_err(|e| e.to_string())?;
        if head.bones.len() != BONES
            || head
                .bones
                .iter()
                .zip(FILE_NAMES)
                .any(|(b, want)| b.name != want)
        {
            return Err("the clip file has other bones than this build".into());
        }
        let blob = &data[8 + n..];
        let (mut parent, mut rest_q) = ([0; BONES], [Quaternion::default(); BONES]);
        let (mut rest_p, mut rest_g) = ([Vector3::ZERO; BONES], [Transform3D::IDENTITY; BONES]);
        for (i, b) in head.bones.iter().enumerate() {
            parent[i] = b.parent.max(0) as usize;
            rest_q[i] = Quaternion::new(b.q[0], b.q[1], b.q[2], b.q[3]).normalized();
            rest_p[i] = Vector3::new(b.p[0], b.p[1], b.p[2]);
            let l = Transform3D::new(Basis::from_quaternion(rest_q[i]), rest_p[i]);
            rest_g[i] = if i == 0 { l } else { rest_g[parent[i]] * l };
        }
        let mut clips = Vec::new();
        let mut by_name = HashMap::new();
        for c in head.clips {
            let rots = c.frames * BONES;
            let raw = blob
                .get(c.at..c.at + rots * 8 + c.frames * 12)
                .ok_or("short clip data")?;
            let rot = raw[..rots * 8]
                .as_chunks::<8>()
                .0
                .iter()
                .map(|b| {
                    let v = |i: usize| f32::from(i16::from_le_bytes([b[i * 2], b[i * 2 + 1]]));
                    Quaternion::new(v(0), v(1), v(2), v(3)).normalized()
                })
                .collect();
            let hip = raw[rots * 8..]
                .as_chunks::<12>()
                .0
                .iter()
                .map(|b| {
                    let v = |i: usize| {
                        f32::from_le_bytes([b[i * 4], b[i * 4 + 1], b[i * 4 + 2], b[i * 4 + 3]])
                    };
                    Vector3::new(v(0), v(1), v(2))
                })
                .collect();
            by_name.insert(c.name.clone(), clips.len());
            clips.push(Clip {
                name: c.name,
                looped: c.looped,
                length: c.length,
                frames: c.frames,
                rot,
                hip,
            });
        }
        Ok(Self {
            clips,
            by_name,
            fps: head.fps,
            parent,
            rest_q,
            rest_p,
            rest_g,
        })
    }

    /// Index of a clip; the idle pose when there is none of that name.
    pub fn find(&self, name: &str) -> usize {
        self.by_name
            .get(name)
            .or_else(|| self.by_name.get("Idle"))
            .copied()
            .unwrap_or(0)
    }
    pub fn has(&self, name: &str) -> bool {
        self.by_name.contains_key(name)
    }

    /// Local rotations and the hip position at a time in seconds.
    pub fn sample(&self, clip: usize, time: f32, q: &mut [Quaternion; BONES], hip: &mut Vector3) {
        let c = &self.clips[clip];
        let t = if c.looped {
            time.rem_euclid(c.length)
        } else {
            time.clamp(0.0, c.length)
        };
        let f = (t * self.fps).min((c.frames - 1) as f32);
        let a = f.floor() as usize;
        let b = (a + 1).min(c.frames - 1);
        let u = f - a as f32;
        for (i, out) in q.iter_mut().enumerate() {
            let (x, y) = (c.rot[a * BONES + i], c.rot[b * BONES + i]);
            let s = if x.dot(y) < 0.0 { -1.0 } else { 1.0 };
            let l = |p: f32, r: f32| p + (r * s - p) * u;
            *out = Quaternion::new(l(x.x, y.x), l(x.y, y.y), l(x.z, y.z), l(x.w, y.w)).normalized();
        }
        *hip = c.hip[a].lerp(c.hip[b], u);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn library() -> Library {
        let p = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../godot/assets/gen/clips.kanm"
        );
        Library::parse(&std::fs::read(p).unwrap()).unwrap()
    }

    #[test]
    fn the_rest_pose_stands_upright() {
        let l = library();
        let y = |b: Bone| l.rest_g[b as usize].origin.y;
        assert!(y(Bone::Head) > 1.5 && y(Bone::Hips) > 0.85 && y(Bone::FootL) < 0.15);
        assert!(
            l.rest_g[Bone::HandL as usize].origin.x > 0.6,
            "+x is the figure's left"
        );
    }

    #[test]
    fn loops_close_and_ends_hold() {
        let l = library();
        let mut a = [Quaternion::default(); BONES];
        let mut b = a;
        let (mut pa, mut pb) = (Vector3::ZERO, Vector3::ZERO);
        let run = l.find("Jog_Fwd");
        l.sample(run, 0.1, &mut a, &mut pa);
        l.sample(run, 0.1 + l.clips[run].length, &mut b, &mut pb);
        assert!((pa - pb).length() < 1e-3);
        let death = l.find("Death01");
        l.sample(death, 99.0, &mut a, &mut pa);
        l.sample(death, l.clips[death].length, &mut b, &mut pb);
        assert!((pa - pb).length() < 1e-6);
    }

    #[test]
    fn a_broken_file_is_an_error() {
        assert!(Library::parse(b"").is_err());
        assert!(Library::parse(b"KANM\xff\xff\0\0").is_err());
    }
}
