//! One figure on the stage: skinned body, weapons, cape. Poses are held on a grid of 12 drawings a second and 16 facings, the root moves every frame
//! on the pixel grid.

mod sip;
mod stays;

use std::f32::consts::{PI, TAU};
use std::rc::Rc;

use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::{ArrayMesh, MeshInstance3D, Node3D, RenderingServer};
use godot::obj::{EngineEnum, NewAlloc, NewGd};
use godot::prelude::*;

use super::assets::{Assets, material, param};
use super::beast::{Beast, Now, ROOKS};
use super::clips::{BONES, Bone};
use super::cloth::{CALM, Cloth, MESH_COLS, MESH_ROWS};
use super::moves::{self, Act, Cue, Move};
use super::outfit::Outfit;
use super::pose::{DEG, Pose, Tracks, WheelPose, smooth};

type V3 = Vector3;
pub const HOLD_FPS: f32 = 12.0;

/// Everybody who can stand on the stage.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Kind {
    /// a player's character; `View::dress` changes what a living one wears
    Warden(Outfit),
    /// starved, in a cage helm; runs in packs and claws
    Gaunt,
    /// tall pointed shroud, sickle; glides
    Mourner,
    /// rusted plates, halberd; slow, long reach
    Penitent,
    /// wide hat, coffin lid as a shield, maul
    Pallbearer,
    /// a candle rack of a man; throws fire
    Candler,
    /// the boss
    Wheelbearer,
    // Rowanfall: made things, see `beast.rs`
    /// a sheaf that hops
    Stookling,
    /// wicker hurdles on four posts, with horns
    HurdleRam,
    /// a woman on stilts with a long rake
    Gleaner,
    /// an apple press that walks and throws casks
    Pressman,
    /// a coat of rooks
    Rookwife,
    /// one of them, flying
    Rook,
    /// a scarecrow
    Tatterjack,
    /// the boss: a wicker plough-horse that drags his harrow
    OldHarrow,
    // Saltmere
    /// bent under a basket of shells; `posed`: a ripple in the sand
    Cockler,
    /// a back full of eel traps
    Creelman,
    /// one of the traps, set
    Creel,
    /// one of two with a net between them (`Figure::net`)
    Netmender,
    /// a heron in a stole
    GreyAngler,
    /// a warden's own reflection, wearing what they wear
    Twin(Outfit),
    /// a drowned swimmer
    Strandling,
    /// the boss: ribs of a ship, a ship's copper for a head
    Tidewife,
    // the third act (beast/tide.rs)
    /// white, out of a church front, open arms, no face
    SaltSaint,
    /// rows through the air, eight in two rows
    Oarsman,
    /// `aloft`: his cask swims above everybody and he hangs from it
    Buoyman,
    /// a heap of weed with a hook
    Wrackman,
    /// brass, and keys for fingers
    Harbourmaster,
    /// `aloft`: below, only a wave; `net`: where he bites
    EelFather,
    /// Abel Wick, who has oiled the lamp every evening
    Lampman,
    /// the captain, dead for some time
    Fenn,
    /// an old man who mends nets
    FisherA,
    /// a woman with a blue scarf
    FisherB,
    /// has taken them across, always
    Ferryman,
    /// a friendly man with a lantern in the wrong place
    Wrecker,
    /// counts to eleven
    Teacher,
    /// does not look up much
    SluiceKeeper,
    /// forty years on one wall
    Mason,
    /// laid for the drowned, then was one
    Sister,
    /// eleven of them (`posed`: twelve), only to be seen in the water
    Children,
    // later in the cloister (beast/choir.rs)
    /// runs and gives the alarm, never strikes
    Novice,
    /// walks on two spades that have become its hands
    Delver,
    /// a pit with hands in it
    OpenGrave,
    /// bent over the desk at its belly, pages round it
    Scrivener,
    /// a cope as wide as a tent; `Figure::swing` is where his censer is
    Thurifer,
    /// one of three who sing; the ring over its head says that it does
    Chorister,
    /// bones that try to be a man; `Figure::arms`
    TheHeap,
    /// a thin man on a lectern with wheels
    Choirmaster,
    /// somebody stands up again while it burns
    Candle,
    // those one meets; nobody fights them
    /// the healer: broad, spectacles, a stick with a lantern
    Osk,
    /// the smith
    Tamsin,
    /// the candle maker
    Maud,
    /// somebody who is always a little ahead
    GreyCloak,
    /// her brother: a rod of candles across his shoulders, wax on his head (`figure/stays.rs`, as the next two)
    Wat,
    /// counts the spoons of the refectory; nothing of him reaches the floor
    Ghost,
    /// a copyist on his knees
    DeadMonk,
    /// one of the novices, no longer in a hurry; 1 to 6: each with the wreath of their own portrait
    NoviceFree(u8),
    /// the mule
    Penny,
    /// `posed`: somebody has fed it
    Dog,
    // the drove road (beast/road.rs)
    /// a coat of straw and a goad twice his height
    Drover,
    /// cattle of plaited straw
    StrawBeast,
    /// one of the three that belong to the inn: a red ribbon
    RibbonCow,
    /// Jory's mother, the twin of that ribbon in her hair
    MumPell,
    /// Jory's father; the loop at his belt is empty
    DadPell,
    /// has taken his hat off and would like to know what his field is worth
    FarmerDead,
    /// nine in a row on a wall; `posed`: they have not forgotten, and go up when somebody comes
    NineRooks,
    /// a scarecrow that has been waiting for a hat; `posed`: wears it
    Scarecrow,
    /// sits on a post (the prop `vane_post`), 1.2 m above the ground
    Weathercock,
    // the orchards and the brook (beast/orchard.rs)
    /// a rotten apple that rolls after one; `lit`: baked
    Windfall,
    /// stuffed with straw, a jug on his finger, never upright
    Toper,
    /// one who wants to go home: a flower in his hat
    ToperHome,
    // Rowanfall and its rookery (beast/village.rs, beast/nest.rs)
    /// a pair of scales on a long black coat
    Reeve,
    /// as large as a cart; circles as long as one root holds her tree
    MotherRook,
    NestRoot,
    /// sits in the Hollow Elm and collects what shines
    RookwifeOld,
    /// one of the four who are always hungry; `posed`: holds out both hands
    Hungry(u8),
    /// ten years old, and runs the inn
    Jory,
    /// an old woman in a shawl, a broad man in a cap, a young woman
    Villager(u8),
}

impl Kind {
    pub fn by_name(n: &str) -> Option<Self> {
        Some(match n {
            "warden" => Self::Warden(Outfit::knight(0)),
            "gaunt" => Self::Gaunt,
            "mourner" => Self::Mourner,
            "penitent" => Self::Penitent,
            "pallbearer" => Self::Pallbearer,
            "candler" => Self::Candler,
            "wheelbearer" => Self::Wheelbearer,
            "stookling" => Self::Stookling,
            "hurdle_ram" => Self::HurdleRam,
            "gleaner" => Self::Gleaner,
            "pressman" => Self::Pressman,
            "rookwife" => Self::Rookwife,
            "rook" => Self::Rook,
            "tatterjack" => Self::Tatterjack,
            "old_harrow" => Self::OldHarrow,
            "cockler" => Self::Cockler,
            "creelman" => Self::Creelman,
            "creel" => Self::Creel,
            "netmender" => Self::Netmender,
            "grey_angler" => Self::GreyAngler,
            "shallow_twin" => Self::Twin(Outfit::knight(2)),
            "strandling" => Self::Strandling,
            "tidewife" => Self::Tidewife,
            "novice" => Self::Novice,
            "delver" => Self::Delver,
            "open_grave" => Self::OpenGrave,
            "scrivener" => Self::Scrivener,
            "thurifer" => Self::Thurifer,
            "chorister" => Self::Chorister,
            "the_heap" => Self::TheHeap,
            "choirmaster" => Self::Choirmaster,
            "candle" => Self::Candle,
            "osk" => Self::Osk,
            "tamsin" => Self::Tamsin,
            "maud" => Self::Maud,
            "grey_cloak" => Self::GreyCloak,
            "wat" => Self::Wat,
            "ghost" => Self::Ghost,
            "dead_monk" => Self::DeadMonk,
            "novice_free" => Self::NoviceFree(0),
            "novice_1" => Self::NoviceFree(1),
            "novice_2" => Self::NoviceFree(2),
            "novice_3" => Self::NoviceFree(3),
            "novice_4" => Self::NoviceFree(4),
            "novice_5" => Self::NoviceFree(5),
            "novice_6" => Self::NoviceFree(6),
            "penny" => Self::Penny,
            "dog" => Self::Dog,
            "drover" => Self::Drover,
            "strawbeast" => Self::StrawBeast,
            "ribbon_cow" => Self::RibbonCow,
            "weathercock" => Self::Weathercock,
            "windfall" => Self::Windfall,
            "toper" => Self::Toper,
            "toper_home" => Self::ToperHome,
            "scarecrow" => Self::Scarecrow,
            "salt_saint" => Self::SaltSaint,
            "oarsman" => Self::Oarsman,
            "buoyman" => Self::Buoyman,
            "wrackman" => Self::Wrackman,
            "harbourmaster" => Self::Harbourmaster,
            "eel_father" => Self::EelFather,
            "lampman" => Self::Lampman,
            "fenn" => Self::Fenn,
            "fisher_a" => Self::FisherA,
            "fisher_b" => Self::FisherB,
            "ferryman" => Self::Ferryman,
            "wrecker" => Self::Wrecker,
            "teacher" => Self::Teacher,
            "sluice_keeper" => Self::SluiceKeeper,
            "mason" => Self::Mason,
            "sister" => Self::Sister,
            "child_dim" => Self::Children,
            "jory" => Self::Jory,
            "mum_pell" => Self::MumPell,
            "dad_pell" => Self::DadPell,
            "farmer_dead" => Self::FarmerDead,
            "nine_rooks" => Self::NineRooks,
            "the_reeve" => Self::Reeve,
            "mother_rook" => Self::MotherRook,
            "nest_root" => Self::NestRoot,
            "rookwife_old" => Self::RookwifeOld,
            "hungry_1" => Self::Hungry(0),
            "hungry_2" => Self::Hungry(1),
            "hungry_3" => Self::Hungry(2),
            "hungry_4" => Self::Hungry(3),
            "villager_a" | "villager" => Self::Villager(0),
            "villager_b" => Self::Villager(1),
            "villager_c" => Self::Villager(2),
            _ => return None,
        })
    }
    /// Nobody one fights: the living, and those of the dead one talks to.
    pub fn is_friend(self) -> bool {
        matches!(
            self,
            Self::Osk
                | Self::Tamsin
                | Self::Maud
                | Self::GreyCloak
                | Self::Wat
                | Self::Ghost
                | Self::DeadMonk
                | Self::NoviceFree(_)
                | Self::Penny
                | Self::Dog
                | Self::Jory
                | Self::Lampman
                | Self::Fenn
                | Self::FisherA
                | Self::FisherB
                | Self::Ferryman
                | Self::Wrecker
                | Self::Teacher
                | Self::SluiceKeeper
                | Self::Mason
                | Self::Sister
                | Self::Children
                | Self::MumPell
                | Self::DadPell
                | Self::FarmerDead
                | Self::NineRooks
                | Self::Scarecrow
                | Self::ToperHome
                | Self::RookwifeOld
                | Self::Hungry(_)
                | Self::Villager(_)
        )
    }
    pub fn is_warden(self) -> bool {
        matches!(self, Self::Warden(_))
    }
    pub fn is_boss(self) -> bool {
        matches!(self, Self::Wheelbearer | Self::OldHarrow | Self::Tidewife)
    }
    /// What a body like a warden's has on: wardens, and what looks like them.
    pub fn outfit(self) -> Option<Outfit> {
        match self {
            Self::Warden(o) | Self::Twin(o) => Some(o),
            _ => None,
        }
    }
    /// Only to be seen in the wet floor.
    pub fn is_reflection(self) -> bool {
        matches!(self, Self::Twin(_) | Self::Children)
    }
    /// Made of driftwood, cloth and weed: drops fly, no straw.
    pub fn of_the_sea(self) -> bool {
        matches!(
            self,
            Self::Cockler
                | Self::Creelman
                | Self::Creel
                | Self::Netmender
                | Self::GreyAngler
                | Self::Strandling
                | Self::Oarsman
                | Self::Buoyman
                | Self::Wrackman
                | Self::Harbourmaster
                | Self::EelFather
                | Self::Tidewife
        )
    }
}

