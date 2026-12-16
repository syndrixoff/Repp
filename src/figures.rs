//! Pictures and live views of the 3D figures. On a phone they are drawn on a worker thread so the
//! interface never waits; the desktop preview draws them directly.
use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

use crate::images::{AssetLoader, RgbaImage};
use crate::models::Exercise;
use crate::motion::catalog::Spec;
use crate::motion::{spec_for, Studio, View};

const FILES: [&str; 4] = ["male.fig", "female.fig", "gear.eqp", "tuned.mot"];
const KEEP: usize = 140;

/// Picture sizes in pixels.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Size {
    Small,
    Card,
}
impl Size {
    fn px(self) -> (usize, usize) {
        match self {
            Size::Small => (112, 112),
            Size::Card => (336, 272),
        }
    }
}

#[derive(Clone, Copy)]
struct Job {
    id: usize,
    female: bool,
    spec: Spec,
    clock: f32,
    view: View,
    size: (usize, usize),
    fine: bool,
    key: Key,
}
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Key {
    Live,
    Still(usize, bool, Size),
}
type Done = (Key, usize, bool, Option<RgbaImage>);

pub struct Figures {
    specs: HashMap<usize, Spec>,
    stills: HashMap<(usize, bool, Size), Option<RgbaImage>>,
    order: Vec<(usize, bool, Size)>,
    waiting: HashSet<Key>,
    live: Option<(usize, bool, RgbaImage)>,
    direct: Option<Studio>,
    link: Option<(Sender<Job>, Receiver<Done>)>,
}

fn run(st: &mut Studio, j: &Job) -> Option<RgbaImage> {
    let (w, h) = j.size;
    let px = st.draw(j.id, j.female, &j.spec, j.clock, j.view, w, h, 2, usize::from(!j.fine))?;
    Some((w as u32, h as u32, Arc::from(px.into_boxed_slice())))
}

impl Figures {
    pub fn new(loader: &dyn AssetLoader, exercises: &[Exercise]) -> Figures {
        let specs = exercises.iter().map(|e| (e.id, spec_for(e.id, &e.name, &e.equipment, &e.primary_muscle))).collect();
        let files: HashMap<&str, Vec<u8>> = FILES.iter().filter_map(|f| Some((*f, loader.load_bytes(&format!("figure/{f}"))?))).collect();
        let make = move || Studio::new(|n| files.get(n).cloned());
        let mut me = Figures { specs, stills: HashMap::new(), order: Vec::new(), waiting: HashSet::new(), live: None, direct: None, link: None };
        if cfg!(target_os = "android") {
            let (tx, jobs) = channel::<Job>();
            let (done, rx) = channel::<Done>();
            let worker = std::thread::Builder::new().name("figures".into()).spawn(move || {
                let mut st = make();
                let mut queue: Vec<Job> = Vec::new();
                // picture scale of the live view, lowered when the phone cannot keep up
                let mut scale = 1.0f32;
                loop {
                    if queue.is_empty() {
                        match jobs.recv() {
                            Ok(j) => queue.push(j),
                            Err(_) => return,
                        }
                    }
                    queue.extend(jobs.try_iter());
                    // the live view goes first, then whatever was asked for last (what is on screen now)
                    let i = queue.iter().rposition(|j| j.key == Key::Live).unwrap_or(queue.len() - 1);
                    let mut j = queue.remove(i);
                    let live = j.key == Key::Live;
                    if live {
                        let fit = |v: usize| (v as f32 * scale) as usize & !1;
                        j.size = (fit(j.size.0), fit(j.size.1));
                    }
                    let t = std::time::Instant::now();
                    let img = run(&mut st, &j);
                    if live {
                        match t.elapsed().as_millis() {
                            0..=14 => scale = (scale * 1.06).min(1.0),
                            15..=36 => {}
                            _ => scale = (scale * 0.9).max(0.5),
                        }
                    }
                    if done.send((j.key, j.id, j.female, img)).is_err() {
                        return;
                    }
                }
            });
            if worker.is_ok() {
                me.link = Some((tx, rx));
            }
        } else {
            me.direct = Some(make());
        }
        me
    }

    pub fn spec(&self, id: usize) -> Option<&Spec> {
        self.specs.get(&id)
    }

    fn collect(&mut self) {
        let Some((_, rx)) = &self.link else { return };
        for (key, id, female, img) in rx.try_iter() {
            self.waiting.remove(&key);
            match key {
                Key::Live => self.live = img.map(|i| (id, female, i)),
                Key::Still(id, f, s) => {
                    self.stills.insert((id, f, s), img);
                    self.order.push((id, f, s));
                }
            }
        }
        while self.order.len() > KEEP {
            let old = self.order.remove(0);
            self.stills.remove(&old);
        }
    }

    fn ask(&mut self, j: Job) -> Option<RgbaImage> {
        if let Some(st) = &mut self.direct {
            return run(st, &j);
        }
        if self.waiting.insert(j.key) {
            let sent = self.link.as_ref().is_some_and(|(tx, _)| tx.send(j).is_ok());
            if !sent {
                self.waiting.remove(&j.key);
            }
        }
        None
    }

    /// Picture of an exercise near its hardest point, or `None` while it is still being drawn.
    pub fn still(&mut self, id: usize, female: bool, size: Size) -> Option<RgbaImage> {
        self.collect();
        let k = (id, female, size);
        if let Some(i) = self.stills.get(&k) {
            return i.clone();
        }
        let spec = *self.spec(id)?;
        let len = match spec.time {
            crate::motion::catalog::Time::Cycle(c) if c > 0.0 => c,
            _ => 4.2,
        };
        let j = Job { id, female, spec, clock: len * 0.42, view: View { yaw: 0.0, pitch: 8.0, zoom: 1.06 }, size: size.px(), fine: size == Size::Card, key: Key::Still(id, female, size) };
        let img = self.ask(j);
        if self.direct.is_some() {
            self.stills.insert(k, img.clone());
        }
        img
    }

    /// Newest frame of the moving figure; asks for the next one.
    pub fn live(&mut self, id: usize, female: bool, clock: f32, view: View, size: (usize, usize)) -> Option<RgbaImage> {
        self.collect();
        let spec = *self.spec(id)?;
        let img = self.ask(Job { id, female, spec, clock, view, size, fine: true, key: Key::Live });
        if self.direct.is_some() {
            return img;
        }
        self.live.as_ref().filter(|l| l.0 == id && l.1 == female).map(|l| l.2.clone())
    }
}
