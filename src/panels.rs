use crate::{
    art,
    bitmap::*,
    browser::{Action as A, *},
    icons::icon,
    mac::*,
    render::*,
    ui::*,
};
impl Browser {
    pub fn overlay(&mut self, s: &mut Scene, t: Theme) {
        let (w, h) = (s.w, s.h);
        let (width, height, title): (f64, f64, &str) = match self.panel {
            Panel::Settings => (480., 540., "Using Rollcase"),
            Panel::Delete { .. } => (464., 280., "Delete roll?"),
            Panel::Details => (
                580.,
                610.,
                if self.editing {
                    "Roll details"
                } else {
                    "Import roll"
                },
            ),
            Panel::Filters => (480., 476., "Filter rolls"),
            Panel::Stocks => (890., h * 0.91, "Choose a film stock"),
            Panel::Sheet => (
                1230.,
                h * 0.91,
                self.all[self.visible[self.shelf.index]].title(),
            ),
            Panel::Favorites => (1230., h * 0.91, "Favorite frames"),
            Panel::None => return,
        };
        let body = center(w / 2., h / 2., width.min(w * 0.94), height.min(h - 30.));
        let x = body.x + 26.;
        let right = body.x + body.w - 26.;
        let ww = right - x;
        let top = body.y;
        let bottom = body.y + body.h;
        let cy = top + 40.;
        s.fill(s.clip, if self.dark { 0x0503028c } else { 0x15151455 }, 0.);
        s.fill(body, t.panel, 24.);
        self.hits.clear();
        self.hits.push((s.clip, A::Close));
        self.hits.push((body, A::None));
        self.limit = 0.;
        let extra = if self.panel == Panel::Sheet {
            188.
        } else {
            50.
        };
        s.text(
            title,
            rect(x, cy - 19., ww - extra, 38.),
            26.,
            t.ink,
            BOLD,
            0.,
            -1.,
        );
        let close = center(right - 18., cy, 36., 36.);
        s.fill(
            close,
            if self.hover == A::Close {
                t.line
            } else {
                t.surface
            },
            18.,
        );
        icon(s, "close", close.inset(8.), t.ink);
        self.hits.push((close, A::Close));
        match self.panel {
            Panel::Delete { index, .. } => {
                let roll = &self.all[self.visible[index]];
                let art = center(x + 23., top + 105., 45., 70.);
                s.roll(roll.stock(), art);
                s.text(
                    roll.title(),
                    rect(x + 60., top + 77., ww - 60., 26.),
                    18.,
                    t.ink,
                    BOLD,
                    0.,
                    -0.4,
                );
                let summary = [
                    if roll.data[1].is_empty() {
                        String::new()
                    } else {
                        roll.stock().to_string()
                    },
                    frame_count(roll.photos.len()),
                    roll.date(),
                ]
                .into_iter()
                .filter(|v| !v.is_empty())
                .collect::<Vec<_>>()
                .join("   ·   ");
                s.normal(
                    &summary,
                    rect(x + 60., top + 106., ww - 60., 20.),
                    14.,
                    t.grey,
                );
                s.normal(
                    "This roll and its scans will move to Recently Removed.",
                    rect(x, top + 151., ww, 22.),
                    15.,
                    t.ink,
                );
                s.normal(
                    "Your original files outside Rollcase stay untouched.",
                    rect(x, top + 174., ww, 22.),
                    14.,
                    t.grey,
                );
                let half = (ww - 12.) * 0.5;
                let cancel = rect(x, bottom - 68., half, 44.);
                let delete = rect(right - half, bottom - 68., half, 44.);
                button(
                    s,
                    t,
                    cancel,
                    "Cancel",
                    false,
                    self.hover == A::Close && cancel.contains(self.pointer.0, self.pointer.1),
                );
                s.fill(
                    delete,
                    if self.hover == A::ConfirmDelete {
                        0xa7291dff
                    } else {
                        0xc53928ff
                    },
                    22.,
                );
                s.label("Delete roll", delete, 15., 0xffffffff);
                self.hits.push((cancel, A::Close));
                self.hits.push((delete, A::ConfirmDelete));
            }
            Panel::Settings => {
                let y = top + 70.;
                for (i, (label, value, action, on)) in [
                    (
                        "Browse rolls and photos",
                        "Scroll, drag or ← →",
                        A::None,
                        false,
                    ),
                    ("Open a roll or photo", "Click or Enter", A::None, false),
                    ("Zoom in or out", "Click the photo", A::None, false),
                    ("Go back", "Esc", A::None, false),
                    ("Favorite a frame", "F", A::None, false),
                    ("Delete a roll", "⌘ Delete", A::None, false),
                    ("Mechanical sounds", "", A::Sound, self.sounds),
                    ("Darkroom mode", "", A::Theme, self.dark),
                ]
                .into_iter()
                .enumerate()
                {
                    let r = rect(x, y + i as f64 * 40., ww, 40.);
                    s.fill(rect(x, r.y + 39., ww, 1.), t.line, 0.);
                    s.normal(
                        label,
                        rect(x, r.y, ww * 0.55, r.h),
                        14.5,
                        if action == A::None { t.grey } else { t.ink },
                    );
                    if action != A::None {
                        let check = center(right - 10., r.y + 20., 19., 19.);
                        if on {
                            s.fill(check, t.orange, 5.);
                            icon(s, "check", check, 0xffffffff)
                        } else {
                            s.border(check, t.input, t.line, 5.)
                        }
                        self.hits.push((r, action))
                    } else {
                        s.text(value, r, 14.5, t.ink, FONT, 1., 0.)
                    }
                }
                for (i, msg) in [
                    "Scans stay in a separate local library on this Mac.",
                    "Find deleted rolls in File → Show Recently Removed in Finder.",
                ]
                .iter()
                .enumerate()
                {
                    s.normal(
                        msg,
                        rect(x, y + 333. + i as f64 * 19., ww, 19.),
                        13.5,
                        t.grey,
                    )
                }
                let r = rect(x, bottom - 68., ww, 44.);
                button(s, t, r, "Show library in Finder", true, false);
                self.hits.push((r, A::Folder))
            }
            Panel::Filters => {
                for (i, (label, placeholder)) in [
                    ("Search", "Name, notes, lens, date…"),
                    ("Film stock", "All"),
                    ("Camera", "All"),
                    ("Location", "All"),
                ]
                .into_iter()
                .enumerate()
                {
                    let y = top + 74. + 82. * i as f64;
                    s.normal(label, rect(x, y, ww, 20.), 14., t.ink);
                    let r = rect(x, y + 25., ww, 43.);
                    s.border(r, t.input, t.line, 11.);
                    self.inputs.push(Input {
                        i,
                        r,
                        placeholder,
                        lines: false,
                    });
                    if s.blocking {
                        s.normal(
                            if self.form[i].is_empty() {
                                placeholder
                            } else {
                                &self.form[i]
                            },
                            r.inset(10.),
                            15.,
                            t.grey,
                        )
                    }
                }
                let n = self
                    .all
                    .iter()
                    .filter(|r| self.matches(r, &self.form[..4]))
                    .count();
                let left = rect(x, bottom - 68., 80., 44.);
                let r = rect(right - 150., bottom - 68., 150., 44.);
                s.normal("Clear all", left, 15., t.orange);
                button(
                    s,
                    t,
                    r,
                    &format!("Show {n} roll{}", if n == 1 { "" } else { "s" }),
                    true,
                    false,
                );
                self.hits.push((left, A::Clear));
                self.hits.push((r, A::Apply))
            }
            Panel::Details => {
                let locked = self.busy.is_some();
                let y = top + 70.;
                let row = if body.h < 600. { 62. } else { 68. };
                let half = (ww - 14.) * 0.5;
                let stock = if self.form[0].trim().is_empty() {
                    "Kodak Gold 200"
                } else {
                    self.form[0].trim()
                };
                let image_height = row * 2. - 25.;
                s.roll(
                    stock,
                    center(
                        x + 53.,
                        y + image_height * 0.5,
                        image_height * 0.64,
                        image_height,
                    ),
                );
                s.label(
                    "Browse stocks",
                    rect(x, y + image_height, 106., 20.),
                    12.,
                    t.grey,
                );
                self.hits.push((rect(x, y, 106., row * 2.), A::Browse));
                let field_area = |i: usize| match i {
                    0 | 1 => rect(x + 125., y + i as f64 * row, ww - 125., row - 5.),
                    _ => rect(
                        x + (i % 2) as f64 * (half + 14.),
                        y + (1 + i / 2) as f64 * row,
                        half,
                        row - 5.,
                    ),
                };
                for (i, (label, placeholder)) in [
                    ("Film stock    35mm", "Choose or type a film stock"),
                    ("Roll name", "Hangzhou Botanical Garden"),
                    ("Camera", "Nikon FM2n"),
                    ("Lens", "Nikkor 35mm f/2"),
                    ("Location", "Hangzhou"),
                    ("Date shot", "YYYY-MM-DD"),
                    ("Development", "C-41"),
                    ("Notes", "Metered for the shadows…"),
                ]
                .into_iter()
                .enumerate()
                {
                    let f = field_area(i);
                    s.normal(label, rect(f.x, f.y, f.w, 17.), 14., t.ink);
                    let r = rect(f.x, f.y + 21., f.w, f.h - 21.);
                    s.border(r, t.input, t.line, 10.);
                    if !locked {
                        self.inputs.push(Input {
                            i,
                            r,
                            placeholder,
                            lines: i == 7,
                        })
                    }
                    if locked || s.blocking {
                        s.normal(
                            if !locked && self.form[i].is_empty() {
                                placeholder
                            } else {
                                &self.form[i]
                            },
                            rect(r.x + 10., r.y, r.w - 20., r.h),
                            15.,
                            if self.form[i].is_empty() {
                                t.grey
                            } else {
                                t.ink
                            },
                        )
                    }
                }
                let y = y + 5. * row + 7.;
                if !self.editing {
                    let r = rect(x, y, ww, (bottom - 106. - y).min(85.));
                    s.border(r, t.surface, t.line, 14.);
                    if self.files.is_empty() {
                        icon(
                            s,
                            "pic",
                            center(x + ww * 0.5, y + r.h * 0.5 - 19., 23., 23.),
                            t.orange,
                        );
                        s.label(
                            "Select photos or drop them here",
                            center(x + ww * 0.5, y + r.h * 0.5 + 3., ww, 20.),
                            15.,
                            t.ink,
                        );
                        s.label(
                            "JPEG, PNG, HEIC, TIFF or WebP · Sorted by filename",
                            center(x + ww * 0.5, y + r.h * 0.5 + 22., ww, 16.),
                            12.,
                            t.grey,
                        )
                    } else {
                        s.label(
                            &format!("{} selected · Choose again", frame_count(self.files.len())),
                            rect(x, y + 2., ww, 22.),
                            14.,
                            t.ink,
                        );
                        for (i, path) in self.files.iter().take(10).enumerate() {
                            s.photo(
                                path,
                                rect(x + 9. + i as f64 * 50.5, y + 29., 46., (r.h - 35.).max(20.)),
                                200,
                                true,
                                1.,
                            );
                        }
                    }
                    self.hits.push((r, A::Choose));
                    s.label(
                        "Rollcase saves a full copy of each scan in the preview library.",
                        rect(x, bottom - 99., ww, 22.),
                        13.,
                        t.grey,
                    )
                } else {
                    s.label(
                        "You can edit the details without changing the scans.",
                        rect(x, y + 7., ww, 24.),
                        14.,
                        t.grey,
                    );
                    let r = rect(x, bottom - 67., ww, 43.);
                    let ink = if self.dark { 0xff8769ff } else { 0xb82e1eff };
                    s.fill(r, if self.dark { 0x3c2721ff } else { 0xf9e4ddff }, 22.);
                    icon(
                        s,
                        "trash",
                        center(r.center().0 - 52., r.center().1, 17., 17.),
                        ink,
                    );
                    s.label("Delete roll…", rect(x + 10., r.y, ww, r.h), 15., ink);
                    self.hits.push((r, A::Delete))
                }
                let enabled = !locked
                    && !self.form[0].trim().is_empty()
                    && (self.editing || !self.files.is_empty());
                let save = rect(x, bottom - if self.editing { 121. } else { 66. }, ww, 44.);
                if !enabled && !locked {
                    s.alpha = 0.38
                }
                button(
                    s,
                    t,
                    save,
                    self.busy.as_deref().unwrap_or(if self.editing {
                        "Save changes"
                    } else {
                        "Import roll"
                    }),
                    true,
                    false,
                );
                s.alpha = 1.;
                self.hits.push((save, A::Save))
            }
            Panel::Stocks => {
                let stocks = art::stocks();
                let cols = if w < 860. { 5 } else { 6 };
                let step = (ww + 8.) / cols as f64;
                let old = s.clip;
                s.clip = rect(x - 3., top + 78., ww + 6., body.h - 101.);
                let dy = 191.;
                self.limit = (stocks.len().div_ceil(cols) as f64 * dy - s.clip.h).max(0.);
                self.scroll = self.scroll.min(self.limit);
                for (i, name) in stocks.iter().enumerate() {
                    let r = rect(
                        x + (i % cols) as f64 * step,
                        top + 81. + (i / cols) as f64 * dy - self.scroll,
                        step - 8.,
                        dy - 8.,
                    );
                    if r.intersect(s.clip).h <= 0. {
                        continue;
                    }
                    let a = A::Stock(i);
                    let active = self.form[0].eq_ignore_ascii_case(name) || self.hover == a;
                    s.border(r, t.surface, if active { t.orange } else { t.surface }, 13.);
                    s.roll(name, center(r.center().0, r.y + 74., 76., 118.));
                    let lines = if name.len() > 17 {
                        let k = name
                            .match_indices(' ')
                            .min_by_key(|v| v.0.abs_diff(name.len() / 2))
                            .map_or(name.len(), |v| v.0);
                        let (a, b) = name.split_at(k);
                        vec![a, b.trim_start()]
                    } else {
                        vec![*name]
                    };
                    for (j, part) in lines.iter().enumerate() {
                        s.label(
                            part,
                            rect(r.x + 3., r.y + 140. + j as f64 * 17., r.w - 6., 17.),
                            12.5,
                            t.ink,
                        )
                    }
                    self.hits.push((r.intersect(s.clip), a))
                }
                s.clip = old
            }
            Panel::Sheet | Panel::Favorites => {
                let fav = self.panel == Panel::Favorites;
                let entries = &self.cells;
                let meta = if fav {
                    if self.filters.iter().any(|v| !v.is_empty()) {
                        "Filtered rolls".to_string()
                    } else {
                        "All visible rolls".to_string()
                    }
                } else {
                    let r = self.current();
                    [
                        if r.data[1].is_empty() {
                            String::new()
                        } else {
                            r.stock().to_owned()
                        },
                        r.data[2].clone(),
                        r.data[4].clone(),
                        r.date(),
                    ]
                    .into_iter()
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
                    .join("  ·  ")
                };
                let desc = [meta, frame_count(entries.len())]
                    .into_iter()
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
                    .join("  ·  ");
                s.normal(&desc, rect(x, cy + 17., ww - extra, 19.), 13.5, t.grey);
                if !fav {
                    let r = rect(right - 177., cy - 16., 124., 40.);
                    button(
                        s,
                        t,
                        r,
                        self.busy.as_deref().unwrap_or("Save JPEG"),
                        true,
                        false,
                    );
                    self.hits.push((r, A::Export))
                }
                if entries.is_empty() {
                    s.label(
                        "Press F on a frame to save it here.",
                        center(w * 0.5, top + 156., ww, 50.),
                        15.,
                        t.grey,
                    )
                }
                let cols = if w <= 950. { 5 } else { 6 };
                let dx = (ww + 5.) / cols as f64;
                let dy = (dx - 17.) / 1.5 + 51.;
                let old = s.clip;
                s.clip = rect(x - 4., top + 93., ww + 8., body.h - 111.);
                self.limit = (entries.len().div_ceil(cols) as f64 * dy - s.clip.h).max(0.);
                self.scroll = self.scroll.min(self.limit);
                let first = (self.scroll / dy).floor() as usize * cols;
                let count = ((s.clip.h / dy).ceil() as usize + 1) * cols;
                for (j, &(vi, i)) in entries.iter().enumerate().skip(first).take(count) {
                    let r = &self.all[self.visible[vi]];
                    let p = &r.photos[i];
                    let star = fav || self.starred(r, i);
                    let cell = rect(
                        x + (j % cols) as f64 * dx,
                        top + 97. + (j / cols) as f64 * dy - self.scroll,
                        dx - 5.,
                        dy - 16.,
                    );
                    if cell.intersect(s.clip).h <= 0. {
                        continue;
                    }
                    let action = A::Cell(vi, i);
                    if self.hover == action || (!fav && self.track().index == i) {
                        s.fill(cell.inset(-2.), t.orange, 5.)
                    }
                    s.fill(cell, 0x211d1bff, 3.);
                    let image = rect(cell.x + 6., cell.y + 7., cell.w - 12., cell.h - 35.);
                    s.fill(image, 0x121110ff, 0.);
                    // Even at the largest sheet width, each cell is under 180 points.
                    s.photo(&p.preview, image, SHEET_PIXELS, false, 1.);
                    let label = if fav {
                        format!("{:02}  {}", i + 1, r.title())
                    } else {
                        format!("{:02}", i + 1)
                    };
                    s.text(
                        &label,
                        rect(image.x, image.y + image.h + 5., image.w - 16., 18.),
                        11.,
                        0xe8be82ff,
                        MONO,
                        0.,
                        0.,
                    );
                    if star {
                        icon(
                            s,
                            "filled",
                            center(image.x + image.w - 6., image.y + image.h + 14., 12., 12.),
                            0xff7552ff,
                        )
                    }
                    self.hits.push((cell.intersect(s.clip), action))
                }
                s.clip = old
            }
            _ => {}
        }
    }
}
pub fn export(
    roll: &crate::archive::Roll,
    stars: &std::collections::HashSet<(String, usize)>,
    path: &std::path::Path,
) -> Result<(), String> {
    let _pool = Pool::new();
    let rows = roll.photos.len().div_ceil(6);
    if rows == 0 || rows > 137 {
        return Err("Too many frames for a single contact sheet.".into());
    }
    let width = (11000 / rows).min(460);
    let height = (width as f64 * 0.72).round() as usize;
    let (w, h) = (width * 6 + 160, height * rows + 310);
    let c = Canvas::new(w, h, 1.);
    c.fill(rect(0., 0., w as f64, h as f64), 0x181716ff, 0.);
    let gold = 0xe1b87eff;
    let line = |text: &str, y: f64, size: f64, font: &str, col: u32| {
        let max = w as f64 - 160.;
        let span = Line::new(text, size, font, 0.).width();
        c.text(text, 80., y, size, font, col, 0., span.min(max), 0.);
    };
    line(roll.title(), 108., 64., BOLD, 0xf4f2ecff);
    let desc = [0, 2, 3, 4, 5, 6]
        .iter()
        .filter(|&&i| i != 0 || !roll.data[1].is_empty())
        .map(|&i| roll.data[i].as_str())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("  /  ");
    line(&desc, 169., 32., MONO, gold);
    for (i, photo) in roll.photos.iter().enumerate() {
        let _pool = Pool::new();
        let px = read(&photo.preview, 1024)?;
        let (x, y) = ((80 + i % 6 * width) as f64, (215 + i / 6 * height) as f64);
        let r =
            rect(x + 11., y + 3., width as f64 - 22., height as f64 - 54.).fit(px.ratio(), false);
        c.image(&px, r);
        let star = stars.contains(&(roll.id.clone(), i));
        c.text(
            &format!("{:02}{}", i + 1, if star { " ♥" } else { "" }),
            x + 10.,
            y + height as f64 - 15.,
            24.,
            MONO,
            if star { 0xff6e42ff } else { gold },
            0.,
            0.,
            0.,
        );
    }
    line(
        &format!("ROLLCASE    /    135    /    {} FRAMES", roll.photos.len()),
        h as f64 - 34.,
        24.,
        MONO,
        gold,
    );
    let temp = path.with_file_name(format!(
        ".{}.jpg",
        string(m!(m!(cls("NSUUID"), "UUID"), "UUIDString"))
    ));
    let result = c
        .finish()
        .save(&temp, true)
        .and_then(|_| std::fs::rename(&temp, path).map_err(|e| e.to_string()));
    if result.is_err() {
        let _ = std::fs::remove_file(temp);
    }
    result
}
