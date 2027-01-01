//! Who says something, and when: a new line opens by itself when one comes near, an old one at a press. Nobody is
//! ever stopped by it: walking away closes it, and in a fight it is a small line over the head.

use std::collections::BTreeSet;

use knell_sim::{Content, Said, V2};

/// Names of buttons that texts may ask for.
pub const KEYS: [&str; 5] = ["pour", "tree", "use", "dodge", "strike"];

/// So near a new line opens, and an old one can be asked for.
const NEAR: f32 = 3.5;
/// So far away it closes.
const AWAY: f32 = 5.5;
/// In a fight one is heard from further off.
const CALLS: f32 = 9.0;

/// What somebody would say now.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    /// The kind of figure: `osk`.
    pub who: String,
    pub at: V2,
    /// Of the text, `act1/osk_meets`.
    pub key: String,
    /// Empty: a thing, or what one sees.
    pub name: String,
    pub text: String,
    /// What to press, below it.
    pub hint: String,
    /// What there is to do with them, `smith` or `stash`; else empty.
    pub does: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Open {
    pub line: Line,
    /// Seconds since.
    pub t: f32,
    /// Over the head instead of in the box.
    pub small: bool,
}

#[derive(Default)]
pub struct Talk {
    pub open: Option<Open>,
}

/// What came of a step.
#[derive(Debug, PartialEq, Eq, Default)]
pub struct Came {
    /// The key of a line that was opened, and who murmurs with it.
    pub opened: Option<(String, String)>,
    /// The press was for this.
    pub took: bool,
    /// What the one who was asked does, if they have nothing new to say.
    pub does: String,
}

/// Puts what is to be pressed into a hint: `{pour} empties your bowl`.
pub fn with_keys(hint: &str, key: impl Fn(&str) -> Option<String>) -> String {
    let mut out = String::new();
    let mut rest = hint;
    while let Some((before, more)) = rest.split_once('{') {
        out += before;
        let Some((name, after)) = more.split_once('}') else {
            return out + "{" + more;
        };
        match key(name) {
            Some(k) => out += &k,
            None => out += &format!("{{{name}}}"),
        }
        rest = after;
    }
    out + rest
}

/// What of all that is in the texts is said or read: not the names of things to do, their answers and the hints.
fn is_told(c: &Content, key: &str) -> bool {
    c.areas.iter().any(|a| {
        let says = a.def.people.iter().flat_map(|p| &p.says).map(|s| &s.text);
        let notes = a.def.finds.iter().map(|f| &f.text);
        says.chain(notes).any(|t| t == key)
    })
}

/// The pages of a diary, the oldest first. What is not in the game any more is left out.
pub fn diary<'a>(c: &'a Content, heard: &'a [String]) -> impl Iterator<Item = &'a Said> {
    let told = heard.iter().filter(|k| is_told(c, k));
    told.filter_map(|k| c.said(k))
}

/// Seconds that a text needs: slow readers are meant.
pub fn reading(text: &str) -> f32 {
    2.0 + text.chars().count() as f32 / 12.0
}

impl Talk {
    /// `lines`: of everybody who is here. `press`: the button to take and use, if nothing else has used it.
    pub fn step(
        &mut self,
        dt: f32,
        me: V2,
        lines: &[Line],
        heard: &BTreeSet<String>,
        (fight, press): (bool, bool),
    ) -> Came {
        let mut came = Came::default();
        if let Some(o) = &mut self.open {
            o.t += dt;
            let limit = if o.small { CALLS + 2.0 } else { AWAY };
            let gone = o.line.at.dist(me) > limit || !lines.iter().any(|l| l.who == o.line.who);
            let over = o.small && o.t > reading(&o.line.text);
            if press && !o.small && !gone {
                came.took = true;
            }
            if gone || over || came.took {
                self.open = None;
                if came.took {
                    return came;
                }
            } else if fight {
                // (A box in the way of a fight goes up over the head. It does not come down again.)
                o.small = true;
            }
        }
        let far = if fight { CALLS } else { NEAR };
        let near = |l: &&Line| l.at.dist(me) < far;
        let nearest = |a: &&Line, b: &&Line| a.at.dist(me).total_cmp(&b.at.dist(me));
        let fresh = lines
            .iter()
            .filter(near)
            .filter(|l| !heard.contains(&l.key))
            .min_by(nearest);
        // (Nobody is interrupted by another; whoever talks may go on to their next line.)
        let free = self.open.as_ref().map(|o| o.line.who.clone());
        let next = match fresh {
            Some(l) if free.as_ref().is_none_or(|w| *w == l.who) => Some(l),
            _ if press && !fight && free.is_none() => {
                came.took = lines.iter().any(|l| near(&l));
                let who = lines.iter().filter(near).min_by(nearest);
                match who {
                    Some(l) if !l.does.is_empty() => {
                        came.does.clone_from(&l.does);
                        None
                    }
                    l => l,
                }
            }
            _ => None,
        };
        if let Some(l) = next
            && self.open.as_ref().is_none_or(|o| o.line.key != l.key)
        {
            self.open = Some(Open {
                line: l.clone(),
                t: 0.0,
                small: fight,
            });
            came.opened = Some((l.key.clone(), l.who.clone()));
        }
        came
    }

