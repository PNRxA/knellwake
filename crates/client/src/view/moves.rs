//! Every one-shot action: which clip, how it is re-timed (anticipation, snap, hold, recovery), what is laid over it, and when effects start.
//! The numbers are key poses, tuned by eye on frame strips. Times are seconds at rate 1.

use super::clips::Bone;
use super::pose::{
    Ch,
    E::{self, In, Io, Lin, Out},
    Key, Track,
};

/// What the figures can be told to do.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Act {
    // wardens
    LightA,
    LightB,
    Heavy,
    Leap,
    Dash,
    Roll,
    Shoot,
    Nova,
    Pour,
    Raise,
    /// a full turn with the blade held out
    Mow,
    /// a coffin lid held up, for as long as it takes
    Lid,
    /// something thrown out with the whole arm
    Throw,
    /// a handful from the hip; again and again
    Sow,
    /// down on one knee, something set on the ground, and up
    SetDown,
    // everybody
    Hit,
    Stagger,
    Kneel,
    Rise,
    GetUp,
    Collapse,
    // foes
    Claw,
    Reap,
    Thrust,
    Bash,
    Fling,
    Chant,
    // the Wheelbearer
    WheelIntro,
    WheelSlam,
    WheelSweep,
    WheelRoll,
    WheelCatch,
    WheelPhase,
    /// the wheel lifted like a crown, without the fire: calls and curses
    WheelCall,
    /// runs with the wheel before him
    WheelCharge,
    WheelKneel,
    WheelDeath,
    // Rowanfall (beast.rs moves these; here are only their times)
    Peck,
    Hop,
    Flare,
    Charge,
    Crash,
    Butt,
    RakeIn,
    StiltStab,
    Ring,
    Topple,
    Lob,
    Backhand,
    Tread,
    SendRooks,
    CallRooks,
    Scold,
    Stoop,
    Scythe,
    Vault,
    Plough,
    Rear,
    HarrowSwing,
    Chaff,
    Gather,
    Blaze,
    Kindle,
    Stumble,
    HarrowFall,
    // Saltmere (beast/salt.rs)
    Emerge,
    Rake,
    Shells,
    SetCreel,
    Gaff,
    Snap,
    Needle,
    Stab,
    DragIn,
    Thrash,
    AnchorSwing,
    Cast,
    Haul,
    CallWater,
    Spouts,
    Breaker,
    Undertow,
    Drowned,
    Lash,
    Strand,
    TideFall,
    // the drove road (beast/road.rs)
    Whistle,
    GoadThrust,
    Startle,
    Feathers,
    Crow,
    /// a windfall comes at one
    Bump,
    /// and goes to pieces
    Burst,
    /// a Toper swings his jug
    JugSwipe,
    /// and falls flat on whoever is there
    Totter,
    // Rowanfall and its rookery (beast/village.rs, beast/nest.rs)
    /// both arms up: a pillar of salt
    SaltRise,
    /// oar over the head and down
    Stroke,
    /// all of them at once, oar levelled
    Ram,
    /// what hangs from his hands goes down
    DropWeight,
    /// the whole cask round him
    Slop,
    /// a rope of weed
    ThrowRope,
    /// hand over hand
    HaulRope,
    /// a boat hook, from the side
    HookSwing,
    /// a key into a lock that is somebody
    KeyStab,
    /// the whole ring, round
    KeyRing,
    /// a lock that nobody else sees
    OpenSluice,
    /// he whistles for his hands
    PipeUp,
    /// out of the wave and down
    EelBite,
    /// a neck that spits
    EelSpray,
    /// a hoop of him across the wall
    EelCoil,
    /// the Reeve's rod, flat
    RodSweep,
    /// he is there and holds one
    Seize,
    /// the pans fly round, then everything comes down
    Reckon,
    /// three knocks
    Summons,
    /// he counts, and sees nothing else
    CountUp,
    /// two pans, tipped out together
    Collection,
    RootCall,
    Branches,
    WingBlast,
    SendBrood,
    BigPeck,
    BigFlap,
    Heave,
    /// a nest root falls in two and sinks
    Split,
    // later in the cloister (beast/choir.rs)
    Alarm,
    Dig,
    Spade,
    Climb,
    Letters,
    Blot,
    CenserDrop,
    Note,
    ThrowArm,
    Embrace,
    Flail,
    Rattle,
    GatherUp,
    Downbeat,
    Fermata,
    Baton,
    Voices,
}

impl Act {
    pub const BEASTS: [Act; 105] = [
        Act::Peck,
        Act::Hop,
        Act::Flare,
        Act::Charge,
        Act::Crash,
        Act::Butt,
        Act::RakeIn,
        Act::StiltStab,
        Act::Ring,
        Act::Topple,
        Act::Lob,
        Act::Backhand,
        Act::Tread,
        Act::SendRooks,
        Act::CallRooks,
        Act::Scold,
        Act::Stoop,
        Act::Scythe,
        Act::Vault,
        Act::Plough,
        Act::Rear,
        Act::HarrowSwing,
        Act::Chaff,
        Act::Gather,
        Act::Blaze,
        Act::Kindle,
        Act::Stumble,
        Act::HarrowFall,
        Act::Emerge,
        Act::Rake,
        Act::Shells,
        Act::SetCreel,
        Act::Gaff,
        Act::Snap,
        Act::Needle,
        Act::Stab,
        Act::DragIn,
        Act::Thrash,
        Act::AnchorSwing,
        Act::Cast,
        Act::Haul,
        Act::CallWater,
        Act::Spouts,
        Act::Breaker,
        Act::Undertow,
        Act::Drowned,
        Act::Lash,
        Act::Strand,
        Act::TideFall,
        Act::Whistle,
        Act::GoadThrust,
        Act::Startle,
        Act::Feathers,
        Act::Crow,
        Act::Bump,
        Act::Burst,
        Act::JugSwipe,
        Act::Totter,
        Act::SaltRise,
        Act::Stroke,
        Act::Ram,
        Act::DropWeight,
        Act::Slop,
        Act::ThrowRope,
        Act::HaulRope,
        Act::HookSwing,
        Act::KeyStab,
        Act::KeyRing,
        Act::OpenSluice,
        Act::PipeUp,
        Act::EelBite,
        Act::EelSpray,
        Act::EelCoil,
        Act::RodSweep,
        Act::Seize,
        Act::Reckon,
        Act::Summons,
        Act::CountUp,
        Act::Collection,
        Act::RootCall,
        Act::Branches,
        Act::WingBlast,
        Act::SendBrood,
        Act::BigPeck,
        Act::BigFlap,
        Act::Heave,
        Act::Split,
        Act::Stagger,
        Act::Alarm,
        Act::Dig,
        Act::Spade,
        Act::Climb,
        Act::Letters,
        Act::Blot,
        Act::CenserDrop,
        Act::Note,
        Act::ThrowArm,
        Act::Embrace,
        Act::Flail,
        Act::Rattle,
        Act::GatherUp,
        Act::Downbeat,
        Act::Fermata,
        Act::Baton,
        Act::Voices,
    ];
    /// The motion for an attack as `godot/data/foes.json` names it (creatures of Rowanfall).
    pub fn of(foe: &str, attack: &str) -> Option<Act> {
        Some(match (foe, attack) {
            ("stookling", "jab") => Act::Peck,
            ("stookling", "hop") => Act::Hop,
            ("stookling", "flare") => Act::Flare,
            ("hurdle_ram", "charge") => Act::Charge,
            ("hurdle_ram", "crash") => Act::Crash,
            ("hurdle_ram", "butt") => Act::Butt,
            ("gleaner", "rake") => Act::RakeIn,
            ("gleaner", "stilt") => Act::StiltStab,
            ("gleaner", "sweep") => Act::Ring,
            ("gleaner", "fall") => Act::Topple,
            ("pressman", "cask") => Act::Lob,
            ("pressman", "swipe") => Act::Backhand,
            ("pressman", "tread") => Act::Tread,
            ("rookwife", "send") => Act::SendRooks,
            ("rookwife", "call_home") => Act::CallRooks,
            ("rookwife", "scold") => Act::Scold,
            ("rook", "stoop") => Act::Stoop,
            ("tatterjack", "scythe") => Act::Scythe,
            ("tatterjack", "leap") => Act::Vault,
            ("old_harrow", "plough") => Act::Plough,
            ("old_harrow", "fire_plough") => Act::Plough,
            ("old_harrow", "stamp" | "stamp_hard" | "tremor") => Act::Rear,
            ("old_harrow", "swing") => Act::HarrowSwing,
            ("old_harrow", "chaff") => Act::Chaff,
            ("old_harrow", "gather") => Act::Gather,
            ("old_harrow", "blaze") => Act::Blaze,
            ("old_harrow", "stumble") => Act::Stumble,
            ("cockler", "rake") => Act::Rake,
            ("cockler", "shells") => Act::Shells,
            ("creelman", "set") => Act::SetCreel,
            ("creelman", "gaff") => Act::Gaff,
            ("creel", "snap") => Act::Snap,
            ("netmender", "needle") => Act::Needle,
            ("grey_angler", "stab") => Act::Stab,
            ("shallow_twin", "answer") => Act::Thrust,
            ("strandling", "drag") => Act::DragIn,
            ("strandling", "thrash") => Act::Thrash,
            ("tidewife", "anchor") => Act::AnchorSwing,
            ("tidewife", "cast") => Act::Cast,
            ("tidewife", "drag") => Act::Haul,
            ("tidewife", "spouts") => Act::Spouts,
            ("tidewife", "breaker") => Act::Breaker,
            ("tidewife", "lash") => Act::Lash,
            ("tidewife", "call_flood" | "call_ebb") => Act::CallWater,
            ("tidewife", "drowned") => Act::Drowned,
            ("tidewife", "undertow") => Act::Undertow,
            ("drover", "whistle") => Act::Whistle,
            ("drover", "goad") => Act::GoadThrust,
            ("strawbeast", "startle" | "stampede") => Act::Startle,
            ("weathercock", "feathers") => Act::Feathers,
            ("weathercock", "crow") => Act::Crow,
            ("windfall", "bump") => Act::Bump,
            ("windfall", "burst") => Act::Burst,
            ("toper", "swipe") => Act::JugSwipe,
            ("toper", "fall") => Act::Totter,
            ("salt_saint", "pillar") => Act::SaltRise,
            ("oarsman", "stroke") => Act::Stroke,
            ("oarsman", "ram") => Act::Ram,
            ("buoyman", "weight") => Act::DropWeight,
            ("buoyman", "slop") => Act::Slop,
            ("wrackman", "tie") => Act::ThrowRope,
            ("wrackman", "haul") => Act::HaulRope,
            ("wrackman", "hook") => Act::HookSwing,
            ("harbourmaster", "key") => Act::KeyStab,
            ("harbourmaster", "ring_of_keys") => Act::KeyRing,
            ("harbourmaster", "open") => Act::OpenSluice,
            ("harbourmaster", "whistle") => Act::PipeUp,
            ("eel_father", "bite") => Act::EelBite,
            ("eel_father", "spray") => Act::EelSpray,
            ("eel_father", "coil") => Act::EelCoil,
            ("the_reeve", "rod") => Act::RodSweep,
            ("the_reeve", "seize") => Act::Seize,
            ("the_reeve", "reckoning") => Act::Reckon,
            ("the_reeve", "summon") => Act::Summons,
            ("the_reeve", "count") => Act::CountUp,
            ("the_reeve", "collection") => Act::Collection,
            ("mother_rook", "roots") => Act::RootCall,
            ("mother_rook", "branches") => Act::Branches,
            ("mother_rook", "wing") => Act::WingBlast,
            ("mother_rook", "send") => Act::SendBrood,
            ("mother_rook", "peck") => Act::BigPeck,
            ("mother_rook", "flap") => Act::BigFlap,
            ("nest_root", "heave") => Act::Heave,
            ("nest_root", "split") => Act::Split,
            ("novice", "alarm") => Act::Alarm,
            ("delver", "dig") => Act::Dig,
            ("delver", "spade") => Act::Spade,
            ("open_grave", "climb") => Act::Climb,
            ("scrivener", "line") => Act::Letters,
            ("scrivener", "blot") => Act::Blot,
            ("thurifer", "drop") => Act::CenserDrop,
            ("chorister", "note") => Act::Note,
            ("the_heap", "throw_arm") => Act::ThrowArm,
            ("the_heap", "embrace") => Act::Embrace,
            ("the_heap", "flail") => Act::Flail,
            ("the_heap", "rattle") => Act::Rattle,
            ("the_heap", "gather") => Act::GatherUp,
            ("choirmaster", "downbeat") => Act::Downbeat,
            ("choirmaster", "fermata") => Act::Fermata,
            ("choirmaster", "baton") => Act::Baton,
            ("choirmaster", "voices") => Act::Voices,
            _ => return None,
        })
    }
}

/// Effects that belong to the motion itself, so that every blow has its trail without the game asking.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cue {
    /// flat crescent, +1 from left to right
    Slash(f32),
    /// falling crescent; radius
    Chop(f32),
    /// two crescents that close to a ring; radius
    Mow(f32),
    /// small crescent of a foe
    Swipe(f32),
    /// crescent of the boss's sweep
    Whirl,
    Dust(f32),
    /// the wheel meets the floor
    Quake,
    /// second phase: the rim catches fire
    Ignite,
    /// bits of straw fly from the figure: how many
    Straw(u8),
    /// must spurts out of the press
    Juice(u8),
    /// wide flat cut of a long blade: radius, height
    Cut(f32, f32),
    /// the same all the way round
    Round(f32, f32),
    /// a lane is struck: length
    Lane(f32),
    /// a heavy foot comes down: 0.4 a man's, 1 a horse's
    Stamp(f32),
    /// wet sand flies
    Sand(u8),
    /// shells fly out of the basket
    Spill(u8),
    /// water goes up
    Splash(u8),
    /// a thrust, drawn as one thin line: reach
    Pierce(f32),
    /// the anchor bites into the floor
    Anchor,
    /// and tears it open on its way back: length
    Furrow(f32),
    /// what is in the copper, or in the cask, boils over
    Call,
    /// rooks fly up from her (or come home)
    Rooks(bool),
    /// a sheaf goes up in flames
    Blast,
    /// the horse catches fire
    Kindle,
}

