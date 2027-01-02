//! The two message enums. `at` is always world time in ms.

use serde::{Deserialize, Serialize};

use crate::{Angle, EnemyId, List, MAX_PLAYERS, PlayerId, PlayerState, Pos, Snapshot, Text};

/// Proves that a seat was ours. Only ever sent to the server it came from.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Token(pub [u8; 16]);

/// (Not for logs.)
impl std::fmt::Debug for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Token(..)")
    }
}

/// What others need to know of somebody's character. The save itself stays with its player.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Sheet {
    pub name: Text<24>,
    pub level: u8,
    /// Colours and pieces of clothing; only the view knows what they mean.
    pub look: [u8; 8],
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClientMsg {
    /// First message. Variant 0 with the version first in every version of the game.
    Hello {
        version: u16,
        /// `Content::hash`: both sides must have the same data files.
        content: u32,
        sheet: Sheet,
        /// To get the seat back after a lost connection.
        token: Option<Token>,
    },
    /// About 15 a second. The newest counts.
    State(PlayerState),
    /// My blow has landed on this enemy.
    Hit {
        enemy: EnemyId,
        /// 0: the chain, 1-4: the skill in that slot.
        source: u8,
        damage: u16,
        /// How much it puts the enemy off balance.
        stagger: u8,
        crit: bool,
        /// Where the blow pushes, and how far in 1/8 m.
        dir: Angle,
        push: u8,
    },
    /// I use a skill: others show it.
    Cast(Cast),
    /// I drink from my flask: others show it.
    Drink,
    /// I empty the bowl here.
    Pour {
        pos: Pos,
        /// In 1/8 m.
        radius: u8,
        damage: u16,
        /// Armour it takes away.
        crack: u16,
        /// An echo or a splash: makes no Feast.
        small: bool,
    },
    /// Something of mine sets fire to what can burn here.
    Spark {
        pos: Pos,
    },
    /// Takes me to a waypoint that is open (index in its area).
    Travel {
        area: u8,
        way: u8,
    },
    /// Takes me to a friend, wherever in this world.
    Follow {
        friend: PlayerId,
    },
    /// Something has hit me for this much: others show it.
    Hurt {
        amount: u16,
    },
    /// My health has run out.
    Downed,
    /// Level or looks have changed.
    Sheet(Sheet),
    /// I stand in this exit and want through.
    Exit {
        exit: u8,
    },
    Chat(Text<200>),
    Ping {
        pos: Pos,
        kind: u8,
    },
    /// The answer to the question an event of my area asks.
    Choose {
        event: u8,
        option: u8,
    },
    /// Goodbye: the seat is free at once.
    Leave,
    /// I want to trade with them; or here is a gift, which they only have to accept. If they have
    /// asked me already, this accepts.
    TradeAsk {
        with: PlayerId,
        gift: Option<Laid>,
    },
    /// To whoever has asked me.
    TradeAnswer {
        yes: bool,
    },
    /// All that I lay out, each time it changes.
    TradeOffer {
        laid: Laid,
    },
    /// I agree to what I saw in this state of the trade.
    TradeConfirm {
        turn: u16,
    },
    TradeStop,
    /// What I give is put aside, and that is on my disk.
    TradeHeld(DealId),
    /// I cannot: something is gone, or it could not be written.
    TradeCannot(DealId),
    /// (The host.) That this trade counts is on my disk.
    TradeLogged(DealId),
    /// On coming in: the mark of my save, and trades of which I do not know how they ended.
    Deals {
        mark: u64,
        open: List<OpenDeal, 8>,
    },
    /// This one has taken a part of my gold with its blow.
    Tithe {
        enemy: EnemyId,
    },
    /// Its rope has caught me (`on`), or I am free of it.
    Tied {
        enemy: EnemyId,
        on: bool,
    },
    /// How that one ended, as I know it.
    TradeWas {
        deal: DealId,
        yes: bool,
    },
    /// I have struck something of the place that can break (by index in this area), so hard, that way.
    Smash {
        area: u8,
        thing: u8,
        blows: u8,
        dir: Angle,
    },
}

/// A skill of somebody, as large and as long as tree and relics have made it. Only for the picture: what it does is said by
/// their `Hit`s.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cast {
    /// `id` in `hero.json`, and which variant (0: the plain one).
    pub skill: u8,
    pub way: u8,
    /// `false`: it begins. `true`: what comes at its end, or in between: the answer of a lid, what was gathered is thrown, a
    /// ribbon or a candle bursts.
    pub then: bool,
    /// How far it reaches, in 1/16 m, how long what it leaves stays, in 1/10 s, and how many there are of it (128 is
    /// added if fire goes from these to those that were set before: `LINKED` in `crafts.rs`).
    pub size: u8,
    pub secs: u8,
    pub many: u8,
    /// Whom it is tied to.
    pub on: Option<EnemyId>,
    pub pos: Pos,
    pub aim: Pos,
}