    /// Whom a press would let speak: nobody while somebody does.
    pub fn asks<'a>(&self, me: V2, lines: &'a [Line], fight: bool) -> Option<&'a Line> {
        if fight || self.open.is_some() {
            return None;
        }
        let near = lines.iter().filter(|l| l.at.dist(me) < NEAR);
        near.min_by(|a, b| a.at.dist(me).total_cmp(&b.at.dist(me)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use knell_sim::v2;

    fn line(who: &str, key: &str, x: f32) -> Line {
        Line {
            who: who.into(),
            at: v2(x, 0.0),
            key: key.into(),
            name: who.to_uppercase(),
            text: "You're breathing. Good.".into(),
            hint: String::new(),
            does: String::new(),
        }
    }

    struct Scene {
        talk: Talk,
        heard: BTreeSet<String>,
    }

    impl Scene {
        fn new() -> Self {
            Self {
                talk: Talk::default(),
                heard: BTreeSet::new(),
            }
        }

        fn go(&mut self, x: f32, lines: &[Line], fight: bool, press: bool) -> Came {
            let c = self
                .talk
                .step(0.1, v2(x, 0.0), lines, &self.heard, (fight, press));
            self.heard.extend(c.opened.iter().map(|o| o.0.clone()));
            c
        }

        fn key(&self) -> Option<(&str, bool)> {
            self.talk.open.as_ref().map(|o| (&*o.line.key, o.small))
        }
    }

    #[test]
    fn a_new_line_opens_by_itself_and_closes_when_one_walks_away() {
        let mut s = Scene::new();
        let all = [line("osk", "a", 10.0)];
        s.go(0.0, &all, false, false);
        assert_eq!(s.key(), None);
        assert!(s.go(7.0, &all, false, false).opened.is_some());
        s.go(5.0, &all, false, false);
        assert_eq!(s.key(), Some(("a", false)), "a step back is not away");
        s.go(4.0, &all, false, false);
        assert_eq!(s.key(), None);
        // It is not told twice, unless one asks.
        s.go(9.0, &all, false, false);
        assert_eq!(s.key(), None);
        assert!(s.talk.asks(v2(9.0, 0.0), &all, false).is_some());
        assert!(s.go(9.0, &all, false, true).took);
        assert_eq!(s.key(), Some(("a", false)));
        // And the same button closes it, without opening it again.
        assert!(s.go(9.0, &all, false, true).took);
        assert_eq!(s.key(), None);
    }

    #[test]
    fn in_a_fight_it_is_a_small_line_that_goes_by_itself() {
        let mut s = Scene::new();
        let all = [line("osk", "a", 0.0)];
        s.go(8.0, &all, true, false);
        assert_eq!(s.key(), Some(("a", true)), "he calls from further off");
        assert!(!s.go(8.0, &all, true, true).took, "no press is lost to it");
        for _ in 0..60 {
            s.go(8.0, &all, true, false);
        }
        assert_eq!(s.key(), None);
        // A box that is open when a fight begins makes way.
        let next = [line("osk", "b", 0.0)];
        s.go(1.0, &next, false, false);
        assert_eq!(s.key(), Some(("b", false)));
        s.go(1.0, &next, true, false);
        assert_eq!(s.key(), Some(("b", true)));
    }

    #[test]
    fn two_people_do_not_talk_at_once_and_one_goes_on() {
        let mut s = Scene::new();
        let (a, b) = (line("osk", "a", 0.0), line("tamsin", "t", 2.0));
        s.go(0.0, &[a, b.clone()], false, false);
        assert_eq!(s.key(), Some(("a", false)));
        s.go(0.9, &[line("osk", "a2", 0.0), b.clone()], false, false);
        assert_eq!(
            s.key(),
            Some(("a2", false)),
            "the next line of the same one"
        );
        s.go(0.9, &[line("osk", "a2", 0.0), b.clone()], false, false);
        assert_eq!(s.key(), Some(("a2", false)));
        // He is not here any more: now it is her turn.
        s.go(0.9, &[b], false, false);
        assert_eq!(s.key(), Some(("t", false)));
    }

    #[test]
    fn whoever_has_a_trade_works_when_asked_again() {
        let mut s = Scene::new();
        let mut smith = line("tamsin", "t", 0.0);
        smith.does = "smith".into();
        let all = [smith];
        // First what she has to say, then the work.
        assert!(s.go(1.0, &all, false, false).opened.is_some());
        assert_eq!(s.go(1.0, &all, false, true).does, "");
        let c = s.go(1.0, &all, false, true);
        assert_eq!((c.took, &*c.does, s.key()), (true, "smith", None));
    }

    #[test]
    fn only_what_was_said_or_read_is_in_the_diary() {
        let c = Content::game().unwrap();
        let all = |keys: &[&str]| {
            let keys: Vec<String> = keys.iter().map(|k| (*k).to_owned()).collect();
            diary(&c, &keys).count()
        };
        assert_eq!(all(&["act1/osk_meets", "act1/note_farm", "act1/dog_1"]), 3);
        let not = [
            "act1/book_keep",
            "act1/book_burn",
            "act1/book_do",
            "act1/book",
            "act1/light_it",
            "act1/hint_toll",
            "gone",
        ];
        assert_eq!(all(&not), 0);
    }

    #[test]
    fn hints_name_the_buttons_in_use() {
        let key = |k: &str| (k == "pour").then(|| "Q".to_owned());
        assert_eq!(
            with_keys("{pour} empties your bowl", key),
            "Q empties your bowl"
        );
        assert_eq!(with_keys("{what}: {pour}", key), "{what}: Q");
        assert_eq!(with_keys("nothing {", key), "nothing {");
        // Whatever the texts of the game ask for is known.
        let c = knell_sim::Content::everything().unwrap();
        for (k, s) in &c.texts {
            let s = with_keys(&s.text, |n| KEYS.contains(&n).then(String::new));
            assert!(!s.contains('{'), "{k}: {s}");
        }
    }

    #[test]
    fn the_press_belongs_to_nobody_when_nobody_is_near() {
        let mut s = Scene::new();
        assert!(!s.go(0.0, &[line("osk", "a", 30.0)], false, true).took);
    }
}
