//! Keeps the painted squares round the camera in a texture. Two threads paint ahead of it; what the picture needs at once is painted at once.

use std::collections::HashSet;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};

use godot::classes::image::Format;
use godot::classes::{Image, ImageTexture, Texture2DArray};
use godot::prelude::*;

use super::painter::{AH, AW, DEEP, H, Painted, Painter, W, WIDE};

/// squares each way that are kept: 48 m by 50 m
const N: i32 = 8;
const NOWHERE: (i32, i32) = (i32::MIN, i32::MIN);
type Square = (i32, i32);

pub struct Ground {
    painter: Arc<Painter>,
    ask: Sender<Square>,
    done: Receiver<(Square, Painted)>,
    asked: HashSet<Square>,
    /// what each layer holds
    held: Vec<(Square, Painted)>,
    pub texture: Gd<Texture2DArray>,
    /// light and fog in the air of all of them; it goes round at the edges, so it can be read softly across the seams
    pub air: Gd<ImageTexture>,
    sky: Vec<u8>,
    stale: bool,
}

fn layer(s: Square) -> usize {
    (s.0.rem_euclid(N) + s.1.rem_euclid(N) * N) as usize
}

fn picture(b: &[u8]) -> Option<Gd<Image>> {
    let b = PackedByteArray::from(b);
    Image::create_from_data(W as i32, H as i32, false, Format::RGBA8, &b)
}

fn clouds(b: &[u8]) -> Option<Gd<Image>> {
    let (w, h) = (AW as i32 * N, AH as i32 * N);
    Image::create_from_data(w, h, false, Format::RGBA8, &PackedByteArray::from(b))
}

impl Ground {
    pub fn new(painter: Painter) -> Result<Self, String> {
        let painter = Arc::new(painter);
        let (ask, jobs) = channel::<Square>();
        let (tell, done) = channel();
        let jobs = Arc::new(Mutex::new(jobs));
        for _ in 0..2 {
            let (p, jobs, tell) = (painter.clone(), jobs.clone(), tell.clone());
            std::thread::spawn(move || {
                loop {
                    // (ends when the area is gone)
                    let Ok(Ok(s)) = jobs.lock().map(|j| j.recv()) else {
                        return;
                    };
                    if tell.send((s, p.paint(s.0, s.1))).is_err() {
                        return;
                    }
                }
            });
        }
        let empty = picture(&vec![0; W * H * 4]).ok_or("no picture for the ground")?;
        let all: Array<Gd<Image>> = (0..N * N).map(|_| empty.clone()).collect();
        let mut texture = Texture2DArray::new_gd();
        texture.create_from_images(&all);
        let sky = vec![0; AW * AH * 4 * (N * N) as usize];
        let air = clouds(&sky)
            .and_then(|i| ImageTexture::create_from_image(&i))
            .ok_or("no picture for the air")?;
        Ok(Self {
            painter,
            ask,
            done,
            asked: HashSet::new(),
            held: vec![(NOWHERE, Painted::default()); (N * N) as usize],
            texture,
            air,
            sky,
            stale: true,
        })
    }
    fn put(&mut self, s: Square, b: Painted) {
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
        self.held[layer(s)] = (s, b);
    }
    /// The picture shows the ground round `c`, `half` metres each way.
    pub fn tick(&mut self, c: Vector3, half: (f32, f32)) {
        // (Light falls slantwise: what lies a little beside the picture shines into it.)
        const EDGE: f32 = 2.2;
        let a = Painter::square(c.x - half.0 - EDGE, c.z - half.1 - EDGE);
        let b = Painter::square(c.x + half.0 + EDGE, c.z + half.1 + EDGE);
        let ahead =
            |s: Square| s.0 >= a.0 - 1 && s.0 <= b.0 + 1 && s.1 >= a.1 - 1 && s.1 <= b.1 + 1;
        // a few each time: handing one over costs time, too
        for _ in 0..3 {
            let Ok((s, bytes)) = self.done.try_recv() else {
                break;
            };
            self.asked.remove(&s);
            if ahead(s) {
                self.put(s, bytes);
            }
        }
        let mut now = Vec::new();
        for z in a.1 - 1..=b.1 + 1 {
            for x in a.0 - 1..=b.0 + 1 {
                let s = (x, z);
                if self.held[layer(s)].0 == s {
                    continue;
                }
                if x >= a.0 && x <= b.0 && z >= a.1 && z <= b.1 {
                    now.push(s);
                } else if self.asked.insert(s) {
                    // (it fails only if the threads are gone; then it is painted when it is seen)
                    let _ = self.ask.send(s);
                }
            }
        }
        // after a jump there are many: all hands
        let p = &self.painter;
        let done: Vec<_> = std::thread::scope(|t| {
            let all: Vec<_> = now
                .chunks(now.len().div_ceil(4).max(1))
                .map(|c| {
                    t.spawn(move || {
                        c.iter()
                            .map(|s| (*s, p.paint(s.0, s.1)))
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            all.into_iter()
                .filter_map(|h| h.join().ok())
                .flatten()
                .collect()
        });
        for (s, b) in done {
            self.put(s, b);
        }
        if std::mem::take(&mut self.stale)
            && let Some(i) = clouds(&self.sky)
        {
            self.air.update(&i);
        }
    }
    /// 0 dry, 1 damp, 2 water, as far as it is known.
    pub fn wetness(&self, p: Vector3) -> u8 {
        let s = Painter::square(p.x, p.z);
        let (at, b) = &self.held[layer(s)];
        if *at != s {
            return 0;
        }
        let x = ((p.x / WIDE).rem_euclid(1.0) * W as f32) as usize;
        let y = ((p.z / DEEP).rem_euclid(1.0) * H as f32) as usize;
        b.floor
            .get((y.min(H - 1) * W + x.min(W - 1)) * 4 + 2)
            .map_or(0, |w| (f32::from(*w) / 127.5).round() as u8)
    }
}