/// The name of one trade, for ever: by whose world it was judged, and which one it was.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct DealId {
    pub judge: u64,
    pub number: u64,
}

/// A trade of which somebody does not know how it ended, and the mark of the save it was with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenDeal {
    pub deal: DealId,
    pub other: u64,
}

/// Scales are full with so many blows.
pub const SCALES: u8 = 4;

/// Most gold that goes over at once.
pub const MOST_GOLD: u32 = 999_999_999;

/// What somebody lays out.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Laid {
    pub items: List<Item, 24>,
    pub gold: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TradeSide {
    pub laid: Laid,
    /// They agree.
    pub ok: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TradeStage {
    /// They ask us; with a gift, it lies on their side.
    Asked,
    /// We wait for their answer.
    Asking,
    Open,
    /// Both have agreed: it is being written down.
    Settling,
}

/// A trade as one of the two sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TradeView {
    pub with: PlayerId,
    pub stage: TradeStage,
    /// Goes up with everything that changes what is agreed to.
    pub turn: u16,
    pub mine: TradeSide,
    pub theirs: TradeSide,
    /// ms until one may agree.
    pub wait: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TradeEnd {
    Done,
    /// One of the two has closed it.
    Stopped,
    Refused,
    /// They are trading with somebody else, or we are.
    Busy,
    Left,
    Down,
    /// Nobody has answered.
    Late,
    /// Something was no longer there, or there was no room.
    Unable,
}

impl ClientMsg {
    /// Whether an older one may be dropped for a newer one.
    pub fn is_state(&self) -> bool {
        matches!(self, ClientMsg::State(_))
    }
}

/// Why somebody is not let in. Variant order never changes; new ones go to the end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Reject {
    Version { server: u16 },
    Content,
    Full,
    Closed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerInfo {
    pub id: PlayerId,
    pub sheet: Sheet,
    pub area: u8,
    /// Whose computer the world is on. Never a guest.
    pub host: bool,
    pub downed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BossInfo {
    pub enemy: EnemyId,
    pub kind: u8,
    pub phase: u8,
}

/// Where an area stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AreaState {
    pub area: u8,
    /// One bit for each spawn group (by index) that is cleared.
    pub cleared: u32,
    /// One bit for each gate (by index) that is open.
    pub open: u32,
    /// One bit for each waypoint (by index) that somebody has been at.
    pub ways: u32,
    /// The boss that is awake.
    pub boss: Option<BossInfo>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Affix {
    /// `id` in `loot.json`.
    pub id: u8,
    pub value: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    /// `id` in `loot.json`.
    pub base: u8,
    /// Index into the rarities of `loot.json`.
    pub rarity: u8,
    pub level: u8,
    pub affixes: List<Affix, 6>,
    /// `id` of a relic in `loot.json`; 0: an ordinary thing.
    #[serde(default)]
    pub relic: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Gone {
    Left,
    /// The connection is lost. They may come back to the same seat.
    Lost,
    Kicked,
}

/// What became of a blow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct HitKind {
    pub crit: bool,
    /// A raised shield took most of it.
    pub blocked: bool,
    /// Armour took part of it.
    pub armoured: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ServerMsg {
    /// Variant 0 in every version of the game.
    Rejected(Reject),
    /// Before `Welcome`, over the network only: what to say to get this seat back.
    Seat(Token),
    /// You are in.
    Welcome {
        you: PlayerId,
        at: u32,
        pos: Pos,
        area: AreaState,
        /// Everybody else in the world.
        players: List<PlayerInfo, MAX_PLAYERS>,
        /// What is lying around already: danger zones that began before you came.
        zones: List<Zone, 32>,
    },
    Snapshot(Snapshot),
    Joined(PlayerInfo),
    Left {
        player: PlayerId,
        why: Gone,
    },
    Sheet {
        player: PlayerId,
        sheet: Sheet,
    },
    /// You are now in this area, at this place.
    Enter {
        at: u32,
        pos: Pos,
        area: AreaState,
        zones: List<Zone, 32>,
    },
    /// Somebody else has gone to this area.
    Moved {
        player: PlayerId,
        area: u8,
    },
    /// The area you are in has changed: a group is cleared, a gate open, a boss awake.
    Area(AreaState),

    /// An enemy begins an attack: it lands at `at + windup`. Its shape is in `foes.json`.
    Telegraph {
        at: u32,
        windup: u16,
        enemy: EnemyId,
        kind: u8,
        attack: u8,
        from: Pos,
        dir: Angle,
        /// For attacks that come down in several places.
        marks: List<Pos, 12>,
    },
    /// The announced attack does not happen: the enemy is off balance or dead.
    Cancel {
        at: u32,
        enemy: EnemyId,
    },
    /// Shots leave the enemy now. They fly straight; speed and size are in `foes.json`.
    Shots {
        at: u32,
        enemy: EnemyId,
        kind: u8,
        attack: u8,
        from: Pos,
        dirs: List<Angle, 24>,
    },
    Zone(Zone),
    /// An enemy was hit, also by you: sparks and sound come at once when your blow lands, the number
    /// comes with this, which knows of armour and shields.
    Hit {
        at: u32,
        enemy: EnemyId,
        by: PlayerId,
        damage: u16,
        kind: HitKind,
    },
    /// Its armour has burst.
    Cracked {
        at: u32,
        enemy: EnemyId,
    },
    Death {
        at: u32,
        enemy: EnemyId,
        kind: u8,
        pos: Pos,
        by: Option<PlayerId>,
        /// For you. 0 if you were too far away.
        xp: u16,
    },
    /// Yours alone; nobody else sees it.
    Loot {
        pos: Pos,
        item: Item,
        /// For something that was done, not out of an enemy or a chest: no rule sells it.
        gift: bool,
    },
    /// Yours alone, and already in your purse (`Hero` has added it).
    Gold {
        pos: Pos,
        amount: u16,
    },
    Pour {
        at: u32,
        by: PlayerId,
        pos: Pos,
        /// Eighths of a metre.
        radius: u8,
        /// Only a splash, of a rule of theirs.
        small: bool,
    },
    /// Two pourings as one, at both places. The `Pour` of `by` came just before.
    Feast {
        at: u32,
        by: PlayerId,
        with: PlayerId,
        pos: Pos,
        other: Pos,
    },
    Cast {
        at: u32,
        by: PlayerId,
        cast: Cast,
    },
    /// They drink from their flask.
    Drink {
        by: PlayerId,
    },
    Hurt {
        player: PlayerId,
        amount: u16,
    },
    Downed {
        player: PlayerId,
    },
    /// Up again (also you). `by`: who helped.
    Lifted {
        player: PlayerId,
        by: Option<PlayerId>,
    },
    /// Everybody was down: you wake here with full health, and what was not cleared is as before.
    Wake {
        at: u32,
        pos: Pos,
    },
    /// The boss begins another phase (0 is its first).
    Phase {
        at: u32,
        enemy: EnemyId,
        kind: u8,
        phase: u8,
    },
    Chat {
        from: PlayerId,
        text: Text<200>,
    },
    Ping {
        from: PlayerId,
        pos: Pos,
        kind: u8,
    },
    /// How far the whole world is, all areas somebody has been in. After `Welcome`, and whenever it
    /// changes anywhere.
    Realm {
        tier: u8,
        /// How kind it is: 0 gentle, 1 as meant, 2 hard. The host's choice, for everybody.
        ease: u8,
        areas: List<AreaState, 64>,
    },
    /// That is not possible now.
    No(No),
    /// The last boss is down: the world can be played at this tier from now on.
    TierOpen {
        tier: u8,
    },
    /// Wind that pushes everybody in the zone of this hazard, from `at + windup` on.
    Gust {
        at: u32,
        hazard: u8,
        dir: Angle,
    },
    /// These pieces of stubble (`Stubble::cell`) catch fire at `at`.
    Fire {
        at: u32,
        cells: List<u16, 96>,
    },
    /// The ground is torn open along this line. Only the last few stay.
    Furrow {
        at: u32,
        from: Pos,
        to: Pos,
        /// In 1/16 m.
        width: u8,
    },
    /// Somebody has called the water: so much is added to the clock that the tide goes by, in ms.
    Tide {
        shift: u32,
    },
    /// A cloud: new, or going another way from now on.
    Cloud(Cloud),
    /// It is gone. `flash`: fire has set it off, which hurts whoever is in it.
    CloudGone {
        at: u32,
        id: u16,
        flash: bool,
    },
    /// These two hold a net between them, until one of them dies.
    Net {
        a: EnemyId,
        b: EnemyId,
    },
    /// How an event of the area goes (by index). `points`: how far each of its places is, of 255.
    Event {
        event: u8,
        state: EventState,
        points: List<u8, 8>,
    },
    /// More about an event: who carries the thing (or where it lies), where the fire is, the one
    /// who is led. `left`: tenths of a second there still are, 0 if nobody counts.
    Errand {
        event: u8,
        by: Option<PlayerId>,
        at: Pos,
        left: u16,
    },
    /// Of the story of this world: area, event, and what was chosen (from 1 on; 0: nothing to
    /// choose). `whole`: all of it, for who comes in; otherwise what has just been done.
    Story {
        whole: bool,
        steps: List<(u8, u8, u8), 128>,
    },
    /// A pack that has woken here calls the next one.
    Called {
        pos: Pos,
    },
    /// One enemy hits another: `by` turns to `enemy` at once, and its blow lands at this time.
    Quarrel {
        at: u32,
        by: EnemyId,
        enemy: EnemyId,
    },
    /// Things to find in this area, by index: `done` of them are open, broken or taken. All of
    /// them for who comes in, and each new one, with who has found it.
    Found {
        by: Option<PlayerId>,
        done: List<u8, 128>,
    },
    /// You are put here, because something has caught up with you: it costs a little health.
    Shoved {
        pos: Pos,
    },
    /// The last message.
    Bye(Bye),
    /// How far somebody who is down has been helped up, of 255; 0: nobody helps any more.
    Lifting {
        player: PlayerId,
        part: u8,
    },
    /// Our trade, each time something in it has changed.
    Trade(TradeView),
    /// There is no trade any more.
    TradeOver {
        why: TradeEnd,
    },
    /// Both have agreed. Put this aside, write it down, then say so (`TradeHeld`).
    TradeDue {
        deal: DealId,
        with: Text<24>,
        /// The mark of their save.
        other: u64,
        gives: Laid,
        gets: Laid,
    },
    /// To the host: write down that this one counts, then say so (`TradeLogged`).
    TradeLog(DealId),
    /// It counts: what was put aside is gone, and what was promised is yours.
    TradeDone(DealId),
    /// It does not count: what was put aside is yours again.
    TradeOff(DealId),
    /// Does somebody know how this one ended?
    TradeAsked(OpenDeal),
    /// How full its scales are, of [`crate::SCALES`].
    Scales {
        enemy: EnemyId,
        full: u8,
    },
    /// This player hangs on a rope of this enemy, or no longer.
    Tied {
        player: PlayerId,
        enemy: EnemyId,
        on: bool,
    },
    /// Everything it has taken falls out: each has their own back, and a little more.
    Spill {
        at: u32,
        enemy: EnemyId,
    },
    /// Something of the place was struck, that way, and holds `left` blows more. 0: it is broken, for everybody.
    Broke {
        at: u32,
        thing: u8,
        by: Option<PlayerId>,
        dir: Angle,
        left: u8,
    },
    /// For who comes in: all that is broken here (one bit for each), and how many blows others have taken.
    Rubble {
        broken: List<u8, 32>,
        cracked: List<(u8, u8), 64>,
    },
    /// Yours alone, and already in your flask: this part of a draught, of 255.
    Broth {
        pos: Pos,
        part: u8,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cloud {
    pub id: u16,
    pub at: u32,
    pub until: u32,
    /// The kind of enemy it comes from; 0: the place.
    pub kind: u8,
    pub pos: Pos,
    /// In 1/16 m/s.
    pub vel: [i8; 2],
    /// In 1/16 m.
    pub radius: u8,
    /// Every half second.
    pub damage: u16,
    pub flash: u16,
    /// Whom it follows.
    pub seeks: Option<PlayerId>,
    /// Harmless until then.
    pub stunned: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum EventState {
    #[default]
    Waiting,
    Running,
    Done,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum No {
    /// Enemies are too near.
    Fighting,
    /// Nobody has been there yet, or it does not exist.
    Unknown,
    /// You are down, or your friend is not there.
    Unable,
}

/// A circle on the ground that hurts whoever stands in it from `at + windup` on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Zone {
    pub at: u32,
    pub kind: ZoneKind,
    pub pos: Pos,
    /// In 1/16 m.
    pub radius: u8,
    pub windup: u16,
    /// 0: hurts once. Otherwise for how long, in ms, `damage` being that of each half second.
    pub life: u16,
    pub damage: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ZoneKind {
    /// A hazard of the area, by index.
    Hazard(u8),
    /// Left by an attack of this kind of enemy.
    Attack { kind: u8, attack: u8 },
    /// Under a wall that comes down (`topples` of the area, by index): one for each of its parts.
    Topple(u8),
    /// Oil or hay that burns, by index among the things that break.
    Thing(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Bye {
    Closing,
    Kicked,
    /// The same seat is played from another connection.
    Replaced,
}
