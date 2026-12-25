//! What a warden wears, as a picture: a colour, and for each of five places a look and the rarity of its trim. Engine-free.
//!
//! It fits into `Sheet.look`, so friends see it without another message:
//! byte 0 = the player's own colour (0..=3), as 4 the second body, and in the upper five bits `hair * SKINS + skin`; bytes 1..=5 = weapon, hood, coat, gloves, boots, each `rarity << 5 | look`, bytes 6 and 7 are free.
//! Whatever arrives there from somebody else is allowed: what is not known is drawn as the plain look.

use knell_protocol::Item;
use knell_sim::{LootDef, Slot};

/// One place: number of the look (0 = nothing worn) and rarity 0..=4.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub struct Wear {
    pub look: u8,
    pub rarity: u8,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub struct Outfit {
    /// Which of the two bodies: 0 = the first, broad in the shoulder, 1 = the second, a woman's. Looks only: no rule knows of it.
    pub body: u8,
    /// 0..HAIRS: brown, black, red, light brown, fair, white
    pub hair: u8,
    /// 0..SKINS, from light to dark
    pub skin: u8,
    /// red, gold, ice, bone
    pub cloak: u8,
    /// weapon, hood, coat, gloves, boots
    pub wear: [Wear; PLACES],
}

pub const PLACES: usize = 5;
pub const BODIES: u8 = 2;
pub const HAIRS: u8 = 6;
pub const SKINS: u8 = 5;
const SLOTS: [Slot; PLACES] = [
    Slot::Weapon,
    Slot::Hood,
    Slot::Coat,
    Slot::Gloves,
    Slot::Boots,
];
/// The looks by the keys of `godot/data/loot.json`. Their numbers travel and are saved: only ever add at the end, at most 31.
const LOOKS: [&[&str]; PLACES] = [
    &["", "sexton_blade", "bell_founder_sword", "thorn_brand"],
    &["", "wool_hood", "visored_hood"],
    &["", "road_coat", "plated_coat"],
    &["", "rope_gloves", "ringer_gloves"],
    &["", "mud_boots", "greaves"],
];
const RARITIES: u8 = 5;
/// Metres from the middle of the grip to the foot and to the tip of each blade, as `tools/artgen/outfits.py` makes them.
const BLADES: [(f32, f32); 4] = [(0.14, 1.20), (0.62, 1.28), (0.25, 1.52), (0.20, 1.74)];

impl Outfit {
    /// Nothing worn yet. Takes the whole first byte of `Sheet.look`: the colour, and the body if one was chosen.
    pub fn plain(first: u8) -> Self {
        // (What nobody knows is drawn as the first of everything, only the colour stays.)
        let known = if first >> 3 < HAIRS * SKINS {
            first
        } else {
            first & 3
        };
        Self {
            cloak: first & 3,
            body: known >> 2 & 1,
            hair: (known >> 3) / SKINS,
            skin: (known >> 3) % SKINS,
            ..Self::default()
        }
    }
    /// The same things on this body; what there is not becomes the first.
    pub fn on(self, body: u8, hair: u8, skin: u8) -> Self {
        let within = |x: u8, n: u8| if x < n { x } else { 0 };
        Self {
            body: within(body, BODIES),
            hair: within(hair, HAIRS),
            skin: within(skin, SKINS),
            ..self
        }
    }
    /// What belongs into `Sheet.look[0]`.
    pub fn first(&self) -> u8 {
        let o = self.on(self.body, self.hair, self.skin);
        o.cloak & 3 | o.body << 2 | (o.hair * SKINS + o.skin) << 3
    }
    /// The warden of the title picture: visor, plates, founder's sword.
    pub fn knight(cloak: u8) -> Self {
        let w = |look| Wear { look, rarity: 2 };
        Self {
            cloak: cloak & 3,
            wear: [w(2), w(2), w(2), w(2), w(2)],
            ..Self::default()
        }
    }
    /// What these things look like, on the colour and body of the first byte of `Sheet.look`. Charms are not seen.
    pub fn of(loot: &LootDef, first: u8, worn: &[Item]) -> Self {
        let mut o = Self::plain(first);
        for i in worn {
            let Some(b) = loot.bases.iter().find(|b| b.id == i.base) else {
                continue;
            };
            let Some(p) = SLOTS.iter().position(|s| *s == b.slot) else {
                continue;
            };
            if let Some(look) = LOOKS[p].iter().position(|k| *k == b.key) {
                o.wear[p] = Wear {
                    look: look as u8,
                    rarity: i.rarity.min(RARITIES - 1),
                };
            }
        }
        o
    }
    /// Writes itself into the bytes of a sheet; the free ones stay as they are.
    pub fn pack(&self, look: &mut [u8; 8]) {
        look[0] = self.first();
        for (b, w) in look[1..].iter_mut().zip(self.wear) {
            *b = (w.rarity << 5) | (w.look & 31);
        }
    }
    pub fn unpack(look: &[u8; 8]) -> Self {
        let mut o = Self::plain(look[0]);
        for (p, (w, b)) in o.wear.iter_mut().zip(&look[1..]).enumerate() {
            let (l, r) = (b & 31, b >> 5);
            if usize::from(l) < LOOKS[p].len() && r < RARITIES {
                *w = Wear { look: l, rarity: r };
            }
        }
        o
    }

