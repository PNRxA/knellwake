//! Keeps the painted squares round the camera in a texture. Threads paint ahead of it, nearest first; a frame of the game never paints.
//! What is not ready when it comes into the picture is shown in plain tones and replaced as soon as it is.

use std::collections::HashMap;
use std::sync::{Arc, Condvar, LazyLock, Mutex, PoisonError};

use godot::classes::image::Format;
use godot::classes::{Image, ImageTexture, Texture2DArray};
use godot::prelude::*;

use super::painter::{AH, AW, DEEP, H, Painted, Painter, TH, TW, W, WIDE};

/// squares each way that are in the texture: 48 m by 50 m
const N: i32 = 8;
/// Painted squares that are kept for coming back, a quarter of a megabyte each.
const KEPT: usize = 220;
pub type Square = (i32, i32);

#[derive(Default)]
struct Desk {
    /// the next one to paint is the last
    wanted: Vec<Square>,
    /// being painted now
    busy: Vec<Square>,
    done: Vec<(Square, Painted)>,
    closed: bool,
}
type Shared = Arc<(Mutex<Desk>, Condvar)>;

fn desk(s: &Shared) -> std::sync::MutexGuard<'_, Desk> {
    s.0.lock().unwrap_or_else(PoisonError::into_inner)
}

/// All threads that may still paint. Nobody waits for one that is no longer needed, but the engine must not unload this library under it.
static HANDS: Mutex<Vec<std::thread::JoinHandle<()>>> = Mutex::new(Vec::new());