struct Spec {
    mesh: &'static str,
    scale: f32,
    idle: &'static str,
    walk: &'static str,
    run: &'static str,
    /// ground speed at which the feet of the loops do not slide, body scale 1
    stride: (f32, f32),
    /// from here on the run is used
    run_from: f32,
    /// mesh, bone, base and tip along the blade
    weapon: Option<(&'static str, f32, f32)>,
    /// half width and depth of the body for light and marks
    radius: f32,
    /// rest position of the left eye; mirrored for the right one
    eye: [f32; 3],
    posture: &'static [(Bone, [f32; 3])],
}

/// Straw, wicker and wood: no clips, no eyes of light.
const MADE: Spec = Spec {
    mesh: "",
    scale: 1.0,
    idle: "Idle",
    walk: "Idle",
    run: "Idle",
    stride: (1.0, 1.0),
    run_from: 99.0,
    weapon: None,
    radius: 0.3,
    eye: [0.0; 3],
    posture: &[],
};

fn posture(s: &Spec) -> Vec<(Bone, V3)> {
    s.posture
        .iter()
        .map(|(b, e)| (*b, V3::new(e[0], e[1], e[2]) * DEG))
        .collect()
}

fn spec(k: Kind) -> &'static Spec {
    use Bone::{Chest, Head, LowerL, Spine, UpperL, UpperR};
    match k {
        Kind::Warden(o) | Kind::Twin(o) if o.body == 1 => &Spec {
            mesh: "wear_coat_2w",
            scale: 1.06,
            idle: "Idle",
            walk: "Walk_Formal",
            run: "Jog_Fwd",
            stride: (1.45, 5.2),
            run_from: 2.0,
            weapon: Some(("blade_2", 0.25, 1.52)),
            radius: 0.27,
            eye: [0.0; 3],
            posture: &[(Chest, [1.0, 0.0, 0.0]), (Head, [-10.0, 0.0, 0.0])],
        },
        Kind::Warden(_) | Kind::Twin(_) => &Spec {
            mesh: "wear_coat_2",
            scale: 1.06,
            idle: "Sword_Idle",
            walk: "Walk",
            run: "Jog_Fwd",
            stride: (1.45, 5.2),
            run_from: 2.0,
            weapon: Some(("blade_2", 0.25, 1.52)),
            radius: 0.27,
            eye: [0.0; 3],
            posture: &[(Chest, [4.0, 0.0, 0.0]), (Head, [-18.0, 0.0, 0.0])],
        },
        Kind::Gaunt => &Spec {
            mesh: "gaunt",
            scale: 1.0,
            idle: "Zombie_Idle",
            walk: "Zombie_Walk_Fwd",
            run: "Jog_Fwd",
            stride: (0.95, 5.2),
            run_from: 2.6,
            weapon: Some(("fclub", 0.2, 0.76)),
            radius: 0.24,
            eye: [0.052, 1.69, 0.20],
            posture: &[(Chest, [14.0, 0.0, 0.0]), (Head, [-14.0, 0.0, 0.0])],
        },
        Kind::Mourner => &Spec {
            mesh: "mourner",
            scale: 1.05,
            idle: "Zombie_Idle",
            walk: "Walk_Formal",
            run: "Walk_Formal",
            stride: (1.35, 1.35),
            run_from: 99.0,
            weapon: Some(("sickle", 0.3, 0.9)),
            radius: 0.27,
            eye: [0.036, 1.665, 0.215],
            posture: &[(Chest, [10.0, 0.0, 0.0]), (Head, [-6.0, 0.0, 8.0])],
        },
        Kind::Penitent => &Spec {
            mesh: "penitent",
            scale: 1.10,
            idle: "Sword_Idle",
            walk: "Walk",
            run: "Jog_Fwd",
            stride: (1.45, 5.2),
            run_from: 3.0,
            weapon: Some(("halberd", 0.5, 1.3)),
            radius: 0.30,
            eye: [0.05, 1.715, 0.19],
            posture: &[(Chest, [8.0, 0.0, 0.0]), (Head, [-8.0, 0.0, 0.0])],
        },
        Kind::Pallbearer => &Spec {
            mesh: "pallbearer",
            scale: 1.16,
            idle: "Idle_Shield",
            walk: "Walk",
            run: "Walk",
            stride: (1.45, 1.45),
            run_from: 99.0,
            weapon: Some(("maul", 0.4, 0.8)),
            radius: 0.36,
            eye: [0.045, 1.66, 0.19],
            posture: &[
                (Spine, [8.0, 0.0, 0.0]),
                (Head, [-6.0, 0.0, 0.0]),
                (UpperL, [-46.0, 0.0, 6.0]),
                (LowerL, [-34.0, -44.0, 0.0]),
            ],
        },
        Kind::Candler => &Spec {
            mesh: "candler",
            scale: 1.08,
            idle: "Idle_Lantern",
            walk: "Walk_Formal",
            run: "Walk_Formal",
            stride: (1.35, 1.35),
            run_from: 99.0,
            weapon: Some(("snuffer", 0.5, 1.0)),
            radius: 0.25,
            eye: [0.0; 3],
            posture: &[
                (Chest, [12.0, 0.0, 0.0]),
                (Head, [-4.0, 0.0, 0.0]),
                (UpperR, [6.0, 0.0, 0.0]),
            ],
        },
        Kind::Wheelbearer => &Spec {
            mesh: "wheelbearer",
            scale: 1.55,
            idle: "Idle",
            walk: "Walk",
            run: "Walk",
            stride: (1.45, 1.45),
            run_from: 99.0,
            weapon: None,
            radius: 0.55,
            eye: [0.050, 1.667, 0.315],
            posture: &[
                (Spine, [10.0, 0.0, 0.0]),
                (Head, [-14.0, 0.0, 0.0]),
                (UpperL, [0.0, 0.0, 12.0]),
                (UpperR, [0.0, 0.0, -12.0]),
            ],
        },
        Kind::Stookling => &Spec {
            mesh: "st_body",
            scale: 0.76,
            radius: 0.24,
            ..MADE
        },
        Kind::HurdleRam => &Spec {
            mesh: "hr_body",
            scale: 1.0,
            radius: 0.5,
            ..MADE
        },
        Kind::Gleaner => &Spec {
            mesh: "gl_torso",
            scale: 1.0,
            radius: 0.34,
            ..MADE
        },
        Kind::Pressman => &Spec {
            mesh: "pm_body",
            scale: 1.0,
            radius: 0.52,
            ..MADE
        },
        Kind::Rookwife => &Spec {
            mesh: "rw_cloak",
            scale: 1.04,
            radius: 0.42,
            ..MADE
        },
        Kind::Rook => &Spec {
            mesh: "rk_body",
            scale: 1.15,
            radius: 0.22,
            ..MADE
        },
        Kind::Tatterjack => &Spec {
            mesh: "tj_coat",
            scale: 1.0,
            radius: 0.28,
            ..MADE
        },
        Kind::Cockler => &Spec {
            mesh: "ck_body",
            scale: 1.0,
            radius: 0.28,
            ..MADE
        },
        Kind::Creelman => &Spec {
            mesh: "cm_body",
            scale: 1.0,
            radius: 0.4,
            ..MADE
        },
        Kind::Creel => &Spec {
            mesh: "cr_base",
            scale: 1.0,
            radius: 0.34,
            ..MADE
        },
        Kind::Netmender => &Spec {
            mesh: "nm_body",
            scale: 1.06,
            radius: 0.28,
            ..MADE
        },
        Kind::GreyAngler => &Spec {
            mesh: "ga_body",
            scale: 1.0,
            radius: 0.3,
            ..MADE
        },
        Kind::Strandling => &Spec {
            mesh: "sl_chest",
            scale: 1.0,
            radius: 0.36,
            ..MADE
        },
        Kind::Tidewife => &Spec {
            mesh: "tw_skirt",
            scale: 1.0,
            radius: 1.1,
            ..MADE
        },
        Kind::Osk => &Spec {
            mesh: "osk",
            scale: 0.97,
            idle: "Idle_Torch",
            walk: "Walk_Formal",
            run: "Walk_Formal",
            stride: (1.2, 1.2),
            run_from: 99.0,
            weapon: Some(("osk_staff", 0.5, 1.0)),
            radius: 0.3,
            eye: [0.0; 3],
            posture: &[(Chest, [4.0, 0.0, 0.0]), (Head, [-30.0, 0.0, 4.0])],
        },
        Kind::Tamsin => &Spec {
            mesh: "tamsin",
            scale: 1.05,
            idle: "Idle_FoldArms",
            walk: "Walk",
            run: "Jog_Fwd",
            stride: (1.45, 5.2),
            run_from: 3.0,
            weapon: None,
            radius: 0.3,
            eye: [0.0; 3],
            posture: &[(Head, [-26.0, 0.0, 0.0])],
        },
        Kind::Drover => &Spec {
            mesh: "dv_body",
            scale: 1.0,
            radius: 0.45,
            ..MADE
        },
        Kind::StrawBeast => &Spec {
            mesh: "sb_body",
            scale: 1.0,
            radius: 0.75,
            ..MADE
        },
        Kind::RibbonCow => &Spec {
            mesh: "rc_body",
            scale: 1.0,
            radius: 0.75,
            ..MADE
        },
        Kind::Windfall => &Spec {
            mesh: "wf_apple",
            scale: 1.0,
            radius: 0.35,
            ..MADE
        },
        Kind::Toper | Kind::ToperHome => &Spec {
            mesh: "tp_body",
            scale: 1.08,
            radius: 0.60,
            ..MADE
        },
        Kind::Reeve => &Spec {
            mesh: "rv_coat",
            scale: 0.92,
            radius: 0.70,
            ..MADE
        },
        Kind::MotherRook => &Spec {
            mesh: "mr_body",
            scale: 1.15,
            radius: 1.20,
            ..MADE
        },
        Kind::NestRoot => &Spec {
            mesh: "nr_root",
            scale: 1.0,
            radius: 0.60,
            ..MADE
        },
        Kind::RookwifeOld => &Spec {
            mesh: "rw_body",
            scale: 1.0,
            radius: 0.45,
            ..MADE
        },
        Kind::Hungry(v) => {
            const fn one(mesh: &'static str, scale: f32) -> Spec {
                Spec {
                    mesh,
                    scale,
                    idle: "Idle_FoldArms",
                    walk: "Walk_Formal",
                    run: "Walk_Formal",
                    stride: (1.1, 1.1),
                    radius: 0.26,
                    posture: &[(Chest, [9.0, 0.0, 0.0]), (Head, [-20.0, 0.0, 6.0])],
                    ..MADE
                }
            }
            static FOUR: [Spec; 4] = [
                one("hungry_a", 1.04),
                one("hungry_b", 0.94),
                one("hungry_c", 0.99),
                one("hungry_d", 0.90),
            ];
            &FOUR[usize::from(v.min(3))]
        }
        Kind::Weathercock => &Spec {
            mesh: "wc_body",
            scale: 1.0,
            radius: 0.40,
            ..MADE
        },
        Kind::Jory => &Spec {
            mesh: "jory",
            scale: 0.76,
            idle: "Idle",
            walk: "Walk",
            run: "Jog_Fwd",
            stride: (1.15, 3.8),
            run_from: 2.6,
            weapon: None,
            radius: 0.24,
            eye: [0.0; 3],
            posture: &[(Head, [-22.0, 0.0, 5.0])],
        },
        Kind::MumPell => &Spec {
            mesh: "mum_pell",
            scale: 1.0,
            idle: "Idle",
            walk: "Walk",
            run: "Jog_Fwd",
            stride: (1.35, 5.0),
            run_from: 3.0,
            weapon: None,
            radius: 0.28,
            eye: [0.0; 3],
            posture: &[(Head, [-22.0, 0.0, -3.0])],
        },
        Kind::DadPell => &Spec {
            mesh: "dad_pell",
            scale: 1.07,
            idle: "Idle",
            walk: "Walk",
            run: "Jog_Fwd",
            stride: (1.35, 5.0),
            run_from: 3.0,
            weapon: None,
            radius: 0.33,
            eye: [0.0; 3],
            posture: &[(Chest, [4.0, 0.0, 0.0]), (Head, [-24.0, 0.0, 3.0])],
        },
        Kind::FarmerDead => &Spec {
            mesh: "farmer_dead",
            scale: 1.02,
            idle: "Idle_FoldArms",
            walk: "Walk",
            run: "Jog_Fwd",
            stride: (1.35, 5.0),
            run_from: 3.0,
            weapon: None,
            radius: 0.27,
            eye: [0.0; 3],
            posture: &[(Chest, [10.0, 0.0, 0.0]), (Head, [-18.0, 0.0, 5.0])],
        },
        Kind::NineRooks => &Spec {
            mesh: "rook_one",
            scale: 1.0,
            radius: 0.5,
            ..MADE
        },
        Kind::Villager(0) => &Spec {
            mesh: "villager_a",
            scale: 0.90,
            idle: "Idle_FoldArms",
            walk: "Walk_Formal",
            run: "Walk_Formal",
            stride: (0.95, 0.95),
            run_from: 99.0,
            weapon: None,
            radius: 0.28,
            eye: [0.0; 3],
            posture: &[(Chest, [14.0, 0.0, 0.0]), (Head, [-34.0, 0.0, 4.0])],
        },
        Kind::Villager(1) => &Spec {
            mesh: "villager_b",
            scale: 1.04,
            idle: "Idle",
            walk: "Walk",
            run: "Jog_Fwd",
            stride: (1.35, 5.0),
            run_from: 3.0,
            weapon: None,
            radius: 0.32,
            eye: [0.0; 3],
            posture: &[(Head, [-22.0, 0.0, 0.0])],
        },
        Kind::Villager(_) => &Spec {
            mesh: "villager_c",
            scale: 0.97,
            idle: "Idle",
            walk: "Walk",
            run: "Jog_Fwd",
            stride: (1.3, 5.0),
            run_from: 3.0,
            weapon: None,
            radius: 0.28,
            eye: [0.0; 3],
            posture: &[(Head, [-22.0, 6.0, -5.0])],
        },
        Kind::Novice => &Spec {
            mesh: "nv_body",
            scale: 0.95,
            radius: 0.24,
            ..MADE
        },
        Kind::Delver => &Spec {
            mesh: "dl_body",
            scale: 1.05,
            radius: 0.50,
            ..MADE
        },
        Kind::OpenGrave => &Spec {
            mesh: "og_pit",
            scale: 1.0,
            radius: 0.90,
            ..MADE
        },
        Kind::Scrivener => &Spec {
            mesh: "sc_body",
            scale: 1.0,
            radius: 0.30,
            ..MADE
        },
        Kind::Thurifer => &Spec {
            mesh: "th_body",
            scale: 1.08,
            radius: 0.50,
            ..MADE
        },
        Kind::Chorister => &Spec {
            mesh: "cs_body",
            scale: 0.98,
            radius: 0.30,
            ..MADE
        },
        Kind::TheHeap => &Spec {
            mesh: "hp_core",
            scale: 1.15,
            radius: 0.95,
            ..MADE
        },
        Kind::Choirmaster => &Spec {
            mesh: "mr_lectern",
            scale: 1.12,
            radius: 0.50,
            ..MADE
        },
        Kind::Candle => &Spec {
            mesh: "cd_stub",
            scale: 1.0,
            radius: 0.20,
            ..MADE
        },
        Kind::Maud => &Spec {
            mesh: "maud",
            scale: 0.93,
            idle: "Idle_Torch",
            walk: "Walk",
            run: "Jog_Fwd",
            stride: (1.2, 4.6),
            run_from: 3.0,
            weapon: Some(("maud_hand", 0.05, 0.3)),
            radius: 0.3,
            eye: [0.0; 3],
            posture: &[(Head, [-26.0, 0.0, -4.0])],
        },
        Kind::GreyCloak => &Spec {
            mesh: "grey_cloak",
            scale: 1.14,
            idle: "Idle",
            walk: "Walk_Formal",
            run: "Walk_Formal",
            stride: (1.4, 1.4),
            run_from: 99.0,
            weapon: Some(("grey_lamp", 0.1, 0.4)),
            radius: 0.3,
            eye: [0.0; 3],
            posture: &[(Head, [-14.0, 0.0, 0.0])],
        },
        Kind::Wat => &Spec {
            mesh: "wat",
            scale: 1.12,
            idle: "Idle",
            walk: "Walk_Formal",
            run: "Walk_Formal",
            stride: (1.2, 1.2),
            run_from: 99.0,
            weapon: None,
            radius: 0.3,
            eye: [0.0; 3],
            posture: &[
                (Spine, [9.0, 0.0, 0.0]),
                (Chest, [13.0, 0.0, 0.0]),
                (Head, [-44.0, 0.0, 5.0]),
            ],
        },
        Kind::Ghost => &Spec {
            mesh: "ghost",
            scale: 1.0,
            idle: "Idle",
            walk: "Walk_Formal",
            run: "Walk_Formal",
            stride: (1.2, 1.2),
            run_from: 99.0,
            weapon: None,
            radius: 0.28,
            eye: [0.0; 3],
            posture: &[(Chest, [9.0, 0.0, 0.0]), (Head, [-34.0, 0.0, 4.0])],
        },
        Kind::DeadMonk => &Spec {
            mesh: "dead_monk",
            scale: 1.04,
            idle: "Idle",
            walk: "Walk_Formal",
            run: "Walk_Formal",
            stride: (1.2, 1.2),
            run_from: 99.0,
            weapon: None,
            radius: 0.34,
            eye: [0.0; 3],
            posture: &[(Head, [-30.0, 0.0, 0.0])],
        },
        Kind::NoviceFree(_) => &Spec {
            mesh: "nv_body",
            scale: 0.95,
            radius: 0.24,
            ..MADE
        },
        Kind::Scarecrow => &Spec {
            mesh: "scarecrow",
            scale: 1.0,
            radius: 0.3,
            ..MADE
        },
        Kind::SaltSaint => &Spec {
            mesh: "ss_body",
            scale: 1.0,
            radius: 0.50,
            ..MADE
        },
        Kind::Oarsman => &Spec {
            mesh: "om_body",
            scale: 1.06,
            radius: 0.40,
            ..MADE
        },
        Kind::Buoyman => &Spec {
            mesh: "bo_body",
            scale: 1.0,
            radius: 0.50,
            ..MADE
        },
        Kind::Wrackman => &Spec {
            mesh: "wm_heap",
            scale: 1.12,
            radius: 0.70,
            ..MADE
        },
        Kind::Harbourmaster => &Spec {
            mesh: "hm_coat",
            scale: 1.10,
            radius: 0.75,
            ..MADE
        },
        Kind::EelFather => &Spec {
            mesh: "ef_head",
            scale: 1.05,
            radius: 1.30,
            ..MADE
        },
        Kind::Lampman => &Spec {
            mesh: "lampman",
            scale: 0.90,
            idle: "Idle",
            walk: "Walk",
            run: "Walk",
            stride: (1.3, 1.3),
            run_from: 99.0,
            weapon: Some(("lamp_oil", 0.05, 0.3)),
            radius: 0.28,
            eye: [0.0; 3],
            posture: &[(Chest, [8.0, 0.0, 0.0]), (Head, [-26.0, 0.0, -4.0])],
        },
        Kind::Fenn => &Spec {
            mesh: "fenn",
            scale: 1.06,
            idle: "Idle",
            walk: "Walk",
            run: "Walk",
            stride: (1.3, 1.3),
            run_from: 99.0,
            weapon: None,
            radius: 0.28,
            eye: [0.0; 3],
            posture: &[(Head, [-14.0, 0.0, 0.0])],
        },
        Kind::FisherA => &Spec {
            mesh: "fisher_a",
            scale: 0.98,
            idle: "Idle",
            walk: "Walk",
            run: "Walk",
            stride: (1.3, 1.3),
            run_from: 99.0,
            weapon: None,
            radius: 0.32,
            eye: [0.0; 3],
            posture: &[(Chest, [7.0, 0.0, 0.0]), (Head, [-26.0, 0.0, 3.0])],
        },
        Kind::FisherB => &Spec {
            mesh: "fisher_b",
            scale: 1.0,
            idle: "Idle_FoldArms",
            walk: "Walk",
            run: "Walk",
            stride: (1.3, 1.3),
            run_from: 99.0,
            weapon: None,
            radius: 0.32,
            eye: [0.0; 3],
            posture: &[(Head, [-22.0, 0.0, -3.0])],
        },
        Kind::Ferryman => &Spec {
            mesh: "ferryman",
            scale: 1.10,
            idle: "Idle",
            walk: "Walk",
            run: "Walk",
            stride: (1.3, 1.3),
            run_from: 99.0,
            weapon: None,
            radius: 0.28,
            eye: [0.0; 3],
            posture: &[(Chest, [10.0, 0.0, 0.0]), (Head, [-24.0, 0.0, 4.0])],
        },
        Kind::Wrecker => &Spec {
            mesh: "wrecker",
            scale: 0.98,
            idle: "Idle",
            walk: "Walk",
            run: "Walk",
            stride: (1.3, 1.3),
            run_from: 99.0,
            weapon: Some(("lamp_oil", 0.05, 0.3)),
            radius: 0.34,
            eye: [0.0; 3],
            posture: &[(Head, [-20.0, 0.0, 8.0])],
        },
        Kind::Teacher => &Spec {
            mesh: "teacher",
            scale: 1.02,
            idle: "Idle_FoldArms",
            walk: "Walk",
            run: "Walk",
            stride: (1.3, 1.3),
            run_from: 99.0,
            weapon: None,
            radius: 0.26,
            eye: [0.0; 3],
            posture: &[(Head, [-14.0, 0.0, 0.0])],
        },
        Kind::SluiceKeeper => &Spec {
            mesh: "sluice_keeper",
            scale: 1.03,
            idle: "Idle_FoldArms",
            walk: "Walk",
            run: "Walk",
            stride: (1.3, 1.3),
            run_from: 99.0,
            weapon: None,
            radius: 0.34,
            eye: [0.0; 3],
            posture: &[(Chest, [6.0, 0.0, 0.0]), (Head, [-10.0, 0.0, 0.0])],
        },
        Kind::Mason => &Spec {
            mesh: "mason",
            scale: 1.02,
            idle: "Idle",
            walk: "Walk",
            run: "Walk",
            stride: (1.3, 1.3),
            run_from: 99.0,
            weapon: None,
            radius: 0.34,
            eye: [0.0; 3],
            posture: &[(Head, [-22.0, 0.0, 0.0])],
        },
        Kind::Sister => &Spec {
            mesh: "sister",
            scale: 1.0,
            idle: "Idle_FoldArms",
            walk: "Walk",
            run: "Walk",
            stride: (1.3, 1.3),
            run_from: 99.0,
            weapon: None,
            radius: 0.27,
            eye: [0.0; 3],
            posture: &[(Head, [-12.0, 0.0, 5.0])],
        },
        Kind::Children => &Spec {
            mesh: "child_a",
            scale: 1.0,
            radius: 0.5,
            ..MADE
        },
        Kind::Penny => &Spec {
            mesh: "pn_body",
            scale: 1.04,
            radius: 0.5,
            ..MADE
        },
        Kind::Dog => &Spec {
            mesh: "dg_body",
            scale: 1.3,
            radius: 0.2,
            ..MADE
        },
        Kind::OldHarrow => &Spec {
            mesh: "oh_body",
            scale: 1.0,
            radius: 0.95,
            ..MADE
        },
    }
}