pub struct Move {
    pub clip: &'static str,
    pub keys: &'static [(f32, f32)],
    pub over: &'static [Track],
    /// seconds until the figure goes back to standing or walking by itself
    pub len: f32,
    /// the moment the blow lands (or the spell leaves the hand)
    pub contact: f32,
    pub blend: f32,
    /// left hand stays on the grip of a two-handed weapon
    pub two_hands: bool,
    pub plant: bool,
    pub cues: &'static [(f32, Cue)],
}

const Z: [f32; 3] = [0.0; 3];
const fn k(t: f32, x: f32, y: f32, z: f32, e: E) -> Key {
    (t, [x, y, z], e)
}
const fn z(t: f32) -> Key {
    (t, Z, Io)
}
use Bone::{Chest, Head, Hips, LowerR, Spine, UpperL, UpperR};
use Ch::{Air, Grip, HandL, HandR, Rot, StepL, StepR, WheelHold, WheelPos, WheelRot};

pub fn get(a: Act) -> &'static Move {
    match a {
        Act::LightA => &LIGHT_A,
        Act::LightB => &LIGHT_B,
        Act::Heavy => &HEAVY,
        Act::Leap => &LEAP,
        Act::Dash => &DASH,
        Act::Roll => &ROLL,
        Act::Shoot => &SHOOT,
        Act::Nova => &NOVA,
        Act::Pour => &POUR,
        Act::Raise => &RAISE,
        Act::Mow => &MOW,
        Act::Lid => &LID,
        Act::Throw => &THROW,
        Act::Sow => &SOW,
        Act::SetDown => &SET_DOWN,
        Act::Hit => &HIT,
        Act::Stagger => &STAGGER,
        Act::Kneel => &KNEEL,
        Act::Rise => &RISE,
        Act::GetUp => &GETUP,
        Act::Collapse => &COLLAPSE,
        Act::Claw => &CLAW,
        Act::Reap => &REAP,
        Act::Thrust => &THRUST,
        Act::Bash => &BASH,
        Act::Fling => &FLING,
        Act::Chant => &CHANT,
        Act::WheelIntro => &W_INTRO,
        Act::WheelSlam => &W_SLAM,
        Act::WheelSweep => &W_SWEEP,
        Act::WheelRoll => &W_ROLL,
        Act::WheelCatch => &W_CATCH,
        Act::WheelPhase => &W_PHASE,
        Act::WheelCall => &W_CALL,
        Act::WheelCharge => &W_CHARGE,
        Act::WheelKneel => &W_KNEEL,
        Act::WheelDeath => &W_DEATH,
        Act::Peck => &PECK,
        Act::Hop => &HOP,
        Act::Flare => &FLARE,
        Act::Charge => &CHARGE,
        Act::Crash => &CRASH,
        Act::Butt => &BUTT,
        Act::RakeIn => &RAKE_IN,
        Act::StiltStab => &STILT,
        Act::Ring => &RING,
        Act::Topple => &TOPPLE,
        Act::Lob => &LOB,
        Act::Backhand => &BACKHAND,
        Act::Tread => &TREAD,
        Act::SendRooks => &SEND,
        Act::CallRooks => &CALL,
        Act::Scold => &SCOLD,
        Act::Stoop => &STOOP,
        Act::Scythe => &SCYTHE,
        Act::Vault => &VAULT,
        Act::Plough => &PLOUGH,
        Act::Rear => &REAR,
        Act::HarrowSwing => &SWING,
        Act::Chaff => &CHAFF,
        Act::Gather => &GATHER,
        Act::Blaze => &BLAZE,
        Act::Kindle => &KINDLE,
        Act::Stumble => &STUMBLE,
        Act::HarrowFall => &H_FALL,
        Act::Emerge => &S_EMERGE,
        Act::Alarm => &C_ALARM,
        Act::Whistle => &R_WHISTLE,
        Act::GoadThrust => &R_GOAD,
        Act::Startle => &R_STARTLE,
        Act::Feathers => &R_FEATHERS,
        Act::Crow => &R_CROW,
        Act::Bump => &O_BUMP,
        Act::Burst => &O_BURST,
        Act::JugSwipe => &O_SWIPE,
        Act::Totter => &O_TOTTER,
        Act::SaltRise => &T_SALTRISE,
        Act::Stroke => &T_STROKE,
        Act::Ram => &T_RAM,
        Act::DropWeight => &T_DROPWEIGHT,
        Act::Slop => &T_SLOP,
        Act::ThrowRope => &T_THROWROPE,
        Act::HaulRope => &T_HAULROPE,
        Act::HookSwing => &T_HOOKSWING,
        Act::KeyStab => &T_KEYSTAB,
        Act::KeyRing => &T_KEYRING,
        Act::OpenSluice => &T_OPENSLUICE,
        Act::PipeUp => &T_PIPEUP,
        Act::EelBite => &T_EELBITE,
        Act::EelSpray => &T_EELSPRAY,
        Act::EelCoil => &T_EELCOIL,
        Act::RodSweep => &V_ROD,
        Act::Seize => &V_SEIZE,
        Act::Reckon => &V_RECKON,
        Act::Summons => &V_SUMMONS,
        Act::CountUp => &V_COUNT,
        Act::Collection => &V_COLLECTION,
        Act::RootCall => &V_ROOTS,
        Act::Branches => &V_BRANCHES,
        Act::WingBlast => &V_WING,
        Act::SendBrood => &V_BROOD,
        Act::BigPeck => &V_PECK,
        Act::BigFlap => &V_FLAP,
        Act::Heave => &V_HEAVE,
        Act::Split => &V_SPLIT,
        Act::Dig => &C_DIG,
        Act::Spade => &C_SPADE,
        Act::Climb => &C_CLIMB,
        Act::Letters => &C_LETTERS,
        Act::Blot => &C_BLOT,
        Act::CenserDrop => &C_CENSER_DROP,
        Act::Note => &C_NOTE,
        Act::ThrowArm => &C_THROW_ARM,
        Act::Embrace => &C_EMBRACE,
        Act::Flail => &C_FLAIL,
        Act::Rattle => &C_RATTLE,
        Act::GatherUp => &C_GATHER_UP,
        Act::Downbeat => &C_DOWNBEAT,
        Act::Fermata => &C_FERMATA,
        Act::Baton => &C_BATON,
        Act::Voices => &C_VOICES,
        Act::Rake => &S_RAKE,
        Act::Shells => &S_SHELLS,
        Act::SetCreel => &S_SET_CREEL,
        Act::Gaff => &S_GAFF,
        Act::Snap => &S_SNAP,
        Act::Needle => &S_NEEDLE,
        Act::Stab => &S_STAB,
        Act::DragIn => &S_DRAG_IN,
        Act::Thrash => &S_THRASH,
        Act::AnchorSwing => &S_ANCHOR_SWING,
        Act::Cast => &S_CAST,
        Act::Haul => &S_HAUL,
        Act::CallWater => &S_CALL_WATER,
        Act::Spouts => &S_SPOUTS,
        Act::Breaker => &S_BREAKER,
        Act::Undertow => &S_UNDERTOW,
        Act::Drowned => &S_DROWNED,
        Act::Lash => &S_LASH,
        Act::Strand => &S_STRAND,
        Act::TideFall => &S_TIDE_FALL,
    }
}

const PLAIN: Move = Move {
    clip: "Idle",
    keys: &[(0.0, 0.0), (1.0, 1.0)],
    over: &[],
    len: 0.6,
    contact: 0.0,
    blend: 0.08,
    two_hands: true,
    plant: true,
    cues: &[],
};