/// At the very end: lets whoever still paints finish their square. (Never longer than two seconds.)
pub fn lay_down_brushes() {
    let hands = std::mem::take(&mut *HANDS.lock().unwrap_or_else(PoisonError::into_inner));
    let end = std::time::Instant::now() + std::time::Duration::from_secs(2);
    for h in hands {
        while !h.is_finished() && std::time::Instant::now() < end {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        if h.is_finished() {
            h.join().ok();
        }
    }
}

/// The threads and what they have painted. Knows nothing of the engine.
pub struct Studio {
    painter: Arc<LazyLock<Painter, Make>>,
    shared: Shared,
    /// painted, and when it was last wanted
    kept: HashMap<Square, (Arc<Painted>, u64)>,
    now: u64,
}

type Make = Box<dyn FnOnce() -> Painter + Send>;
impl Studio {
    /// The painter is made on the first thread, beside whatever else is being loaded.
    pub fn new(painter: impl FnOnce() -> Painter + Send + 'static, threads: usize) -> Self {
        let make: Make = Box::new(painter);
        let painter = Arc::new(LazyLock::new(make));
        let shared = Shared::default();
        let new = Self {
            painter,
            shared,
            kept: HashMap::new(),
            now: 0,
        };
        new.hire(threads.max(1));
        new
    }
    /// With as many threads as the machine can spare, or so many. It may have begun with one, beside a game that goes on.
    pub fn at_full_strength(self, threads: Option<usize>, had: usize) -> Self {
        let most = threads.unwrap_or_else(Self::hands);
        self.hire(most.saturating_sub(had));
        self
    }
    /// So many threads more.
    fn hire(&self, threads: usize) {
        for _ in 0..threads {
            let (p, shared) = (self.painter.clone(), self.shared.clone());
            let hand = std::thread::spawn(move || {
                LazyLock::force(&p);
                loop {
                    let mut d = desk(&shared);
                    let s = loop {
                        if d.closed {
                            return;
                        }
                        if let Some(s) = d.wanted.pop() {
                            break s;
                        }
                        d = shared.1.wait(d).unwrap_or_else(PoisonError::into_inner);
                    };
                    d.busy.push(s);
                    drop(d);
                    let b = p.paint(s.0, s.1);
                    let mut d = desk(&shared);
                    d.busy.retain(|x| *x != s);
                    d.done.push((s, b));
                }
            });
            let mut all = HANDS.lock().unwrap_or_else(PoisonError::into_inner);
            all.retain(|h| !h.is_finished());
            all.push(hand);
        }
    }
    /// Begins with what one sees on arriving at `at`, while everybody is still somewhere else.
    pub fn look_ahead(&mut self, at: (f32, f32), half: (f32, f32), tall: f32) {
        let (at, half) = higher(at, half, tall);
        self.want(&arrival(at, half));
    }
    /// How many threads there should be: the game and the engine need the others.
    fn hands() -> usize {
        let all = std::thread::available_parallelism().map_or(2, usize::from);
        (all / 2).clamp(1, 3)
    }
    /// Says what is needed, the most urgent first, and takes in what is finished.
    pub fn want(&mut self, squares: &[Square]) {
        self.now += 1;
        let mut d = desk(&self.shared);
        for (s, b) in d.done.drain(..) {
            self.kept.insert(s, (Arc::new(b), self.now));
        }
        for s in squares {
            if let Some(k) = self.kept.get_mut(s) {
                k.1 = self.now;
            }
        }
        let missing = |s: &&Square| !self.kept.contains_key(s) && !d.busy.contains(s);
        let wanted: Vec<Square> = squares.iter().rev().filter(missing).copied().collect();
        let some = !wanted.is_empty();
        d.wanted = wanted;
        drop(d);
        if some {
            self.shared.1.notify_all();
        }
        while self.kept.len() > KEPT {
            let Some(old) = self.kept.iter().min_by_key(|x| x.1.1).map(|x| *x.0) else {
                break;
            };
            self.kept.remove(&old);
        }
    }
    pub fn get(&self, s: Square) -> Option<Arc<Painted>> {
        self.kept.get(&s).map(|x| x.0.clone())
    }
    /// Waits until all of these are painted. Only while an area is being loaded.
    fn wait(&mut self, squares: &[Square]) {
        self.want(squares);
        while squares.iter().any(|s| !self.kept.contains_key(s)) {
            std::thread::sleep(std::time::Duration::from_millis(1));
            self.want(squares);
        }
    }
}
impl Drop for Studio {
    fn drop(&mut self) {
        desk(&self.shared).closed = true;
        self.shared.1.notify_all();
    }
}

/// The squares a picture round `c` shows, and those round it that will come next, the nearest first; the camera moves by `v` metres a second.
pub fn needed(c: (f32, f32), half: (f32, f32), v: (f32, f32)) -> (Vec<Square>, Vec<Square>) {
    // (Light falls slantwise: what lies a little beside the picture shines into it.)
    const EDGE: f32 = 1.0;
    let a = Painter::square(c.0 - half.0 - EDGE, c.1 - half.1 - EDGE);
    let b = Painter::square(c.0 + half.0 + EDGE, c.1 + half.1 + EDGE);
    let (mut shown, mut next) = (vec![], vec![]);
    // seconds until the edge of the picture reaches a square; whoever runs may turn round at any moment
    let one = |lo: f32, wide: f32, c: f32, half: f32, v: f32| {
        const TURN: f32 = 3.0;
        let (after, before) = (lo - (c + half + EDGE), (c - half - EDGE) - (lo + wide));
        (after / v.max(TURN)).max(before / (-v).max(TURN)).max(0.0)
    };
    let far = |s: &Square| {
        let x = one(s.0 as f32 * WIDE, WIDE, c.0, half.0, v.0);
        x.max(one(s.1 as f32 * DEEP, DEEP, c.1, half.1, v.1))
    };
    // never more than the texture holds
    let (rx, rz) = ((N - 1 - (b.0 - a.0)) / 2, (N - 1 - (b.1 - a.1)) / 2);
    for z in a.1 - rz..=b.1 + rz {
        for x in a.0 - rx..=b.0 + rx {
            if x >= a.0 && x <= b.0 && z >= a.1 && z <= b.1 {
                shown.push((x, z));
            } else {
                next.push((x, z));
            }
        }
    }
    shown.sort_by(|a, b| far(a).total_cmp(&far(b)));
    next.sort_by(|a, b| far(a).total_cmp(&far(b)));
    (shown, next)
}

/// What has to be there when somebody arrives: the picture, and the squares nearest to it, in case they run at once.
pub fn arrival(c: (f32, f32), half: (f32, f32)) -> Vec<Square> {
    let (mut shown, next) = needed(c, half, (0.0, 0.0));
    shown.extend(next.into_iter().take(8));
    shown
}

/// What is tall enters the picture before its foot does.
fn higher(at: (f32, f32), half: (f32, f32), tall: f32) -> ((f32, f32), (f32, f32)) {
    ((at.0, at.1 + tall * 0.5), (half.0, half.1 + tall * 0.5))
}

#[derive(Clone, Default)]
struct Slot {
    at: Option<Square>,
    /// only plain tones yet
    plain: bool,
    painted: Option<Arc<Painted>>,
}

pub struct Ground {
    studio: Studio,
    /// what each layer holds
    held: Vec<Slot>,
    was: Option<Vector3>,
    way: (f32, f32),
    pub texture: Gd<Texture2DArray>,
    /// where the sea comes: from which level a place is under water, and from which it is deep
    pub tides: Option<Gd<Texture2DArray>>,
    /// light and fog in the air of all of them; it goes round at the edges, so it can be read softly across the seams
    pub air: Gd<ImageTexture>,
    /// how far to the south of the picture something may stand that still reaches into it
    pub tall: f32,
    sky: Vec<u8>,
    stale: bool,
    /// this frame stood still to wait: a new area, a way stone
    pub jumped: bool,
    /// how long that was
    pub waited: std::time::Duration,
    /// squares that were seen in plain tones, for the tests on the way
    pub late: u32,
}

fn layer(s: Square) -> usize {
    (s.0.rem_euclid(N) + s.1.rem_euclid(N) * N) as usize
}
fn picture(b: &[u8]) -> Option<Gd<Image>> {
    let b = PackedByteArray::from(b);
    Image::create_from_data(W as i32, H as i32, false, Format::RGBA8, &b)
}
fn levels(b: &[u8]) -> Option<Gd<Image>> {
    if b.is_empty() {
        return None;
    }
    let b = PackedByteArray::from(b);
    Image::create_from_data(TW as i32, TH as i32, false, Format::RG8, &b)
}
fn clouds(b: &[u8]) -> Option<Gd<Image>> {
    let (w, h) = (AW as i32 * N, AH as i32 * N);
    Image::create_from_data(w, h, false, Format::RGBA8, &PackedByteArray::from(b))
}

impl Ground {
    pub fn new(studio: Studio, sea: bool) -> Result<Self, String> {
        let empty = picture(&vec![0; W * H * 4]).ok_or("no picture for the ground")?;
        let all: Array<Gd<Image>> = (0..N * N).map(|_| empty.clone()).collect();
        let mut texture = Texture2DArray::new_gd();
        texture.create_from_images(&all);
        let none = levels(&vec![0; TW * TH * 2]).ok_or("no picture for the tide")?;
        let tides = sea.then(|| {
            let all: Array<Gd<Image>> = (0..N * N).map(|_| none.clone()).collect();
            let mut t = Texture2DArray::new_gd();
            t.create_from_images(&all);
            t
        });
        let sky = vec![0; AW * AH * 4 * (N * N) as usize];
        let air = clouds(&sky)
            .and_then(|i| ImageTexture::create_from_image(&i))
            .ok_or("no picture for the air")?;
        Ok(Self {
            studio,
            held: vec![Slot::default(); (N * N) as usize],
            was: None,
            way: (0.0, 0.0),
            texture,
            tides,
            air,
            sky,
            tall: 0.0,
            stale: true,
            jumped: false,
            waited: std::time::Duration::ZERO,
            late: 0,
        })
    }
    fn put(&mut self, s: Square, b: Arc<Painted>, plain: bool) {
        let (x, y) = (
            s.0.rem_euclid(N) as usize * AW,
            s.1.rem_euclid(N) as usize * AH,
        );
        for (j, row) in b.air.chunks_exact(AW * 4).enumerate() {
            let at = ((y + j) * AW * N as usize + x) * 4;
            self.sky[at..at + AW * 4].copy_from_slice(row);
        }
        self.stale = true;
        if let Some(i) = picture(&b.floor) {
            self.texture.update_layer(&i, layer(s) as i32);
        }
        if let Some((t, i)) = self.tides.as_mut().zip(levels(&b.tide)) {
            t.update_layer(&i, layer(s) as i32);
        }
        self.held[layer(s)] = Slot {
            at: Some(s),
            plain,
            painted: Some(b),
        };
    }
    /// The picture shows the ground round `c`, `half` metres each way.
    pub fn tick(&mut self, c: Vector3, half: (f32, f32), dt: f32) {
        let step = self.was.map_or(V3::ZERO, |w| c - w);
        // a new area, a way stone: now there is time
        let jump = self.was.is_none() || step.length() > 8.0;
        self.was = Some(c);
        self.jumped = jump;
        if !jump && dt > 1e-4 {
            let k = 1.0 - (-6.0 * dt).exp();
            self.way.0 += (step.x / dt - self.way.0) * k;
            self.way.1 += (step.z / dt - self.way.1) * k;
        }
        let (at, half) = higher((c.x, c.z), half, self.tall);
        let (shown, next) = needed(at, half, self.way);
        if jump {
            self.way = (0.0, 0.0);
            let there = arrival(at, half);
            let from = std::time::Instant::now();
            self.studio.wait(&there);
            self.waited = from.elapsed();
            for s in &there {
                if let Some(b) = self.studio.get(*s) {
                    self.put(*s, b, false);
                }
            }
        }
        let all: Vec<Square> = shown.iter().chain(&next).copied().collect();
        self.studio.want(&all);
        // handing one over costs time, too: one in a frame, the visible ones first
        let mut left = 1;
        for s in &all {
            if left == 0 {
                break;
            }
            let h = &self.held[layer(*s)];
            if h.at == Some(*s) && !h.plain {
                continue;
            }
            if let Some(b) = self.studio.get(*s) {
                self.put(*s, b, false);
                left -= 1;
            }
        }
        for s in &shown {
            if self.held[layer(*s)].at != Some(*s) {
                let b = Arc::new(self.studio.painter.plain(s.0, s.1));
                self.put(*s, b, true);
                self.late += 1;
            }
        }
        if std::mem::take(&mut self.stale)
            && let Some(i) = clouds(&self.sky)
        {
            self.air.update(&i);
        }
    }
    /// The squares that are painted now, with what grows on them.
    pub fn painted(&self) -> impl Iterator<Item = (Square, &Arc<Painted>)> {
        let real = self.held.iter().filter(|h| !h.plain);
        real.filter_map(|h| h.at.zip(h.painted.as_ref()))
    }
    /// The two levels of the tide there, 0..=255, as far as the place is known.
    pub fn tide(&self, p: Vector3) -> Option<[u8; 2]> {
        let s = Painter::square(p.x, p.z);
        let h = &self.held[layer(s)];
        let b = h.painted.as_ref().filter(|_| h.at == Some(s))?;
        let x = ((p.x / WIDE).rem_euclid(1.0) * (TW - 2) as f32) as usize + 1;
        let y = ((p.z / DEEP).rem_euclid(1.0) * (TH - 2) as f32) as usize + 1;
        let k = (y.min(TH - 1) * TW + x.min(TW - 1)) * 2;
        Some([*b.tide.get(k)?, *b.tide.get(k + 1)?])
    }
    /// 0 dry, 1 damp, 2 water, as far as it is known.
    pub fn wetness(&self, p: Vector3) -> u8 {
        let s = Painter::square(p.x, p.z);
        let h = &self.held[layer(s)];
        let Some(b) = h.painted.as_ref().filter(|_| h.at == Some(s)) else {
            return 0;
        };
        let x = ((p.x / WIDE).rem_euclid(1.0) * W as f32) as usize;
        let y = ((p.z / DEEP).rem_euclid(1.0) * H as f32) as usize;
        b.floor
            .get((y.min(H - 1) * W + x.min(W - 1)) * 4 + 2)
            .map_or(0, |w| (f32::from(*w) / 127.5).round() as u8)
    }
}
type V3 = Vector3;

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::*;

    const WAY: [(f32, f32); 6] = [
        (27.0, 119.0),
        (76.0, 126.0),
        (70.0, 66.0),
        (120.0, 92.0),
        (176.0, 126.0),
        (168.0, 82.0),
    ];
    /// The largest there is: the far view, in a window of 21:9.
    const HALF: (f32, f32) = (14.1, 9.3);

    /// Processor time this thread has used, in seconds. A machine that is busy with other things does not make it longer.
    fn used(since: Instant) -> f64 {
        std::fs::read_to_string("/proc/thread-self/schedstat")
            .ok()
            .and_then(|s| s.split(' ').next()?.parse::<f64>().ok())
            .map_or_else(|| since.elapsed().as_secs_f64(), |ns| ns / 1e9)
    }

    /// A warden runs and leaps through the graveyard at 12 m/s, and one painter works beside it: how often is a square not
    /// ready? The walk goes by a clock of its own on which each square takes what it cost the processor, so the answer is
    /// the same on a busy machine. (`numbers_of_a_run` does it in real time, for a release.)
    #[test]
    fn somebody_runs_and_the_ground_is_there() {
        walk("graveyard", &WAY, 0.0);
        // (through the orchard, over the ford and across the stubble; crowns are asked for before their feet are seen)
        let fields = [
            (-5.0, 8.0),
            (12.0, 2.0),
            (45.0, -2.0),
            (62.0, -16.0),
            (75.0, -19.0),
            (76.0, -60.0),
        ];
        walk("rowanfall", &fields, 6.5);
        let sea = [
            (0.0, 4.0),
            (0.0, -36.0),
            (24.0, -40.0),
            (50.0, -39.0),
            (50.0, 2.0),
            (10.0, 4.0),
        ];
        walk("saltmere", &sea, 0.0);
    }
    fn walk(name: &str, way: &[(f32, f32)], tall: f32) {
        const SPEED: f32 = 12.0;
        let half = (HALF.0, HALF.1 + tall * 0.5);
        let eye = |p: (f32, f32)| (p.0, p.1 + tall * 0.5);
        let p = Painter::of_area(name);
        let begin = Instant::now();
        let mut done: HashMap<Square, f64> = HashMap::new();
        for q in arrival(eye(way[0]), half) {
            done.insert(q, 0.0);
        }
        let mut seen: HashMap<Square, bool> = HashMap::new();
        let (mut now, mut free, mut work) = (0.0f64, 0.0f64, 0.0f64);
        let mut at = way[0];
        for to in &way[1..] {
            loop {
                let (dx, dz) = (to.0 - at.0, to.1 - at.1);
                let l = f32::hypot(dx, dz);
                if l < 0.3 {
                    break;
                }
                let v = (dx / l * SPEED, dz / l * SPEED);
                at = (at.0 + v.0 / 60.0, at.1 + v.1 / 60.0);
                now += 1.0 / 60.0;
                let (shown, next) = needed(eye(at), half, v);
                for q in &shown {
                    let ready = done.get(q).is_some_and(|t| *t <= now);
                    seen.entry(*q).or_insert(ready);
                }
                // until the next picture the painter takes the most urgent of what is asked for now
                free = free.max(now);
                while free < now + 1.0 / 60.0 {
                    let Some(q) = shown.iter().chain(&next).find(|q| !done.contains_key(q)) else {
                        break;
                    };
                    let before = used(begin);
                    std::hint::black_box(p.paint(q.0, q.1));
                    let cost = used(begin) - before;
                    free += cost;
                    work += cost;
                    done.insert(*q, free);
                }
            }
        }
        let late = seen.values().filter(|r| !**r).count();
        let (all, each) = (seen.len(), work / done.len() as f64 * 1000.0);
        println!(
            "{name}: {late} of {all} squares too late, {each:.1} ms of the processor for each"
        );
        assert!(
            late * 100 <= all,
            "{name}: {late} of {all} squares, {each:.1} ms each"
        );
    }

    /// The same in real time, with real threads: for a release, on a machine that has nothing else to do.
    /// `cargo test --release --lib numbers_of_a_run -- --ignored --nocapture`
    #[test]
    #[ignore = "takes two minutes and wants a quiet machine"]
    fn numbers_of_a_run() {
        for (threads, speed) in [(1, 12.0), (2, 12.0), (1, 6.0), (2, 6.0)] {
            let (seen, late) = run(threads, speed);
            assert!(late * 100 <= seen, "{late} of {seen} squares were too late");
        }
    }

    /// How many squares came into view, and how many of them were not ready.
    fn run(threads: usize, speed: f32) -> (u32, u32) {
        {
            let p = Painter::of_area("graveyard");
            let mut s = Studio::new(move || p, threads);
            let half = HALF;
            let mut at = WAY[0];
            let (mut late, mut seen, mut slow) = (0, 0, Duration::ZERO);
            let mut held: HashMap<Square, bool> = HashMap::new();
            let first = Instant::now();
            s.wait(&arrival(at, half));
            let first = first.elapsed();
            let begin = Instant::now();
            let mut n = 0;
            for to in &WAY[1..] {
                loop {
                    let (dx, dz) = (to.0 - at.0, to.1 - at.1);
                    let l = f32::hypot(dx, dz);
                    if l < 0.3 {
                        break;
                    }
                    let v = (dx / l * speed, dz / l * speed);
                    at = (at.0 + v.0 / 60.0, at.1 + v.1 / 60.0);
                    let t = Instant::now();
                    let (shown, next) = needed(at, half, v);
                    let all: Vec<_> = shown.iter().chain(&next).copied().collect();
                    s.want(&all);
                    for q in shown {
                        let ready = s.get(q).is_some();
                        let was = held.insert(q, ready);
                        if was.is_none() {
                            seen += 1;
                            late += u32::from(!ready);
                        }
                    }
                    slow = slow.max(t.elapsed());
                    n += 1;
                    std::thread::sleep(
                        (begin + Duration::from_millis(n * 1000 / 60))
                            .saturating_duration_since(Instant::now()),
                    );
                }
            }
            println!(
                "{threads} threads, {speed} m/s: first picture {first:?}, {seen} squares seen, {late} of them too late, slowest step on the game's side {slow:?}"
            );
            (seen, late)
        }
    }
}