/// How a body comes to rest on its back, on its face, on its side ...: angles in degrees about the axes of the lying body.
pub struct Fall {
    roll: f32,
    flip: f32,
    lift: f32,
    limbs: &'static [(Bone, [f32; 3])],
}
#[rustfmt::skip]
pub static FALLS: [Fall; 5] = {
    use Bone::*;
    [
        Fall { roll: 0.0, flip: 0.0, lift: 0.0, limbs: &[(Chest, [0., 16., 14.]), (Head, [0., 35., 0.]), (UpperL, [0., 95., 0.]), (LowerL, [0., 55., 0.]), (UpperR, [0., -48., 0.]), (LowerR, [0., 70., 0.]), (ThighL, [-62., 12., 0.]), (CalfL, [98., 0., 0.]), (ThighR, [0., -24., 0.]), (CalfR, [0., 28., 0.])] },
        Fall { roll: 180.0, flip: 0.0, lift: 0.13, limbs: &[(Chest, [0., -14., 0.]), (Head, [0., -28., 34.]), (UpperL, [0., 128., 0.]), (LowerL, [0., 48., 0.]), (UpperR, [0., -30., 0.]), (LowerR, [0., 34., 0.]), (ThighL, [0., 42., 0.]), (CalfL, [0., -78., 0.]), (ThighR, [0., -8., 0.]), (CalfR, [0., 14., 0.])] },
        Fall { roll: 96.0, flip: 0.0, lift: 0.15, limbs: &[(Chest, [34., 0., -26.]), (Head, [26., 0., 0.]), (UpperL, [-70., 0., 0.]), (LowerL, [-60., 0., 0.]), (UpperR, [-112., 0., 0.]), (LowerR, [-38., 0., 0.]), (ThighL, [-78., 0., 0.]), (CalfL, [84., 0., 0.]), (ThighR, [-34., 0., 0.]), (CalfR, [62., 0., 0.])] },
        Fall { roll: 180.0, flip: -360.0, lift: 0.13, limbs: &[(Chest, [0., 24., 0.]), (Head, [0., 20., -30.]), (UpperL, [0., 148., 0.]), (LowerL, [0., -34., 0.]), (UpperR, [0., -132., 0.]), (LowerR, [0., -52., 0.]), (ThighL, [0., 16., 0.]), (CalfL, [0., -12., 0.]), (ThighR, [0., -34., 0.]), (CalfR, [0., 82., 0.])] },
        Fall { roll: -62.0, flip: 0.0, lift: 0.09, limbs: &[(Chest, [0., -12., 58.]), (Head, [0., -30., 0.]), (UpperL, [0., 116., 0.]), (LowerL, [0., 30., 0.]), (UpperR, [0., -86., 0.]), (LowerR, [0., -62., 0.]), (ThighL, [-52., 0., 0.]), (CalfL, [86., 0., 0.]), (ThighR, [-14., 0., 0.]), (CalfR, [36., 0., 0.])] },
    ]
};

struct Flight {
    vy: f32,
    v: V3,
    spin: f32,
    t: f32,
    dur: f32,
    bounces: u8,
    fall: &'static Fall,
}

/// Another skinned piece of the same body: hood, gloves, boots.
struct Skin {
    node: Gd<MeshInstance3D>,
    through: Option<Gd<MeshInstance3D>>,
}

struct Held {
    node: Gd<MeshInstance3D>,
    bone: Bone,
    xf: Transform3D,
    /// carried upright before the body: only the place follows the bone
    upright: bool,
    through: Option<Gd<MeshInstance3D>>,
}

pub enum Event {
    Cue(Cue),
    Step(V3, bool),
    /// a thrown body hits the floor; force 0..1
    Fell(f32),
}