// --- Rowanfall: times and effects only ---------------------------------------------------------------------------------------------------
const fn beast(contact: f32, len: f32, cues: &'static [(f32, Cue)]) -> Move {
    Move {
        clip: PLAIN.clip,
        keys: PLAIN.keys,
        over: PLAIN.over,
        len,
        contact,
        blend: 0.0,
        two_hands: false,
        plant: false,
        cues,
    }
}
static PECK: Move = beast(0.5, 0.95, &[(0.5, Cue::Straw(4))]);
static HOP: Move = beast(
    0.7,
    1.05,
    &[
        (0.46, Cue::Dust(0.2)),
        (0.7, Cue::Dust(0.4)),
        (0.7, Cue::Straw(6)),
    ],
);
static FLARE: Move = beast(0.75, 0.80, &[(0.75, Cue::Blast)]);
static CHARGE: Move = beast(
    0.95,
    1.95,
    &[
        (0.16, Cue::Dust(0.2)),
        (0.48, Cue::Dust(0.2)),
        (0.8, Cue::Dust(0.2)),
        (0.95, Cue::Dust(0.8)),
    ],
);
static CRASH: Move = beast(
    0.0,
    2.8,
    &[
        (0.0, Cue::Straw(16)),
        (0.02, Cue::Dust(1.0)),
        (0.34, Cue::Dust(0.4)),
    ],
);
static BUTT: Move = beast(0.65, 1.25, &[(0.65, Cue::Swipe(1.0))]);
static RAKE_IN: Move = beast(0.8, 1.95, &[(0.8, Cue::Lane(5.6))]);
static STILT: Move = beast(0.7, 1.3, &[(0.7, Cue::Dust(0.6))]);
static RING: Move = beast(1.25, 2.65, &[(1.27, Cue::Round(3.9, 0.55))]);
static TOPPLE: Move = beast(0.0, 3.2, &[(0.52, Cue::Dust(1.0)), (0.54, Cue::Straw(9))]);
static LOB: Move = beast(1.15, 2.05, &[(1.15, Cue::Dust(0.3))]);
static BACKHAND: Move = beast(0.85, 1.55, &[(0.85, Cue::Swipe(-1.0))]);
static TREAD: Move = beast(
    1.15,
    2.05,
    &[(1.15, Cue::Stamp(0.45)), (1.15, Cue::Juice(16))],
);
static SEND: Move = beast(0.9, 1.8, &[(0.9, Cue::Rooks(true))]);
static CALL: Move = beast(0.8, 1.2, &[(0.8, Cue::Rooks(false))]);
static SCOLD: Move = beast(0.75, 1.95, &[]);
static STOOP: Move = beast(0.55, 1.15, &[]);
static SCYTHE: Move = beast(0.55, 1.35, &[(0.54, Cue::Cut(2.25, 1.15))]);
static VAULT: Move = beast(
    0.6,
    1.1,
    &[
        (0.3, Cue::Dust(0.3)),
        (0.6, Cue::Chop(1.9)),
        (0.6, Cue::Dust(0.8)),
    ],
);
static PLOUGH: Move = beast(
    1.15,
    2.75,
    &[
        (0.19, Cue::Dust(0.6)),
        (0.57, Cue::Dust(0.6)),
        (0.95, Cue::Dust(0.6)),
        (1.15, Cue::Dust(1.0)),
    ],
);
static REAR: Move = beast(1.0, 2.0, &[(1.0, Cue::Stamp(1.0)), (1.02, Cue::Straw(14))]);
static SWING: Move = beast(
    0.85,
    2.35,
    &[(0.86, Cue::Cut(4.4, 0.5)), (1.3, Cue::Dust(1.0))],
);
static CHAFF: Move = beast(
    1.35,
    2.15,
    &[
        (0.4, Cue::Straw(18)),
        (0.9, Cue::Straw(18)),
        (1.35, Cue::Straw(30)),
    ],
);
static GATHER: Move = beast(1.3, 2.1, &[(0.5, Cue::Straw(12)), (1.3, Cue::Straw(18))]);
static BLAZE: Move = beast(
    1.15,
    2.2,
    &[
        (0.19, Cue::Dust(0.6)),
        (0.57, Cue::Dust(0.6)),
        (1.15, Cue::Stamp(1.0)),
    ],
);
// Saltmere
static S_EMERGE: Move = beast(1.0, 1.0, &[(0.05, Cue::Sand(8)), (0.45, Cue::Sand(22))]);
static C_ALARM: Move = beast(1.30, 1.90, &[]);
static R_WHISTLE: Move = beast(1.3, 2.4, &[]);
static R_GOAD: Move = beast(
    0.7,
    1.45,
    &[(0.68, Cue::Pierce(3.4)), (0.70, Cue::Dust(0.3))],
);
static R_STARTLE: Move = beast(
    0.7,
    2.3,
    &[
        (0.16, Cue::Straw(5)),
        (0.45, Cue::Straw(5)),
        (0.70, Cue::Dust(0.9)),
    ],
);
static R_FEATHERS: Move = beast(0.8, 1.45, &[]);
static R_CROW: Move = beast(1.2, 2.4, &[]);
static O_BUMP: Move = beast(0.5, 1.0, &[(0.48, Cue::Dust(0.3))]);
static O_BURST: Move = beast(0.3, 0.7, &[(0.29, Cue::Juice(16)), (0.30, Cue::Dust(0.5))]);
static O_SWIPE: Move = beast(
    0.85,
    1.7,
    &[(0.80, Cue::Cut(2.2, 0.9)), (0.86, Cue::Juice(6))],
);
static O_TOTTER: Move = beast(
    1.0,
    3.1,
    &[
        (0.99, Cue::Stamp(1.0)),
        (1.0, Cue::Dust(1.4)),
        (1.0, Cue::Straw(9)),
        (1.02, Cue::Juice(12)),
    ],
);
static T_SALTRISE: Move = beast(1.0, 1.9, &[(1.0, Cue::Dust(0.4))]);
static T_STROKE: Move = beast(0.8, 1.5, &[(0.74, Cue::Chop(2.4)), (0.80, Cue::Splash(8))]);
static T_RAM: Move = beast(
    1.2,
    2.2,
    &[(1.18, Cue::Pierce(3.0)), (1.22, Cue::Splash(10))],
);
static T_DROPWEIGHT: Move = beast(1.1, 2.0, &[(1.1, Cue::Call)]);
static T_SLOP: Move = beast(
    1.0,
    1.9,
    &[
        (0.94, Cue::Round(2.4, 1.0)),
        (1.0, Cue::Call),
        (1.0, Cue::Stamp(0.8)),
    ],
);
static T_THROWROPE: Move = beast(0.9, 1.8, &[(0.9, Cue::Splash(8))]);
static T_HAULROPE: Move = beast(1.0, 1.8, &[(1.0, Cue::Dust(0.8)), (1.0, Cue::Splash(8))]);
static T_HOOKSWING: Move = beast(
    0.8,
    1.7,
    &[(0.76, Cue::Cut(2.1, 0.9)), (0.8, Cue::Splash(6))],
);
static T_KEYSTAB: Move = beast(0.8, 1.7, &[(0.76, Cue::Pierce(3.2)), (0.8, Cue::Lane(3.6))]);
static T_KEYRING: Move = beast(
    1.2,
    2.1,
    &[
        (0.80, Cue::Round(1.8, 2.2)),
        (1.14, Cue::Round(3.2, 1.4)),
        (1.2, Cue::Stamp(1.0)),
        (1.2, Cue::Dust(2.4)),
    ],
);
static T_OPENSLUICE: Move = beast(1.4, 2.0, &[(1.4, Cue::Stamp(0.6)), (1.4, Cue::Splash(16))]);
static T_PIPEUP: Move = beast(1.2, 2.1, &[]);
static T_EELBITE: Move = beast(1.1, 1.9, &[(0.10, Cue::Splash(20)), (1.1, Cue::Splash(24))]);
static T_EELSPRAY: Move = beast(1.2, 2.1, &[(0.12, Cue::Splash(18)), (1.2, Cue::Splash(12))]);
static T_EELCOIL: Move = beast(
    1.4,
    2.9,
    &[
        (0.2, Cue::Splash(20)),
        (1.38, Cue::Splash(24)),
        (1.42, Cue::Stamp(1.0)),
    ],
);
static V_ROD: Move = beast(0.8, 1.7, &[(0.75, Cue::Cut(2.6, 1.0))]);
static V_SEIZE: Move = beast(0.9, 2.4, &[(0.92, Cue::Dust(0.9))]);
static V_RECKON: Move = beast(
    1.4,
    2.7,
    &[
        (1.30, Cue::Round(2.2, 1.9)),
        (1.40, Cue::Stamp(1.0)),
        (1.40, Cue::Dust(2.0)),
    ],
);
static V_SUMMONS: Move = beast(
    1.2,
    2.0,
    &[
        (0.51, Cue::Stamp(0.4)),
        (0.87, Cue::Stamp(0.4)),
        (1.23, Cue::Stamp(0.4)),
    ],
);
static V_COUNT: Move = beast(3.0, 3.5, &[]);
static V_COLLECTION: Move = beast(1.6, 3.2, &[(1.60, Cue::Stamp(0.7)), (1.60, Cue::Dust(1.2))]);
static V_ROOTS: Move = beast(1.2, 1.9, &[]);
static V_BRANCHES: Move = beast(1.1, 2.0, &[(0.5, Cue::Straw(6)), (0.9, Cue::Straw(8))]);
static V_WING: Move = beast(1.0, 2.0, &[(1.0, Cue::Dust(2.6))]);
static V_BROOD: Move = beast(1.0, 1.8, &[]);
static V_PECK: Move = beast(
    0.7,
    1.4,
    &[(0.69, Cue::Pierce(3.2)), (0.70, Cue::Dust(0.6))],
);
static V_FLAP: Move = beast(1.2, 2.1, &[(1.2, Cue::Dust(3.0)), (1.2, Cue::Stamp(1.0))]);
static V_HEAVE: Move = beast(1.1, 2.0, &[(1.1, Cue::Stamp(1.0)), (1.1, Cue::Dust(1.6))]);
static V_SPLIT: Move = beast(0.1, 1.7, &[(0.05, Cue::Straw(10)), (0.6, Cue::Dust(1.0))]);
static C_DIG: Move = beast(
    1.10,
    1.80,
    &[
        (0.36, Cue::Dust(0.4)),
        (0.68, Cue::Dust(0.4)),
        (1.02, Cue::Sand(16)),
    ],
);
static C_SPADE: Move = beast(
    0.66,
    1.45,
    &[(0.66, Cue::Swipe(1.0)), (0.68, Cue::Dust(0.3))],
);
static C_CLIMB: Move = beast(0.95, 1.30, &[(0.9, Cue::Dust(0.7))]);
static C_LETTERS: Move = beast(1.90, 2.40, &[]);
static C_BLOT: Move = beast(0.86, 1.50, &[(0.84, Cue::Pierce(1.6))]);
static C_CENSER_DROP: Move = beast(
    0.95,
    1.90,
    &[
        (0.94, Cue::Chop(1.9)),
        (0.95, Cue::Dust(0.9)),
        (0.95, Cue::Stamp(0.6)),
    ],
);
static C_NOTE: Move = beast(0.86, 1.60, &[(0.86, Cue::Round(1.8, 0.9))]);
static C_THROW_ARM: Move = beast(0.86, 1.50, &[]);
static C_EMBRACE: Move = beast(
    1.05,
    1.80,
    &[(1.04, Cue::Cut(3.0, 0.8)), (1.05, Cue::Dust(0.6))],
);
static C_FLAIL: Move = beast(
    1.27,
    2.30,
    &[
        (1.26, Cue::Round(4.0, 0.7)),
        (1.6, Cue::Round(4.0, 0.9)),
        (1.27, Cue::Dust(1.0)),
    ],
);
static C_RATTLE: Move = beast(1.15, 1.70, &[]);
static C_GATHER_UP: Move = beast(1.55, 2.10, &[(1.55, Cue::Dust(0.8))]);
static C_DOWNBEAT: Move = beast(1.10, 1.55, &[]);
static C_FERMATA: Move = beast(1.95, 2.80, &[]);
static C_BATON: Move = beast(0.65, 1.20, &[(0.65, Cue::Pierce(6.4))]);
static C_VOICES: Move = beast(1.10, 1.80, &[]);
static S_RAKE: Move = beast(0.55, 1.15, &[(0.55, Cue::Swipe(1.0))]);
static S_SHELLS: Move = beast(
    0.8,
    1.6,
    &[(0.8, Cue::Spill(18)), (0.82, Cue::Round(1.6, 0.6))],
);
static S_SET_CREEL: Move = beast(0.8, 1.4, &[]);
static S_GAFF: Move = beast(0.75, 1.5, &[(0.75, Cue::Pierce(4.0))]);
static S_SNAP: Move = beast(0.5, 1.9, &[(0.5, Cue::Straw(7))]);
static S_NEEDLE: Move = beast(0.6, 1.4, &[(0.6, Cue::Pierce(2.2))]);
static S_STAB: Move = beast(
    0.62,
    1.3,
    &[(0.61, Cue::Pierce(7.2)), (0.62, Cue::Dust(0.3))],
);
static S_DRAG_IN: Move = beast(0.8, 1.5, &[(0.4, Cue::Splash(8)), (0.8, Cue::Splash(18))]);
static S_THRASH: Move = beast(
    0.8,
    1.6,
    &[(0.8, Cue::Round(2.4, 0.4)), (0.82, Cue::Splash(26))],
);
static S_ANCHOR_SWING: Move = beast(
    0.95,
    2.0,
    &[(0.95, Cue::Cut(5.0, 1.1)), (1.05, Cue::Splash(14))],
);
static S_CAST: Move = beast(
    0.95,
    1.15,
    &[(0.95, Cue::Pierce(12.0)), (0.96, Cue::Anchor)],
);
static S_HAUL: Move = beast(0.8, 1.9, &[(0.82, Cue::Furrow(12.0))]);
static S_CALL_WATER: Move = beast(1.6, 2.4, &[(0.8, Cue::Call), (1.6, Cue::Call)]);
static S_SPOUTS: Move = beast(1.3, 2.0, &[(0.5, Cue::Splash(20)), (1.3, Cue::Splash(30))]);
static S_BREAKER: Move = beast(1.2, 2.2, &[(0.5, Cue::Splash(20)), (1.2, Cue::Splash(44))]);
static S_UNDERTOW: Move = beast(1.3, 2.2, &[(0.5, Cue::Splash(20)), (1.3, Cue::Splash(36))]);
static S_DROWNED: Move = beast(1.2, 1.8, &[(0.5, Cue::Splash(16)), (1.2, Cue::Call)]);
static S_LASH: Move = beast(
    0.85,
    1.9,
    &[(0.85, Cue::Cut(4.8, 1.2)), (0.9, Cue::Splash(20))],
);
static S_STRAND: Move = beast(0.0, 4.5, &[(0.45, Cue::Stamp(1.0)), (0.5, Cue::Splash(30))]);
static S_TIDE_FALL: Move = beast(
    0.0,
    99.0,
    &[
        (0.45, Cue::Stamp(1.0)),
        (0.5, Cue::Splash(40)),
        (1.8, Cue::Call),
    ],
);
static KINDLE: Move = beast(
    1.0,
    3.0,
    &[
        (0.45, Cue::Dust(1.0)),
        (0.98, Cue::Kindle),
        (2.35, Cue::Stamp(1.0)),
    ],
);
static STUMBLE: Move = beast(
    0.0,
    3.0,
    &[
        (0.12, Cue::Dust(1.0)),
        (0.2, Cue::Straw(20)),
        (0.3, Cue::Dust(1.0)),
    ],
);
static H_FALL: Move = beast(
    0.0,
    99.0,
    &[
        (0.4, Cue::Dust(1.0)),
        (0.5, Cue::Straw(24)),
        (1.6, Cue::Stamp(1.0)),
        (1.62, Cue::Straw(40)),
    ],
);

