use crate::{
    art,
    bitmap::{self, rgba, Canvas, Line, Pixels},
    mac::*,
    metal::{Instance, Metal},
};
use std::{
    collections::{HashMap, HashSet, VecDeque},
    path::{Path, PathBuf},
    sync::mpsc,
};
pub const SHEET_PIXELS: usize = 384;
pub const FONT: &str = "HelveticaNeue";
pub const BOLD: &str = "HelveticaNeue-Bold";
pub const MONO: &str = "Menlo";
struct Asset {
    #[cfg(any(test, feature = "qa"))]
    cpu: Option<Pixels>,
    texture: Option<Owned>,
    bytes: usize,
    w: f64,
    h: f64,
    last: u64,
}
struct Draw {
    key: String,
    area: Rect,
    clip: Rect,
    radius: f64,
    col: u32,
    opacity: f64,
    brightness: f64,
}
pub enum Work {
    Image(PathBuf, usize),
    Roll(String),
}
impl Work {
    fn load(self) -> Result<Pixels, String> {
        match self {
            Work::Image(path, max) => bitmap::read(&path, max),
            Work::Roll(s) => Ok(art::canister(&s, 2)),
        }
    }
}
type Ready = (String, Result<Pixels, String>);
pub struct Scene {
    pub w: f64,
    pub h: f64,
    pub clip: Rect,
    pub alpha: f64,
    pub metal: Option<Metal>,
    pub blocking: bool,
    ops: Vec<Draw>,
    assets: HashMap<String, Asset>,
    generation: u64,
    sender: mpsc::Sender<Ready>,
    receiver: mpsc::Receiver<Ready>,
    running: HashSet<String>,
    queue: VecDeque<(String, Work)>,
    failed: HashSet<String>,
    pub warning: Option<String>,
}
impl Scene {
    pub fn new(metal: Option<Metal>, blocking: bool) -> Self {
        let (sender, receiver) = mpsc::channel();
        let mut s = Self {
            w: 0.,
            h: 0.,
            clip: Rect::default(),
            alpha: 1.,
            metal,
            blocking,
            ops: vec![],
            assets: HashMap::new(),
            generation: 0,
            sender,
            receiver,
            running: HashSet::new(),
            queue: VecDeque::new(),
            failed: HashSet::new(),
            warning: None,
        };
        s.add(
            "",
            Pixels {
                bytes: vec![255; 4],
                w: 1,
                h: 1,
            },
        );
        s
    }
    fn add(&mut self, key: &str, px: Pixels) {
        let texture = self.metal.as_ref().map(|m| m.upload(&px));
        let bytes = px.bytes.len();
        let (w, h) = (px.w as f64, px.h as f64);
        self.assets.insert(
            key.into(),
            Asset {
                #[cfg(any(test, feature = "qa"))]
                cpu: if texture.is_none() { Some(px) } else { None },
                texture,
                bytes,
                w,
                h,
                last: self.generation,
            },
        );
    }
    pub fn forget_roll(&mut self, folder: &Path) {
        let for_roll = |key: &str| {
            key.split_once('/').is_some_and(|(kind, path)| {
                kind.parse::<usize>().is_ok() && Path::new(path).starts_with(folder)
            })
        };
        self.assets.retain(|key, _| !for_roll(key));
        self.queue.retain(|(key, _)| !for_roll(key));
        self.failed.retain(|key| !for_roll(key));
        // A decode started just before the move may return a missing-file
        // warning or a stale image. Ignore its reply in begin().
        self.running.retain(|key| !for_roll(key));
    }
    pub fn begin(&mut self, w: f64, h: f64) {
        self.w = w;
        self.h = h;
        self.clip = rect(0., 0., w, h);
        self.alpha = 1.;
        self.ops.clear();
        self.generation += 1;
        self.queue.clear();
        while let Ok((k, r)) = self.receiver.try_recv() {
            if self.running.remove(&k) {
                self.finish(&k, r);
            }
        }
    }
    fn finish(&mut self, k: &str, r: Result<Pixels, String>) {
        match r {
            Ok(p) => self.add(k, p),
            Err(e) => {
                self.failed.insert(k.into());
                self.warning = Some(e)
            }
        }
    }
    pub fn end(&mut self) -> bool {
        // Rebuild requests each frame. Fast flicks never leave a long queue of stale scans.
        while self.running.len() < 3 {
            let Some((key, work)) = self.queue.pop_front() else {
                break;
            };
            // Never decode three full originals concurrently while arrowing.
            if matches!(&work,Work::Image(_,max) if *max>1024)
                && self
                    .running
                    .iter()
                    .any(|k| k.starts_with("5200/") || k.starts_with("2560/"))
            {
                continue;
            }
            if !self.running.insert(key.clone()) {
                continue;
            }
            let sender = self.sender.clone();
            std::thread::spawn(move || {
                let _pool = Pool::new();
                let result = work.load();
                let _ = sender.send((key, result));
            });
        }
        // Release a large viewer texture as soon as it leaves the screen.
        // Small previews stay warm for dragging, scrolling and rewinding.
        self.assets
            .retain(|_, a| a.bytes <= 8 * 1024 * 1024 || a.last == self.generation);
        let mut size = self.assets.values().map(|a| a.bytes).sum::<usize>();
        const BUDGET: usize = 56 * 1024 * 1024;
        if size > BUDGET || self.assets.len() > 420 {
            let mut stale = self
                .assets
                .iter()
                .filter(|(k, a)| !k.is_empty() && a.last < self.generation)
                .map(|(k, a)| (a.last, k.clone()))
                .collect::<Vec<_>>();
            stale.sort_unstable();
            for (_, k) in stale {
                if size <= BUDGET && self.assets.len() <= 420 {
                    break;
                }
                size -= self.assets.remove(&k).unwrap().bytes
            }
        }
        !self.running.is_empty()
    }
    fn request(&mut self, k: &str, make: impl FnOnce() -> Work) -> bool {
        if self.assets.contains_key(k) {
            return true;
        }
        if self.failed.contains(k) || self.running.contains(k) {
            return false;
        }
        if self.blocking {
            self.finish(k, make().load());
            return self.assets.contains_key(k);
        }
        if !self.queue.iter().any(|(s, _)| s == k) {
            self.queue.push_back((k.to_owned(), make()))
        }
        false
    }
    fn draw(&mut self, key: &str, r: Rect, radius: f64, col: u32, opacity: f64, brightness: f64) {
        let clip = r.intersect(self.clip);
        if clip.w <= 0. || clip.h <= 0. || opacity * self.alpha <= 0. {
            return;
        }
        self.assets.get_mut(key).unwrap().last = self.generation;
        self.ops.push(Draw {
            key: key.into(),
            area: r,
            clip,
            radius,
            col,
            opacity: opacity * self.alpha,
            brightness,
        })
    }
    pub fn fill(&mut self, r: Rect, col: u32, radius: f64) {
        self.draw("", r, radius, col, 1., 1.)
    }
    pub fn border(&mut self, r: Rect, bg: u32, line: u32, radius: f64) {
        self.fill(r, line, radius);
        self.fill(r.inset(1.), bg, (radius - 1.).max(0.))
    }
    pub fn sprite(&mut self, key: &str, r: Rect, make: impl FnOnce() -> Pixels) {
        if !self.assets.contains_key(key) {
            self.add(key, make())
        }
        self.draw(key, r, 0., 0xffffffff, 1., 1.)
    }
    pub fn prepare_center(&mut self, name: &str) {
        let key = format!("roll/{name}");
        self.request(&key, || Work::Roll(name.to_owned()));
    }
    pub fn prepare_preview(&mut self, path: &Path) {
        let key = format!("1024/{}", path.display());
        if self.request(&key, || Work::Image(path.into(), 1024)) {
            self.assets.get_mut(&key).unwrap().last = self.generation;
        }
    }
    pub fn roll(&mut self, name: &str, r: Rect) {
        let k = format!("roll/{name}");
        if self.request(&k, || Work::Roll(name.to_string())) {
            self.draw(&k, r, 0., 0xffffffff, 1., 1.)
        }
    }
    pub fn photo(
        &mut self,
        path: &Path,
        r: Rect,
        max: usize,
        cover: bool,
        brightness: f64,
    ) -> bool {
        let k = format!("{max}/{}", path.display());
        if !self.request(&k, || Work::Image(path.into(), max)) {
            return false;
        }
        let a = &self.assets[&k];
        let fit = r.fit(a.w / a.h, cover);
        let clip = self.clip;
        self.clip = self.clip.intersect(r);
        self.draw(&k, fit, 0., 0xffffffff, 1., brightness);
        self.clip = clip;
        true
    }
    #[cfg(test)]
    pub fn image_bytes(&self, max: usize) -> usize {
        let prefix = format!("{max}/");
        self.assets
            .iter()
            .filter(|(k, _)| k.starts_with(&prefix))
            .map(|(_, a)| a.bytes)
            .sum()
    }
    pub fn ratio(&self, path: &Path, max: usize) -> Option<f64> {
        let a = self.assets.get(&format!("{max}/{}", path.display()))?;
        Some(a.w / a.h)
    }
    pub fn text(
        &mut self,
        s: &str,
        r: Rect,
        size: f64,
        col: u32,
        font: &str,
        align: f64,
        kern: f64,
    ) {
        if s.is_empty() || r.w <= 0. || r.intersect(self.clip).h <= 0. {
            return;
        }
        let key = format!("t/{font}/{size:.2}/{kern:.2}/{col}/{:.0}/{s}", r.w);
        if !self.assets.contains_key(&key) {
            let mut text = s.replace(['\n', '\r'], " ");
            let width = |s: &str| Line::new(s, size, font, kern).width();
            if width(&text) > r.w {
                let chars = text.chars().collect::<Vec<_>>();
                let (mut lo, mut hi) = (0, chars.len());
                while lo < hi {
                    let mid = (lo + hi).div_ceil(2);
                    let test = chars[..mid].iter().chain([&'…']).collect::<String>();
                    if width(&test) <= r.w {
                        lo = mid
                    } else {
                        hi = mid - 1
                    }
                }
                text = chars[..lo].iter().chain([&'…']).collect()
            }
            let w = (width(&text) + 6.).ceil();
            let h = (size * 1.55 + 4.).ceil();
            let c = Canvas::new((w * 2.) as usize, (h * 2.) as usize, 2.);
            c.text(
                &text,
                3.,
                h * 0.5 + size * 0.345,
                size,
                font,
                col,
                kern,
                0.,
                0.,
            );
            self.add(&key, c.finish());
        }
        let a = &self.assets[&key];
        let (w, h) = (a.w * 0.5, a.h * 0.5);
        self.draw(
            &key,
            rect(
                r.x - 3. + (r.w - w + 6.) * align,
                r.y + (r.h - h) * 0.5,
                w,
                h,
            ),
            0.,
            0xffffffff,
            1.,
            1.,
        )
    }
    pub fn label(&mut self, s: &str, r: Rect, size: f64, col: u32) {
        self.text(s, r, size, col, FONT, 0.5, 0.)
    }
    pub fn normal(&mut self, s: &str, r: Rect, size: f64, col: u32) {
        self.text(s, r, size, col, FONT, 0., 0.)
    }
    fn instances(&self) -> impl Iterator<Item = (Id, Instance)> + '_ {
        let xy = |r: Rect| [r.x as f32, r.y as f32, r.w as f32, r.h as f32];
        self.ops.iter().map(move |op| {
            let tex = self.assets[&op.key].texture.as_ref().unwrap().0;
            let [r, g, b, a] = rgba(op.col);
            let v = op.brightness;
            (
                tex,
                Instance {
                    area: xy(op.area),
                    clip: xy(op.clip),
                    tint: [
                        (v * r) as f32,
                        (v * g) as f32,
                        (v * b) as f32,
                        (a * op.opacity) as f32,
                    ],
                    screen: [self.w as f32, self.h as f32, op.radius as f32, 0.],
                },
            )
        })
    }
    pub fn present(&self, view: Id) {
        self.metal.as_ref().unwrap().present(view, self.instances())
    }
    /// Deterministic QA path. This is never used for an application window.
    #[cfg(any(test, feature = "qa"))]
    pub fn snapshot(&self) -> Result<Pixels, String> {
        if let Some(m) = &self.metal {
            return m.offscreen(self.w as usize, self.h as usize, self.instances());
        }
        let c = Canvas::new(self.w as usize, self.h as usize, 1.);
        for op in &self.ops {
            c.save();
            c.clip(op.clip, 0.);
            c.alpha(op.opacity);
            if op.key.is_empty() {
                c.fill(op.area, op.col, op.radius)
            } else {
                c.image(self.assets[&op.key].cpu.as_ref().unwrap(), op.area);
                if op.brightness < 1. {
                    c.fill(op.area, ((1. - op.brightness) * 255.) as u32, 0.)
                }
            }
            c.restore()
        }
        Ok(c.finish())
    }
}