pub struct Figure {
    pub kind: Kind,
    pub pose: Pose,
    pub act: Option<(Act, f32, f32)>,
    /// the body is no longer the game's: it lies, falls or burns up
    pub dead: bool,
    /// 0..1 eaten away; negative rate = green fire
    pub fade: Option<(f32, f32)>,
    pub freeze: f32,
    pub shown: Transform3D,
    pub gs: [Transform3D; BONES],
    pub ghost: bool,
    pub visible: bool,
    /// the wheel's second phase; a creature of Rowanfall that burns
    pub lit: bool,
    /// Tatterjack among the scarecrows
    pub posed: bool,
    /// whoever carries this one on their back; `View` puts the two together
    pub rides: Option<super::Id>,
    /// somebody hangs on its back: both arms are behind it, the weapon is put away
    pub bears: bool,
    /// says something just now: the hands join in
    pub talking: bool,
    /// how far the face of whoever speaks is lifted
    lifts: f32,
    chat: f32,
    burdened: bool,
    /// Drinks: seconds since, and for how long.
    sips: (f32, f32),
    /// the old woman of the orchards: 1 = sits in her tree, 0 = stands before it
    perch: f32,
    /// Mother Rook: one of her roots still holds (`View` sees to it)
    pub aloft: bool,
    /// the Reeve: how full his scales are, 0 to 5
    pub scales: usize,
    pub had: usize,
    /// rooks that sit on their mistress
    pub flock: usize,
    /// Thurifer: where his censer is in the world just now; none: it hangs still
    pub swing: Option<V3>,
    /// the Heap: how many arms it has, 0 to 6
    pub arms: usize,
    beast: Option<Beast>,
    age: f32,
    /// metres under water, and how deep the water is there
    sunk: f32,
    pub wet: f32,
    /// the other end of her net
    pub net: Option<V3>,
    /// what comes out of the water when a reflection answers
    risen: Option<Gd<MeshInstance3D>>,
    /// the wheel rolls on its own: from the moment it leaves the hands until `Act::WheelCatch`
    pub away: bool,
    pub name: String,
    pub health: f32,
    spec: &'static Spec,
    assets: Rc<Assets>,
    skeleton: Rid,
    ghost_skeleton: Option<Rid>,
    body: Gd<MeshInstance3D>,
    held: Vec<Held>,
    skins: Vec<Skin>,
    wheel: Option<Gd<MeshInstance3D>>,
    cape: Option<Cape>,
    /// second drawing of the local warden: a flat shape through whoever stands in front
    through: Option<Gd<MeshInstance3D>>,
    flight: Option<Flight>,
    /// where the picture is, while the game's position runs ahead during a hit-stop
    show_pos: V3,
    lag: V3,
    facing: f32,
    flash: f32,
    white: bool,
    flash_on: f32,
    veiled: bool,
    tucked: bool,
    tick: i64,
    sub: usize,
    loco: u8,
    gait: f32,
    held_root: Transform3D,
    held_pos: V3,
    held_yaw: f32,
    acc: f32,
}

struct Cape {
    node: Gd<MeshInstance3D>,
    through: Option<Gd<MeshInstance3D>>,
    mesh: Gd<ArrayMesh>,
    cloth: Cloth,
    uv: PackedVector2Array,
    index: PackedInt32Array,
}

/// blade along +y, edge along +z, origin in the middle of the grip -> right hand
fn grip() -> Transform3D {
    Transform3D::from_cols(
        V3::new(-1.0, 0.0, 0.0),
        V3::new(0.0, 0.342, 0.940),
        V3::new(0.0, 0.940, -0.342),
        V3::new(-0.035, 0.1, 0.0),
    )
}

/// something held upright, so far before the wrist
fn in_hand(before: f32) -> Transform3D {
    Transform3D::new(Basis::IDENTITY, V3::new(0.0, 0.02, before))
}

impl Figure {
    pub fn new(assets: &Rc<Assets>, kind: Kind, sub: usize, parent: &mut Gd<Node3D>) -> Self {
        let spec = spec(kind);
        let cls = match kind {
            Kind::Warden(_) => 1.0,
            Kind::Wheelbearer | Kind::OldHarrow | Kind::Tidewife => 2.0,
            Kind::Twin(_) => 14.0,
            _ => 3.0,
        };
        let lib = &assets.lib;
        let mut pose = Pose::new(lib, spec.idle, spec.scale);
        pose.offsets = posture(spec);
        let beast = Beast::new(kind, (sub as f32 * 0.618).fract());
        let first = beast.as_ref().map_or(spec.mesh, |b| b.parts[0]);
        let mut body = assets.named(first, cls, sub);
        body.set_custom_aabb(Aabb::new(V3::splat(-4.0), V3::splat(8.0)));
        parent.add_child(&body);
        let mut rs = RenderingServer::singleton();
        let skeleton = rs.skeleton_create();
        rs.skeleton_allocate_data(skeleton, BONES as i32);
        if beast.is_none() {
            rs.instance_attach_skeleton(body.get_instance(), skeleton);
        }
        let mut held = Vec::new();
        let mut hold = |name: &str, bone: Bone, xf: Transform3D| {
            let node = assets.named(name, cls, sub);
            parent.add_child(&node);
            held.push(Held {
                node,
                bone,
                xf,
                upright: matches!(
                    name,
                    "lid" | "basket_arm" | "wat_light" | "ghost_fan" | "monk_quill"
                ),
                through: None,
            });
        };
        for p in beast.iter().flat_map(|b| &b.parts[1..]) {
            hold(p, Bone::Root, Transform3D::IDENTITY);
        }
        if let Some((w, _, _)) = spec.weapon {
            // a warden shows the flat of the blade at a slant: seen on edge every blade would be the same line
            let slant = if kind.outfit().is_some() { 42.0 } else { 0.0 };
            let roll = Basis::from_axis_angle(V3::UP, slant * DEG);
            hold(w, Bone::HandR, grip() * Transform3D::new(roll, V3::ZERO));
        }
        match kind {
            Kind::Warden(_) | Kind::Twin(_) => {
                pose.grip = Some(grip() * V3::new(0.0, -0.18, 0.0));
                pose.grip_axis = grip().basis.col_b();
                if matches!(kind, Kind::Warden(_)) {
                    hold("bowl", Bone::Hips, Transform3D::IDENTITY);
                    hold("bowl_full", Bone::Hips, Transform3D::IDENTITY);
                    hold("flask", Bone::HandL, sip::grip());
                }
            }
            Kind::Pallbearer => {
                let b = Basis::from_euler(EulerOrder::YXZ, V3::new(-6.0, 22.0, -5.0) * DEG);
                hold(
                    "lid",
                    Bone::HandL,
                    Transform3D::new(b, V3::new(-0.10, -0.02, 0.10)),
                );
            }
            Kind::Jory => hold("ladle", Bone::HandL, grip()),
            Kind::Wat => hold("wat_light", Bone::HandR, in_hand(0.06)),
            Kind::Ghost => {
                // (Half turned, so that one sees it from before and from beside.)
                let b = Basis::from_axis_angle(V3::UP, 42.0 * DEG);
                let at = V3::new(0.0, 0.02, 0.05);
                hold("ghost_fan", Bone::HandL, Transform3D::new(b, at));
            }
            Kind::DeadMonk => {
                // (It stands off to the side: one should see his face.)
                let b = Basis::from_euler(EulerOrder::YXZ, V3::new(0.0, -35.0, 38.0) * DEG);
                let at = V3::new(-0.05, 0.03, 0.05);
                hold("monk_quill", Bone::HandR, Transform3D::new(b, at));
            }
            Kind::FarmerDead => hold(
                "farmer_hat",
                Bone::HandR,
                Transform3D::new(Basis::IDENTITY, V3::new(0.10, -0.24, 0.06)),
            ),
            Kind::Villager(2) => {
                let at = V3::new(0.0, 0.03, 0.0);
                hold(
                    "basket_arm",
                    Bone::HandL,
                    Transform3D::new(Basis::IDENTITY, at),
                );
            }
            _ => {}
        }
        let wheel = (kind == Kind::Wheelbearer).then(|| {
            pose.wheel = Some(WheelPose::default());
            let n = assets.named("wheel", cls, sub + 1);
            parent.add_child(&n);
            n
        });
        let cape = kind
            .outfit()
            .map(|o| Cape::new(assets, &pose, o.body, cls, sub, parent));
        let mut f = Self {
            kind,
            pose,
            act: None,
            dead: false,
            fade: None,
            freeze: 0.0,
            shown: Transform3D::IDENTITY,
            gs: lib.rest_g,
            ghost: false,
            visible: true,
            lit: false,
            posed: false,
            rides: None,
            bears: false,
            burdened: false,
            sips: (1.0, 0.0),
            perch: if matches!(kind, Kind::MotherRook | Kind::Buoyman | Kind::EelFather) {
                1.0
            } else {
                0.0
            },
            scales: 0,
            had: 0,
            aloft: false,
            flock: ROOKS,
            talking: false,
            lifts: 0.0,
            chat: 0.0,
            swing: None,
            arms: 2,
            // (a root comes up when it comes, not a while ago)
            age: if kind == Kind::NestRoot {
                0.0
            } else {
                (sub as f32 * 0.77) % 5.0
            },
            beast,
            sunk: 0.0,
            wet: 0.0,
            net: None,
            risen: None,
            away: false,
            name: String::new(),
            health: 1.0,
            spec,
            assets: assets.clone(),
            skeleton,
            ghost_skeleton: None,
            body,
            held,
            skins: Vec::new(),
            wheel,
            cape,
            through: None,
            flight: None,
            show_pos: V3::ZERO,
            lag: V3::ZERO,
            facing: 0.0,
            flash: 0.0,
            white: false,
            flash_on: 0.0,
            veiled: false,
            tucked: false,
            tick: -1,
            sub,
            loco: 0,
            gait: 0.0,
            held_root: Transform3D::IDENTITY,
            held_pos: V3::ZERO,
            held_yaw: 0.0,
            acc: 0.0,
        };
        if let Some(o) = kind.outfit() {
            for _ in 0..3 {
                let mut node = assets.named("wear_hood_0", cls, sub);
                node.set_custom_aabb(Aabb::new(V3::splat(-4.0), V3::splat(8.0)));
                parent.add_child(&node);
                f.skins.push(Skin {
                    node,
                    through: None,
                });
            }
            f.dress(o);
        }
        if kind == Kind::Ghost {
            for (name, gone) in stays::FADES {
                let mut node = assets.named(name, cls, sub);
                node.set_custom_aabb(Aabb::new(V3::splat(-4.0), V3::splat(8.0)));
                param(&mut node, "thin", gone);
                parent.add_child(&node);
                rs.instance_attach_skeleton(node.get_instance(), skeleton);
                f.skins.push(Skin {
                    node,
                    through: None,
                });
            }
            f.each(|m| m.set_cast_shadows_setting(ShadowCastingSetting::OFF));
        }
        if kind.is_reflection() {
            // hangs upside down in the wet floor: a picture, no body
            let mut arm = assets.named("glass_arm", 3.0, sub);
            arm.set_visible(false);
            parent.add_child(&arm);
            f.risen = Some(arm);
            f.each(|m| m.set_cast_shadows_setting(ShadowCastingSetting::OFF));
            if let Some(c) = &mut f.cape {
                c.node.set_cast_shadows_setting(ShadowCastingSetting::OFF);
            }
        }
        // crowds do not march in step
        let from = (sub as f32 * 0.37) % 1.0;
        let idle = lib.find(spec.idle);
        f.pose.play(idle, 0.0, 1.0, from * lib.clips[idle].length);
        f
    }

    /// Put on other things. The figure goes on with what it is doing.
    pub fn dress(&mut self, o: Outfit) {
        self.kind = match self.kind {
            Kind::Warden(_) => Kind::Warden(o),
            Kind::Twin(_) => Kind::Twin(o),
            _ => return,
        };
        if !std::ptr::eq(self.spec, spec(self.kind)) {
            // another body stands otherwise
            self.spec = spec(self.kind);
            self.pose.offsets = posture(self.spec);
            self.pose.hips_offset = V3::ZERO;
            self.loco = 255;
            if let Some(c) = &mut self.cape {
                c.cloth = Cloth::new(&self.assets.lib, &self.pose, o.body);
            }
        }
        let a = self.assets.clone();
        let r = a.ramp;
        let cloak = [-1.0, f32::from(r.gold), f32::from(r.ice), f32::from(r.bone)]
            [usize::from(o.cloak & 3)];
        // a ramp, and in the fraction how much lighter or darker
        let tone = |ramp: u8, by: f32| f32::from(ramp) + (by + 4.0) / 8.0;
        let hair = [
            tone(r.leather, 0.8),
            tone(r.char, -0.5),
            tone(r.leafred, -0.6),
            tone(r.wicker, -0.4),
            tone(r.straw, 0.0),
            tone(r.bone, 0.4),
        ][usize::from(o.hair.min(5))];
        let skin = [
            tone(r.skin, 0.9),
            tone(r.skin, 0.0),
            tone(r.skin, -1.1),
            tone(r.skind, 0.7),
            tone(r.skind, -0.6),
        ][usize::from(o.skin.min(4))];
        // worn, kept, hallowed, brimming (it glows like what is in the bowl), relic (like embers)
        let trim = |rarity: u8| {
            f32::from([r.bronze, r.steel, r.gold, r.soul, r.ember][usize::from(rarity.min(4))])
        };
        let mut rs = RenderingServer::singleton();
        let mut put = |n: &mut Gd<MeshInstance3D>, mesh: &str, rarity: u8, bones: Option<Rid>| {
            n.set_mesh(&a.mesh(mesh));
            param(n, "cloak", cloak);
            param(n, "hair", hair);
            param(n, "skin", skin);
            param(n, "trim", trim(rarity));
            if let Some(b) = bones {
                // the engine drops the bones together with the old mesh
                rs.instance_attach_skeleton(n.get_instance(), Rid::Invalid);
                rs.instance_attach_skeleton(n.get_instance(), b);
            }
        };
        if let Some(n) = &mut self.risen {
            param(n, "cloak", cloak);
        }
        let (own, ghost) = (Some(self.skeleton), self.ghost_skeleton);
        let mut nodes = vec![(&mut self.body, &mut self.through)];
        nodes.extend(self.skins.iter_mut().map(|s| (&mut s.node, &mut s.through)));
        for ((n, g), (mesh, rarity)) in nodes.into_iter().zip(o.body_meshes()) {
            put(n, &mesh, rarity, own);
            if let Some(g) = g {
                put(g, &mesh, rarity, ghost);
            }
        }
        if let Some(h) = self.held.first_mut() {
            put(&mut h.node, &o.weapon_mesh(), o.wear[0].rarity, None);
            if let Some(g) = &mut h.through {
                put(g, &o.weapon_mesh(), o.wear[0].rarity, None);
            }
        }
        if let Some(c) = &mut self.cape {
            param(&mut c.node, "cloak", cloak);
            if let Some(g) = &mut c.through {
                param(g, "cloak", cloak);
            }
        }
        self.tick = -1;
    }
    /// How far cuts are drawn, 1 = as made.
    pub fn sweep(&self) -> f32 {
        match self.kind {
            Kind::Warden(o) | Kind::Twin(o) => o.sweep(),
            _ => 1.0,
        }
    }

