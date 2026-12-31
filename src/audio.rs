//! Same macOS samples, volumes and eased ratchet envelope as Rollcase 1.0.
use crate::mac::*;
use std::path::Path;
fn players(names: &[&str], volume: f32) -> Vec<Owned> {
    for name in names {
        let path = if name.starts_with('/') {
            name.to_string()
        } else {
            format!("/System/Library/PrivateFrameworks/ScreenReader.framework/Versions/A/Resources/Sounds/{name}.aiff")
        };
        if !Path::new(&path).is_file() {
            continue;
        }
        let mut out = vec![];
        for _ in 0..3 {
            let v = m!(m!(cls("AVAudioPlayer"),"alloc"),"initWithContentsOfURL:error:",file(Path::new(&path))=>Id,NIL=>Id);
            if !v.is_null() {
                set!(v,"setEnableRate:",true=>bool);
                set!(v,"setVolume:",volume=>f32);
                m!(v,"prepareToPlay";bool);
                out.push(Owned(v))
            }
        }
        if !out.is_empty() {
            return out;
        }
    }
    vec![]
}
fn play(group: &[Owned], rate: f32) {
    if let Some(p) = group.iter().find(|p| !m!(p.0,"isPlaying";bool)) {
        set!(p.0,"setCurrentTime:",0.=>f64);
        set!(p.0,"setRate:",rate=>f32);
        m!(p.0,"play";bool);
    }
}
pub struct Audio {
    clicks: Vec<Owned>,
    pawls: Vec<Owned>,
    rub: Vec<Owned>,
    last: f64,
    queue: std::collections::VecDeque<(f64, f32, Option<f32>, bool)>,
}
impl Audio {
    pub fn new() -> Self {
        Self {
            clicks: players(
                &[
                    "ClickFast",
                    "SingleClick",
                    "/System/Library/Sounds/Pop.aiff",
                ],
                0.12,
            ),
            pawls: players(
                &[
                    "ClickFast",
                    "BrailleChordClockTick",
                    "/System/Library/Sounds/Pop.aiff",
                ],
                0.065,
            ),
            rub: players(
                &[
                    "DragShort",
                    "ScrollPage",
                    "/System/Library/Sounds/Morse.aiff",
                ],
                0.24,
            ),
            last: -100.,
            queue: Default::default(),
        }
    }
    pub fn tick(&mut self, t: f64) {
        if t - self.last > 55. {
            play(&self.clicks, 0.90);
            self.last = t
        }
    }
    pub fn stop(&mut self) {
        self.queue.clear();
        for p in self.clicks.iter().chain(&self.pawls).chain(&self.rub) {
            set!(p.0, "stop")
        }
    }
    pub fn wind(&mut self, t: f64, reverse: bool, length: f64) {
        self.queue.clear();
        let n = ((length / if reverse { 54. } else { 72. }) as usize).clamp(6, 34);
        for i in 0..n {
            let f = i as f64 / (n - 1) as f64;
            let at = 0.5 + (2. * f - 1.).asin() / std::f64::consts::PI;
            let speed = (at * std::f64::consts::PI).sin() as f32;
            let rate = if reverse { 0.94 } else { 0.7 }
                + speed * 0.37
                + if i % 2 == 0 { 0.04 } else { 0. };
            self.queue.push_back((
                t + (0.035 + at * 0.90) * length,
                rate,
                (i % 3 == 0 && i < n - 1).then_some(0.78 + speed * 0.35),
                i == n - 1,
            ));
        }
    }
    pub fn advance(&mut self, t: f64) -> bool {
        while self.queue.front().is_some_and(|p| p.0 <= t) {
            let (_, rate, rub, end) = self.queue.pop_front().unwrap();
            play(&self.pawls, rate);
            if let Some(rubbing_rate) = rub {
                play(&self.rub, rubbing_rate)
            }
            if end {
                play(&self.clicks, 0.74)
            }
        }
        !self.queue.is_empty()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ratchet_envelope_and_cancellation() {
        // No player is opened in this timing test.
        let mut a = Audio {
            clicks: vec![],
            pawls: vec![],
            rub: vec![],
            last: -100.,
            queue: Default::default(),
        };
        a.wind(10., false, 990.);
        assert_eq!(a.queue.len(), 13);
        let first = a.queue.front().unwrap();
        assert!((first.0 - 44.65).abs() < 0.001);
        assert!((first.1 - 0.74).abs() < 0.001);
        assert_eq!(first.2, Some(0.78));
        assert!(a.queue.back().unwrap().3);
        assert!((a.queue[6].1 - 1.11).abs() < 0.001);
        a.wind(50., true, 1390.);
        assert_eq!(a.queue.len(), 25);
        assert!((a.queue[0].1 - 0.98).abs() < 0.001);
        a.stop();
        assert!(!a.advance(100.));
        a.tick(200.);
        a.tick(250.);
        assert_eq!(a.last, 200.);
        a.tick(256.);
        assert_eq!(a.last, 256.);
    }
}