    fn look(&self, place: usize) -> usize {
        usize::from(self.wear[place].look).min(LOOKS[place].len() - 1)
    }
    pub fn weapon_mesh(&self) -> String {
        format!("blade_{}", self.look(0))
    }
    /// Coat, hood, gloves, boots, each with the rarity of its trim. Together they are the whole body.
    pub fn body_meshes(&self) -> [(String, u8); 4] {
        let w = if self.body == 1 { "w" } else { "" };
        [(2, "coat"), (1, "hood"), (3, "gloves"), (4, "boots")]
            .map(|(p, n)| (format!("wear_{n}_{}{w}", self.look(p)), self.wear[p].rarity))
    }
    /// Foot and tip of the blade, metres from the grip.
    pub fn blade(&self) -> (f32, f32) {
        BLADES[self.look(0)]
    }
    /// How far a cut with this blade is drawn, 1 = the founder's sword.
    pub fn sweep(&self) -> f32 {
        // (an arm's length is always there)
        (self.blade().1 + 0.6) / (BLADES[2].1 + 0.6)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use knell_sim::Content;

    fn thing(base: u8, rarity: u8) -> Item {
        Item {
            base,
            rarity,
            level: 1,
            affixes: Default::default(),
            relic: 0,
        }
    }

    #[test]
    fn every_base_that_is_worn_where_one_sees_it_has_a_look_and_its_meshes() {
        let c = Content::game().unwrap();
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../godot/assets/gen/mesh");
        let there = |m: &str| std::path::Path::new(&format!("{dir}/{m}.kmsh")).exists();
        let mut seen = std::collections::HashSet::new();
        for b in c.loot.bases.iter().filter(|b| b.slot != Slot::Charm) {
            let o = Outfit::of(&c.loot, 0, &[thing(b.id, 1)]);
            let p = SLOTS.iter().position(|s| *s == b.slot).unwrap();
            assert!(o.wear[p].look > 0, "{} has no look of its own", b.key);
            assert!(seen.insert((p, o.wear[p].look)), "{}", b.key);
            assert!(there(&o.weapon_mesh()), "{}", b.key);
            for o in [o, o.on(1, 0, 0)] {
                assert!(o.body_meshes().iter().all(|m| there(&m.0)), "{}", b.key);
            }
        }
        assert_eq!(BLADES.len(), LOOKS[0].len());
    }

    #[test]
    fn it_travels_in_a_sheet() {
        let mut o = Outfit::knight(3);
        o.wear[0] = Wear { look: 3, rarity: 4 };
        o.wear[4] = Wear { look: 0, rarity: 0 };
        let mut b = [0, 0, 0, 0, 0, 0, 77, 78];
        o.pack(&mut b);
        assert_eq!(Outfit::unpack(&b), o);
        assert_eq!(b[6..], [77, 78]);
        // sheets from before there were outfits
        assert_eq!(Outfit::unpack(&[2, 0, 0, 0, 0, 0, 0, 0]), Outfit::plain(2));
    }

    #[test]
    fn a_body_with_hair_and_skin_travels_and_nobody_loses_theirs() {
        let mut b = [0; 8];
        let mut seen = std::collections::HashSet::new();
        for cloak in 0..4 {
            // whoever played before there was a choice: the first of everything
            assert_eq!(
                Outfit::unpack(&[cloak, 0, 0, 0, 0, 0, 0, 0]),
                Outfit::plain(cloak)
            );
            assert_eq!(Outfit::plain(cloak).on(0, 0, 0), Outfit::plain(cloak));
            for (body, hair, skin) in (0..BODIES)
                .flat_map(|b| (0..HAIRS).flat_map(move |h| (0..SKINS).map(move |s| (b, h, s))))
            {
                let o = Outfit::knight(cloak).on(body, hair, skin);
                o.pack(&mut b);
                assert_eq!(Outfit::unpack(&b), o);
                assert_eq!((o.body, o.hair, o.skin), (body, hair, skin));
                assert_eq!((b[0], b[0] & 3), (o.first(), cloak));
                assert!(seen.insert(b[0]));
                // only the picture differs
                let plain = Outfit::knight(cloak);
                assert_eq!(
                    (o.blade(), o.weapon_mesh()),
                    (plain.blade(), plain.weapon_mesh())
                );
            }
        }
        // the sixteen bytes that mean nothing
        assert_eq!(seen.len(), 240);
        for first in (0..=255u8).filter(|x| !seen.contains(x)) {
            assert_eq!(Outfit::plain(first), Outfit::plain(first & 3));
        }
        assert_eq!(Outfit::plain(0).on(2, 6, 5), Outfit::plain(0));
        let c = Content::game().unwrap();
        let first = Outfit::plain(2).on(1, 3, 4).first();
        assert_eq!(
            Outfit::of(&c.loot, first, &[]),
            Outfit::plain(2).on(1, 3, 4)
        );
    }

    #[test]
    fn nonsense_from_elsewhere_is_a_plain_look() {
        for x in 0..=255u8 {
            let o = Outfit::unpack(&[x; 8]);
            assert!(o.cloak < 4);
            for (p, w) in o.wear.iter().enumerate() {
                assert!(usize::from(w.look) < LOOKS[p].len() && w.rarity < RARITIES);
            }
            o.weapon_mesh();
            o.body_meshes();
            assert!(o.blade().1 > 1.0);
        }
        assert_eq!(Outfit::unpack(&[255; 8]), Outfit::plain(3));
        let c = Content::game().unwrap();
        let odd = Outfit::of(&c.loot, 9, &[thing(250, 9), thing(1, 9)]);
        assert_eq!(odd.wear[0], Wear { look: 1, rarity: 4 });
    }
}
