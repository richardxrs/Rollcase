use crate::{
    archive::{Fields, Roll},
    art,
    mac::*,
    motion::{Track, Winding},
};
use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
};
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Panel {
    #[default]
    None,
    Settings,
    Filters,
    Details,
    Stocks,
    Delete {
        index: usize,
        from_details: bool,
    },
    Sheet,
    Favorites,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    None,
    Home,
    Grid,
    Shelf,
    Import,
    Filter,
    Favorites,
    Sheet,
    Back,
    Prev,
    Next,
    Open,
    Star,
    Edit,
    Theme,
    Help,
    Zoom,
    Close,
    Sound,
    Folder,
    Clear,
    Apply,
    Choose,
    Save,
    Delete,
    DeleteCard(usize),
    ConfirmDelete,
    Browse,
    Export,
    Select(usize),
    Card(usize),
    Frame(usize),
    Tick(usize),
    Cell(usize, usize),
    Stock(usize),
}
#[derive(Debug)]
pub enum Effect {
    Tick,
    Wind(bool, f64),
    Pref(&'static str, String),
    Favorite(String, usize, bool),
    Save,
    Delete(String),
    Folder,
    Choose,
    Export,
    RemovedFolder,
}
#[derive(Clone, Copy)]
pub struct Zoom {
    pub scale: f64,
    pub x: f64,
    pub y: f64,
    pub start: f64,
    pub origin_x: f64,
}
impl Zoom {
    fn new(start: f64) -> Self {
        Self {
            scale: 1.,
            x: 0.,
            y: 0.,
            start,
            origin_x: 0.,
        }
    }
    pub fn progress(&self, t: f64) -> f64 {
        // Solve cubic-bezier(0.2,0.75,0.2,1) in time, as in the photo viewer.
        let x = ((t - self.start) / 320.).clamp(0., 1.);
        if x == 0. || x == 1. {
            return x;
        }
        let (mut l, mut r) = (0., 1.);
        for _ in 0..14 {
            let u = (l + r) * 0.5;
            if 0.6 * u * (1. - u) + u * u * u < x {
                l = u
            } else {
                r = u
            }
        }
        let u = (l + r) * 0.5;
        2.25 * u * (1. - u) * (1. - u) + 3. * u * u * (1. - u) + u * u * u
    }
}
/// A CSS "ease" transition, including the shorter reverse when the pointer
/// leaves a canister before it has reached the top of its six-point lift.
#[derive(Clone, Copy)]
struct Hover {
    action: Action,
    initial: f64,
    target: f64,
    start: f64,
}
impl Hover {
    fn duration(&self) -> f64 {
        (self.initial - self.target).abs() * 250.
    }
    fn value(&self, now: f64) -> f64 {
        if now >= self.start + self.duration() {
            return self.target;
        }
        let t = ((now - self.start) / self.duration()).clamp(0., 1.);
        self.initial + (self.target - self.initial) * crate::motion::ease(t)
    }
}
pub struct Layout {
    pub w: f64,
    pub h: f64,
    pub roll: f64,
    pub pitch: f64,
    pub spacing: f64,
    pub strip: f64,
    pub pad: f64,
    pub info: f64,
}
impl Layout {
    pub fn new(w: f64, h: f64) -> Self {
        let roll = if h <= 630. {
            (0.34 * h).min(0.42 * w)
        } else if w <= 950. {
            (0.38 * h).min(0.34 * w)
        } else {
            (0.39 * h).min(0.26 * w).min(450.)
        };
        let pitch = (w * 0.36)
            .min(h * if h < 620. { 0.33 } else { 0.39 })
            .min(530.)
            .round();
        Self {
            w,
            h,
            roll,
            pitch,
            spacing: (roll * 0.8).max(w * if w < 950. { 0.285 } else { 0.224 }),
            strip: (pitch * 0.93).round(),
            pad: (w * 0.0364).clamp(24., 74.),
            info: if h <= 630. { 0.72 * h } else { 0.73 * h },
        }
    }
}
#[derive(Debug, Clone)]
pub struct Input {
    pub i: usize,
    pub r: Rect,
    pub placeholder: &'static str,
    pub lines: bool,
}
#[derive(Clone, Copy)]
struct Drag {
    x: f64,
    y: f64,
    pos: f64,
    pan: (f64, f64),
    active: bool,
    hit: Action,
}
/// Dim neighboring frames and ease the height of the selected tick.
#[derive(Default)]
pub struct Highlights {
    from: usize,
    to: usize,
    strip: bool,
    start: f64,
    elapsed: f64,
    initialized: bool,
}
impl Highlights {
    pub fn update(&mut self, target: usize, strip: bool, now: f64, instant: bool) {
        if instant || !self.initialized || self.strip != strip {
            self.from = target;
            self.to = target;
            self.strip = strip;
            self.initialized = true;
            self.start = now - 300.;
        } else if self.to != target {
            self.from = self.to;
            self.to = target;
            self.start = now
        }
        self.elapsed = now - self.start;
    }
    pub fn weight(&self, i: usize, duration: f64) -> f64 {
        let t = crate::motion::ease(self.elapsed / duration);
        if i == self.to {
            t
        } else if i == self.from {
            1. - t
        } else {
            0.
        }
    }
}
pub struct Browser {
    pub highlights: Highlights,
    pub all: Vec<Roll>,
    pub visible: Vec<usize>,
    pub shelf: Track,
    pub strip: Option<Track>,
    pub grid: bool,
    pub viewer: Option<Zoom>,
    pub opened: f64,
    pub winding: Option<Winding>,
    pub reduce: bool,
    pub stars: HashSet<(String, usize)>,
    pub dark: bool,
    pub sounds: bool,
    pub filters: [String; 4],
    pub form: Fields,
    pub files: Vec<PathBuf>,
    pub editing: bool,
    pub panel: Panel,
    pub cells: Vec<(usize, usize)>,
    pub grid_scroll: f64,
    pub scroll: f64,
    pub limit: f64,
    pub hits: Vec<(Rect, Action)>,
    pub inputs: Vec<Input>,
    pub hover: Action,
    transitions: Vec<Hover>,
    pub pointer: (f64, f64),
    pub effects: Vec<Effect>,
    pub layout: Layout,
    pub now: f64,
    pub busy: Option<String>,
    pub toast: Option<(String, f64)>,
    drag: Option<Drag>,
    return_sheet: bool,
    refresh_after: bool,
    quiet: f64,
}
impl Browser {
    pub fn from_archive(
        archive: &crate::archive::Archive,
        reduce: bool,
    ) -> crate::archive::Result<Self> {
        Ok(Self::new(
            archive.load()?,
            archive.preferences()?,
            archive.stars()?,
            reduce,
        ))
    }
    pub fn new(
        rolls: Vec<Roll>,
        prefs: HashMap<String, String>,
        stars: HashSet<(String, usize)>,
        reduce: bool,
    ) -> Self {
        let enabled = |key: &str| prefs.get(key).is_none_or(|v| v != "0");
        let mut b = Self {
            highlights: Highlights::default(),
            all: rolls,
            visible: vec![],
            shelf: Track::new(0, 0, true),
            strip: None,
            grid: false,
            viewer: None,
            opened: 0.,
            winding: None,
            reduce,
            stars,
            dark: prefs.get("dark").is_some_and(|s| s == "1"),
            sounds: enabled("sound"),
            filters: Default::default(),
            form: Default::default(),
            files: vec![],
            editing: false,
            panel: Panel::None,
            cells: Vec::new(),
            grid_scroll: 0.,
            scroll: 0.,
            limit: 0.,
            hits: vec![],
            inputs: vec![],
            hover: Action::None,
            transitions: Vec::new(),
            pointer: (-1., -1.),
            effects: vec![],
            layout: Layout::new(1190., 772.),
            now: 0.,
            busy: None,
            toast: None,
            drag: None,
            return_sheet: false,
            refresh_after: false,
            quiet: 0.,
        };
        b.refresh(prefs.get("latest").map_or("", String::as_str));
        b
    }
    pub fn matches(&self, r: &Roll, filters: &[String]) -> bool {
        if !(1..=3).all(|i| filters[i].is_empty() || filters[i] == r.data[[0, 0, 2, 4][i]]) {
            return false;
        }
        if filters[0].trim().is_empty() {
            return true;
        }
        let hay = r.data.join(" ").to_lowercase();
        filters[0]
            .to_lowercase()
            .split_whitespace()
            .all(|w| hay.contains(w))
    }
    pub fn refresh(&mut self, id: &str) {
        self.visible = self
            .all
            .iter()
            .enumerate()
            .filter_map(|(i, r)| self.matches(r, &self.filters).then_some(i))
            .collect();
        let i = self
            .visible
            .iter()
            .position(|&n| self.all[n].id == id)
            .unwrap_or(0);
        self.shelf = Track::new(self.visible.len(), i, true);
        self.refresh_after = false;
    }
    pub fn current(&self) -> &Roll {
        &self.all[self.visible[self.shelf.index]]
    }
    pub fn id(&self) -> String {
        if self.visible.is_empty() {
            String::new()
        } else {
            self.current().id.clone()
        }
    }
    pub fn track(&self) -> &Track {
        self.strip.as_ref().unwrap_or(&self.shelf)
    }
    fn track_mut(&mut self) -> &mut Track {
        self.strip.as_mut().unwrap_or(&mut self.shelf)
    }
    pub fn starred(&self, r: &Roll, i: usize) -> bool {
        self.stars.contains(&(r.id.clone(), i))
    }
    pub fn note(&mut self, s: impl Into<String>) {
        self.toast = Some((s.into(), self.now + 3900.))
    }
    pub fn rewinding(&self) -> bool {
        matches!(self.winding, Some(Winding::Back { .. }))
    }
    fn tick(&mut self) {
        if self.sounds {
            self.effects.push(Effect::Tick)
        }
    }
    fn pref(&mut self, k: &'static str, v: bool) {
        self.effects
            .push(Effect::Pref(k, if v { "1" } else { "0" }.into()))
    }
    fn step(&mut self, index: isize) {
        let now = self.now;
        if self.track_mut().aim(index, now) {
            self.tick()
        }
        if self.viewer.is_some() {
            self.viewer = Some(Zoom::new(now - 400.))
        }
    }
    fn settle(&mut self) {
        let t = self.now;
        self.track_mut().settle(t)
    }
    fn open(&mut self, instant: bool) {
        if self.visible.is_empty() || self.strip.is_some() {
            return;
        }
        self.settle();
        self.strip = Some(Track::new(self.current().photos.len(), 0, false));
        self.effects.push(Effect::Pref("latest", self.id()));
        if instant || self.reduce {
            self.opened = 1.
        } else {
            self.winding = Some(Winding::Out { start: self.now })
        }
        if !instant && self.sounds {
            self.effects
                .push(Effect::Wind(false, if self.reduce { 280. } else { 990. }))
        }
    }
    fn back(&mut self) {
        if self.viewer.take().is_some() {
            self.settle();
            if self.return_sheet {
                self.return_sheet = false;
                self.panel(Panel::Sheet)
            }
            return;
        }
        if let Some(strip) = self.strip {
            let back = Winding::back(self.now, strip.pos, self.opened, self.reduce);
            if self.sounds {
                self.effects.push(Effect::Wind(
                    true,
                    if self.reduce { 280. } else { back.duration() },
                ))
            }
            self.winding = Some(back);
            self.drag = None;
        } else {
            self.grid = false
        }
    }
    pub fn advance(&mut self, t: f64) -> bool {
        self.now = t;
        self.transitions.retain(|h| t < h.start + h.duration());
        let mut busy = false;
        if let Some(w) = self.winding {
            let (open, frame, done) = w.sample(t, self.reduce);
            self.opened = open;
            if let Some(f) = frame {
                if let Some(s) = self.strip.as_mut() {
                    s.drag(f, t);
                }
            }
            if done {
                self.winding = None;
                if frame.is_some() {
                    self.strip = None;
                    self.quiet = t + 100.;
                    if self.refresh_after {
                        self.refresh(&self.id())
                    }
                }
            } else {
                busy = true
            }
        }
        let reduce = self.reduce;
        if self.track_mut().advance(t, reduce) {
            self.tick()
        }
        if self.toast.as_ref().is_some_and(|v| t >= v.1) {
            self.toast = None
        }
        self.highlights.update(
            self.track().index,
            self.strip.is_some(),
            t,
            self.reduce || self.rewinding(),
        );
        busy || self.animating_hover()
            || self.highlights.elapsed < 250.
            || self.track().active()
            || self.viewer.is_some_and(|z| z.progress(t) < 1.)
    }
    fn show_photo(&mut self) {
        // Keep the actual position on the strip before centering the selection.
        let dx = (self.track().index as f64 - self.track().pos) * self.layout.pitch;
        self.settle();
        let mut z = Zoom::new(self.now - if self.reduce { 400. } else { 0. });
        z.origin_x = dx;
        self.viewer = Some(z)
    }
    pub fn animating_hover(&self) -> bool {
        !self.transitions.is_empty()
    }
    pub fn hover_weight(&self, a: Action) -> f64 {
        self.transitions
            .iter()
            .find(|h| h.action == a)
            .map_or(if a == self.hover { 1. } else { 0. }, |h| h.value(self.now))
    }
    pub fn set_hover(&mut self, a: Action) {
        if self.hover == a {
            return;
        }
        for (action, target) in [(self.hover, 0.), (a, 1.)] {
            if !matches!(action, Action::Card(_) | Action::Frame(_)) {
                continue;
            }
            let initial = self.hover_weight(action);
            self.transitions.retain(|h| h.action != action);
            if !self.reduce && initial != target {
                self.transitions.push(Hover {
                    action,
                    initial,
                    target,
                    start: self.now,
                });
            }
        }
        self.hover = a;
    }
    pub fn panel(&mut self, p: Panel) {
        self.settle();
        self.panel = p;
        self.drag = None;
        self.hits.clear();
        // Construct the contact sheet once per opening. A scroll or texture
        // upload should never scan every frame in the photo library.
        self.cells.clear();
        if p == Panel::Sheet {
            self.cells
                .extend((0..self.current().photos.len()).map(|i| (self.shelf.index, i)));
        } else if p == Panel::Favorites {
            let by_id: HashMap<_, _> = self
                .visible
                .iter()
                .enumerate()
                .map(|(vi, &idx)| (self.all[idx].id.as_str(), (vi, self.all[idx].photos.len())))
                .collect();
            for (id, i) in &self.stars {
                if let Some(&(vi, n)) = by_id.get(id.as_str()) {
                    if *i < n {
                        self.cells.push((vi, *i));
                    }
                }
            }
            self.cells.sort_unstable();
        }
        self.scroll = 0.;
        self.toast = None;
        self.transitions.clear();
        self.hover = Action::None;
    }
    pub fn can_delete(&self) -> bool {
        !self.visible.is_empty()
            && (!self.grid || self.strip.is_some())
            && self.viewer.is_none()
            && self.busy.is_none()
            && !self.rewinding()
            && (self.panel == Panel::None || (self.panel == Panel::Details && self.editing))
    }
    fn request_delete(&mut self, index: usize) {
        if index < self.visible.len() {
            self.panel(Panel::Delete {
                index,
                from_details: self.panel == Panel::Details,
            });
        }
    }
    pub fn perform(&mut self, a: Action) {
        use Action::*;
        if self.busy.is_some() || self.rewinding() {
            return;
        }
        if let Panel::Delete {
            index,
            from_details,
        } = self.panel
        {
            // Only the distinct confirmation button may issue the archive operation.
            match a {
                Close | Back => self.panel(if from_details {
                    Panel::Details
                } else {
                    Panel::None
                }),
                ConfirmDelete => {
                    if let Some(&i) = self.visible.get(index) {
                        self.effects.push(Effect::Delete(self.all[i].id.clone()));
                    }
                }
                _ => {}
            }
            return;
        }
        if a == Delete && self.can_delete() {
            self.request_delete(self.shelf.index);
            return;
        }
        if self.panel != Panel::None {
            match a {
                Close | Back => {
                    if self.panel == Panel::Stocks {
                        self.panel(Panel::Details)
                    } else {
                        self.panel(Panel::None);
                        self.files.clear()
                    }
                }
                Theme | Sound | Folder if self.panel == Panel::Settings => match a {
                    Theme => self.theme(),
                    Sound => {
                        self.sounds = !self.sounds;
                        self.pref("sound", self.sounds);
                        self.tick()
                    }
                    _ => self.effects.push(Effect::Folder),
                },
                Apply | Clear if self.panel == Panel::Filters => {
                    self.filters = if a == Clear {
                        Default::default()
                    } else {
                        std::array::from_fn(|i| self.form[i].trim().into())
                    };
                    self.panel(Panel::None);
                    self.refresh(&self.id());
                    self.grid_scroll = 0.
                }
                Browse => self.panel(Panel::Stocks),
                Stock(i) => {
                    self.form[0] = art::stocks()[i].into();
                    self.panel(Panel::Details)
                }
                Choose => self.effects.push(Effect::Choose),
                Save => {
                    if self.form[0].trim().is_empty() {
                        self.note("Enter a film stock.")
                    } else if !self.editing && self.files.is_empty() {
                        self.note("Choose at least one scan.")
                    } else {
                        if let Some(stock) = art::stocks()
                            .into_iter()
                            .find(|s| s.eq_ignore_ascii_case(self.form[0].trim()))
                        {
                            self.form[0] = stock.to_owned();
                        }
                        self.effects.push(Effect::Save)
                    }
                }
                Export => self.effects.push(Effect::Export),
                Cell(idx, f) => {
                    self.return_sheet = self.panel == Panel::Sheet;
                    if !self.return_sheet {
                        self.shelf = Track::new(self.visible.len(), idx, true);
                        self.open(true);
                    }
                    self.panel(Panel::None);
                    self.strip = Some(Track::new(self.current().photos.len(), f, false));
                    self.show_photo()
                }
                _ => {}
            }
            return;
        }
        if self.viewer.is_some()
            && !matches!(a, Back | Close | Zoom | Star | Next | Prev | Open | Tick(_))
        {
            return;
        }
        let i = self.track().index as isize;
        match a {
            Home | Shelf => self.grid = false,
            Grid => {
                self.settle();
                self.grid = true
            }
            Import | Edit => {
                if (a == Import && self.strip.is_some()) || (a == Edit && self.strip.is_none()) {
                    return;
                }
                self.editing = a == Edit;
                self.files.clear();
                self.form = if self.editing {
                    self.current().data.clone()
                } else {
                    Fields::default()
                };
                self.panel(Panel::Details)
            }
            Theme => self.theme(),
            Help => self.panel(Panel::Settings),
            Filter if self.strip.is_none() => {
                self.form[..4].clone_from_slice(&self.filters);
                self.panel(Panel::Filters)
            }
            Favorites if self.strip.is_none() => self.panel(Panel::Favorites),
            Sheet if self.strip.is_some() => self.panel(Panel::Sheet),
            Back | Close => self.back(),
            Star if self.strip.is_some() => {
                self.settle();
                let r = self.current();
                self.effects.push(Effect::Favorite(
                    r.id.clone(),
                    i as usize,
                    !self.starred(r, i as usize),
                ))
            }
            Clear => {
                self.filters = Default::default();
                self.refresh("");
            }
            _ if self.visible.is_empty() => {}
            DeleteCard(n) if self.grid && self.strip.is_none() => self.request_delete(n),
            Card(n) if n < self.visible.len() => {
                self.shelf = Track::new(self.visible.len(), n, true);
                self.open(false)
            }
            _ if self.grid && self.strip.is_none() => {}
            Prev => self.step(i - 1),
            Next => self.step(i + 1),
            Tick(n) => self.step(n as isize),
            Select(n) => {
                if n == self.shelf.index {
                    self.open(false)
                } else {
                    self.step(n as isize)
                }
            }
            Frame(n) => {
                self.step(n as isize);
                self.show_photo()
            }
            Open | Zoom => {
                if let Some(z) = &mut self.viewer {
                    if z.scale > 1. {
                        *z = crate::browser::Zoom::new(self.now - 400.)
                    } else {
                        z.scale = 2.3;
                        if a == Zoom {
                            z.x = (self.layout.w * 0.5 - self.pointer.0) * 1.3;
                            z.y = (self.layout.h * 0.5 - self.pointer.1) * 1.3
                        }
                    }
                } else if self.strip.is_some() {
                    self.show_photo()
                } else {
                    self.open(false)
                }
            }
            _ => {}
        }
    }
    fn theme(&mut self) {
        self.dark = !self.dark;
        self.pref("dark", self.dark)
    }
    pub fn key(&mut self, code: u16, ch: &str, repeat: bool) {
        use Action::*;
        if self.panel != Panel::None {
            if code == 53 {
                self.perform(Close)
            }
            return;
        }
        match code {
            123 => self.perform(Prev),
            124 => self.perform(Next),
            53 => self.perform(Back),
            115 => self.perform(Tick(0)),
            119 => self.perform(Tick(self.track().len.saturating_sub(1))),
            36 | 49 | 76 if !repeat => self.perform(Open),
            _ if !repeat && ch.eq_ignore_ascii_case("f") => self.perform(Star),
            _ if ch == "?" => self.perform(Help),
            _ => {}
        }
    }
    pub fn wheel(&mut self, dx: f64, dy: f64, precise: bool) {
        if self.rewinding() || self.busy.is_some() || self.drag.is_some() || self.now < self.quiet {
            return;
        }
        let d = if dx.abs() > dy.abs() { dx } else { dy };
        if self.panel != Panel::None || self.grid && self.strip.is_none() {
            let v = if self.panel != Panel::None {
                &mut self.scroll
            } else {
                &mut self.grid_scroll
            };
            *v = (*v + d * if precise { 1. } else { 30. }).clamp(0., self.limit);
            return;
        }
        let unit = if precise { self.stride() } else { 4. };
        let t = self.now;
        if self.viewer.is_some() && !self.track().sliding() {
            self.settle();
            self.viewer = Some(Zoom::new(t - 400.))
        }
        self.track_mut().scroll(d / unit, t)
    }
    fn stride(&self) -> f64 {
        if self.strip.is_some() {
            self.layout.pitch
        } else {
            self.layout.spacing
        }
    }
    pub fn hit(&self, x: f64, y: f64) -> Action {
        self.hits
            .iter()
            .rev()
            .find(|v| v.0.contains(x, y))
            .map(|v| v.1)
            .unwrap_or(Action::None)
    }
    pub fn down(&mut self, x: f64, y: f64) {
        self.pointer = (x, y);
        let hit = self.hit(x, y);
        if self.track().sliding() {
            self.settle()
        }
        self.drag = Some(Drag {
            x,
            y,
            pos: self.track().pos,
            pan: self.viewer.map(|z| (z.x, z.y)).unwrap_or_default(),
            active: false,
            hit,
        })
    }
    pub fn dragging(&mut self, x: f64, y: f64) {
        if self.rewinding() || self.panel != Panel::None || self.grid && self.strip.is_none() {
            return;
        }
        let Some(mut drag) = self.drag else { return };
        let dx = x - drag.x;
        let dy = y - drag.y;
        if !drag.active && dx.abs() < 5. && dy.abs() < 6. {
            return;
        }
        if drag.y < self.layout.h * 0.1
            || drag.y > self.layout.h * if self.viewer.is_some() { 0.9 } else { 0.68 }
        {
            return;
        }
        drag.active = true;
        self.drag = Some(drag);
        if let Some(z) = &mut self.viewer {
            if z.scale > 1. {
                z.x = drag.pan.0 + dx;
                z.y = drag.pan.1 + dy
            }
            return;
        }
        let value = drag.pos - dx / self.stride();
        let t = self.now;
        if self.track_mut().drag(value, t) {
            self.tick()
        }
    }
    pub fn up(&mut self, x: f64, y: f64) {
        self.pointer = (x, y);
        let Some(d) = self.drag.take() else { return };
        if self.rewinding() {
            return;
        }
        if !d.active {
            if self.hit(x, y) == d.hit {
                self.perform(d.hit)
            }
            return;
        }
        let dx = d.x - x;
        if let Some(z) = self.viewer {
            if z.scale == 1. && dx.abs() > 35. {
                self.perform(if dx > 0. { Action::Next } else { Action::Prev })
            }
            return;
        }
        let mut pos = self.track().pos.round();
        if dx.abs() > 30. && pos == d.pos.round() {
            pos += dx.signum()
        }
        self.step(pos as isize)
    }
    pub fn changed(&mut self, r: Roll, edit: bool) {
        self.busy = None;
        self.panel(Panel::None);
        self.files.clear();
        if edit {
            let i = self.visible[self.shelf.index];
            self.all[i] = r;
            self.refresh_after = true
        } else {
            self.filters = Default::default();
            let id = r.id.clone();
            self.all.push(r);
            self.refresh(&id);
            self.grid = false;
            self.effects.push(Effect::Pref("latest", id))
        }
    }
    pub fn delete_roll(
        &mut self,
        id: &str,
        archive: &crate::archive::Archive,
    ) -> crate::archive::Result<()> {
        let Panel::Delete { index, .. } = self.panel else {
            return Err("Select a roll to delete.".into());
        };
        let Some(&target) = self.visible.get(index).filter(|&&i| self.all[i].id == id) else {
            return Err("The selected roll changed. Please try again.".into());
        };
        // A grid card can be different from the carousel selection.
        let next = if self.shelf.index != index {
            self.id()
        } else {
            self.visible
                .get(index + 1)
                .or_else(|| index.checked_sub(1).and_then(|i| self.visible.get(i)))
                .map(|&i| self.all[i].id.clone())
                .unwrap_or_default()
        };
        archive.remove(id)?;
        self.stars.retain(|(v, _)| v != id);
        self.all.remove(target);
        self.viewer = None;
        self.strip = None;
        self.winding = None;
        self.opened = 0.;
        self.return_sheet = false;
        self.editing = false;
        self.form = Fields::default();
        self.panel(Panel::None);
        if self.all.is_empty() {
            self.filters = Default::default();
            self.grid = false;
            self.grid_scroll = 0.;
        }
        self.refresh(&next);
        self.note("Roll moved to Recently Removed.");
        Ok(())
    }
}