    pub fn free(mut self) {
        self.each(|m| m.queue_free());
        if let Some(mut a) = self.risen.take() {
            a.queue_free();
        }
        for mut g in self
            .through
            .take()
            .into_iter()
            .chain(self.cape.as_mut().and_then(|c| c.through.take()))
            .chain(self.held.iter_mut().filter_map(|h| h.through.take()))
            .chain(self.skins.iter_mut().filter_map(|h| h.through.take()))
        {
            g.queue_free();
        }
        RenderingServer::singleton().free_rid(self.skeleton);
        if let Some(g) = self.ghost_skeleton {
            RenderingServer::singleton().free_rid(g);
        }
    }

    fn each(&mut self, mut f: impl FnMut(&mut Gd<MeshInstance3D>)) {
        f(&mut self.body);
        self.held.iter_mut().for_each(|h| f(&mut h.node));
        self.skins.iter_mut().for_each(|h| f(&mut h.node));
        if let Some(w) = &mut self.wheel {
            f(w);
        }
        if let Some(c) = &mut self.cape {
            f(&mut c.node);
        }
    }
    pub fn set(&mut self, name: &str, v: f32) {
        self.each(|m| param(m, name, v));
    }
    /// Half-drawn where it covers the local warden.
    pub fn veil(&mut self, on: bool) {
        if on != self.veiled {
            self.veiled = on;
            self.set("veil", f32::from(u8::from(on)));
        }
    }
    /// Out of the picture for a while, though they are there: somebody looks at themselves in the bag.
    pub fn tuck(&mut self, on: bool) {
        if on != self.tucked {
            self.tucked = on;
            let seen = self.visible && !on;
            self.each(|m| m.set_visible(seen));
        }
    }
    pub fn show(&mut self, on: bool) {
        self.visible = on;
        self.each(|m| m.set_visible(on));
        if let Some(a) = &mut self.risen {
            a.set_visible(false);
        }
        for g in self
            .through
            .iter_mut()
            .chain(self.cape.as_mut().and_then(|c| c.through.as_mut()))
            .chain(self.held.iter_mut().filter_map(|h| h.through.as_mut()))
            .chain(self.skins.iter_mut().filter_map(|h| h.through.as_mut()))
        {
            g.set_visible(on);
        }
        self.tick = -1;
    }
    /// Make this the local warden: his shape shows through everybody who stands in front of him.
    pub fn mark_local(&mut self, parent: &mut Gd<Node3D>) {
        self.set("sub", 126.0);
        let ghost = |m: &Gd<MeshInstance3D>, parent: &mut Gd<Node3D>| {
            let mut g = MeshInstance3D::new_alloc();
            if let Some(mesh) = m.get_mesh() {
                g.set_mesh(&mesh);
            }
            if let Some(mat) = m.get_material_override() {
                g.set_material_override(&mat);
            }
            for k in ["cls", "cloak", "trim", "hair", "skin"] {
                let v = m.get_instance_shader_parameter(k);
                if !v.is_nil() {
                    g.set_instance_shader_parameter(k, &v);
                }
            }
            param(&mut g, "flag", 0.0);
            g.set_custom_aabb(m.get_custom_aabb());
            g.set_cast_shadows_setting(ShadowCastingSetting::OFF);
            param(&mut g, "sub", 127.0);
            param(&mut g, "through", 1.0);
            parent.add_child(&g);
            g
        };
        let g = ghost(&self.body, parent);
        let mut rs = RenderingServer::singleton();
        let sk = rs.skeleton_create();
        rs.skeleton_allocate_data(sk, BONES as i32);
        rs.instance_attach_skeleton(g.get_instance(), sk);
        self.ghost_skeleton = Some(sk);
        self.tick = -1;
        self.through = Some(g);
        for s in &mut self.skins {
            let g = ghost(&s.node, parent);
            rs.instance_attach_skeleton(g.get_instance(), sk);
            s.through = Some(g);
        }
        for h in &mut self.held {
            h.through = Some(ghost(&h.node, parent));
        }
        if let Some(c) = &mut self.cape {
            c.through = Some(ghost(&c.node, parent));
        }
    }
    pub fn sub(&self) -> usize {
        self.sub
    }
    /// The skinned meshes that make up the body.
    pub fn mesh_names(&self) -> Vec<String> {
        match self.kind {
            Kind::Warden(o) | Kind::Twin(o) => o.body_meshes().map(|m| m.0).to_vec(),
            _ => vec![self.spec.mesh.into()],
        }
    }
    pub fn radius(&self) -> f32 {
        self.spec.radius
    }
    pub fn scale(&self) -> f32 {
        self.spec.scale
    }

    pub fn play(&mut self, act: Act, rate: f32) {
        if act == Act::WheelCatch {
            self.away = false;
        }
        let m: &Move = moves::get(act);
        let lib = &self.assets.lib;
        self.pose.play_keys(lib.find(m.clip), m.keys, m.blend, rate);
        self.pose.overlay(Tracks::Fixed(m.over), rate);
        self.pose.grip_want = if m.two_hands { 1.0 } else { 0.0 };
        self.pose.foot_lock = if m.plant { 1.0 } else { 0.0 };
        self.act = Some((act, 0.0, rate));
        // the drawing changes with the order, not up to a twelfth of a second later
        self.tick = -1;
    }
    /// Go on with the running action at another speed, so that it keeps the time of the game.
    pub fn pace(&mut self, rate: f32) {
        if let Some((_, _, r)) = &mut self.act {
            *r = rate;
            self.pose.pace(rate);
        }
    }
    /// The wheel is on his back again, however it got there.
    pub fn wheel_home(&mut self) {
        self.away = false;
    }
    pub fn wheel_away(&self) -> bool {
        self.away
    }
    /// Cut an action short (a dodge out of a swing, a stagger).
    pub fn stop(&mut self) {
        self.act = None;
        self.loco = 255;
        self.pose.clear_overlay();
        self.pose.grip_want = 1.0;
        self.pose.foot_lock = 1.0;
    }
    /// Struck: `white` for one drawing, else only a shade lighter.
    pub fn flash(&mut self, white: bool) {
        self.flash = 0.06;
        self.white = white;
    }

    /// Thrown through the air by a blow; the body is on its own from here.
    pub fn throw(
        &mut self,
        dir: V3,
        speed: f32,
        up: f32,
        spin: f32,
        style: usize,
        rnd: &mut impl FnMut(f32, f32) -> f32,
    ) {
        const G: f32 = 17.0;
        let dur = 2.0 * up / G;
        let fall = &FALLS[style % FALLS.len()];
        self.act = None;
        self.dead = true;
        self.pose.foot_ik = false;
        self.pose.grip_want = 0.0;
        self.pose.look = None;
        self.pose.yaw = (-dir.x).atan2(-dir.z);
        let knock = self.assets.lib.find("Hit_Knockback");
        let keys = vec![
            (0.0, 0.0),
            (dur * 0.35, 0.135),
            (dur, 0.225),
            (dur + 0.09, 0.40),
            (dur + 0.5, 0.83),
        ];
        self.pose.play_keys(knock, keys, 0.05, 1.0);
        use super::pose::{Ch, E};
        let limbs = fall
            .limbs
            .iter()
            .map(|(b, v)| {
                let k = rnd(0.85, 1.15);
                let v = V3::new(v[0] * k, v[1] * k + rnd(-7.0, 7.0), v[2] * k);
                let mut fling = V3::new(0.0, v.y * 0.7, 0.0);
                match b {
                    Bone::UpperL | Bone::UpperR => fling.x -= 46.0,
                    Bone::ThighL => fling.x -= 20.0,
                    _ => {}
                }
                let a = |v: V3| [v.x, v.y, v.z];
                let keys = vec![
                    (0.0, [0.0; 3], E::Io),
                    (dur * 0.45, a(fling), E::Out),
                    (dur * 0.95, a(fling.lerp(v, 0.4)), E::Io),
                    (dur + 0.07, a(v * 1.12), E::Out),
                    (dur + 0.24, a(v * 0.94), E::Io),
                    (dur + 0.42, a(v), E::Io),
                ];
                (Ch::Rot(*b), keys)
            })
            .collect();
        self.pose.overlay(Tracks::Made(limbs), 1.0);
        self.flight = Some(Flight {
            vy: up,
            v: dir * speed,
            spin,
            t: 0.0,
            dur,
            bounces: 0,
            fall,
        });
        self.pose.air = 0.001;
        self.tick = -1;
        self.set("lift", -0.9);
    }
    pub fn flying(&self) -> bool {
        self.flight.is_some()
    }

    fn fly(&mut self, dt: f32, out: &mut Vec<Event>) {
        let Some(f) = &mut self.flight else { return };
        let p = &mut self.pose;
        f.vy -= 17.0 * dt;
        p.air += f.vy * dt;
        f.t += dt;
        p.pos += f.v * dt;
        if p.air <= 0.001 {
            f.v *= (-7.0 * dt).exp();
        }
        let u = (f.t / f.dur).clamp(0.0, 1.0);
        let ur = (f.t / (f.dur + 0.10)).clamp(0.0, 1.0);
        let ur = ur * ur * (3.0 - 2.0 * ur);
        if f.bounces == 0 {
            p.tilt = V3::new(
                f.fall.flip * DEG * u - 0.35 * (u * PI).sin(),
                f.spin * u,
                0.0,
            );
        } else {
            p.tilt.x = 0.0;
        }
        p.tilt.z = f.fall.roll * DEG * ur;
        p.lift = f.fall.lift * ur;
        if p.air <= 0.0 && f.vy < 0.0 {
            p.air = 0.0;
            f.bounces += 1;
            out.push(Event::Fell((-f.vy / 8.0).clamp(0.1, 1.0)));
            if f.bounces == 1 {
                p.yaw += p.tilt.y;
                p.tilt = V3::new(0.0, 0.0, p.tilt.z);
            }
            if f.bounces >= 2 || -f.vy < 1.5 {
                f.vy = 0.0;
                if f.t > f.dur + 0.10 || f.bounces >= 2 {
                    p.tilt.z = f.fall.roll * DEG;
                    p.lift = f.fall.lift;
                    self.flight = None;
                }
            } else {
                f.vy = -f.vy * 0.28;
                f.v *= 0.55;
            }
        }
    }

