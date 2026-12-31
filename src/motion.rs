//! Motion is evaluated in milliseconds, independently of frame rate. Keep
//! trackpad travel continuous across the seam. A click interrupts a glide.
#[derive(Clone, Copy, Debug)]
enum Travel {
    Still,
    Click,
    Glide { dest: f64, last: f64 },
    Snap { from: f64, to: f64, start: f64 },
}
#[derive(Clone, Copy, Debug)]
pub struct Track {
    pub pos: f64,
    pub index: usize,
    pub len: usize,
    pub wrap: bool,
    target: f64,
    last: f64,
    quiet: f64,
    motion: Travel,
}
fn nearest(v: f64) -> f64 {
    (v + 0.5).floor()
}
pub fn smooth(t: f64) -> f64 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
/// The original CSS ease curve, cubic-bezier(.25, .1, .25, 1).
pub fn ease(t: f64) -> f64 {
    if t <= 0. || t >= 1. {
        return t.clamp(0., 1.);
    }
    let (mut lo, mut hi) = (0., 1.);
    for _ in 0..14 {
        let u = (lo + hi) / 2.;
        if 0.75 * u * (1. - u) + u * u * u < t {
            lo = u
        } else {
            hi = u
        }
    }
    let u = (lo + hi) / 2.;
    0.3 * u * (1. - u) * (1. - u) + 3. * u * u * (1. - u) + u * u * u
}
impl Track {
    pub fn new(len: usize, i: usize, shelf: bool) -> Self {
        let index = i.min(len.saturating_sub(1));
        let pos = index as f64;
        Self {
            len,
            index,
            pos,
            target: pos,
            wrap: shelf && len >= 7,
            motion: Travel::Still,
            last: 0.,
            quiet: 0.,
        }
    }
    pub fn active(&self) -> bool {
        !matches!(self.motion, Travel::Still)
    }
    pub fn sliding(&self) -> bool {
        matches!(self.motion, Travel::Glide { .. } | Travel::Snap { .. })
    }
    pub fn distance(&self, d: f64) -> f64 {
        let n = self.len as f64;
        if self.wrap {
            (d + n * 0.5).rem_euclid(n) - n * 0.5
        } else {
            d
        }
    }
    fn bound(&self, v: f64) -> f64 {
        if self.wrap {
            v
        } else {
            v.clamp(0., self.len.saturating_sub(1) as f64)
        }
    }
    fn item(&self, v: f64) -> usize {
        if self.wrap {
            (nearest(v) as isize).rem_euclid(self.len as isize) as usize
        } else {
            nearest(self.bound(v)) as usize
        }
    }
    pub fn settle(&mut self, t: f64) {
        self.interrupt(t);
        self.pos = self.index as f64;
        self.target = self.pos
    }
    fn interrupt(&mut self, t: f64) {
        if let Travel::Glide { last, .. } = self.motion {
            if t - last < 100. {
                self.quiet = t + 100.
            }
        }
        self.motion = Travel::Still;
    }
    pub fn aim(&mut self, index: isize, t: f64) -> bool {
        if self.len == 0 {
            return false;
        }
        let old = self.index;
        self.interrupt(t);
        self.index = self.item(index as f64);
        self.target += self.distance(self.index as f64 - self.target);
        self.motion = Travel::Click;
        self.last = t;
        old != self.index
    }
    pub fn drag(&mut self, value: f64, t: f64) -> bool {
        let old = self.index;
        self.interrupt(t);
        self.pos = self.bound(value);
        self.target = nearest(self.pos);
        self.index = self.item(self.pos);
        self.index != old
    }
    pub fn scroll(&mut self, amount: f64, t: f64) {
        if self.len < 2 || amount == 0. {
            return;
        }
        if t < self.quiet {
            self.quiet = t + 100.;
            return;
        }
        let prev = match self.motion {
            Travel::Glide { dest, .. } => dest,
            _ => self.pos,
        };
        let dest = self.bound(prev + amount);
        if !self.sliding() {
            if dest == self.pos {
                return;
            }
            self.last = t - 12.
        }
        self.motion = Travel::Glide { dest, last: t }
    }
    pub fn advance(&mut self, t: f64, reduced: bool) -> bool {
        let dt = (t - self.last).clamp(1., 70.);
        self.last = t;
        let old = self.index;
        match self.motion {
            Travel::Still => return false,
            Travel::Click => {
                let d = self.target - self.pos;
                if d.abs() < 0.001 || reduced {
                    self.pos = self.target;
                    self.motion = Travel::Still
                } else {
                    self.pos += d * (1. - (-dt.max(6.) / 88.).exp())
                }
                return false;
            }
            Travel::Glide { last, dest } => {
                if t - last < 125. {
                    self.pos +=
                        (dest - self.pos) * if reduced { 1. } else { 1. - (-dt / 31.).exp() }
                } else {
                    self.motion = Travel::Snap {
                        from: self.pos,
                        to: nearest(dest),
                        start: t,
                    }
                }
            }
            Travel::Snap { .. } => {}
        }
        if let Travel::Snap { from, to, start } = self.motion {
            let p = if reduced {
                1.
            } else {
                ((t - start) / 185.).clamp(0., 1.)
            };
            self.pos = from + (to - from) * (1. - (1. - p).powi(3));
            if (to - self.pos).abs() < 0.00015 {
                self.pos = to;
                self.motion = Travel::Still
            }
        }
        self.index = self.item(self.pos);
        self.target = nearest(self.pos);
        if !self.active() {
            self.target = self.index as f64;
            self.pos = self.target
        }
        self.index != old
    }
}
#[derive(Clone, Copy, Debug)]
pub enum Winding {
    Out {
        start: f64,
    },
    Back {
        start: f64,
        from: f64,
        open: f64,
        travel: f64,
    },
}
impl Winding {
    pub fn back(start: f64, from: f64, open: f64, reduced: bool) -> Self {
        let travel = if reduced || from < 0.01 {
            0.
        } else {
            (250. + 150. * from.sqrt()).min(1050.)
        };
        Self::Back {
            start,
            from,
            open,
            travel,
        }
    }
    pub fn duration(&self) -> f64 {
        match self {
            Self::Out { .. } => 990.,
            Self::Back { travel, .. } => travel + 690.,
        }
    }
    /// (leader extension, rewind frame if applicable, finished)
    pub fn sample(&self, t: f64, reduce: bool) -> (f64, Option<f64>, bool) {
        match *self {
            Self::Out { start } => {
                let u = if reduce { 1. } else { (t - start) / 990. };
                (smooth(u), None, u >= 1.)
            }
            Self::Back {
                start,
                from,
                open,
                travel,
            } => {
                let elapsed = if reduce { self.duration() } else { t - start };
                let f = if elapsed < travel && travel > 0. {
                    from * (1. - smooth(elapsed / travel))
                } else {
                    0.
                };
                (
                    open * (1. - smooth((elapsed - travel) / 690.)),
                    Some(f),
                    elapsed >= self.duration(),
                )
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn until(track: &mut Track, t: &mut f64, delta: f64) {
        let end = *t + delta;
        while *t < end {
            *t += 10.;
            track.advance(*t, false);
        }
    }
    #[test]
    fn glide_and_interrupt() {
        let mut a = Track::new(12, 0, false);
        let mut t = 1000.;
        a.scroll(0.03, t);
        until(&mut a, &mut t, 20.);
        assert!(a.pos > 0. && a.pos < 0.03);
        until(&mut a, &mut t, 550.);
        assert_eq!(a.index, 0);
        for _ in 0..56 {
            a.scroll(15. / 320., t);
            until(&mut a, &mut t, 10.)
        }
        assert!(a.pos > 2.36 && a.pos < 2.625);
        until(&mut a, &mut t, 400.);
        assert_eq!(a.pos, 3.);
        a.scroll(-0.75, t);
        until(&mut a, &mut t, 70.);
        assert_eq!(a.index, 2);
        assert!(a.aim(3, t));
        a.scroll(-2., t + 14.);
        until(&mut a, &mut t, 900.);
        assert_eq!(a.pos, 3.);
        a.aim(4, t);
        a.aim(5, t);
        until(&mut a, &mut t, 900.);
        assert_eq!(a.pos, 5.);
        a.scroll(50., t);
        until(&mut a, &mut t, 900.);
        assert_eq!(a.pos, 11.);
        a.scroll(-50., t);
        until(&mut a, &mut t, 900.);
        assert_eq!(a.pos, 0.);
    }
    #[test]
    fn wrap_and_resume() {
        let mut a = Track::new(7, 0, true);
        let mut t = 300.;
        a.scroll(-1.04, t);
        until(&mut a, &mut t, 80.);
        assert!(a.pos < 0. && a.index == 6);
        until(&mut a, &mut t, 500.);
        assert_eq!(a.pos, 6.);
        a.scroll(0.96, t);
        until(&mut a, &mut t, 160.);
        let prev = a.pos;
        a.scroll(-0.3, t);
        until(&mut a, &mut t, 10.);
        assert!((a.pos - prev).abs() < 0.13);
        until(&mut a, &mut t, 500.);
        assert_eq!(a.index, 0);
        a.aim(-1, t);
        a.advance(t + 10., true);
        assert_eq!(a.index, 6);
        assert_eq!(a.distance(a.pos - 6.), 0.);
    }
    #[test]
    fn wind_timing() {
        let open = Winding::Out { start: 0. };
        assert_eq!(open.sample(495., false).0, 0.5);
        let back = Winding::back(0., 9., 1., false);
        assert_eq!(back.duration(), 1390.);
        assert_eq!(back.sample(350., false), (1., Some(4.5), false));
        assert_eq!(back.sample(1390., false), (0., Some(0.), true));
        assert_eq!(back.sample(2., true), (0., Some(0.), true))
    }
}