// --- wardens -------------------------------------------------------------------------------------------------------------------------
static LIGHT_A: Move = Move {
    clip: "Sword_Regular_A",
    keys: &[
        (0.0, 0.02),
        (0.13, 0.155),
        (0.18, 0.172),
        (0.30, 0.238),
        (0.35, 0.29),
        (0.42, 0.33),
        (0.70, 0.43),
    ],
    over: &[
        (
            Ch::Hips,
            &[
                z(0.0),
                k(0.15, 0.0, 0.0, -0.10, Io),
                k(0.30, 0.0, -0.02, 0.16, Out),
                z(0.60),
            ],
        ),
        (
            Rot(Chest),
            &[
                z(0.0),
                k(0.16, 4.0, -18.0, 0.0, Io),
                k(0.32, 8.0, 20.0, 0.0, Out),
                z(0.70),
            ],
        ),
    ],
    len: 0.62,
    contact: 0.30,
    blend: 0.10,
    cues: &[(0.17, Cue::Slash(-1.0))],
    ..PLAIN
};
static LIGHT_B: Move = Move {
    clip: "Sword_Regular_B",
    keys: &[
        (0.0, 0.0),
        (0.15, 0.15),
        (0.23, 0.185),
        (0.35, 0.25),
        (0.40, 0.305),
        (0.47, 0.35),
        (0.80, 0.52),
    ],
    over: &[
        (
            Ch::Hips,
            &[
                z(0.0),
                k(0.20, 0.0, 0.0, -0.08, Io),
                k(0.36, 0.0, -0.03, 0.18, Out),
                z(0.70),
            ],
        ),
        (
            Rot(Chest),
            &[
                z(0.0),
                k(0.20, 0.0, 20.0, 0.0, Io),
                k(0.38, 10.0, -22.0, 0.0, Out),
                z(0.75),
            ],
        ),
    ],
    len: 0.70,
    contact: 0.35,
    blend: 0.07,
    cues: &[(0.22, Cue::Slash(1.0))],
    ..PLAIN
};
static HEAVY: Move = Move {
    clip: "Sword_Regular_C",
    keys: &[
        (0.0, 0.02),
        (0.20, 0.31),
        (0.36, 0.50),
        (0.49, 0.585),
        (0.60, 0.735),
        (0.66, 0.77),
        (0.95, 0.95),
        (1.20, 1.25),
        (1.65, 1.85),
    ],
    over: &[
        (
            Ch::Hips,
            &[
                z(0.0),
                z(0.60),
                k(0.66, 0.0, -0.12, 0.14, Out),
                k(0.95, 0.0, -0.08, 0.10, Io),
                z(1.35),
            ],
        ),
        (
            Rot(Chest),
            &[
                z(0.0),
                k(0.48, -18.0, 0.0, 0.0, Io),
                k(0.62, 20.0, 0.0, 0.0, Out),
                k(1.0, 9.0, 0.0, 0.0, Io),
                z(1.5),
            ],
        ),
        (
            Air,
            &[
                z(0.12),
                k(0.34, 0.0, 0.30, 0.0, Out),
                k(0.58, 0.0, 0.0, 0.0, In),
            ],
        ),
    ],
    len: 1.15,
    contact: 0.60,
    blend: 0.10,
    plant: false,
    cues: &[(0.50, Cue::Chop(2.35)), (0.60, Cue::Dust(0.9))],
    ..PLAIN
};
static LEAP: Move = Move {
    clip: "Sword_Heavy_Combo",
    keys: &[
        (0.0, 2.17),
        (0.18, 2.21),
        (0.32, 2.42),
        (0.50, 2.53),
        (0.57, 2.56),
        (0.70, 2.68),
        (0.76, 2.72),
        (1.10, 3.25),
        (1.55, 3.7),
        (2.1, 4.25),
    ],
    over: &[
        (
            Ch::Hips,
            &[
                z(0.0),
                k(0.16, 0.0, -0.24, -0.06, Io),
                k(0.24, 0.0, 0.0, 0.0, In),
                z(0.68),
                k(0.74, 0.0, -0.24, 0.10, Out),
                k(1.15, 0.0, -0.20, 0.08, Io),
                z(1.7),
            ],
        ),
        (
            Rot(Chest),
            &[
                z(0.0),
                k(0.16, 26.0, 0.0, 0.0, Io),
                k(0.32, -10.0, 0.0, 0.0, Out),
                k(0.55, -26.0, 0.0, 0.0, Io),
                k(0.70, 24.0, 0.0, 0.0, In),
                k(1.2, 16.0, 0.0, 0.0, Io),
                z(1.7),
            ],
        ),
        (
            Rot(Head),
            &[
                z(0.0),
                k(0.16, -18.0, 0.0, 0.0, Io),
                k(0.6, 20.0, 0.0, 0.0, Io),
                z(1.0),
            ],
        ),
        (
            Air,
            &[
                z(0.19),
                k(0.44, 0.0, 1.75, 0.0, Out),
                k(0.69, 0.0, 0.0, 0.0, In),
            ],
        ),
    ],
    len: 1.50,
    contact: 0.70,
    blend: 0.10,
    plant: false,
    cues: &[
        (0.19, Cue::Dust(0.7)),
        (0.55, Cue::Chop(2.7)),
        (0.70, Cue::Dust(1.4)),
    ],
    ..PLAIN
};
static DASH: Move = Move {
    clip: "Shield_Dash",
    keys: &[
        (0.0, 0.02),
        (0.07, 0.10),
        (0.36, 0.40),
        (0.52, 0.55),
        (0.85, 0.95),
    ],
    over: &[
        (
            Rot(Chest),
            &[
                z(0.0),
                k(0.08, 20.0, 0.0, 0.0, Out),
                k(0.35, 12.0, 0.0, 0.0, Io),
                z(0.6),
            ],
        ),
        (
            Ch::Hips,
            &[z(0.0), z(0.36), k(0.46, 0.0, -0.12, 0.0, Io), z(0.66)],
        ),
        (
            Air,
            &[
                z(0.0),
                k(0.16, 0.0, 0.16, 0.0, Out),
                k(0.40, 0.0, 0.0, 0.0, In),
            ],
        ),
    ],
    len: 0.55,
    contact: 0.42,
    blend: 0.07,
    plant: false,
    cues: &[(0.0, Cue::Dust(0.6)), (0.42, Cue::Dust(0.4))],
    ..PLAIN
};
/// A long low lunge, blade trailing, cape streaming: one diagonal that reads at a glance. (A somersault is a knot of cape and sword at this size.)
static ROLL: Move = Move {
    clip: "Sword_Dash",
    keys: &[(0.0, 0.0), (0.06, 0.30), (0.40, 0.46), (0.56, 0.62)],
    over: &[
        (
            Ch::Hips,
            &[
                z(0.0),
                k(0.07, 0.0, -0.26, 0.04, Out),
                k(0.36, 0.0, -0.24, 0.08, Io),
                k(0.46, 0.0, -0.14, 0.0, Io),
                z(0.62),
            ],
        ),
        (
            Rot(Chest),
            &[
                z(0.0),
                k(0.07, 30.0, 0.0, 0.0, Out),
                k(0.36, 26.0, 0.0, 0.0, Io),
                z(0.60),
            ],
        ),
        (
            Rot(Head),
            &[
                z(0.0),
                k(0.07, -34.0, 0.0, 0.0, Out),
                k(0.36, -30.0, 0.0, 0.0, Io),
                z(0.60),
            ],
        ),
        (
            Rot(UpperR),
            &[
                z(0.0),
                k(0.08, 40.0, 0.0, -14.0, Out),
                k(0.38, 34.0, 0.0, -14.0, Io),
                z(0.58),
            ],
        ),
        (
            Rot(UpperL),
            &[
                z(0.0),
                k(0.08, 26.0, 0.0, 20.0, Out),
                k(0.38, 20.0, 0.0, 18.0, Io),
                z(0.58),
            ],
        ),
    ],
    len: 0.56,
    contact: 0.50,
    blend: 0.05,
    two_hands: false,
    plant: false,
    cues: &[(0.0, Cue::Dust(0.7)), (0.40, Cue::Dust(0.5))],
};
static SHOOT: Move = Move {
    clip: "Spell_Simple_Enter",
    keys: &[
        (0.0, 0.0),
        (0.13, 0.17),
        (0.27, 0.21),
        (0.33, 0.45),
        (0.38, 0.52),
        (0.55, 0.53),
    ],
    over: &[
        (
            Rot(Hips),
            &[
                z(0.0),
                k(0.23, 0.0, 26.0, 0.0, Io),
                k(0.33, 0.0, -20.0, 0.0, In),
                k(0.45, 0.0, -6.0, 0.0, Out),
                z(0.70),
            ],
        ),
        (
            Rot(Chest),
            &[
                z(0.0),
                k(0.23, -10.0, 34.0, 0.0, Io),
                k(0.29, -12.0, 38.0, 0.0, Io),
                k(0.33, 20.0, -30.0, 0.0, In),
                k(0.38, 22.0, -34.0, 0.0, Io),
                k(0.49, -16.0, -4.0, 0.0, Out),
                z(0.75),
            ],
        ),
        (
            Rot(Head),
            &[
                z(0.0),
                k(0.23, 4.0, -52.0, 0.0, Io),
                k(0.33, -10.0, 42.0, 0.0, In),
                k(0.49, 6.0, 8.0, 0.0, Io),
                z(0.75),
            ],
        ),
        (
            Rot(UpperL),
            &[
                z(0.0),
                k(0.25, 34.0, 0.0, 12.0, Io),
                k(0.33, 0.0, 0.0, 0.0, In),
                k(0.46, -34.0, 0.0, 10.0, Out),
                z(0.72),
            ],
        ),
        (
            Rot(UpperR),
            &[
                z(0.0),
                k(0.25, -18.0, 0.0, 0.0, Io),
                k(0.33, 42.0, 0.0, -14.0, In),
                k(0.53, 20.0, 0.0, -8.0, Io),
                z(0.75),
            ],
        ),
        (
            Ch::Hips,
            &[
                z(0.0),
                k(0.25, 0.0, -0.16, -0.20, Io),
                k(0.33, 0.0, -0.14, 0.30, In),
                k(0.38, 0.0, -0.15, 0.32, Io),
                k(0.51, 0.0, -0.05, -0.06, Out),
                z(0.75),
            ],
        ),
    ],
    len: 0.66,
    contact: 0.33,
    blend: 0.10,
    two_hands: false,
    ..PLAIN
};
/// gathers low, rises off the floor with the chest open, hangs, smashes down
static NOVA: Move = Move {
    clip: "Sword_Attack",
    keys: &[
        (0.0, 0.0),
        (0.21, 0.10),
        (0.44, 0.30),
        (0.53, 0.335),
        (0.82, 0.35),
        (0.90, 0.475),
        (0.95, 0.50),
        (1.45, 0.60),
        (1.8, 0.86),
        (2.2, 1.25),
    ],
    over: &[
        (
            Ch::Hips,
            &[
                z(0.0),
                k(0.24, 0.0, -0.17, -0.04, Io),
                k(0.44, 0.0, 0.03, 0.0, Io),
                k(0.82, 0.0, 0.03, -0.04, Io),
                k(0.90, 0.0, -0.12, 0.16, In),
                k(0.94, 0.0, -0.17, 0.18, Out),
                k(1.35, 0.0, -0.11, 0.15, Io),
                z(1.9),
            ],
        ),
        (
            Air,
            &[
                z(0.26),
                k(0.53, 0.0, 0.42, 0.0, Out),
                k(0.80, 0.0, 0.47, 0.0, Io),
                k(0.89, 0.0, 0.0, 0.0, In),
            ],
        ),
        (
            Rot(Chest),
            &[
                z(0.0),
                k(0.24, 26.0, -12.0, 0.0, Io),
                k(0.51, -26.0, 0.0, 0.0, Out),
                k(0.82, -32.0, 0.0, 0.0, Io),
                k(0.90, 26.0, 0.0, 0.0, In),
                k(1.35, 18.0, 0.0, 0.0, Io),
                z(1.95),
            ],
        ),
        (
            Rot(Head),
            &[
                z(0.0),
                k(0.24, 14.0, 0.0, 0.0, Io),
                k(0.51, -22.0, 0.0, 0.0, Io),
                k(0.82, -26.0, 0.0, 0.0, Io),
                k(0.90, 4.0, 0.0, 0.0, In),
                k(1.3, -18.0, 0.0, 0.0, Io),
                z(1.8),
            ],
        ),
        (
            Rot(UpperL),
            &[
                z(0.0),
                k(0.24, -20.0, 0.0, 0.0, Io),
                k(0.51, -128.0, 0.0, 34.0, Out),
                k(0.82, -138.0, 0.0, 38.0, Io),
                k(0.90, 30.0, 0.0, 34.0, In),
                k(1.35, 26.0, 0.0, 30.0, Io),
                z(1.8),
            ],
        ),
    ],
    len: 1.55,
    contact: 0.90,
    blend: 0.12,
    two_hands: false,
    plant: true,
    cues: &[(0.90, Cue::Dust(1.4))],
};
/// the bowl goes up from the belt, brim-full, over the head, and is emptied before the feet with the whole body
static POUR: Move = Move {
    clip: "Idle",
    keys: &[(0.0, 0.2), (1.0, 0.6)],
    over: &[
        (
            Ch::Hips,
            &[
                z(0.0),
                k(0.22, 0.0, -0.12, -0.08, Io),
                k(0.40, 0.0, 0.02, -0.12, Io),
                k(0.50, 0.0, -0.10, 0.14, In),
                k(0.80, 0.0, -0.06, 0.10, Io),
                z(1.05),
            ],
        ),
        (
            Rot(Chest),
            &[
                z(0.0),
                k(0.22, 14.0, 14.0, 0.0, Io),
                k(0.40, -26.0, 22.0, 0.0, Io),
                k(0.50, 22.0, -18.0, 0.0, In),
                k(0.62, 12.0, -10.0, 0.0, Out),
                k(0.72, 18.0, -14.0, 0.0, Io),
                z(1.05),
            ],
        ),
        (
            Rot(Head),
            &[
                z(0.0),
                k(0.40, -20.0, -14.0, 0.0, Io),
                k(0.50, 10.0, 10.0, 0.0, In),
                z(0.9),
            ],
        ),
        (
            Rot(UpperL),
            &[
                z(0.0),
                k(0.16, -40.0, 0.0, 14.0, Io),
                k(0.34, -158.0, 0.0, 12.0, Io),
                k(0.42, -160.0, 0.0, 12.0, Io),
                k(0.50, -72.0, 0.0, 10.0, In),
                k(0.66, -58.0, 0.0, 14.0, Out),
                k(0.98, -62.0, 0.0, 14.0, Io),
                z(1.22),
            ],
        ),
        (
            Rot(UpperR),
            &[
                z(0.0),
                k(0.40, 30.0, 0.0, -24.0, Io),
                k(0.50, 48.0, 0.0, -34.0, In),
                z(1.0),
            ],
        ),
        (
            StepL,
            &[
                z(0.0),
                k(0.40, 0.0, 0.10, 0.05, Io),
                k(0.50, 0.0, 0.0, 0.26, In),
                k(0.85, 0.0, 0.0, 0.26, Io),
                z(1.0),
            ],
        ),
    ],
    len: 1.0,
    contact: 0.50,
    blend: 0.10,
    two_hands: false,
    ..PLAIN
};
/// The scythe turn: low, the whole body goes round once with the blade far out.
static MOW: Move = Move {
    clip: "Sword_Regular_B",
    keys: &[
        (0.0, 0.0),
        (0.16, 0.17),
        (0.26, 0.24),
        (0.52, 0.31),
        (0.60, 0.35),
        (0.95, 0.52),
    ],
    over: &[
        (
            Ch::Hips,
            &[
                z(0.0),
                k(0.16, 0.0, -0.16, 0.0, Io),
                k(0.50, 0.0, -0.20, 0.0, Lin),
                k(0.70, 0.0, -0.10, 0.0, Io),
                z(0.95),
            ],
        ),
        (
            Rot(Hips),
            &[
                z(0.0),
                k(0.16, 0.0, 40.0, 0.0, Io),
                k(0.52, 0.0, -300.0, 0.0, Lin),
                k(0.72, 0.0, -360.0, 0.0, Out),
                k(3.0, 0.0, -360.0, 0.0, Lin),
            ],
        ),
        (
            Rot(Chest),
            &[
                z(0.0),
                k(0.16, 8.0, 22.0, 0.0, Io),
                k(0.40, 14.0, -20.0, 0.0, Io),
                z(0.85),
            ],
        ),
    ],
    len: 0.92,
    contact: 0.34,
    blend: 0.06,
    plant: false,
    cues: &[(0.18, Cue::Mow(3.0)), (0.20, Cue::Dust(0.9))],
    ..PLAIN
};
static RAISE: Move = Move {
    clip: "Fixing_Kneeling",
    keys: &[(0.0, 0.05), (0.30, 0.60), (0.45, 0.90), (3.0, 3.4)],
    len: 3.0,
    contact: 0.45,
    blend: 0.12,
    two_hands: false,
    ..PLAIN
};