    /// Chooses standing, walking or running from the speed the figure really has.
    /// Stands upright for a mirror, or as in a fight again.
    pub fn upright(&mut self, on: bool) {
        const MIRROR: u8 = 9;
        if on && self.loco != MIRROR {
            let i = self.assets.lib.find("Idle");
            self.act = None;
            self.pose.play(i, 0.22, 1.0, 0.0);
            self.pose.set_speed(1.0);
            self.loco = MIRROR;
        } else if !on && self.loco == MIRROR {
            self.loco = 255;
        }
    }
    /// Jory waves, wipes both hands on an apron that is too big, or sits (`posed`) on a gate and swings both legs. The basket keeps
    /// an arm bent.
    fn gestures(&mut self, still: bool) {
        let t = self.age + self.sub as f32 * 2.7;
        let mut add = |b: Bone, x: f32, y: f32, z: f32| {
            self.pose.offsets.push((b, V3::new(x, y, z) * DEG));
        };
        if self.kind == Kind::Villager(0) {
            // she sits on the lowest branch with her legs hanging down; climbs down backwards, a hand and a foot at a time
            let u = self.perch;
            // (off the ground nothing holds the feet)
            self.pose.foot_ik = u < 0.02;
            let sit = smooth(0.72, 1.0, u);
            let climb = smooth(0.0, 0.12, u) * (1.0 - sit);
            let up = 0.80 * smooth(0.08, 0.72, u);
            let back = -0.62 * smooth(0.0, 0.14, u) - 0.50 * sit;
            // (the tree stands to the north of her, however she is turned)
            let yaw = self.pose.yaw;
            self.pose.hips_offset =
                V3::new(-back * yaw.sin(), up, back * yaw.cos()) / self.spec.scale;
            let step = (u * 26.0).sin();
            let swing = (t * 1.7).sin();
            add(
                Bone::ThighL,
                -78.0 * sit - (34.0 + 30.0 * step) * climb,
                0.0,
                0.0,
            );
            add(
                Bone::ThighR,
                -84.0 * sit - (34.0 - 30.0 * step) * climb,
                0.0,
                0.0,
            );
            add(
                Bone::CalfL,
                (66.0 + 13.0 * swing) * sit + 40.0 * climb,
                0.0,
                0.0,
            );
            add(
                Bone::CalfR,
                (60.0 - 11.0 * swing) * sit + 40.0 * climb,
                0.0,
                0.0,
            );
            add(Bone::UpperL, -(96.0 - 26.0 * step) * climb, 0.0, 0.0);
            add(Bone::UpperR, -(96.0 + 26.0 * step) * climb, 0.0, 0.0);
            add(Bone::Head, 30.0 * sit, 0.0, 0.0);
            return;
        }
        if matches!(self.kind, Kind::Hungry(_)) {
            // both hands held out like a bowl; when something was put into them a bow, very low, and then they eat
            let ask = if self.posed {
                smooth(0.0, 1.0, self.perch)
            } else {
                0.0
            };
            let bow = if self.posed {
                0.0
            } else {
                (self.perch * PI).sin()
            };
            let eats = f32::from(u8::from(!self.posed && self.perch <= 0.0 && still));
            let bite = eats
                * (0.5 + 0.5 * (t * 2.6).sin())
                * f32::from(u8::from((t * 0.13).fract() < 0.7));
            let shy = 3.0 * (t * 1.1).sin() * ask;
            add(Bone::Hips, 24.0 * bow, 0.0, 0.0);
            add(Bone::Chest, 26.0 * bow + 6.0 * ask + shy, 0.0, 0.0);
            add(
                Bone::Head,
                16.0 * bow - 10.0 * ask + 14.0 * bite,
                0.0,
                4.0 * ask,
            );
            // (from folded arms to open hands, and from the hands to the mouth)
            for (up, low, q) in [
                (Bone::UpperL, Bone::LowerL, 1.0),
                (Bone::UpperR, Bone::LowerR, -1.0),
            ] {
                add(
                    up,
                    -14.0 * ask - 10.0 * eats - 14.0 * bite,
                    0.0,
                    q * 10.0 * ask,
                );
                add(
                    low,
                    26.0 * ask - 4.0 * eats - 26.0 * bite,
                    q * 46.0 * (ask + 0.6 * eats),
                    0.0,
                );
            }
            return;
        }
        // now and then: a hand over the eyes to see how far the light goes; a hand that looks for a hammer and finds a loop
        let now_and_then = |every: f32, long: f32| {
            let u = (t.rem_euclid(every) - 2.0) / long;
            if (0.0..1.0).contains(&u) && still && !self.talking {
                smooth(0.0, 0.2, u) * (1.0 - smooth(0.8, 1.0, u))
            } else {
                0.0
            }
        };
        if self.kind == Kind::MumPell {
            let k = now_and_then(12.0, 3.4);
            add(Bone::UpperR, -86.0 * k, 0.0, -16.0 * k);
            add(Bone::LowerR, -108.0 * k, 0.0, 34.0 * k);
            add(Bone::Chest, 0.0, 9.0 * k * (t * 0.9).sin(), 0.0);
            return;
        }
        if self.kind == Kind::DadPell {
            let k = now_and_then(9.0, 2.6);
            let feel = (t * 6.0).sin();
            add(Bone::UpperL, 14.0 * k, 0.0, 8.0 * k);
            add(Bone::LowerL, (-34.0 + 7.0 * feel) * k, 0.0, 0.0);
            add(Bone::Head, 22.0 * k, 26.0 * k, 0.0);
            return;
        }
        if self.kind == Kind::FarmerDead {
            // the hat goes round between his fingers; a small bow whenever he has said something
            let turn = 3.0 * (t * 1.7).sin();
            let bow = 14.0 * self.chat * (0.5 + 0.5 * (t * 1.9).sin()).powi(3);
            self.chat += (f32::from(u8::from(self.talking)) - self.chat) * 0.12;
            add(Bone::Chest, bow, 0.0, 0.0);
            add(Bone::Head, 0.6 * bow, 0.0, 0.0);
            add(Bone::LowerL, 24.0 + turn, 0.0, 0.0);
            add(Bone::LowerR, 24.0 - turn, 0.0, 0.0);
            return;
        }
        if self.kind != Kind::Jory {
            add(Bone::UpperL, -8.0, 0.0, 10.0);
            add(Bone::LowerL, -78.0, 0.0, 0.0);
            return;
        }
        // up, for a while, and down again
        let some = |every: f32, from: f32, long: f32| {
            let u = (t.rem_euclid(every) - from) / long;
            if (0.0..1.0).contains(&u) {
                (u * 5.0).min((1.0 - u) * 5.0).min(1.0)
            } else {
                0.0
            }
        };
        let on = f32::from(u8::from(still && !self.talking));
        let wave = on * some(13.0, 1.0, 2.2);
        let wipe = on * some(13.0, 7.0, 2.0);
        let (fast, rub) = ((t * 13.0).sin(), (t * 11.0).sin());
        add(Bone::UpperR, -150.0 * wave - 24.0 * wipe, 0.0, 0.0);
        add(
            Bone::LowerR,
            -30.0 * wave - (52.0 + 16.0 * rub) * wipe,
            0.0,
            26.0 * fast * wave,
        );
        add(Bone::UpperL, -24.0 * wipe, 0.0, 0.0);
        add(Bone::LowerL, -(52.0 - 16.0 * rub) * wipe, 0.0, 0.0);
        add(Bone::Head, 8.0 * wipe, 0.0, 7.0 * wave);
        if self.rides.is_some() != self.burdened {
            self.burdened = !self.burdened;
            let on = !self.burdened && self.visible;
            self.held.iter_mut().for_each(|h| h.node.set_visible(on));
        }
        if self.rides.is_some() {
            // both arms round a neck, knees at somebody's hips, the head on a shoulder
            self.pose.foot_ik = false;
            self.pose.offsets.truncate(self.spec.posture.len());
            for (b, x, y, z) in [
                (Bone::Hips, 12.0, 0.0, 0.0),
                (Bone::Chest, 10.0, 0.0, 0.0),
                (Bone::Head, 16.0, 0.0, 16.0),
                (Bone::UpperL, -78.0, 0.0, -14.0),
                (Bone::UpperR, -78.0, 0.0, 14.0),
                (Bone::LowerL, -34.0, 0.0, -30.0),
                (Bone::LowerR, -34.0, 0.0, 30.0),
                (Bone::ThighL, -74.0, 0.0, 24.0),
                (Bone::ThighR, -74.0, 0.0, -24.0),
                (Bone::CalfL, 72.0, 0.0, 0.0),
                (Bone::CalfR, 72.0, 0.0, 0.0),
            ] {
                let e = V3::new(x, y, z) * DEG;
                self.pose.offsets.push((b, e));
            }
            return;
        }
        let sit = self.posed && still;
        self.pose.foot_ik = !sit;
        self.pose.hips_offset = V3::new(0.0, if sit { 0.62 } else { 0.0 }, 0.0);
        if sit {
            for (thigh, calf, ph) in [
                (Bone::ThighL, Bone::CalfL, 0.0),
                (Bone::ThighR, Bone::CalfR, 2.6),
            ] {
                add(thigh, -80.0, 0.0, 0.0);
                add(calf, 62.0 + 18.0 * (t * 2.3 + ph).sin(), 0.0, 0.0);
            }
        }
    }
    fn locomotion(&mut self) {
        if self.beast.is_some() {
            return;
        }
        let lib = &self.assets.lib;
        let s = self.spec;
        let v = if self.rides.is_some() {
            0.0
        } else {
            self.pose.speed_now()
        };
        let fwd = V3::new(self.pose.yaw.sin(), 0.0, self.pose.yaw.cos());
        let back = self.pose.velocity().dot(fwd) < -0.3 * v;
        // (4: stands and talks)
        let want = match self.loco {
            _ if self.talking && v < 0.30 && s.weapon.is_none() && !self.kind.stays() => 4,
            4 => 0,
            0 | 255 if v > 0.30 => 1 + u8::from(v > s.run_from),
            1 if v < 0.16 => 0,
            1 if v > s.run_from * 1.05 => 2,
            2 if v < 0.16 => 0,
            2 if v < s.run_from * 0.85 => 1,
            255 => 0,
            x => x,
        };
        let (clip, stride) = match want {
            0 => (s.idle, 0.0),
            4 => ("Idle_Talking", 0.0),
            1 => (s.walk, s.stride.0),
            _ => (s.run, s.stride.1),
        };
        let speed = if stride > 0.0 {
            (v / (stride * s.scale)).clamp(0.35, 1.9)
        } else {
            1.0
        };
        if want != self.loco {
            let i = lib.find(clip);
            let still = matches!(want, 0 | 4);
            let from = if still {
                0.0
            } else {
                (self.sub as f32 * 0.29) % 1.0 * lib.clips[i].length
            };
            self.pose
                .play(i, if still { 0.22 } else { 0.14 }, speed, from);
            self.loco = want;
        }
        self.pose.set_speed(if back { -speed } else { speed });
        if self.kind.outfit().is_some_and(|o| o.body == 1) {
            // upright, the weight on one hip while standing; the hips lead when walking and running, the shoulders answer
            let ph = self.pose.phase(lib) * TAU;
            let go = if matches!(want, 0 | 4) { 0.0 } else { 1.0 };
            self.gait += (go - self.gait) * 0.25;
            let g = self.gait;
            let still = if self.act.is_some() { 0.0 } else { 1.0 - g };
            self.pose.hips_offset = V3::new(0.045 * still + 0.022 * g * ph.sin(), 0.0, 0.0);
            self.pose.offsets.truncate(s.posture.len());
            let hips = V3::new(0.0, 6.0 * g * ph.cos(), -5.0 * still - 6.0 * g * ph.sin());
            let chest = V3::new(
                -2.0 * g,
                -5.0 * g * ph.cos(),
                6.0 * still + 5.0 * g * ph.sin(),
            );
            let head = V3::new(0.0, 0.0, 3.0 * still);
            for (b, e) in [(Bone::Hips, hips), (Bone::Chest, chest), (Bone::Head, head)] {
                self.pose.offsets.push((b, e * DEG));
            }
        }
        if self.kind.is_friend() && s.weapon.is_some() && !self.kind.stays() {
            // whoever holds something talks with the other hand
            self.chat += (f32::from(u8::from(self.talking)) - self.chat) * 0.12;
            let (c, t) = (self.chat, self.age);
            let beat = (t * 3.1).sin() * (0.6 + 0.4 * (t * 1.3).sin());
            self.pose.offsets.truncate(s.posture.len());
            for (b, e) in [
                (Bone::UpperL, V3::new(-22.0 - 9.0 * beat, 0.0, 0.0)),
                (Bone::LowerL, V3::new(-48.0 - 26.0 * beat, 0.0, 0.0)),
                (Bone::Chest, V3::new(3.0 * beat, 5.0 * (t * 0.9).sin(), 0.0)),
                (Bone::Head, V3::new(6.0 * beat, 0.0, 5.0 * (t * 1.1).sin())),
            ] {
                self.pose.offsets.push((b, e * c * DEG));
            }
        }
        if matches!(
            self.kind,
            Kind::Jory
                | Kind::MumPell
                | Kind::DadPell
                | Kind::FarmerDead
                | Kind::Villager(0 | 2)
                | Kind::Hungry(_)
        ) {
            self.pose.offsets.truncate(s.posture.len());
            self.gestures(matches!(want, 0 | 4));
        }
        if self.kind.stays() {
            self.keeps_busy();
        }
        if self.kind.is_friend() {
            // Whoever speaks lifts their face: we look down on them, and see it large beside their words.
            self.lifts += (f32::from(u8::from(self.talking)) - self.lifts) * 0.15;
            if s.weapon.is_none()
                && !self.kind.stays()
                && !matches!(
                    self.kind,
                    Kind::Jory | Kind::Villager(0 | 2) | Kind::Hungry(_)
                )
            {
                self.pose.offsets.truncate(s.posture.len());
            }
            let up = V3::new(-34.0 * self.lifts, 0.0, 0.0);
            self.pose.offsets.push((Bone::Head, up * DEG));
        }
        if self.kind.is_warden() && (self.bears || self.burdened) {
            if self.kind.outfit().is_some_and(|o| o.body != 1) {
                self.pose.offsets.truncate(s.posture.len());
            }
            if self.bears {
                for (b, x, z) in [
                    (Bone::Chest, 15.0, 0.0),
                    (Bone::Head, -10.0, 0.0),
                    (Bone::UpperL, 30.0, -9.0),
                    (Bone::UpperR, 30.0, 9.0),
                    (Bone::LowerL, -62.0, 0.0),
                    (Bone::LowerR, -62.0, 0.0),
                ] {
                    self.pose.offsets.push((b, V3::new(x, 0.0, z) * DEG));
                }
            }
            if self.bears != self.burdened {
                self.burdened = self.bears;
                let (on, seen) = (!self.bears, self.visible);
                // (the cloak would hide who hangs there)
                if let Some(c) = &mut self.cape {
                    c.node.set_visible(on && seen);
                    if let Some(g) = &mut c.through {
                        g.set_visible(on && seen);
                    }
                }
                for h in self.held.iter_mut().filter(|h| h.bone == Bone::HandR) {
                    h.node.set_visible(on && seen);
                    if let Some(g) = &mut h.through {
                        g.set_visible(on && seen);
                    }
                }
            }
        }
        if matches!(self.kind, Kind::Warden(_)) {
            self.bends_to_drink();
        }
        if self.kind == Kind::Wheelbearer {
            // his weight goes from leg to leg, the torso drags behind
            let ph = self.pose.phase(&self.assets.lib) * TAU;
            let w = self.gait;
            let bob = V3::new(
                0.07 * (ph + 0.5).sin(),
                -0.05 - 0.035 * (2.0 * ph).cos(),
                0.0,
            );
            self.pose.hips_offset = bob * w;
            let sway = |b: Bone, v: V3| (b, v * (w * DEG));
            self.pose.offsets.truncate(s.posture.len());
            self.pose.offsets.push(sway(
                Bone::Hips,
                V3::new(0.0, 7.0 * ph.sin(), 5.0 * (ph + 0.5).sin()),
            ));
            self.pose.offsets.push(sway(
                Bone::Chest,
                V3::new(
                    10.0 + 4.0 * (2.0 * ph).sin(),
                    -13.0 * (ph - 0.4).sin(),
                    -8.0 * ph.sin(),
                ),
            ));
        }
    }

