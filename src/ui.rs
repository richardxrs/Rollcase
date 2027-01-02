//! Logical layout and hit targets share the same rectangles. This is also the
//! scene used by the deterministic screenshot and input tests.
use crate::{
    art,
    bitmap::*,
    browser::{Action as A, *},
    icons::icon,
    mac::*,
    render::*,
};
#[derive(Clone, Copy)]
pub struct Theme {
    pub paper: u32,
    pub ink: u32,
    pub grey: u32,
    pub orange: u32,
    pub surface: u32,
    pub line: u32,
    pub panel: u32,
    pub button: u32,
    pub bg: u32,
    pub hover: u32,
    pub input: u32,
}
impl Theme {
    pub fn new(dark: bool) -> Self {
        if dark {
            Self {
                paper: 0x171311ff,
                ink: 0xf4e8dcff,
                grey: 0xbba99eff,
                orange: 0xfa6139ff,
                surface: 0x271e1bff,
                line: 0x5a4840ff,
                panel: 0x241c19ff,
                button: 0x1c110fff,
                bg: 0xf0603aff,
                hover: 0x422a23ff,
                input: 0x181311ff,
            }
        } else {
            Self {
                paper: 0xf7f6f2ff,
                ink: 0x1b1b19ff,
                grey: 0x71716cff,
                orange: 0xf45224ff,
                surface: 0xeeede8ff,
                line: 0xd2d1cbff,
                panel: 0xfcfbf8ff,
                button: 0xffffffff,
                bg: 0x1b1b19ff,
                hover: 0xffffffff,
                input: 0xffffffff,
            }
        }
    }
}
pub fn center(x: f64, y: f64, w: f64, h: f64) -> Rect {
    rect(x - w * 0.5, y - h * 0.5, w, h)
}
pub fn button(s: &mut Scene, t: Theme, r: Rect, text: &str, active: bool, over: bool) {
    s.fill(
        r,
        if active {
            t.bg
        } else if over {
            t.hover
        } else {
            t.surface
        },
        r.h * 0.5,
    );
    s.label(text, r, 15., if active { t.button } else { t.ink })
}
fn glow() -> Pixels {
    let mut c = Canvas::new(240, 140, 1.);
    for (i, v) in c.pixels.bytes.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let x = (i % 240) as f64 / 120. - 1.;
        let y = (i / 240) as f64 / 140.;
        let a = (1. - (x * x + y * y).sqrt()).max(0.) * 0.43;
        v.copy_from_slice(&[
            (23. * a) as u8,
            (29. * a) as u8,
            (70. * a) as u8,
            (255. * a) as u8,
        ])
    }
    c.finish()
}
fn burn(mono: bool) -> Pixels {
    let mut c = Canvas::new(460, 428, 1.);
    for (i, p) in c.pixels.bytes.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let x = (i % 460) as f64 / 460.;
        let y = (i / 460) as f64 / 428.;
        let a = (-((x - 0.87 + 0.02 * y) / 0.086).powi(2)).exp();
        let f = (-((y - 0.43) / 0.56).powi(2)).exp() * a;
        let red = 26. + 124. * a + 79. * f;
        let blue = 20. + 34. * f;
        if mono {
            p[..3].fill((21. + a * 39. + f * 58.) as u8)
        } else {
            p[..3].copy_from_slice(&[blue as u8, (21. + 33. * a + 72. * f) as u8, red as u8])
        }
        p[3] = 255
    }
    c.finish()
}
impl Browser {
    pub fn paint(&mut self, s: &mut Scene) {
        self.hits.clear();
        self.inputs.clear();
        self.layout = Layout::new(s.w, s.h);
        self.highlights.update(
            self.track().index,
            self.strip.is_some(),
            self.now,
            self.reduce || self.rewinding(),
        );
        let t = Theme::new(self.dark);
        s.fill(s.clip, t.paper, 0.);
        if self.dark {
            s.sprite(
                "darkroom",
                rect(-s.w * 0.2, 0., 1.4 * s.w, s.h * 0.42),
                glow,
            )
        }
        if self.viewer.is_some() {
            self.paint_viewer(s, t)
        } else {
            if self.grid && self.strip.is_none() || self.visible.is_empty() {
                self.paint_grid(s, t)
            } else {
                self.paint_stage(s, t);
                self.paint_info(s, t)
            }
            self.chrome(s, t);
            if self.panel != Panel::None {
                self.overlay(s, t)
            }
        }
        if let Some((msg, _)) = &self.toast {
            let w = (msg.chars().count() as f64 * 7.2 + 52.).clamp(310., s.w * 0.94);
            let r = center(s.w / 2., s.h * 0.88, w, 44.);
            s.fill(r, 0x222222f5, 22.);
            s.label(msg, r, 14., 0xffffffff)
        }
        self.set_hover(self.hit(self.pointer.0, self.pointer.1))
    }
    fn chrome(&mut self, s: &mut Scene, t: Theme) {
        let l = &self.layout;
        let (w, h, pad) = (l.w, l.h, l.pad);
        let cy = if h <= 630. {
            32.
        } else {
            (h * 0.043).clamp(20., 54.) + 22.
        };
        let right = w - pad;
        if self.strip.is_none() {
            icon(s, "logo", center(pad + 19., cy, 39., 39.), 0xf45224ff);
            s.text(
                "Rollcase",
                rect(pad + 47., cy - 20., 130., 40.),
                27.,
                t.ink,
                BOLD,
                0.,
                -1.5,
            );
            self.hits.push((rect(pad, cy - 22., 152., 44.), A::Home));
            let sub = if w < 950. { 8. } else { 0. };
            let sw = 120. - sub;
            let gw = 87. - sub;
            let start = (w - sw - gw) / 2.;
            s.fill(
                rect(start - 4., cy - 21.5, sw + gw + 8., 43.),
                if self.dark { t.surface } else { 0xeae9e4ff },
                21.5,
            );
            for (left, width, a, v, title, on) in [
                (start, sw, A::Shelf, "shelf", "Carousel", !self.grid),
                (start + sw, gw, A::Grid, "grid", "Grid", self.grid),
            ] {
                let r = rect(left, cy - 17.5, width, 35.);
                if on {
                    s.fill(r, t.hover, 18.)
                }
                let color = if on || a == self.hover { t.ink } else { t.grey };
                icon(s, v, rect(left + 16. - sub / 2., cy - 8.5, 17., 17.), color);
                s.normal(
                    title,
                    rect(left + 41. - sub / 2., cy - 17.5, width - 41., 35.),
                    14.,
                    color,
                );
                self.hits.push((r, a))
            }
            let width = if w < 950. { 129. } else { 139. };
            let r = rect(right - width, cy - 22., width, 44.);
            s.fill(
                r,
                if self.hover == A::Import && !self.dark {
                    0x393935ff
                } else {
                    t.bg
                },
                22.,
            );
            icon(s, "plus", rect(r.x + 17., cy - 10., 20., 20.), t.button);
            s.normal(
                "Import roll",
                rect(r.x + 45., cy - 22., width - 49., 44.),
                15.,
                t.button,
            );
            self.hits.push((r, A::Import));
            for (i, (v, a)) in [("heart", A::Favorites), ("filter", A::Filter)]
                .iter()
                .copied()
                .enumerate()
            {
                let x = r.x - 32. - i as f64 * 43.;
                let hit = center(x, cy, 36., 36.);
                let on = a == A::Filter && self.filters.iter().any(|v| !v.is_empty());
                if self.hover == a || on {
                    s.fill(hit, t.surface, 18.)
                }
                icon(
                    s,
                    v,
                    center(x, cy, 20., 20.),
                    if on { t.orange } else { t.ink },
                );
                self.hits.push((hit, a))
            }
        } else {
            icon(s, "prev", rect(pad, cy - 10., 20., 20.), t.ink);
            s.normal(
                "All rolls",
                rect(pad + 26., cy - 18., 100., 36.),
                16.,
                t.ink,
            );
            self.hits.push((rect(pad, cy - 22., 100., 44.), A::Back));
            let on = self.starred(self.current(), self.track().index);
            for (i, (v, a)) in [
                ("more", A::Edit),
                (if on { "filled" } else { "heart" }, A::Star),
                ("grid", A::Sheet),
                ("trash", A::Delete),
            ]
            .into_iter()
            .enumerate()
            {
                let x = right - 23. - i as f64 * 56.;
                let r = center(x, cy, 46., 46.);
                s.border(
                    r,
                    if a == self.hover { t.hover } else { t.paper },
                    t.line,
                    23.,
                );
                icon(
                    s,
                    v,
                    center(x, cy, 19., 19.),
                    if (a == A::Star && on) || (a == A::Delete && self.hover == a) {
                        t.orange
                    } else {
                        t.ink
                    },
                );
                self.hits.push((r, a))
            }
        }
        if self.grid && self.strip.is_none() {
            return;
        }
        let y = h - if h <= 630. {
            25.
        } else {
            (h * 0.042).clamp(20., 54.) + 16.
        };
        if self.visible.is_empty() {
            s.normal("0 rolls", rect(pad, y - 15., 100., 30.), 15., t.grey)
        } else {
            let track = self.track();
            let n = format!("{:02}", track.index + 1);
            let off = (n.len() as f64) * 9. + 12.;
            for (x, text, col) in [
                (0., n, t.ink),
                (off, "/".into(), t.grey),
                (off + 20., format!("{:02}", track.len), t.grey),
            ] {
                s.text(
                    &text,
                    rect(pad + x, y - 15., 60., 30.),
                    15.,
                    col,
                    MONO,
                    0.,
                    0.,
                )
            }
            let x = w * 0.5 - 147.;
            icon(s, "wheel", center(x + 10., y, 20., 20.), t.grey);
            s.normal(
                "Scroll to browse",
                rect(x + 29., y - 13., 106., 26.),
                14.,
                t.grey,
            );
            s.fill(rect(x + 148., y - 7., 1., 15.), t.line, 0.);
            s.border(rect(x + 169., y - 11., 61., 22.), t.paper, t.line, 5.);
            s.normal("Enter", rect(x + 175., y - 11., 35., 22.), 12.5, t.grey);
            icon(s, "enter", center(x + 216., y, 14., 14.), t.grey);
            s.normal(
                if self.strip.is_some() {
                    "View photo"
                } else {
                    "Open roll"
                },
                rect(x + 239., y - 12., 83., 24.),
                14.,
                t.grey,
            )
        }
        if self.strip.is_none() && !self.visible.is_empty() {
            let r = center(right - 104., y, 36., 36.);
            icon(
                s,
                "trash",
                r.inset(7.5),
                if self.hover == A::Delete {
                    t.orange
                } else {
                    t.grey
                },
            );
            self.hits.push((r, A::Delete));
        }
        for (i, (v, a)) in [
            ("help", A::Help),
            (if self.dark { "sun" } else { "moon" }, A::Theme),
        ]
        .into_iter()
        .enumerate()
        {
            let x = right - 12. - 46. * i as f64;
            let d = if i == 0 { 23. } else { 20. };
            icon(
                s,
                v,
                center(x, y, d, d),
                if self.hover == a { t.ink } else { t.grey },
            );
            self.hits.push((center(x, y, 36., 36.), a))
        }
    }
    fn paint_info(&mut self, s: &mut Scene, t: Theme) {
        let (w, h, y) = (s.w, s.h, self.layout.info);
        let x = w * 0.5;
        let span = (w * 0.39).clamp(492., 620.);
        let strip = self.strip.is_some();
        let a = *self.track();
        let fs = if h <= 630. {
            24.
        } else if strip {
            (w * 0.023).clamp(25.6, 40.)
        } else {
            (w * 0.0285).clamp(34.4, 48.)
        };
        let r = self.current();
        let date = r.date();
        let mut sub = vec![];
        if !r.data[1].is_empty() {
            sub.push(r.stock().to_owned())
        } else if !r.data[2].is_empty() {
            sub.push(r.data[2].clone())
        }
        sub.push(if strip {
            format!("Frame {:02}", a.index + 1)
        } else {
            frame_count(r.photos.len())
        });
        if !date.is_empty() {
            sub.push(date)
        }
        s.text(
            r.title(),
            center(
                x,
                y - if h <= 630. { 12. } else { 15. },
                span - 128.,
                fs * 1.15,
            ),
            fs,
            t.ink,
            BOLD,
            0.5,
            -fs * 0.05,
        );
        s.label(
            &sub.join("   •   "),
            center(
                x,
                y + fs * 0.56 + if h <= 630. { 4. } else { 7. },
                span - 121.,
                20.,
            ),
            15.,
            t.grey,
        );
        self.hits.push((center(x, y, span - 128., 80.), A::Open));
        for (dir, action, name, disabled) in [
            (-1., A::Prev, "prev", a.index == 0),
            (1., A::Next, "next", a.index + 1 == a.len),
        ] {
            let x = x + dir * (span * 0.5 - 23.);
            let r = center(x, y, 46., 46.);
            if disabled && !a.wrap {
                s.alpha = 0.32
            } else {
                self.hits.push((r, action))
            }
            s.border(
                r,
                if action == self.hover {
                    t.hover
                } else {
                    t.paper
                },
                t.line,
                23.,
            );
            icon(s, name, center(x, y, 19., 19.), t.ink);
            s.alpha = 1.
        }
        let n = a.len.min(15);
        let start = a.index.saturating_sub(7).min(a.len - n);
        let step = (w * 0.0255).clamp(26., 46.);
        let y = h * if h <= 630. { 0.84 } else { 0.83 };
        for i in 0..n {
            let x = x + (i as f64 - (n as f64 - 1.) * 0.5) * step;
            let on = i + start == a.index;
            let target = A::Tick(i + start);
            let k = self.highlights.weight(i + start, 180.);
            let r = center(x, y, 1.5 + 1.5 * k, 15. + 11. * k);
            s.fill(
                r,
                if on || self.hover == target {
                    t.orange
                } else if self.dark {
                    0x806b60ff
                } else {
                    0xa9a9a2ff
                },
                1.,
            );
            if i + 1 < n {
                for j in 1..4 {
                    s.fill(
                        center(x + step * 0.25 * j as f64, y, 1., 8.),
                        if self.dark { 0x51453dff } else { 0xcdcdc5ff },
                        0.,
                    )
                }
            }
            self.hits.push((center(x, y, step, 38.), target))
        }
    }
    fn paint_grid(&mut self, s: &mut Scene, t: Theme) {
        if self.visible.is_empty() {
            self.grid_scroll = 0.;
            self.limit = 0.;
            let filtered = self.filters.iter().any(|v| !v.is_empty());
            let x = s.w * 0.5;
            let y = s.h * 0.5;
            if filtered {
                s.text(
                    "No matching rolls",
                    center(x, y - 32., s.w, 44.),
                    26.,
                    t.ink,
                    BOLD,
                    0.5,
                    -1.,
                );
                let r = center(x, y + 23., 156., 44.);
                button(s, t, r, "Clear filters", true, false);
                self.hits.push((r, A::Clear));
            } else {
                // The perforated leader is an illustration, never a selectable roll.
                let leader = center(x, y - 77., 124., 75.);
                s.fill(leader, if self.dark { 0x6b4034ff } else { 0x3d2b23ff }, 7.);
                for i in 0..9 {
                    for edge in [leader.y + 7., leader.y + leader.h - 7.] {
                        s.fill(
                            center(leader.x + 10. + i as f64 * 13., edge, 6.5, 5.),
                            t.paper,
                            1.,
                        );
                    }
                }
                icon(s, "logo", center(x, y - 77., 36., 36.), t.orange);
                s.text(
                    "Your shelf is empty",
                    center(x, y + 4., s.w, 42.),
                    30.,
                    t.ink,
                    BOLD,
                    0.5,
                    -1.,
                );
                s.label(
                    "Choose your film stock and add scans from your Mac.",
                    center(x, y + 39., s.w, 24.),
                    15.,
                    t.grey,
                );
                let r = center(x, y + 94., 200., 44.);
                button(s, t, r, "Import your first roll", true, false);
                self.hits.push((r, A::Import));
            }
            return;
        }
        let pad = self.layout.pad;
        let top = 84. + s.h * 0.05;
        let cols = ((s.w - pad * 2. + 20.) / if s.w < 950. { 220. } else { 280. }).floor() as usize;
        let cols = cols.max(1);
        let cw = (s.w - pad * 2. + 20.) / cols as f64;
        let ch = 342.;
        self.limit = (self.visible.len().div_ceil(cols) as f64 * ch + top + 52. - s.h).max(0.);
        self.grid_scroll = self.grid_scroll.min(self.limit);
        let clip = s.clip;
        s.clip = rect(0., top, s.w, s.h - top);
        let first = (self.grid_scroll / ch).floor() as usize * cols;
        let count = (((s.h - top) / ch).ceil() as usize + 1) * cols;
        for (i, &idx) in self.visible.iter().enumerate().skip(first).take(count) {
            let item = &self.all[idx];
            let r = rect(
                pad + (i % cols) as f64 * cw,
                top + (i / cols) as f64 * ch - self.grid_scroll,
                cw - 20.,
                ch - 20.,
            );
            if r.intersect(s.clip).h <= 0. {
                continue;
            }
            let action = A::Card(i);
            let over = self.hover == action || self.hover == A::DeleteCard(i);
            let x = r.center().0;
            let hover_color = if self.dark { t.hover } else { 0xeae9e2ff };
            s.fill(r, if over { hover_color } else { t.surface }, 20.);
            let y = r.y + 124. - 6. * self.hover_weight(action);
            s.sprite("shadow", center(x, y + 88., 161., 24.), art::shadow);
            s.roll(item.stock(), center(x, y, 112., 175.));
            s.text(
                item.title(),
                center(x, r.y + 246., r.w - 28., 24.),
                19.,
                t.ink,
                BOLD,
                0.5,
                -0.6,
            );
            if !item.data[1].is_empty() {
                s.label(
                    item.stock(),
                    center(x, r.y + 269., r.w - 20., 18.),
                    13.,
                    t.grey,
                )
            }
            let meta = [frame_count(item.photos.len()), item.date()]
                .into_iter()
                .filter(|v| !v.is_empty())
                .collect::<Vec<_>>()
                .join("   •   ");
            s.label(
                &meta,
                center(
                    x,
                    r.y + if item.data[1].is_empty() { 273. } else { 291. },
                    r.w - 24.,
                    18.,
                ),
                14.,
                t.grey,
            );
            self.hits.push((r.intersect(s.clip), action));
            let trash = center(r.x + r.w - 25., r.y + 25., 34., 34.);
            let delete = A::DeleteCard(i);
            let highlighted = self.hover == delete;
            if highlighted {
                s.fill(trash, t.panel, 17.);
            }
            icon(
                s,
                "trash",
                trash.inset(8.),
                if highlighted { t.orange } else { t.grey },
            );
            let hit = trash.intersect(s.clip);
            if hit.h > 0. {
                self.hits.push((hit, delete));
            }
        }
        s.clip = clip
    }
    fn paint_stage(&mut self, s: &mut Scene, t: Theme) {
        let Layout {
            w,
            h,
            roll,
            pitch,
            spacing,
            strip,
            ..
        } = self.layout;
        let x = w * 0.5;
        let cy = h * 0.42;
        let open = self.opened;
        let track = self.shelf;
        let fp = self.strip.map_or(0., |a| a.pos);
        let shift = -(x - pitch * 0.9).clamp(pitch * 0.595, pitch * 0.9) - fp * pitch;
        let loaded = strip * 1.37;
        let lx = shift - loaded * 0.294;
        s.alpha = 1. - open;
        icon(
            s,
            "down",
            center(
                x - roll * 0.11,
                cy - roll * 0.5 - if h <= 630. { 15. } else { 33. },
                17.,
                17.,
            ),
            t.orange,
        );
        s.alpha = 1.;
        if open < 1. {
            s.prepare_center(self.current().stock());
        }
        // The leader initially hides the strip. Start decoding while it is
        // still inside the spool instead of waiting for the first visible frame.
        // On a stationary shelf keep only the first few previews warm.
        let roll_photos = &self.current().photos;
        if self.strip.is_some() {
            let first = (fp.floor() as usize).saturating_sub((x / pitch).ceil() as usize + 1);
            let last =
                (fp.ceil() as usize + (x / pitch).ceil() as usize + 2).min(roll_photos.len());
            s.prepare_preview(&roll_photos[self.track().index].preview);
            for p in &roll_photos[first..last] {
                s.prepare_preview(&p.preview)
            }
        }
        // Only visit the nearest seven canisters, even with thousands of rolls.
        let mut items = Vec::new();
        let nearest = track.pos.round() as isize;
        for offset in -3..=3 {
            let n = nearest + offset;
            if !track.wrap && (n < 0 || n >= track.len as isize) {
                continue;
            }
            let i = n.rem_euclid(track.len as isize) as usize;
            let d = track.distance(i as f64 - track.pos);
            if d.abs() <= 3.5 {
                items.push((i, d))
            }
        }
        items.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
        for (i, d) in items {
            let a = d.abs();
            let active = i == track.index;
            if open >= 1. && !active {
                continue;
            }
            let scale = 1. / (1. + 0.303 * a + 0.037 * a * a);
            let px = roll * (-0.11 + 0.18 * d.clamp(0., 1.))
                + d.signum()
                    * spacing
                    * if a <= 1. {
                        a
                    } else {
                        1. + (a - 1.).min(1.) * 0.77 + (a - 2.).max(0.) * 0.60
                    };
            let py = (1. - scale) * roll * 0.105;
            let height = if active {
                roll * scale * (1. - open) + loaded * open
            } else {
                roll * scale
            };
            let left = x + if active {
                px + (lx - px) * open
            } else {
                px + d.signum() * w * 0.72 * open
            };
            let top = cy
                + if active {
                    py * (1. - open) - loaded * 0.05 * open
                } else {
                    py
                };
            let r = center(left, top, height * 0.64, height);
            if active {
                let slot = left + height * 0.301;
                let unit = height * 0.73 / 0.93;
                let travel = ((open - 0.05) / 0.94).clamp(0., 1.);
                let stub = ((spacing / roll - 0.44) * height).clamp(0.285 * height, 0.51 * height);
                let extent = stub + (x - slot + 1.28 * unit - stub) * travel;
                let tongue = rect(slot, top - height * 0.315, extent, height * 0.73);
                let mono = art::mono(self.current().stock());
                let clip = s.clip;
                if open < 1. {
                    let weight = if track.sliding() {
                        ((0.5 - a) * 6.).clamp(0., 1.)
                    } else {
                        1.
                    };
                    s.alpha = weight
                        * ((scale - 0.80) * 5.).clamp(0., 1.)
                        * (1. - ((travel - 0.88) / 0.12).clamp(0., 1.));
                    s.clip = clip.intersect(tongue);
                    let tip = tongue.x + extent - 1.25 * unit;
                    if tip > slot {
                        s.fill(
                            rect(slot, tongue.y, tip - slot + 1., tongue.h),
                            if mono { 0x222225ff } else { 0x291d18ff },
                            0.,
                        );
                        perforate(
                            s,
                            tip,
                            tongue.y,
                            unit,
                            tongue.h,
                            t.paper,
                            -((tip - slot) / unit).ceil() as i32,
                            0,
                        )
                    }
                    s.sprite(
                        if mono { "mono" } else { "color" },
                        rect(tip, tongue.y, 1.25 * unit, tongue.h),
                        || art::leader(mono),
                    );
                    if self.strip.is_none() {
                        self.hits.push((tongue, A::Open))
                    }
                    s.alpha = 1.;
                    s.clip = clip;
                }
                if let Some(frame) = self.strip {
                    let handoff = ((travel - 0.43) * 2.3).clamp(0., 1.);
                    let right = if open >= 1. {
                        w
                    } else {
                        slot + extent - unit * 1.23
                    };
                    s.alpha = handoff;
                    s.clip = clip.intersect(rect(slot - 2., 0., right - slot + 2., h));
                    if s.clip.w > 0. && handoff > 0. {
                        let base = x - (fp + 0.5) * pitch - (1. - handoff) * pitch * 0.18;
                        let sh = if open == 1. { strip } else { height * 0.73 };
                        let sy = top + height * 0.05 - sh * 0.5;
                        self.film(s, t, base, sy, pitch, sh, frame.index, mono);
                    }
                    s.clip = clip;
                    s.alpha = 1.;
                }
            }
            if r.x + r.w < 0. || r.x > w {
                continue;
            }
            s.alpha = if active {
                1.
            } else {
                (1. - (a - 3.) * 2.).clamp(0., 1.) * (1. - open)
            };
            s.sprite(
                "shadow",
                center(left, r.y + r.h + height * 0.003, r.w * 1.45, height * 0.125),
                art::shadow,
            );
            s.roll(self.all[self.visible[i]].stock(), r);
            self.hits.push((
                r,
                if self.strip.is_some() {
                    A::Back
                } else {
                    A::Select(i)
                },
            ));
            s.alpha = 1.;
        }
        if self.strip.is_none() && !track.active() && self.panel == Panel::None {
            for p in self.current().photos.iter().take(3) {
                s.prepare_preview(&p.preview)
            }
        }
    }
    fn film(
        &mut self,
        s: &mut Scene,
        t: Theme,
        base: f64,
        y: f64,
        p: f64,
        h: f64,
        current: usize,
        mono: bool,
    ) {
        let idx = self.visible[self.shelf.index];
        let roll = &self.all[idx];
        let n = roll.photos.len();
        let fs = (p * 0.036).clamp(9., 15.);
        let gold = 0xffc66cff;
        if base > 0. {
            s.sprite(
                if mono { "burn-b" } else { "burn-c" },
                rect(base - p, y, p + 0.2, h),
                || burn(mono),
            );
            perforate(s, base, y, p, h, t.paper, -1, 0);
            s.text(
                "00A",
                rect(base - p * 0.45, y + h * 0.844, p * 0.42, h * 0.05),
                fs,
                gold,
                MONO,
                1.,
                0.5,
            );
            for i in 0..26 {
                let w = if i % 4 == 2 { 0.006 } else { 0.0025 };
                s.fill(
                    rect(
                        base - p * (0.28 - i as f64 * 0.0095),
                        y + h * 0.119,
                        p * w,
                        h * 0.029,
                    ),
                    0xf6b368bb,
                    0.,
                )
            }
        }
        let end = base + p * n as f64;
        if end < s.w {
            s.sprite(
                if mono { "mono" } else { "color" },
                rect(end - 0.4, y, p * 1.25, h),
                || art::leader(mono),
            )
        }
        let lo = ((-base / p).floor() as usize).min(n);
        let hi = (((s.w - base) / p).ceil() as usize).min(n);
        for i in lo..hi {
            let x = base + i as f64 * p;
            let area = rect(x, y, p, h);
            let a = A::Frame(i);
            s.fill(rect(x - 0.2, y, p + 0.4, h), 0x201e1bff, 0.);
            perforate(s, x, y, p, h, t.paper, 0, 1);
            let frame = rect(x + p * 0.025, y + h * 0.16, p * 0.95, h * 0.68);
            let brightness = if self.rewinding() && i == current {
                1.
            } else {
                0.73 + 0.27 * self.highlights.weight(i, 250.).max(self.hover_weight(a))
            };
            s.photo(&roll.photos[i].preview, frame, 1024, true, brightness);
            let code = format!("{:02}", i + 1);
            let marked = self.starred(roll, i);
            for (dy, left, right) in [
                (0.132, roll.stock().to_uppercase(), code.clone()),
                (0.868, format!("▶  {code}"), format!("{code}A")),
            ] {
                let iy = y + h * dy;
                s.text(
                    &left,
                    rect(x + p * 0.03, iy - 10., p * 0.72, 20.),
                    fs,
                    gold,
                    MONO,
                    0.,
                    fs * 0.065,
                );
                s.text(
                    &right,
                    rect(x + p * 0.76, iy - 10., p * 0.21, 20.),
                    fs,
                    if dy > 0.5 { 0xffc66cbb } else { gold },
                    MONO,
                    1.,
                    fs * 0.065,
                );
            }
            if marked {
                icon(
                    s,
                    "filled",
                    center(x + p * 0.2, y + h * 0.868, fs, fs),
                    0xff6f41ff,
                )
            }
            self.hits.push((area.intersect(s.clip), a))
        }
    }
    fn paint_viewer(&mut self, s: &mut Scene, t: Theme) {
        let (w, h, pad) = (s.w, s.h, self.layout.pad);
        let area = rect(w * 0.07, h * 0.1, w * 0.86, h * 0.8);
        let track = self.strip.unwrap();
        let i = track.index;
        let mut z = self.viewer.unwrap();
        let ink = 0xf4f3eeff;
        let bg = if self.dark { 0x100d0cff } else { 0x121211ff };
        s.fill(s.clip, bg, 0.);
        let clip = s.clip;
        s.clip = area;
        let roll = &self.all[self.visible[self.shelf.index]];
        let photo = &roll.photos[i];
        if track.sliding() {
            for (n, neighbor) in roll
                .photos
                .iter()
                .enumerate()
                .take(track.pos.ceil() as usize + 1)
                .skip(track.pos.floor() as usize)
            {
                let mut dst = area;
                dst.x += (n as f64 - track.pos) * area.w * 1.02;
                s.photo(&neighbor.preview, dst, 1024, false, 1.);
            }
        } else {
            let k = z.progress(self.now);
            let scale = z.scale * (0.42 + 0.58 * k);
            let max = if z.scale > 1. || area.w > 1280. || area.h > 1280. {
                5200
            } else {
                2560
            };
            let ratio = s
                .ratio(&photo.full, max)
                .or_else(|| s.ratio(&photo.preview, 1024))
                .or_else(|| s.ratio(&photo.preview, SHEET_PIXELS))
                .unwrap_or(1.5);
            let fit = area.fit(ratio, false);
            let dx = ((fit.w * z.scale - area.w) * 0.5).max(0.);
            let dy = ((fit.h * z.scale - area.h) * 0.5).max(0.);
            z.x = z.x.clamp(-dx, dx);
            z.y = z.y.clamp(-dy, dy);
            self.viewer = Some(z);
            let dst = center(
                w * 0.5 + z.x + z.origin_x * (1. - k),
                h * 0.5 + z.y - h * 0.08 * (1. - k),
                area.w * scale,
                area.h * scale,
            );
            s.alpha = 0.5 + k * 0.5;
            if !s.photo(&photo.full, dst, max, false, 1.)
                && !s.photo(&photo.preview, dst, 1024, false, 1.)
                && s.ratio(&photo.preview, SHEET_PIXELS).is_some()
            {
                s.photo(&photo.preview, dst, SHEET_PIXELS, false, 1.);
            }
            s.alpha = 1.
        }
        s.clip = clip;
        self.hits.push((area, A::Zoom));
        s.text(
            roll.title(),
            center(w * 0.5, h * 0.05, w * 0.58, 30.),
            16.,
            ink,
            FONT,
            0.5,
            -0.15,
        );
        s.text(
            &format!("{:02} / {:02}", i + 1, track.len),
            center(w * 0.5, h * 0.95 - 11., 300., 20.),
            14.,
            0xbebdb9ff,
            MONO,
            0.5,
            0.,
        );
        let cap = center(w * 0.5, h * 0.95 + 11., w * 0.78, 20.);
        s.label(&photo.name, cap, 13., 0xbebdb9ff);
        let on = self.starred(roll, i);
        for (x, y, name, action, disable) in [
            (pad + 23., h * 0.05, "close", A::Back, false),
            (
                w - pad - 23.,
                h * 0.05,
                if z.scale == 1. { "zoom" } else { "shrink" },
                A::Open,
                false,
            ),
            (
                w - pad - 79.,
                h * 0.05,
                if on { "filled" } else { "heart" },
                A::Star,
                false,
            ),
            (w * 0.035, h * 0.5, "prev", A::Prev, i == 0),
            (w * 0.965, h * 0.5, "next", A::Next, i + 1 == track.len),
        ] {
            let r = center(x, y, 46., 46.);
            if disable {
                s.alpha = 0.32
            } else {
                self.hits.push((r, action))
            }
            s.border(
                r,
                if self.hover == action { 0x333332ff } else { bg },
                0x50504fff,
                23.,
            );
            icon(
                s,
                name,
                center(x, y, 19., 19.),
                if name == "filled" { t.orange } else { ink },
            );
            s.alpha = 1.
        }
    }
}
pub fn frame_count(n: usize) -> String {
    format!("{} frame{}", n, if n == 1 { "" } else { "s" })
}
fn perforate(s: &mut Scene, x: f64, y: f64, p: f64, h: f64, paper: u32, start: i32, end: i32) {
    let stride = p / 8.;
    for i in start * 8..end * 8 {
        for dy in [0.03486, 0.89314] {
            s.fill(
                rect(
                    x + (i as f64 + 0.2874) * stride,
                    y + h * dy,
                    stride * 0.4252,
                    h * 0.072,
                ),
                paper,
                stride * 0.09,
            )
        }
    }
}