static LID: Move = Move {
    clip: "Idle_Shield",
    keys: &[(0.0, 0.0), (2.4, 0.5)],
    over: &[
        (
            Rot(Chest),
            &[
                z(0.0),
                k(0.08, 14.0, 0.0, 0.0, Out),
                k(2.4, 14.0, 0.0, 0.0, Lin),
            ],
        ),
        (
            Rot(UpperR),
            &[
                z(0.0),
                k(0.08, -46.0, 0.0, 26.0, Out),
                k(2.4, -46.0, 0.0, 26.0, Lin),
            ],
        ),
        (
            Rot(UpperL),
            &[
                z(0.0),
                k(0.08, -50.0, 0.0, -20.0, Out),
                k(2.4, -50.0, 0.0, -20.0, Lin),
            ],
        ),
    ],
    len: 2.4,
    contact: 0.05,
    blend: 0.05,
    two_hands: false,
    plant: false,
    ..PLAIN
};
static THROW: Move = Move {
    clip: "OverhandThrow",
    keys: &[
        (0.0, 0.10),
        (0.18, 0.42),
        (0.26, 0.66),
        (0.40, 0.84),
        (0.70, 1.25),
    ],
    len: 0.70,
    contact: 0.24,
    blend: 0.06,
    two_hands: false,
    cues: &[(0.24, Cue::Dust(0.5))],
    ..PLAIN
};
static SOW: Move = Move {
    clip: "Spell_Simple_Shoot",
    keys: &[(0.0, 0.0), (0.12, 0.12), (0.24, 0.30), (0.50, 0.50)],
    over: &[(
        Rot(Chest),
        &[
            z(0.0),
            k(0.10, 0.0, 26.0, 0.0, Io),
            k(0.24, 8.0, -24.0, 0.0, Out),
            z(0.50),
        ],
    )],
    len: 0.50,
    contact: 0.16,
    blend: 0.06,
    two_hands: false,
    plant: false,
    ..PLAIN
};
static SET_DOWN: Move = Move {
    clip: "Fixing_Kneeling",
    keys: &[
        (0.0, 0.10),
        (0.24, 0.70),
        (0.42, 0.95),
        (0.60, 4.30),
        (0.85, 4.85),
    ],
    len: 0.85,
    contact: 0.30,
    blend: 0.08,
    two_hands: false,
    ..PLAIN
};

// --- hurt and dead ------------------------------------------------------------------------------------------------------------------
static HIT: Move = Move {
    clip: "Hit_Chest",
    keys: &[(0.0, 0.0), (0.12, 0.06), (0.45, 0.32)],
    len: 0.42,
    blend: 0.04,
    ..PLAIN
};
static STAGGER: Move = Move {
    clip: "Idle_Shield_Break",
    keys: &[
        (0.0, 0.03),
        (0.07, 0.16),
        (0.22, 0.27),
        (0.55, 0.55),
        (0.75, 0.75),
    ],
    len: 0.72,
    blend: 0.04,
    ..PLAIN
};
static KNEEL: Move = Move {
    clip: "Fixing_Kneeling",
    keys: &[(0.0, 0.05), (0.22, 0.45), (0.38, 0.80), (2.1, 1.4)],
    len: 1.8,
    blend: 0.08,
    two_hands: false,
    ..PLAIN
};
static RISE: Move = Move {
    clip: "Fixing_Kneeling",
    keys: &[(0.0, 4.25), (0.25, 4.45), (0.6, 4.85)],
    len: 0.6,
    blend: 0.15,
    ..PLAIN
};
static GETUP: Move = Move {
    clip: "LayToIdle",
    keys: &[(0.0, 0.0), (0.4, 0.45), (0.8, 0.95), (1.2, 1.50)],
    len: 1.2,
    blend: 0.10,
    two_hands: false,
    ..PLAIN
};
static COLLAPSE: Move = Move {
    clip: "Death01",
    keys: &[
        (0.0, 0.02),
        (0.10, 0.18),
        (0.45, 0.55),
        (0.62, 0.74),
        (0.85, 1.05),
        (1.05, 1.32),
        (1.7, 1.9),
        (2.2, 2.4),
    ],
    len: 1.0e9,
    blend: 0.06,
    two_hands: false,
    ..PLAIN
};

// --- foes: a wind-up that can be read, one fast cut, a recovery that can be punished ---------------------------------------------------
static CLAW: Move = Move {
    clip: "Zombie_Scratch",
    keys: &[
        (0.0, 0.0),
        (0.42, 0.40),
        (0.52, 0.44),
        (0.62, 0.62),
        (0.70, 0.70),
        (1.10, 1.20),
    ],
    over: &[
        (
            Ch::Hips,
            &[
                z(0.0),
                k(0.46, 0.0, -0.10, -0.16, Io),
                k(0.62, 0.0, -0.10, 0.26, In),
                k(0.80, 0.0, -0.08, 0.20, Io),
                z(1.1),
            ],
        ),
        (
            Rot(Chest),
            &[
                z(0.0),
                k(0.46, -26.0, 20.0, 0.0, Io),
                k(0.62, 34.0, -22.0, 0.0, In),
                k(0.80, 28.0, -16.0, 0.0, Io),
                z(1.1),
            ],
        ),
        (
            Rot(UpperR),
            &[
                z(0.0),
                k(0.46, -70.0, 0.0, -20.0, Io),
                k(0.62, -14.0, 40.0, 0.0, In),
                z(1.0),
            ],
        ),
        (
            Rot(Head),
            &[
                z(0.0),
                k(0.46, 20.0, -12.0, 0.0, Io),
                k(0.62, -24.0, 16.0, 0.0, In),
                z(1.0),
            ],
        ),
    ],
    len: 1.05,
    contact: 0.62,
    blend: 0.12,
    two_hands: false,
    cues: &[(0.55, Cue::Swipe(1.0))],
    ..PLAIN
};
static REAP: Move = Move {
    clip: "Sword_Regular_A",
    keys: &[
        (0.0, 0.0),
        (0.40, 0.14),
        (0.62, 0.172),
        (0.72, 0.238),
        (0.78, 0.29),
        (0.90, 0.35),
        (1.25, 0.43),
    ],
    over: &[
        (
            Ch::Hips,
            &[
                z(0.0),
                k(0.60, -0.04, -0.12, -0.16, Io),
                k(0.72, 0.05, -0.12, 0.24, In),
                k(0.95, 0.05, -0.09, 0.20, Io),
                z(1.25),
            ],
        ),
        (
            Rot(Chest),
            &[
                z(0.0),
                k(0.60, -8.0, -46.0, -10.0, Io),
                k(0.72, 16.0, 44.0, 6.0, In),
                k(0.95, 14.0, 52.0, 6.0, Out),
                z(1.3),
            ],
        ),
        (
            Rot(UpperR),
            &[z(0.0), k(0.60, -40.0, 0.0, -10.0, Io), z(0.74)],
        ),
    ],
    len: 1.20,
    contact: 0.72,
    blend: 0.14,
    two_hands: false,
    cues: &[(0.64, Cue::Swipe(-1.0))],
    ..PLAIN
};
static THRUST: Move = Move {
    clip: "Sword_Heavy_Combo",
    keys: &[
        (0.0, 2.20),
        (0.35, 2.30),
        (0.62, 2.46),
        (0.82, 2.545),
        (0.92, 2.68),
        (0.97, 2.71),
        (1.40, 3.0),
        (1.8, 3.7),
    ],
    over: &[
        (
            Ch::Hips,
            &[
                z(0.0),
                k(0.62, 0.0, -0.08, -0.16, Io),
                k(0.82, 0.0, 0.02, -0.20, Io),
                k(0.92, 0.0, -0.18, 0.24, In),
                k(1.30, 0.0, -0.15, 0.20, Io),
                z(1.7),
            ],
        ),
        (
            Rot(Chest),
            &[
                z(0.0),
                k(0.62, -20.0, -14.0, 0.0, Io),
                k(0.82, -32.0, -8.0, 0.0, Io),
                k(0.92, 24.0, 6.0, 0.0, In),
                k(1.30, 18.0, 0.0, 0.0, Io),
                z(1.7),
            ],
        ),
        (
            Rot(Head),
            &[
                z(0.0),
                k(0.82, 22.0, 0.0, 0.0, Io),
                k(0.95, -12.0, 0.0, 0.0, Io),
                z(1.6),
            ],
        ),
    ],
    len: 1.65,
    contact: 0.92,
    blend: 0.18,
    cues: &[(0.82, Cue::Chop(2.0)), (0.92, Cue::Dust(0.6))],
    ..PLAIN
};
static BASH: Move = Move {
    clip: "Shield_OneShot",
    keys: &[
        (0.0, 0.0),
        (0.45, 0.14),
        (0.60, 0.17),
        (0.70, 0.34),
        (0.76, 0.40),
        (1.2, 0.80),
    ],
    over: &[
        (
            Ch::Hips,
            &[
                z(0.0),
                k(0.58, 0.0, -0.14, -0.20, Io),
                k(0.70, 0.0, -0.10, 0.32, In),
                k(0.95, 0.0, -0.08, 0.26, Io),
                z(1.2),
            ],
        ),
        (
            Rot(Chest),
            &[
                z(0.0),
                k(0.58, 14.0, 30.0, 0.0, Io),
                k(0.70, 10.0, -26.0, 0.0, In),
                k(0.95, 6.0, -20.0, 0.0, Io),
                z(1.2),
            ],
        ),
        (
            Rot(UpperL),
            &[
                z(0.0),
                k(0.58, 10.0, 0.0, 10.0, Io),
                k(0.70, -40.0, 0.0, 0.0, In),
                k(0.95, -32.0, 0.0, 0.0, Io),
                z(1.2),
            ],
        ),
    ],
    len: 1.20,
    contact: 0.70,
    blend: 0.14,
    two_hands: false,
    cues: &[(0.70, Cue::Dust(0.7))],
    ..PLAIN
};
static FLING: Move = Move {
    clip: "OverhandThrow",
    keys: &[
        (0.0, 0.0),
        (0.45, 0.42),
        (0.68, 0.50),
        (0.80, 0.66),
        (0.88, 0.76),
        (1.35, 1.25),
    ],
    over: &[
        (
            Ch::Hips,
            &[
                z(0.0),
                k(0.64, 0.0, -0.06, -0.16, Io),
                k(0.80, 0.0, -0.10, 0.20, In),
                z(1.3),
            ],
        ),
        (
            Rot(Chest),
            &[
                z(0.0),
                k(0.64, -22.0, -20.0, 0.0, Io),
                k(0.80, 22.0, 18.0, 0.0, In),
                z(1.3),
            ],
        ),
    ],
    len: 1.30,
    contact: 0.80,
    blend: 0.16,
    two_hands: false,
    ..PLAIN
};
static CHANT: Move = Move {
    clip: "Spell_Simple_Idle",
    keys: &[(0.0, 0.0), (2.1, 2.1)],
    over: &[
        (
            Rot(Chest),
            &[
                z(0.0),
                k(0.5, -16.0, 0.0, 0.0, Io),
                k(1.0, -10.0, 8.0, 0.0, Io),
                k(1.5, -16.0, -8.0, 0.0, Io),
                z(2.0),
            ],
        ),
        (
            Rot(UpperL),
            &[
                z(0.0),
                k(0.5, -60.0, 0.0, 40.0, Io),
                k(1.6, -70.0, 0.0, 44.0, Io),
                z(2.0),
            ],
        ),
        (
            Rot(UpperR),
            &[
                z(0.0),
                k(0.5, -60.0, 0.0, -40.0, Io),
                k(1.6, -70.0, 0.0, -44.0, Io),
                z(2.0),
            ],
        ),
        (
            Rot(Head),
            &[
                z(0.0),
                k(0.5, -26.0, 0.0, 0.0, Io),
                k(1.6, -30.0, 0.0, 0.0, Io),
                z(2.0),
            ],
        ),
    ],
    len: 2.0,
    contact: 1.0,
    blend: 0.2,
    two_hands: false,
    ..PLAIN
};

// --- the Wheelbearer. The free clips have nothing for a two-metre man who fights with a breaking wheel, so these are posed by hand: the wheel is
// keyed in the space of the body, the hands hold it (IK), hips and chest carry the weight, the feet step. Wheel radius 0.82 m plus spikes.
const BACK: [f32; 3] = [0.0, 1.66, -0.40];
const BACK_ROT: [f32; 3] = [-20.0, 0.0, 0.0];