    /// Advance by dt seconds of figure time.
    pub fn advance(&mut self, mut dt: f32, out: &mut Vec<Event>) {
        if self.flash > 0.0 {
            self.flash -= dt;
        }
        if self.freeze > 0.0 {
            self.freeze -= dt;
            dt *= 0.03;
        }
        self.fly(dt, out);
        // slowly up, slowly down; only Mother Rook falls
        let (to, up, down) = match self.kind {
            Kind::Villager(0) => (self.posed, 1.5, 1.5),
            Kind::Hungry(_) => (self.posed, 0.6, 2.4),
            Kind::MotherRook => (self.aloft, 1.6, 0.8),
            Kind::Buoyman => (self.aloft, 2.0, 0.7),
            Kind::EelFather => (self.aloft, 0.8, 0.5),
            _ => (false, 1.0, 1.0),
        };
        let to = if to { 1.0 } else { 0.0 };
        self.perch += (to - self.perch).clamp(-dt / down, dt / up);
        let mut done = false;
        if let Some((act, t, rate)) = &mut self.act {
            let m = moves::get(*act);
            let was = *t;
            *t += dt * *rate;
            out.extend(
                m.cues
                    .iter()
                    .filter(|c| c.0 > was - 1e-6 && c.0 <= *t && !(was > 0.0 && c.0 == was))
                    .map(|c| Event::Cue(c.1)),
            );
            done = *t >= m.len;
            if *act == Act::WheelRoll && *t >= m.contact {
                self.away = true;
            }
        }
        if done {
            self.stop();
        }
        if self.act.is_none() && !self.dead {
            self.locomotion();
        }
        let walking = self.act.is_none() && self.pose.speed_now() > 0.3;
        self.gait += ((if walking { 1.0 } else { 0.0 }) - self.gait) * (1.0 - (-5.0 * dt).exp());
        self.pose.sim(dt);
        self.age += dt;
        self.holds_flask(dt);
        self.stride(dt, out);
        // capes need every step, the others only their drawings
        self.acc += dt;
        if let Some(c) = &mut self.cape {
            self.pose.evaluate(&self.assets.lib, self.acc);
            c.cloth.sim(&self.pose, self.acc);
            self.acc = 0.0;
        }
        out.extend(
            self.pose
                .take_steps()
                .into_iter()
                .map(|(p, l)| Event::Step(p, l)),
        );
    }

    /// Put the present drawing on the stage. `time` is the clock of the drawings.
    pub fn draw(&mut self, time: f32, dt: f32, snap: impl Fn(V3) -> V3, soft: bool) {
        if !self.visible {
            return;
        }
        // the picture hangs during a hit-stop while the game goes on; afterwards it catches up
        if self.freeze > 0.0 {
            self.lag = self.show_pos - self.pose.pos;
        } else {
            self.lag *= (-24.0 * dt).exp();
        }
        if self.lag.length() > 2.5 {
            self.lag = V3::ZERO;
        }
        self.show_pos = self.pose.pos + self.lag;
        if self.kind.is_reflection() {
            let z = 1000.0 + self.show_pos.z;
            self.each(|m| param(m, "flip", z));
            if let Some(c) = &mut self.cape {
                param(&mut c.node, "flip", z);
            }
        }
        let now = (time * HOLD_FPS + 1e-3).floor() as i64;
        let fresh = now != self.tick;
        if fresh {
            self.tick = now;
            if self.cape.is_none() && self.beast.is_none() {
                self.pose.evaluate(&self.assets.lib, self.acc);
                self.acc = 0.0;
            }
            if self.dead && self.beast.is_none() && !self.pose.foot_ik {
                // a lying body rests on whatever part of it is lowest, not on the height the clip had in mind
                self.pose.lift = 0.0;
                let root = self.pose.root();
                let low = [
                    (Bone::Hips, 0.10),
                    (Bone::Chest, 0.11),
                    (Bone::Head, 0.12),
                    (Bone::CalfL, 0.05),
                    (Bone::CalfR, 0.05),
                ]
                .into_iter()
                .map(|(b, r)| (root * self.pose.g[b as usize].origin).y - r * self.pose.scale)
                .fold(f32::MAX, f32::min);
                let free = if self.flight.is_some() {
                    self.pose.air
                } else {
                    0.0
                };
                self.pose.lift = (free - low) / self.pose.scale;
            }
            self.gs = self.pose.g;
            self.held_root = self.pose.root();
            self.held_pos = self.pose.pos;
            self.held_yaw = self.pose.yaw;
            // 16 facings, with a little reluctance to change
            let st = TAU / 16.0;
            let off = (self.pose.yaw - self.facing + PI).rem_euclid(TAU) - PI;
            if off.abs() > st * 0.62 {
                self.facing = (self.pose.yaw / st).round() * st;
            }
            self.compose();
            let mut rs = RenderingServer::singleton();
            for i in 0..if self.beast.is_some() { 0 } else { BONES } {
                let x = self.gs[i] * self.assets.lib.rest_g[i].affine_inverse();
                rs.skeleton_bone_set_transform(self.skeleton, i as i32, x);
                if let Some(g) = self.ghost_skeleton {
                    rs.skeleton_bone_set_transform(g, i as i32, x);
                }
            }
        }
        let turn = Basis::from_axis_angle(V3::UP, self.facing - self.held_yaw);
        let mut arm = self.held_root.origin - self.held_pos;
        let up = arm.y;
        arm.y = 0.0;
        let o = self.show_pos + turn * arm;
        let up = up - self.sunk;
        self.shown = Transform3D::new(turn * self.held_root.basis, snap(V3::new(o.x, up, o.z)));
        if self.beast.is_some() {
            self.set_out();
        } else {
            self.body.set_global_transform(self.shown);
        }
        for s in &mut self.skins {
            s.node.set_global_transform(self.shown);
            if let Some(g) = &mut s.through {
                g.set_global_transform(self.shown);
            }
        }
        let shut = self.dead || self.burdened || self.tucked || !self.visible;
        let bowl = matches!(self.kind, Kind::Warden(_)).then(|| self.bowl());
        for (i, h) in self
            .held
            .iter_mut()
            .enumerate()
            .filter(|_| self.beast.is_none())
        {
            if let (Some((x, full)), 1 | 2) = (bowl, i) {
                // (the bowl and what is in it: one of the two is seen)
                let on = !shut && full == (i == 2);
                h.node.set_visible(on);
                h.node.set_global_transform(self.shown * x);
                if let Some(g) = &mut h.through {
                    g.set_visible(on);
                    g.set_global_transform(self.shown * x);
                }
                continue;
            }
            let b = self.gs[h.bone as usize];
            let x = if h.upright {
                Transform3D::new(h.xf.basis, b.origin + h.xf.origin)
            } else {
                b * h.xf
            };
            h.node.set_global_transform(self.shown * x);
            if let Some(g) = &mut h.through {
                g.set_global_transform(self.shown * x);
            }
        }
        self.break_surface();
        if let (Some(w), Some(n)) = (self.pose.wheel, &mut self.wheel) {
            n.set_visible(w.hold > -0.5 && !self.away);
            if fresh {
                let back = self.gs[Bone::Chest as usize]
                    * self.assets.lib.rest_g[Bone::Chest as usize].affine_inverse()
                    * Transform3D::new(
                        Basis::from_axis_angle(V3::RIGHT, -22.0 * DEG),
                        V3::new(0.0, 1.70, -0.38),
                    );
                let keyed =
                    Transform3D::new(Basis::from_euler(EulerOrder::YXZ, w.rot * DEG), w.pos);
                let k = w.hold.clamp(0.0, 1.0);
                let b = back
                    .basis
                    .orthonormalized()
                    .slerp(&keyed.basis.orthonormalized(), k);
                n.set_meta(
                    "rel",
                    &Transform3D::new(b, back.origin.lerp(keyed.origin, k)).to_variant(),
                );
            }
            let rel = n
                .get_meta("rel")
                .try_to::<Transform3D>()
                .unwrap_or(Transform3D::IDENTITY);
            n.set_global_transform(self.shown * rel);
        }
        if let Some(g) = &mut self.through {
            g.set_global_transform(self.shown);
        }
        if let Some(c) = &mut self.cape {
            if fresh {
                c.redraw();
            }
            // the cloth lives in the world; it is moved along with the drawing it was made for
            let x = self.shown * self.held_root.affine_inverse();
            c.node.set_global_transform(x);
            if let Some(g) = &mut c.through {
                g.set_global_transform(x);
            }
        }
        let on = if self.flash > 0.0 { 1.0 } else { 0.0 };
        let rest = if self.dead { -0.9 } else { 0.0 };
        if on != self.flash_on {
            self.flash_on = on;
            let white = self.white && !soft && !self.kind.is_boss();
            self.set(
                "lift",
                if on > 0.0 {
                    if soft { 0.4 } else { 1.3 }
                } else {
                    rest
                },
            );
            self.set("flash", if white { on } else { 0.0 });
        }
        if let Some((f, rate)) = &mut self.fade {
            *f += rate.abs() * dt;
            let v = f.clamp(0.001, 1.0) * rate.signum();
            self.set("fade", v);
        }
    }

