//! What a boss's fall is worth: the same for every boss there is and will be. The texts are in `godot/data/foes.json`.

use knell_sim::FoeDef;

#[derive(Debug, Clone, PartialEq)]
pub struct Fall {
    pub banner: (String, String),
    /// So many seconds the music of a victory plays.
    pub victory: f32,
}

/// `None` for whoever is no boss. The boss is entered in what the character has felled.
pub fn falls(def: &FoeDef, felled: &mut Vec<String>) -> Option<Fall> {
    if !def.is_boss() {
        return None;
    }
    if !felled.contains(&def.key) {
        felled.push(def.key.clone());
    }
    // (The check of the content sees to it that every boss has one. Should it be missing all the same, nobody loses
    // more than the words.)
    let banner = def.fame.as_ref().map_or_else(
        || (def.name.clone(), "has fallen".into()),
        |f| (f.fall[0].clone(), f.fall[1].clone()),
    );
    let victory = if def.has_bell() { 9.0 } else { 5.0 };
    Some(Fall { banner, victory })
}

/// How many bells a character has rung.
pub fn bells(foes: &[FoeDef], felled: &[String]) -> usize {
    let holds = |f: &&FoeDef| f.has_bell() && felled.contains(&f.key);
    foes.iter().filter(holds).count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use knell_sim::Content;

    /// The Wheelbearer's body with another name: a boss this code has never heard of.
    fn invented(bell: bool) -> FoeDef {
        let c = Content::game().unwrap();
        let body = c.foes.iter().find(|f| f.key == "wheelbearer");
        let mut f = body.unwrap().clone();
        f.key = if bell { "the_tallow" } else { "the_wick" }.into();
        f.name = "The Tallow".into();
        let fame = f.fame.as_mut().unwrap();
        fame.bell = bell;
        fame.fall = ["It gutters".into(), "The Tallow has burned down".into()];
        f
    }

    #[test]
    fn every_boss_that_falls_has_a_banner_a_victory_and_an_entry() {
        let c = Content::everything().unwrap();
        let mut all: Vec<FoeDef> = c.foes.iter().filter(|f| f.is_boss()).cloned().collect();
        assert!(all.iter().any(FoeDef::has_bell) && !all.iter().all(FoeDef::has_bell));
        all.extend([true, false].map(invented));
        for f in &all {
            let mut felled = Vec::new();
            let fall = falls(f, &mut felled).unwrap();
            let fame = f.fame.as_ref().unwrap();
            assert_eq!(fall.banner, (fame.fall[0].clone(), fame.fall[1].clone()));
            assert!(fall.victory > 0.0, "{}", f.key);
            assert_eq!(felled.join(","), f.key);
            // Again: no second entry.
            assert!(falls(f, &mut felled).is_some() && felled.len() == 1);
            assert_eq!(fame.changes.len() + 1, f.phases.len(), "{}", f.key);
            assert_eq!(bells(&all, &felled) > 0, f.has_bell(), "{}", f.key);
        }
        let small = c.foes.iter().find(|f| !f.is_boss()).unwrap();
        let mut felled = Vec::new();
        assert!(falls(small, &mut felled).is_none() && felled.is_empty());
    }
}