/// Kneels under the wheel, head down; a hand comes off the floor; he looks up into the light, stands and lets the wheel strike the stones.
static W_INTRO: Move = Move {
    clip: "Idle",
    keys: &[(0.0, 0.0), (4.2, 2.4)],
    over: &[
        (
            Ch::Hips,
            &[
                k(0.0, 0.0, -0.46, 0.0, Io),
                k(0.9, 0.0, -0.46, 0.0, Io),
                k(1.5, 0.0, -0.40, 0.05, Io),
                k(2.2, 0.0, -0.05, 0.02, Io),
                k(2.6, 0.0, 0.03, -0.06, Io),
                k(3.4, 0.0, -0.04, -0.02, Io),
                z(4.0),
            ],
        ),
        (
            StepL,
            &[
                k(0.0, 0.10, 0.0, 0.24, Io),
                k(2.0, 0.10, 0.0, 0.24, Io),
                z(2.5),
            ],
        ),
        (
            StepR,
            &[
                k(0.0, -0.10, 0.02, -0.34, Io),
                k(1.7, -0.10, 0.02, -0.34, Io),
                k(2.0, -0.10, 0.12, -0.10, Io),
                k(2.3, -0.10, 0.0, 0.0, In),
            ],
        ),
        (
            Rot(Spine),
            &[
                k(0.0, 26.0, 0.0, 0.0, Io),
                k(1.0, 24.0, 0.0, 0.0, Io),
                k(2.2, 6.0, 0.0, 0.0, Io),
                k(2.7, -10.0, 0.0, 0.0, Io),
                z(3.8),
            ],
        ),
        (
            Rot(Chest),
            &[
                k(0.0, 34.0, 0.0, 0.0, Io),
                k(0.9, 32.0, 0.0, 0.0, Io),
                k(1.5, 10.0, 0.0, 0.0, Io),
                k(2.2, 6.0, 0.0, 0.0, Io),
                k(2.7, -26.0, 0.0, 0.0, Io),
                k(3.3, -24.0, 0.0, 0.0, Io),
                z(4.0),
            ],
        ),
        // the face: down, then up to the camera and kept there
        (
            Rot(Head),
            &[
                k(0.0, 34.0, 0.0, 0.0, Io),
                k(0.8, 34.0, 0.0, 0.0, Io),
                k(1.4, -52.0, 0.0, 0.0, Out),
                k(2.2, -40.0, 0.0, 0.0, Io),
                k(2.7, -26.0, 0.0, 10.0, Io),
                k(3.0, -28.0, 0.0, -10.0, Io),
                k(3.3, -26.0, 0.0, 6.0, Io),
                k(4.0, -8.0, 0.0, 0.0, Io),
            ],
        ),
        (
            Rot(UpperL),
            &[
                k(0.0, -26.0, 0.0, -20.0, Io),
                k(1.6, -26.0, 0.0, -20.0, Io),
                k(2.7, -36.0, 0.0, 44.0, Io),
                k(3.3, -30.0, 0.0, 48.0, Io),
                z(4.0),
            ],
        ),
        (
            Rot(UpperR),
            &[
                k(0.0, -34.0, 0.0, 16.0, Io),
                k(1.6, -34.0, 0.0, 16.0, Io),
                k(2.7, -36.0, 0.0, -44.0, Io),
                k(3.3, -30.0, 0.0, -48.0, Io),
                z(4.0),
            ],
        ),
    ],
    len: 4.1,
    contact: 2.7,
    blend: 0.0,
    two_hands: false,
    plant: true,
    cues: &[(2.28, Cue::Dust(1.2))],
};
/// Reach back, heave it over the head, hang, drop everything; it sticks in the floor and has to be torn free.
static W_SLAM: Move = Move {
    clip: "Idle",
    keys: &[(0.0, 0.2), (2.6, 1.6)],
    over: &[
        (
            WheelHold,
            &[
                z(0.0),
                z(0.20),
                k(0.42, 1.0, 0.0, 0.0, Io),
                k(2.25, 1.0, 0.0, 0.0, Io),
                z(2.60),
            ],
        ),
        (
            WheelPos,
            &[
                (0.0, BACK, Io),
                (0.24, BACK, Io),
                k(0.46, 0.0, 2.10, -0.55, Io),
                k(0.72, 0.0, 2.42, -0.30, Io),
                k(0.95, 0.0, 2.48, -0.52, Io),
                k(1.06, 0.0, 0.78, 1.30, In),
                k(1.12, 0.0, 0.72, 1.32, Out),
                k(1.52, 0.0, 0.74, 1.32, Io),
                k(1.62, 0.0, 0.82, 1.22, In),
                k(1.72, 0.0, 0.74, 1.30, Io),
                k(1.96, 0.0, 1.10, 0.95, Out),
                k(2.30, 0.0, 1.95, -0.10, Io),
                (2.60, BACK, Io),
            ],
        ),
        (
            WheelRot,
            &[
                (0.0, BACK_ROT, Io),
                (0.24, BACK_ROT, Io),
                k(0.72, 0.0, 90.0, 0.0, Io),
                k(0.95, 0.0, 90.0, 22.0, Io),
                k(1.06, 0.0, 62.0, -70.0, In),
                k(1.96, 0.0, 62.0, -80.0, Io),
                k(2.30, 0.0, 60.0, 0.0, Io),
                (2.60, BACK_ROT, Io),
            ],
        ),
        (
            Grip,
            &[
                z(0.0),
                k(0.24, 1.0, 1.0, 0.0, Io),
                k(2.35, 1.0, 1.0, 0.0, Io),
                z(2.60),
            ],
        ),
        (
            HandL,
            &[
                k(0.0, 0.34, 0.22, 0.24, Io),
                k(0.30, 0.34, 0.22, 0.24, Io),
                k(0.72, 0.16, -0.62, 0.42, Io),
                k(0.95, 0.16, -0.62, 0.50, Io),
                k(1.06, 0.16, 0.44, -0.66, In),
                k(1.96, 0.16, 0.44, -0.62, Io),
                k(2.45, 0.34, 0.22, 0.24, Io),
            ],
        ),
        (
            HandR,
            &[
                k(0.0, -0.34, 0.22, 0.24, Io),
                k(0.30, -0.34, 0.22, 0.24, Io),
                k(0.72, -0.16, -0.62, 0.42, Io),
                k(0.95, -0.16, -0.62, 0.50, Io),
                k(1.06, -0.16, 0.44, -0.66, In),
                k(1.96, -0.16, 0.44, -0.62, Io),
                k(2.45, -0.34, 0.22, 0.24, Io),
            ],
        ),
        (
            Ch::Hips,
            &[
                z(0.0),
                k(0.28, 0.0, -0.16, 0.02, Io),
                k(0.72, 0.0, 0.02, -0.12, Io),
                k(0.95, 0.0, 0.05, -0.24, Io),
                k(1.06, 0.0, -0.26, 0.26, In),
                k(1.14, 0.0, -0.34, 0.30, Out),
                k(1.52, 0.0, -0.28, 0.24, Io),
                k(1.62, 0.0, -0.16, 0.02, In),
                k(1.72, 0.0, -0.24, 0.12, Io),
                k(1.96, 0.0, -0.06, -0.12, Out),
                z(2.5),
            ],
        ),
        (
            Rot(Spine),
            &[
                z(0.0),
                k(0.28, 14.0, 0.0, 0.0, Io),
                k(0.95, -14.0, 0.0, 0.0, Io),
                k(1.06, 8.0, 0.0, 0.0, In),
                k(1.52, 8.0, 0.0, 0.0, Io),
                k(1.96, 0.0, 0.0, 0.0, Out),
            ],
        ),
        (
            Rot(Chest),
            &[
                z(0.0),
                k(0.28, 16.0, 0.0, 0.0, Io),
                k(0.72, -14.0, 0.0, 0.0, Io),
                k(0.95, -28.0, 0.0, 0.0, Io),
                k(1.06, 12.0, 0.0, 0.0, In),
                k(1.14, 16.0, 0.0, 0.0, Out),
                k(1.52, 12.0, 0.0, 0.0, Io),
                k(1.62, 6.0, 8.0, 0.0, In),
                k(1.72, 22.0, 0.0, 0.0, Io),
                k(1.96, -12.0, 0.0, 0.0, Out),
                z(2.5),
            ],
        ),
        (
            Rot(Head),
            &[
                z(0.0),
                k(0.28, -10.0, 0.0, 0.0, Io),
                k(0.95, 26.0, 0.0, 0.0, Io),
                k(1.06, -24.0, 0.0, 0.0, In),
                k(1.60, -36.0, 14.0, 0.0, Io),
                z(2.4),
            ],
        ),
        (
            StepL,
            &[
                z(0.0),
                k(0.80, 0.06, 0.16, 0.10, Io),
                k(1.02, 0.08, 0.0, 0.38, In),
                k(2.0, 0.08, 0.0, 0.38, Io),
                k(2.2, 0.04, 0.08, 0.16, Io),
                z(2.4),
            ],
        ),
        (
            StepR,
            &[
                z(0.0),
                k(0.30, -0.06, 0.06, -0.12, Io),
                k(0.42, -0.08, 0.0, -0.26, Io),
                k(2.2, -0.08, 0.0, -0.26, Io),
                z(2.55),
            ],
        ),
    ],
    len: 2.6,
    contact: 1.06,
    blend: 0.18,
    two_hands: false,
    plant: true,
    cues: &[
        (0.42, Cue::Dust(0.6)),
        (0.98, Cue::Chop(3.3)),
        (1.06, Cue::Quake),
    ],
};
/// Draws the wheel flat behind the right hip, then one long turn of the whole body; the momentum drags him a step further.
static W_SWEEP: Move = Move {
    clip: "Idle",
    keys: &[(0.0, 0.2), (2.4, 1.6)],
    over: &[
        (
            WheelHold,
            &[
                z(0.0),
                z(0.16),
                k(0.36, 1.0, 0.0, 0.0, Io),
                k(2.0, 1.0, 0.0, 0.0, Io),
                z(2.35),
            ],
        ),
        (
            WheelPos,
            &[
                (0.0, BACK, Io),
                (0.20, BACK, Io),
                k(0.45, -0.75, 1.50, -0.45, Io),
                k(0.92, -0.98, 1.08, -0.55, Io),
                k(1.00, -1.18, 1.02, 0.42, In),
                k(1.08, -0.15, 0.98, 1.32, Lin),
                k(1.17, 1.12, 1.02, 0.62, Lin),
                k(1.34, 1.12, 1.14, -0.42, Out),
                k(1.62, 1.02, 1.16, -0.50, Io),
                k(2.05, 0.35, 1.70, -0.45, Io),
                (2.35, BACK, Io),
            ],
        ),
        (
            WheelRot,
            &[
                (0.0, BACK_ROT, Io),
                (0.20, BACK_ROT, Io),
                k(0.50, -60.0, 30.0, 0.0, Io),
                k(0.92, -82.0, 40.0, 0.0, Io),
                k(1.08, -88.0, 170.0, 0.0, Lin),
                k(1.34, -80.0, 330.0, 0.0, Out),
                k(1.62, -76.0, 350.0, 0.0, Io),
                (2.35, [-20.0, 360.0, 0.0], Io),
            ],
        ),
        (
            Grip,
            &[
                z(0.0),
                k(0.24, 1.0, 1.0, 0.0, Io),
                k(0.40, 1.0, 1.0, 0.0, Io),
                k(2.05, 1.0, 1.0, 0.0, Io),
                z(2.35),
            ],
        ),
        (
            HandR,
            &[
                k(0.0, -0.34, 0.22, 0.24, Io),
                k(0.24, -0.34, 0.22, 0.24, Io),
                k(0.50, 0.20, 0.05, 0.50, Io),
                k(0.92, 0.38, 0.04, 0.44, Io),
                k(1.00, 0.55, 0.04, 0.0, In),
                k(1.08, -0.10, 0.04, -0.58, Lin),
                k(1.17, -0.55, 0.04, -0.15, Lin),
                k(1.34, -0.46, 0.04, 0.36, Out),
                k(1.7, -0.46, 0.04, 0.36, Io),
                k(2.2, -0.34, 0.22, 0.24, Io),
            ],
        ),
        (
            HandL,
            &[
                k(0.0, 0.34, 0.22, 0.24, Io),
                k(0.24, 0.34, 0.22, 0.24, Io),
                k(0.50, 0.50, 0.05, 0.30, Io),
                k(0.92, 0.55, 0.04, 0.30, Io),
                k(1.00, 0.52, 0.04, -0.20, In),
                k(1.08, 0.12, 0.04, -0.58, Lin),
                k(1.17, -0.42, 0.04, -0.36, Lin),
                k(1.34, -0.55, 0.04, 0.16, Out),
                k(1.7, -0.55, 0.04, 0.16, Io),
                k(2.2, 0.34, 0.22, 0.24, Io),
            ],
        ),
        (
            Ch::Hips,
            &[
                z(0.0),
                k(0.45, -0.08, -0.12, -0.06, Io),
                k(0.92, -0.16, -0.24, -0.12, Io),
                k(1.08, 0.04, -0.22, 0.16, In),
                k(1.30, 0.14, -0.18, 0.08, Out),
                k(1.62, 0.12, -0.14, 0.04, Io),
                z(2.2),
            ],
        ),
        (
            Rot(Hips),
            &[
                z(0.0),
                k(0.92, 0.0, -34.0, 0.0, Io),
                k(1.17, 0.0, 34.0, 0.0, In),
                k(1.62, 0.0, 26.0, 0.0, Io),
                z(2.2),
            ],
        ),
        (
            Rot(Chest),
            &[
                z(0.0),
                k(0.45, 8.0, -26.0, 0.0, Io),
                k(0.92, 14.0, -58.0, 6.0, Io),
                k(1.08, 18.0, 4.0, 0.0, In),
                k(1.22, 14.0, 56.0, -8.0, Lin),
                k(1.40, 10.0, 66.0, -10.0, Out),
                k(1.62, 8.0, 56.0, -6.0, Io),
                z(2.2),
            ],
        ),
        (
            Rot(Head),
            &[
                z(0.0),
                k(0.92, -18.0, 54.0, 0.0, Io),
                k(1.17, -14.0, -30.0, 0.0, In),
                k(1.62, -20.0, -46.0, 0.0, Io),
                z(2.2),
            ],
        ),
        (
            StepR,
            &[
                z(0.0),
                k(0.40, -0.16, 0.10, -0.10, Io),
                k(0.55, -0.22, 0.0, -0.18, In),
                k(1.10, -0.22, 0.0, -0.18, Io),
                k(1.24, -0.10, 0.14, 0.16, Io),
                k(1.36, -0.04, 0.0, 0.34, In),
                k(1.95, -0.04, 0.0, 0.34, Io),
                k(2.1, -0.02, 0.08, 0.14, Io),
                z(2.25),
            ],
        ),
        (
            StepL,
            &[
                z(0.0),
                k(0.70, 0.10, 0.08, 0.06, Io),
                k(0.84, 0.16, 0.0, 0.12, In),
                k(1.95, 0.16, 0.0, 0.12, Io),
                z(2.3),
            ],
        ),
    ],
    len: 2.35,
    contact: 1.08,
    blend: 0.18,
    two_hands: false,
    plant: true,
    cues: &[
        (0.55, Cue::Dust(0.6)),
        (0.98, Cue::Whirl),
        (1.36, Cue::Dust(0.9)),
    ],
};
/// Sets the wheel on its rim beside him, draws it back with the whole body and bowls it. From the contact on the wheel is a thing of its own.
static W_ROLL: Move = Move {
    clip: "Idle",
    keys: &[(0.0, 0.2), (2.0, 1.4)],
    over: &[
        (
            WheelHold,
            &[
                z(0.0),
                z(0.16),
                k(0.36, 1.0, 0.0, 0.0, Io),
                k(1.099, 1.0, 0.0, 0.0, Io),
                k(1.10, -1.0, 0.0, 0.0, Io),
                k(9.0, -1.0, 0.0, 0.0, Io),
            ],
        ),
        (
            WheelPos,
            &[
                (0.0, BACK, Io),
                (0.20, BACK, Io),
                k(0.42, -0.62, 1.50, -0.20, Io),
                k(0.60, -0.62, 0.86, 0.12, In),
                k(0.98, -0.62, 0.86, -0.62, Io),
                k(1.10, -0.55, 0.86, 1.05, In),
            ],
        ),
        (
            WheelRot,
            &[
                (0.0, BACK_ROT, Io),
                (0.20, BACK_ROT, Io),
                k(0.60, 0.0, 90.0, 0.0, Io),
                k(0.98, 0.0, 90.0, 52.0, Io),
                k(1.10, 0.0, 90.0, -66.0, In),
            ],
        ),
        (
            Grip,
            &[
                z(0.0),
                k(0.24, 1.0, 1.0, 0.0, Io),
                k(1.08, 1.0, 1.0, 0.0, Io),
                z(1.14),
            ],
        ),
        (
            HandR,
            &[
                k(0.0, -0.34, 0.22, 0.24, Io),
                k(0.24, -0.34, 0.22, 0.24, Io),
                k(0.60, 0.06, 0.66, -0.36, Io),
                k(1.10, 0.06, 0.60, -0.52, Io),
            ],
        ),
        (
            HandL,
            &[
                k(0.0, 0.34, 0.22, 0.24, Io),
                k(0.24, 0.34, 0.22, 0.24, Io),
                k(0.60, 0.14, 0.72, 0.16, Io),
                k(1.10, 0.14, 0.66, -0.36, Io),
            ],
        ),
        (
            Ch::Hips,
            &[
                z(0.0),
                k(0.42, -0.04, -0.06, -0.04, Io),
                k(0.62, -0.06, -0.22, 0.0, In),
                k(0.98, -0.08, -0.26, -0.26, Io),
                k(1.10, 0.0, -0.24, 0.32, In),
                k(1.30, 0.0, -0.20, 0.36, Out),
                k(1.60, 0.0, -0.14, 0.24, Io),
                z(2.0),
            ],
        ),
        (
            Rot(Chest),
            &[
                z(0.0),
                k(0.62, 22.0, -16.0, 0.0, In),
                k(0.98, 24.0, -40.0, 0.0, Io),
                k(1.10, 34.0, 26.0, 0.0, In),
                k(1.30, 30.0, 34.0, 0.0, Out),
                k(1.60, 18.0, 20.0, 0.0, Io),
                z(2.0),
            ],
        ),
        (
            Rot(Head),
            &[
                z(0.0),
                k(0.98, -24.0, 36.0, 0.0, Io),
                k(1.10, -34.0, -20.0, 0.0, In),
                k(1.60, -34.0, -14.0, 0.0, Io),
                z(2.0),
            ],
        ),
        (
            Rot(UpperR),
            &[
                z(0.0),
                z(1.09),
                k(1.20, -64.0, 0.0, 0.0, Out),
                k(1.55, -48.0, 0.0, 0.0, Io),
                z(2.0),
            ],
        ),
        (
            Rot(LowerR),
            &[z(0.0), z(1.09), k(1.20, 24.0, 0.0, 0.0, Out), z(1.8)],
        ),
        (
            StepL,
            &[
                z(0.0),
                k(0.98, 0.04, 0.14, 0.12, Io),
                k(1.08, 0.06, 0.0, 0.46, In),
                k(1.65, 0.06, 0.0, 0.46, Io),
                k(1.8, 0.02, 0.08, 0.2, Io),
                z(1.95),
            ],
        ),
        (
            StepR,
            &[
                z(0.0),
                k(0.50, -0.04, 0.08, -0.10, Io),
                k(0.62, -0.06, 0.0, -0.24, In),
                k(1.7, -0.06, 0.0, -0.24, Io),
                z(2.0),
            ],
        ),
    ],
    len: 2.0,
    contact: 1.10,
    blend: 0.18,
    two_hands: false,
    plant: true,
    cues: &[(0.60, Cue::Dust(0.8)), (1.10, Cue::Dust(0.8))],
};
/// The wheel comes home: it is caught low, its weight pushes him back, and it swings up on his back.
static W_CATCH: Move = Move {
    clip: "Idle",
    keys: &[(0.0, 0.2), (1.3, 1.0)],
    over: &[
        (
            WheelHold,
            &[
                k(0.0, 1.0, 0.0, 0.0, Io),
                k(0.75, 1.0, 0.0, 0.0, Io),
                z(1.10),
            ],
        ),
        (
            WheelPos,
            &[
                k(0.0, -0.10, 0.86, 1.15, Io),
                k(0.14, -0.10, 0.88, 0.78, Out),
                k(0.34, -0.10, 0.92, 0.86, Io),
                k(0.80, -0.20, 1.95, -0.10, Io),
                (1.10, BACK, Io),
            ],
        ),
        (
            WheelRot,
            &[
                k(0.0, 0.0, 90.0, 60.0, Io),
                k(0.34, 0.0, 90.0, 0.0, Out),
                k(0.80, 0.0, 40.0, 0.0, Io),
                (1.10, BACK_ROT, Io),
            ],
        ),
        (
            Grip,
            &[
                k(0.0, 1.0, 1.0, 0.0, Io),
                k(0.80, 1.0, 1.0, 0.0, Io),
                z(1.10),
            ],
        ),
        (
            HandL,
            &[
                k(0.0, 0.20, 0.10, -0.70, Io),
                k(0.40, 0.20, 0.10, -0.70, Io),
                k(0.9, 0.34, 0.22, 0.24, Io),
            ],
        ),
        (
            HandR,
            &[
                k(0.0, -0.20, 0.10, -0.70, Io),
                k(0.40, -0.20, 0.10, -0.70, Io),
                k(0.9, -0.34, 0.22, 0.24, Io),
            ],
        ),
        (
            Ch::Hips,
            &[
                k(0.0, 0.0, -0.18, 0.16, Io),
                k(0.14, 0.0, -0.26, -0.26, Out),
                k(0.34, 0.0, -0.22, -0.14, Io),
                z(1.0),
            ],
        ),
        (
            Rot(Chest),
            &[
                k(0.0, 28.0, 0.0, 0.0, Io),
                k(0.14, 8.0, 0.0, 0.0, Out),
                k(0.34, 26.0, 0.0, 0.0, Io),
                k(0.8, -12.0, 0.0, 0.0, Io),
                z(1.1),
            ],
        ),
        (
            StepR,
            &[
                z(0.0),
                k(0.06, -0.08, 0.06, -0.2, Io),
                k(0.14, -0.10, 0.0, -0.40, In),
                k(0.7, -0.10, 0.0, -0.40, Io),
                z(1.0),
            ],
        ),
    ],
    len: 1.15,
    contact: 0.10,
    blend: 0.06,
    two_hands: false,
    plant: true,
    cues: &[(0.04, Cue::Dust(1.2))],
};
/// Second phase. Doubles over, tears the wheel off, holds it flat above his head like a crown and roars at the sky while the rim catches fire.
const W_PHASE_MOVE: Move = Move {
    clip: "Idle",
    keys: &[(0.0, 0.2), (4.0, 2.2)],
    over: &[
        (
            WheelHold,
            &[
                z(0.0),
                z(0.70),
                k(0.95, 1.0, 0.0, 0.0, Io),
                k(3.25, 1.0, 0.0, 0.0, Io),
                z(3.70),
            ],
        ),
        (
            WheelPos,
            &[
                (0.0, BACK, Io),
                (0.75, BACK, Io),
                k(1.15, 0.0, 1.95, -0.50, Io),
                k(1.55, 0.0, 2.36, -0.42, Out),
                k(1.70, 0.0, 2.30, -0.42, Io),
                k(2.70, 0.0, 2.36, -0.42, Io),
                k(3.10, 0.0, 2.10, -0.46, Io),
                (3.70, BACK, Io),
            ],
        ),
        // held up behind the head like a halo, turning: the face stays free
        (
            WheelRot,
            &[
                (0.0, BACK_ROT, Io),
                (0.75, BACK_ROT, Io),
                k(1.55, -6.0, 0.0, 30.0, Out),
                k(2.70, -6.0, 0.0, 200.0, Io),
                k(3.10, -12.0, 0.0, 216.0, Io),
                (3.70, [-20.0, 0.0, 216.0], Io),
            ],
        ),
        (
            Grip,
            &[
                z(0.0),
                z(0.55),
                k(0.78, 1.0, 1.0, 0.0, Io),
                k(3.40, 1.0, 1.0, 0.0, Io),
                z(3.70),
            ],
        ),
        (
            HandL,
            &[
                k(0.0, 0.34, 0.22, 0.24, Io),
                k(0.8, 0.34, 0.22, 0.24, Io),
                k(1.55, 0.62, -0.42, 0.20, Io),
                k(3.0, 0.62, -0.42, 0.20, Io),
                k(3.6, 0.34, 0.22, 0.24, Io),
            ],
        ),
        (
            HandR,
            &[
                k(0.0, -0.34, 0.22, 0.24, Io),
                k(0.8, -0.34, 0.22, 0.24, Io),
                k(1.55, -0.62, -0.42, 0.20, Io),
                k(3.0, -0.62, -0.42, 0.20, Io),
                k(3.6, -0.34, 0.22, 0.24, Io),
            ],
        ),
        (
            Ch::Hips,
            &[
                z(0.0),
                k(0.18, 0.0, -0.30, -0.12, Out),
                k(0.70, 0.0, -0.34, -0.04, Io),
                k(1.15, 0.0, -0.22, 0.0, Io),
                k(1.55, 0.0, 0.04, 0.02, Out),
                k(2.75, 0.0, 0.0, 0.0, Io),
                z(3.6),
            ],
        ),
        (
            Rot(Spine),
            &[
                z(0.0),
                k(0.18, 20.0, 0.0, 0.0, Out),
                k(0.70, 28.0, 0.0, 0.0, Io),
                k(1.55, -8.0, 0.0, 0.0, Out),
                k(2.75, -10.0, 0.0, 0.0, Io),
                z(3.6),
            ],
        ),
        (
            Rot(Chest),
            &[
                z(0.0),
                k(0.18, 26.0, 10.0, 0.0, Out),
                k(0.70, 34.0, 0.0, 0.0, Io),
                k(1.55, -16.0, 0.0, 0.0, Out),
                k(2.75, -20.0, 0.0, 0.0, Io),
                z(3.6),
            ],
        ),
        (
            Rot(Head),
            &[
                z(0.0),
                k(0.18, 24.0, 0.0, 0.0, Out),
                k(0.70, 20.0, 0.0, 0.0, Io),
                k(1.55, -30.0, 0.0, 0.0, Out),
                k(1.85, -34.0, 0.0, 9.0, Io),
                k(2.15, -34.0, 0.0, -9.0, Io),
                k(2.45, -34.0, 0.0, 8.0, Io),
                k(2.75, -30.0, 0.0, 0.0, Io),
                z(3.6),
            ],
        ),
        (
            StepL,
            &[
                z(0.0),
                k(0.30, 0.12, 0.0, 0.10, Io),
                k(3.2, 0.12, 0.0, 0.10, Io),
                z(3.6),
            ],
        ),
        (
            StepR,
            &[
                z(0.0),
                k(0.30, -0.12, 0.0, -0.10, Io),
                k(3.2, -0.12, 0.0, -0.10, Io),
                z(3.7),
            ],
        ),
    ],
    len: 3.7,
    contact: 1.55,
    blend: 0.10,
    two_hands: false,
    plant: true,
    cues: &[(0.16, Cue::Dust(1.0)), (1.55, Cue::Ignite)],
};
static W_PHASE: Move = W_PHASE_MOVE;
/// The wheel lies flat above him like a crown: nobody is hidden behind it, whichever way he looks.
static W_CALL: Move = Move {
    over: &[
        (
            WheelPos,
            &[
                (0.0, BACK, Io),
                (0.45, BACK, Io),
                k(0.80, 0.0, 2.30, -0.30, Io),
                k(1.05, 0.0, 2.86, 0.0, Out),
                k(1.70, 0.0, 2.80, 0.0, Io),
                k(2.50, 0.0, 2.84, 0.0, Io),
                k(3.05, 0.0, 2.20, -0.40, Io),
                (3.70, BACK, Io),
            ],
        ),
        (
            WheelRot,
            &[
                (0.0, BACK_ROT, Io),
                (0.45, BACK_ROT, Io),
                k(1.02, -84.0, 0.0, 30.0, Out),
                k(2.50, -84.0, 0.0, 230.0, Io),
                k(3.05, -40.0, 0.0, 250.0, Io),
                (3.70, [-20.0, 0.0, 250.0], Io),
            ],
        ),
        W_PHASE_MOVE.over[0],
        W_PHASE_MOVE.over[3],
        W_PHASE_MOVE.over[4],
        W_PHASE_MOVE.over[5],
        W_PHASE_MOVE.over[6],
        W_PHASE_MOVE.over[7],
        W_PHASE_MOVE.over[8],
        W_PHASE_MOVE.over[9],
        W_PHASE_MOVE.over[10],
        W_PHASE_MOVE.over[11],
    ],
    cues: &[(0.16, Cue::Dust(1.0)), (1.55, Cue::Dust(1.6))],
    ..W_PHASE_MOVE
};
/// Head down behind the wheel, both hands on the rim; two steps back, then he runs. The game moves him.
static W_CHARGE: Move = Move {
    clip: "Idle",
    keys: &[(0.0, 0.2), (2.8, 1.6)],
    over: &[
        (
            WheelHold,
            &[
                z(0.0),
                z(0.16),
                k(0.40, 1.0, 0.0, 0.0, Io),
                k(1.95, 1.0, 0.0, 0.0, Io),
                z(2.5),
            ],
        ),
        (
            WheelPos,
            &[
                (0.0, BACK, Io),
                (0.20, BACK, Io),
                k(0.45, -0.45, 1.55, 0.35, Io),
                k(0.62, 0.0, 1.02, 0.72, In),
                k(0.95, 0.0, 1.02, 0.55, Io),
                k(1.05, 0.0, 0.98, 0.95, In),
                k(1.75, 0.0, 0.98, 0.95, Io),
                k(2.1, 0.0, 1.70, 0.30, Io),
                (2.5, BACK, Io),
            ],
        ),
        (
            WheelRot,
            &[
                (0.0, BACK_ROT, Io),
                (0.20, BACK_ROT, Io),
                k(0.62, 8.0, 0.0, 0.0, Io),
                k(1.05, 14.0, 0.0, 0.0, In),
                k(1.75, 14.0, 0.0, 260.0, Lin),
                k(2.1, 0.0, 0.0, 270.0, Io),
                (2.5, [-20.0, 0.0, 270.0], Io),
            ],
        ),
        (
            Grip,
            &[
                z(0.0),
                k(0.30, 1.0, 1.0, 0.0, Io),
                k(2.15, 1.0, 1.0, 0.0, Io),
                z(2.45),
            ],
        ),
        (
            HandL,
            &[
                k(0.0, 0.34, 0.22, 0.24, Io),
                k(0.62, 0.52, 0.10, -0.16, Io),
                k(2.0, 0.52, 0.10, -0.16, Io),
                k(2.4, 0.34, 0.22, 0.24, Io),
            ],
        ),
        (
            HandR,
            &[
                k(0.0, -0.34, 0.22, 0.24, Io),
                k(0.62, -0.52, 0.10, -0.16, Io),
                k(2.0, -0.52, 0.10, -0.16, Io),
                k(2.4, -0.34, 0.22, 0.24, Io),
            ],
        ),
        (
            Ch::Hips,
            &[
                z(0.0),
                k(0.62, 0.0, -0.20, -0.16, Io),
                k(0.95, 0.0, -0.28, -0.30, Io),
                k(1.05, 0.0, -0.20, 0.20, In),
                k(1.18, 0.0, -0.10, 0.18, Lin),
                k(1.31, 0.0, -0.22, 0.20, Lin),
                k(1.44, 0.0, -0.10, 0.18, Lin),
                k(1.57, 0.0, -0.22, 0.20, Lin),
                k(1.75, 0.0, -0.26, 0.06, Out),
                z(2.4),
            ],
        ),
        (
            Rot(Chest),
            &[
                z(0.0),
                k(0.62, 22.0, 0.0, 0.0, Io),
                k(0.95, 14.0, 0.0, 0.0, Io),
                k(1.05, 38.0, 0.0, 0.0, In),
                k(1.70, 38.0, 0.0, 0.0, Io),
                k(1.90, -6.0, 0.0, 0.0, Out),
                z(2.5),
            ],
        ),
        (
            Rot(Head),
            &[
                z(0.0),
                k(0.95, -10.0, 0.0, 0.0, Io),
                k(1.05, -30.0, 0.0, 0.0, In),
                k(1.70, -30.0, 0.0, 0.0, Io),
                z(2.3),
            ],
        ),
        (
            StepL,
            &[
                z(0.0),
                k(0.95, 0.04, 0.0, 0.16, Io),
                k(1.05, 0.04, 0.10, 0.46, Lin),
                k(1.18, 0.04, 0.0, 0.10, Lin),
                k(1.31, 0.04, 0.16, -0.30, Lin),
                k(1.44, 0.04, 0.0, 0.46, Lin),
                k(1.57, 0.04, 0.10, 0.0, Lin),
                k(1.75, 0.06, 0.0, 0.40, Out),
                z(2.4),
            ],
        ),
        (
            StepR,
            &[
                z(0.0),
                k(0.95, -0.04, 0.0, -0.34, Io),
                k(1.05, -0.04, 0.10, -0.30, Lin),
                k(1.18, -0.04, 0.0, 0.46, Lin),
                k(1.31, -0.04, 0.0, 0.05, Lin),
                k(1.44, -0.04, 0.16, -0.30, Lin),
                k(1.57, -0.04, 0.0, 0.46, Lin),
                k(1.75, -0.06, 0.0, -0.20, Out),
                z(2.4),
            ],
        ),
    ],
    len: 2.6,
    contact: 1.0,
    blend: 0.16,
    two_hands: false,
    plant: false,
    cues: &[
        (0.62, Cue::Dust(0.8)),
        (1.02, Cue::Dust(1.4)),
        (1.30, Cue::Dust(0.9)),
        (1.56, Cue::Dust(0.9)),
        (1.76, Cue::Dust(1.6)),
    ],
};
/// On both knees, arms hanging, the face lifted: the opening for the last blow.
static W_KNEEL: Move = Move {
    clip: "Idle",
    keys: &[(0.0, 0.2), (6.0, 2.4)],
    over: &[
        (
            Ch::Hips,
            &[
                z(0.0),
                k(0.16, 0.0, -0.10, -0.16, Out),
                k(0.42, 0.0, -0.44, 0.02, In),
                k(0.50, 0.0, -0.40, 0.04, Io),
                k(0.60, 0.0, -0.45, 0.04, Io),
                k(9.0, 0.0, -0.45, 0.04, Io),
            ],
        ),
        (
            StepL,
            &[
                z(0.0),
                k(0.36, 0.08, 0.02, -0.32, Io),
                k(9.0, 0.08, 0.02, -0.32, Io),
            ],
        ),
        (
            StepR,
            &[
                z(0.0),
                k(0.40, -0.08, 0.02, -0.34, Io),
                k(9.0, -0.08, 0.02, -0.34, Io),
            ],
        ),
        (
            Rot(Chest),
            &[
                z(0.0),
                k(0.16, -24.0, 0.0, 0.0, Out),
                k(0.44, 26.0, 0.0, 0.0, In),
                k(0.95, 4.0, 0.0, 0.0, Io),
                k(1.8, 9.0, 0.0, 3.0, Io),
                k(2.6, 4.0, 0.0, -2.0, Io),
                k(3.4, 9.0, 0.0, 3.0, Io),
            ],
        ),
        (
            Rot(Head),
            &[
                z(0.0),
                k(0.16, -30.0, 0.0, 0.0, Out),
                k(0.44, 24.0, 0.0, 0.0, In),
                k(1.05, -46.0, 0.0, 6.0, Io),
                k(1.9, -40.0, 0.0, -6.0, Io),
                k(2.8, -46.0, 0.0, 6.0, Io),
            ],
        ),
        (
            Rot(UpperL),
            &[
                z(0.0),
                k(0.16, -40.0, 0.0, 40.0, Out),
                k(0.5, 6.0, 0.0, 6.0, In),
            ],
        ),
        (
            Rot(UpperR),
            &[
                z(0.0),
                k(0.16, -40.0, 0.0, -40.0, Out),
                k(0.5, 6.0, 0.0, -6.0, In),
            ],
        ),
    ],
    len: 1.0e9,
    contact: 0.42,
    blend: 0.08,
    two_hands: false,
    plant: true,
    cues: &[(0.42, Cue::Dust(1.6))],
};
/// Struck on his knees: thrown back, the face to the sky, sways, and goes over sideways.
static W_DEATH: Move = Move {
    clip: "Idle",
    keys: &[(0.0, 0.2), (6.0, 1.4)],
    over: &[
        (
            WheelHold,
            &[k(0.0, -1.0, 0.0, 0.0, Io), k(99.0, -1.0, 0.0, 0.0, Io)],
        ),
        (
            Ch::Hips,
            &[
                k(0.0, 0.0, -0.45, 0.04, Io),
                k(0.10, 0.0, -0.40, -0.14, Out),
                k(0.9, 0.0, -0.46, -0.10, Io),
                k(1.5, 0.0, -0.48, 0.0, Io),
            ],
        ),
        (StepL, &[k(0.0, 0.08, 0.02, -0.32, Io)]),
        (StepR, &[k(0.0, -0.08, 0.02, -0.34, Io)]),
        (
            Rot(Chest),
            &[
                k(0.0, 4.0, 0.0, 0.0, Io),
                k(0.10, -40.0, 0.0, 0.0, Out),
                k(0.70, -30.0, 0.0, 4.0, Io),
                k(1.4, 16.0, 0.0, 10.0, Io),
            ],
        ),
        (
            Rot(Head),
            &[
                k(0.0, -40.0, 0.0, 0.0, Io),
                k(0.10, -34.0, 0.0, 0.0, Out),
                k(0.70, -36.0, 0.0, 8.0, Io),
                k(1.4, 26.0, 0.0, 14.0, Io),
            ],
        ),
        (
            Rot(UpperL),
            &[
                k(0.0, 6.0, 0.0, 6.0, Io),
                k(0.12, -70.0, 0.0, 60.0, Out),
                k(0.8, -20.0, 0.0, 30.0, Io),
                k(1.4, 8.0, 0.0, 6.0, Io),
            ],
        ),
        (
            Rot(UpperR),
            &[
                k(0.0, 6.0, 0.0, -6.0, Io),
                k(0.12, -70.0, 0.0, -60.0, Out),
                k(0.8, -20.0, 0.0, -30.0, Io),
                k(1.4, 8.0, 0.0, -6.0, Io),
            ],
        ),
        (
            Ch::Tilt,
            &[
                z(0.0),
                z(1.15),
                k(1.95, 30.0, 0.0, -72.0, In),
                k(2.05, 30.0, 0.0, -68.0, Out),
                k(2.2, 30.0, 0.0, -72.0, Io),
            ],
        ),
    ],
    len: 1.0e9,
    contact: 1.95,
    blend: 0.05,
    two_hands: false,
    plant: true,
    cues: &[(1.95, Cue::Dust(1.8))],
};