    /// World position of a point that is given in the rest pose, as drawn.
    pub fn at(&self, bone: Bone, rest: V3) -> V3 {
        self.shown
            * (self.gs[bone as usize]
                * (self.assets.lib.rest_g[bone as usize].affine_inverse() * rest))
    }
    pub fn bone(&self, b: Bone) -> Transform3D {
        self.shown * self.gs[b as usize]
    }
    pub fn center(&self) -> V3 {
        self.bone(Bone::Chest).origin
    }
    /// The hand that holds the net.
    pub fn net_hand(&self) -> V3 {
        self.bone(Bone::HandR).origin
    }
    pub fn weapon_tip(&self) -> V3 {
        let tip = match self.kind {
            Kind::Warden(o) | Kind::Twin(o) => o.blade().1,
            _ => self.spec.weapon.map_or(0.0, |w| w.2),
        };
        self.bone(Bone::HandR) * (grip() * V3::new(0.0, tip, 0.0))
    }
    pub fn weapon(&self) -> Option<(String, Transform3D)> {
        let h = self.held.first()?;
        let name = match self.kind {
            Kind::Warden(o) | Kind::Twin(o) => o.weapon_mesh(),
            _ => self.spec.weapon?.0.into(),
        };
        Some((name, h.node.get_global_transform()))
    }
    /// The wheel as it is drawn, for the moment it leaves the hands or breaks.
    pub fn wheel_at(&self) -> Option<Transform3D> {
        self.wheel.as_ref().map(|w| w.get_global_transform())
    }
    /// How a made thing goes on: its steps.
    fn stride(&mut self, dt: f32, out: &mut Vec<Event>) {
        let Some(b) = &mut self.beast else { return };
        let still = self.dead || self.posed;
        let turning = if dt > 0.0 {
            ((self.pose.yaw - self.held_yaw + PI).rem_euclid(TAU) - PI)
                .abs()
                .min(0.4)
                * 4.0
        } else {
            0.0
        };
        let speed = if still { 0.0 } else { self.pose.speed_now() };
        if b.walk(
            dt,
            speed,
            if self.act.is_some() || still {
                0.0
            } else {
                turning
            },
        ) {
            out.push(Event::Step(self.pose.pos, true));
        }
        let (act, u) = phase(self.act);
        b.pull(self.pose.pos, self.pose.yaw, act, u);
        // a leg that charges keeps running although an action plays
        let go = speed > 0.3;
        if self.act.is_some() && go {
            self.gait += (1.0 - self.gait) * (1.0 - (-9.0 * dt).exp());
        }
    }
    /// A new drawing of a made thing.
    fn compose(&mut self) {
        let (act, u) = phase(self.act);
        let Some(b) = &mut self.beast else { return };
        let v = self.pose.velocity();
        // a speed that has nearly died away has no direction (and dividing by it gives nonsense)
        let dir = if v.length() > 0.05 {
            (Basis::from_axis_angle(V3::UP, -self.pose.yaw) * v).normalized()
        } else {
            V3::BACK
        };
        b.pose(&Now {
            act,
            u,
            t: self.age,
            gait: self.gait,
            speed: self.pose.speed_now(),
            dir,
            shock: self.pose.shock(),
            posed: self.posed,
            wet: self.wet,
            pull: self
                .net
                .map(|p| Basis::from_axis_angle(V3::UP, -self.pose.yaw) * (p - self.pose.pos)),
            flock: self.flock,
            swing: self.swing.map(|p| {
                Basis::from_axis_angle(V3::UP, -self.pose.yaw) * (p - self.pose.pos)
                    / self.spec.scale
            }),
            arms: self.arms,
            scales: self.scales,
            lift: self.perch,
            falls: !self.aloft,
        });
        for (bone, p) in [
            (Bone::Hips, b.hips),
            (Bone::Chest, b.chest),
            (Bone::Head, b.head),
            (Bone::HandR, b.hand),
            (Bone::HandL, b.hand),
        ] {
            self.gs[bone as usize] = Transform3D::new(Basis::IDENTITY, p);
        }
    }
    fn set_out(&mut self) {
        let Some(b) = &mut self.beast else { return };
        b.hitch(self.shown.affine_inverse());
        for (n, x) in std::iter::once(&mut self.body)
            .chain(self.held.iter_mut().map(|h| &mut h.node))
            .zip(&b.at)
        {
            n.set_visible(x.is_some());
            if let Some(x) = x {
                n.set_global_transform(self.shown * *x);
            }
        }
    }
    /// Arm and blade of a reflection that answers: they are real, and rise out of the floor in front of it.
    fn break_surface(&mut self) {
        let Some(arm) = &mut self.risen else { return };
        let Some(h) = self.held.first_mut() else {
            return;
        };
        let (act, u) = phase(self.act);
        let strikes = act.is_some_and(|a| moves::get(a).contact > 0.3) && !self.dead;
        let line = |keys: &[(f32, f32)]| -> f32 {
            let i = keys.partition_point(|k| k.0 <= u);
            if i == 0 {
                return keys[0].1;
            }
            let Some(b) = keys.get(i) else {
                return keys[i - 1].1;
            };
            let a = keys[i - 1];
            let x = (u - a.0) / (b.0 - a.0);
            a.1 + (b.1 - a.1) * x * x * (3.0 - 2.0 * x)
        };
        let up = if strikes {
            line(&[(0.0, 0.0), (0.4, 1.0), (1.2, 1.0), (1.6, 0.0)])
        } else {
            0.0
        };
        arm.set_visible(up > 0.0);
        param(&mut h.node, "cls", if up > 0.0 { 3.0 } else { 14.0 });
        if up <= 0.0 {
            return;
        }
        param(&mut h.node, "flip", 0.0);
        let lean = line(&[
            (0.0, 0.0),
            (0.7, -38.0),
            (0.93, -42.0),
            (1.04, 72.0),
            (1.3, 66.0),
        ]);
        let turn = Basis::from_axis_angle(V3::UP, self.facing);
        let b = turn * Basis::from_axis_angle(V3::RIGHT, lean * DEG);
        let p = self.show_pos + turn * V3::new(0.0, -1.9 * (1.0 - up), 0.30);
        let x = Transform3D::new(b, super::fx::snap(p));
        arm.set_global_transform(x);
        // the flat of the blade a little to the eye
        let roll = Basis::from_axis_angle(V3::UP, 42.0 * DEG);
        h.node
            .set_global_transform(x * Transform3D::new(roll, V3::new(0.0, 0.62, 0.0)));
    }
    /// The eyes of a reflection, where they lie in the water.
    pub fn eyes_below(&self) -> Option<[V3; 2]> {
        if !self.kind.is_reflection() {
            return None;
        }
        const YS: f32 = 1.2;
        let (eye, up) = (
            V3::new(0.0, 0.64, 0.768_375),
            V3::new(0.0, 0.768_375, -0.64),
        );
        let x = self.shown
            * self.gs[Bone::Head as usize]
            * self.assets.lib.rest_g[Bone::Head as usize].affine_inverse();
        let foot = V3::new(0.0, 0.0, self.show_pos.z);
        Some([1.0f32, -1.0].map(|q| {
            // the same as `mirrored` in common.gdshaderinc
            let mut w = x * V3::new(0.055 * q, 1.66, 0.16);
            w.y *= YS;
            w -= up * (2.0 * (w - foot).dot(up));
            w += eye * ((0.015 - w.y) / 0.64) + eye * 0.12;
            V3::new(w.x, w.y / YS, w.z)
        }))
    }
    /// The parts of a made thing as they are drawn now.
    pub fn made_of(&self) -> Vec<(&'static str, Transform3D)> {
        let Some(b) = &self.beast else { return vec![] };
        b.parts
            .iter()
            .zip(&b.at)
            .filter_map(|(n, x)| {
                let n = charred(n).filter(|_| self.lit).unwrap_or(n);
                Some((n, self.shown * (*x)?))
            })
            .collect()
    }
    /// The water takes the feet, or everything up to the chest; what lies in the way lifts them.
    pub fn wade(&mut self, depth: (f32, bool), step: f32, dt: f32) {
        let k = 1.0 - (-7.0 * dt).exp();
        self.wet += (depth.0 - self.wet) * k;
        // some fly, some swim, one is only seen in it, and the Tidewife sees to it herself
        let own = matches!(
            self.kind,
            Kind::Rook | Kind::MotherRook | Kind::Strandling | Kind::Tidewife | Kind::Twin(_)
        );
        let to = if own { 0.0 } else { depth.0 - step };
        let k = if step > 0.0 {
            1.0 - (-16.0 * dt).exp()
        } else {
            k
        };
        let by = (to - self.sunk) * k;
        // (up and down in strides: never more than a hand's breadth between two drawings)
        self.sunk += if step > 0.0 || self.sunk < 0.0 {
            by.clamp(-2.6 * dt, 2.6 * dt)
        } else {
            by
        };
    }
    /// Wind in the cloak: direction times strength.
    pub fn blow(&mut self, w: V3) {
        if let Some(c) = &mut self.cape {
            c.cloth.wind = CALM + w;
        }
    }
    pub fn is_made(&self) -> bool {
        self.beast.is_some()
    }
    /// Where the harrow lies.
    pub fn dragged(&self) -> Option<(V3, f32)> {
        self.beast.as_ref()?.drag
    }
    pub fn ignite(&mut self) {
        self.lit = true;
        if matches!(self.kind, Kind::OldHarrow | Kind::Windfall) {
            let names: Vec<_> = self.beast.iter().flat_map(|b| b.parts.clone()).collect();
            let a = self.assets.clone();
            for (n, name) in std::iter::once(&mut self.body)
                .chain(self.held.iter_mut().map(|h| &mut h.node))
                .zip(names)
            {
                if let Some(l) = charred(name) {
                    n.set_mesh(&a.mesh(l));
                }
            }
        }
        if let Some(w) = &mut self.wheel {
            w.set_mesh(&self.assets.mesh("wheel_lit"));
        }
    }
    pub fn eyes(&self) -> Option<[(V3, V3); 2]> {
        if self.spec.eye == [0.0; 3] {
            return None;
        }
        let e = self.spec.eye;
        let x = self.shown
            * self.gs[Bone::Head as usize]
            * self.assets.lib.rest_g[Bone::Head as usize].affine_inverse();
        Some([1.0, -1.0].map(|q| {
            (
                x * V3::new(e[0] * q, e[1], e[2]),
                (x.basis * V3::new(0.45 * q, 0.0, 1.0)).normalized(),
            )
        }))
    }
    pub fn look_at(&mut self, p: Option<V3>) {
        self.pose.look = p;
    }
}

/// What a part of Old Harrow looks like once he burns.
fn charred(name: &str) -> Option<&'static str> {
    Some(match name {
        "oh_body" => "oh_body_lit",
        "wf_apple" => "wf_baked",
        "oh_neck" => "oh_neck_lit",
        "oh_head" => "oh_head_lit",
        "oh_tail" => "oh_tail_lit",
        "oh_leg_f" => "oh_leg_f_lit",
        "oh_leg_h" => "oh_leg_h_lit",
        "oh_leg_l" => "oh_leg_l_lit",
        _ => return None,
    })
}

impl Figure {
    /// Where the bowl of a warden is, before the figure is put into the world, and whether it is full: at the belt, mouth to the body;
    /// for the Pouring in the left hand, level until the blow and then tipped over.
    fn bowl(&self) -> (Transform3D, bool) {
        let (act, t) = phase(self.act);
        let hips = self.gs[Bone::Hips as usize];
        let rest = self.assets.lib.rest_g[Bone::Hips as usize];
        let left = self.assets.lib.rest_g[Bone::HandL as usize]
            .origin
            .x
            .signum();
        let at = rest.origin + V3::new(left * 0.215, -0.02, 0.10);
        let turn = Basis::from_axis_angle(V3::BACK, left * 74.0 * DEG)
            * Basis::from_scale(V3::splat(0.78));
        let belt = hips * rest.affine_inverse() * Transform3D::new(turn, at);
        if act != Some(Act::Pour) || !(0.2..1.68).contains(&t) {
            return (belt, false);
        }
        let hand = self.gs[Bone::HandL as usize].origin;
        let tip = smooth(0.92, 1.10, t) * (1.0 - smooth(1.50, 1.66, t));
        let b = Basis::from_axis_angle(V3::RIGHT, 118.0 * DEG * tip)
            * Basis::from_scale(V3::splat(1.25));
        let at = hand + V3::new(0.0, 0.10, 0.09);
        (Transform3D::new(b, at), t < 1.12)
    }

    /// The lip of the bowl while something runs out of it.
    pub fn pours(&self) -> Option<V3> {
        let (act, t) = phase(self.act);
        let on = act == Some(Act::Pour) && (1.0..1.44).contains(&t) && self.visible;
        on.then(|| {
            let hand = self.gs[Bone::HandL as usize].origin;
            self.shown * (hand + V3::new(0.0, 0.03, 0.26))
        })
    }
}

/// 0..1 the warning, then seconds after the blow.
fn phase(act: Option<(Act, f32, f32)>) -> (Option<Act>, f32) {
    let Some((a, t, _)) = act else {
        return (None, 0.0);
    };
    let c = moves::get(a).contact;
    (
        Some(a),
        if t < c {
            t / c
        } else if c > 0.0 {
            1.0 + t - c
        } else {
            t
        },
    )
}

impl Cape {
    fn new(
        assets: &Rc<Assets>,
        pose: &Pose,
        body: u8,
        cls: f32,
        sub: usize,
        parent: &mut Gd<Node3D>,
    ) -> Self {
        let r = &assets.ramp;
        let f = |x: u8| Variant::from(f32::from(x));
        let mat = material(
            "cape",
            &[
                ("r_out", f(r.cape)),
                ("r_in", f(r.gore)),
                ("r_trim", f(r.cape)),
                ("r_white", f(r.white)),
            ],
        );
        let mesh = ArrayMesh::new_gd();
        let mut node = MeshInstance3D::new_alloc();
        node.set_mesh(&mesh);
        node.set_material_override(&mat);
        node.set_custom_aabb(Aabb::new(V3::splat(-400.0), V3::splat(800.0)));
        node.set_cast_shadows_setting(ShadowCastingSetting::ON);
        param(&mut node, "cls", cls);
        param(&mut node, "sub", (sub % 128) as f32);
        param(&mut node, "flag", 0.0);
        parent.add_child(&node);
        let mut uv = PackedVector2Array::new();
        let mut index = PackedInt32Array::new();
        for j in 0..MESH_ROWS {
            for i in 0..MESH_COLS {
                uv.push(Vector2::new(
                    i as f32 / (MESH_COLS - 1) as f32,
                    j as f32 / (MESH_ROWS - 1) as f32,
                ));
                if i + 1 < MESH_COLS && j + 1 < MESH_ROWS {
                    let a = (j * MESH_COLS + i) as i32;
                    let c = MESH_COLS as i32;
                    for k in [a, a + 1, a + c, a + 1, a + c + 1, a + c] {
                        index.push(k);
                    }
                }
            }
        }
        Self {
            node,
            through: None,
            mesh,
            cloth: Cloth::new(&assets.lib, pose, body),
            uv,
            index,
        }
    }
    fn redraw(&mut self) {
        let (v, n) = self.cloth.mesh();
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
        a.set(ArrayType::TEX_UV.ord() as usize, &self.uv.to_variant());
        a.set(ArrayType::INDEX.ord() as usize, &self.index.to_variant());
        self.mesh.clear_surfaces();
        self.mesh
            .add_surface_from_arrays(PrimitiveType::TRIANGLES, &a);
    }
}