pub const ALL: &[Act] = &[
    Act::LightA,
    Act::LightB,
    Act::Heavy,
    Act::Leap,
    Act::Dash,
    Act::Roll,
    Act::Shoot,
    Act::Nova,
    Act::Pour,
    Act::Raise,
    Act::Mow,
    Act::Lid,
    Act::Throw,
    Act::Sow,
    Act::SetDown,
    Act::Hit,
    Act::Stagger,
    Act::Kneel,
    Act::Rise,
    Act::GetUp,
    Act::Collapse,
    Act::Claw,
    Act::Reap,
    Act::Thrust,
    Act::Bash,
    Act::Fling,
    Act::Chant,
    Act::WheelIntro,
    Act::WheelSlam,
    Act::WheelSweep,
    Act::WheelRoll,
    Act::WheelCatch,
    Act::WheelPhase,
    Act::WheelCall,
    Act::WheelCharge,
    Act::WheelKneel,
    Act::WheelDeath,
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::clips::tests::library;

    #[test]
    fn every_move_is_well_formed() {
        let lib = library();
        for a in ALL {
            let m = get(*a);
            assert!(lib.has(m.clip), "{a:?} wants the clip {}", m.clip);
            assert!(m.keys.windows(2).all(|w| w[0].0 < w[1].0), "{a:?} keys");
            assert!(m.contact <= m.len, "{a:?} contact");
            for (c, t) in m.over {
                assert!(
                    t.windows(2).all(|w| w[0].0 < w[1].0),
                    "{a:?} {c:?} keys out of order"
                );
            }
        }
    }

    #[test]
    fn foes_announce_their_blows() {
        for a in [
            Act::Claw,
            Act::Reap,
            Act::Thrust,
            Act::Bash,
            Act::Fling,
            Act::WheelSlam,
        ] {
            assert!(get(a).contact >= 0.6, "{a:?} comes without warning");
        }
    }
}
