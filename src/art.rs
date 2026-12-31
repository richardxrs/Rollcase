//! Static illustrations use the original print coordinates. The label is
//! wrapped around a cylinder once, then cached as a texture.
use crate::{bitmap::*, mac::*};
const LABELS: &str = include_str!("../Resources/labels.txt");
pub fn stocks() -> Vec<&'static str> {
    LABELS.lines().filter_map(|l| l.strip_prefix('@')).collect()
}
pub fn mono(stock: &str) -> bool {
    let s = stock.to_lowercase().replace([' ', '-'], "");
    [
        "ilford",
        "fomapan",
        "trix",
        "tmax",
        "acros",
        "黑白",
        "monochrome",
        "kentmere",
        "orwoun",
        "rolleiretro",
        "rolleirpx",
    ]
    .iter()
    .any(|v| s.contains(v))
}
fn label(stock: &str, k: usize) -> Pixels {
    let c = Canvas::new(344 * k, 286 * k, k as f64);
    let entry = LABELS.split('@').find(|e| {
        e.lines()
            .next()
            .is_some_and(|l| l.eq_ignore_ascii_case(stock))
    });
    if let Some(data) = entry {
        for cmd in data.lines().skip(1) {
            let f = cmd.split('|').collect::<Vec<_>>();
            let v = |i: usize| f[i].parse::<f64>().unwrap();
            match f[0] {
                "R" => c.fill(rect(v(1), v(2), v(3), v(4)), color(f[5]), 0.),
                "T" => {
                    let font = match f[7] {
                        "Helvetica" => "HelveticaNeue-Bold",
                        "Georgia" => "Georgia-Bold",
                        _ => "Arial-BoldMT",
                    };
                    c.text(
                        f[9],
                        v(1) - v(3) * 0.5,
                        v(2),
                        v(4),
                        font,
                        color(f[5]),
                        v(6),
                        v(3),
                        v(8),
                    );
                }
                "H" => {
                    for i in 0..20 {
                        c.fill(rect(4. + 18. * i as f64, v(1), 10., 13.), color(f[2]), 1.5)
                    }
                }
                "S" => {
                    c.save();
                    c.affine(1., -0.12, 0., 1., 0., v(1))
                }
                "E" => c.restore(),
                _ => unreachable!(),
            }
        }
    } else {
        let blue = [
            0x2852a0ff, 0x116762ff, 0x865094ff, 0xc6541eff, 0x29313aff, 0xa02a38ff,
        ][stock.chars().map(|c| c as usize).sum::<usize>() % 6];
        c.fill(rect(0., 0., 344., 286.), blue, 0.);
        for y in [15., 257.] {
            for i in 0..20 {
                c.fill(rect(4. + 18. * i as f64, y, 10., 13.), 0xffffffff, 1.5)
            }
        }
        let iso = stock
            .split_whitespace()
            .find(|s| s.starts_with(|c: char| c.is_ascii_digit()))
            .unwrap_or("135");
        let s = stock.replace(iso, "").trim().to_uppercase();
        let s = if s.is_empty() { "FILM" } else { s.as_str() };
        let font = "Arial-BoldMT";
        let width = (s.chars().count() as f64 * 30.).min(181.);
        c.text(
            s,
            172. - width / 2.,
            95.,
            40.,
            font,
            0xffffffff,
            0.,
            width,
            1.,
        );
        c.fill(rect(0., 131., 344., 73.), 0xffffffff, 0.);
        c.text(iso, 106., 191., 64., font, blue, -1., 132., 1.);
        c.text(
            "35mm    •    36 EXP",
            107.,
            238.,
            14.,
            font,
            0xffffffff,
            0.8,
            130.,
            0.,
        );
    }
    c.fill(rect(16., 0., 9., 286.), 0x151513ff, 0.);
    c.fill(rect(29., 0., 18., 286.), 0xf9f8f2ff, 0.);
    for j in 0..66 {
        c.fill(
            rect(
                30.,
                12. + j as f64 * 4.,
                16.,
                1. + (j * 7 % 4) as f64 * 0.65,
            ),
            0x151515ff,
            0.,
        )
    }
    c.save();
    c.affine(0., 1., -1., 0., 291., 145.);
    c.text(
        "135    36 EXP.    •    35mm FILM",
        -105.,
        0.,
        13.,
        "Arial-BoldMT",
        0x151513ff,
        1.,
        210.,
        0.,
    );
    c.restore();
    for n in 0..9 {
        c.fill(
            rect(303., 10. + n as f64 * 30., 26., 27.),
            if n % 3 == 0 { 0xdbd9d0ff } else { 0x222222ff },
            0.,
        )
    }
    c.finish()
}
fn blend(t: f64, stops: &[(f64, u32)]) -> [f64; 4] {
    for pair in stops.windows(2) {
        let [(x, c), (y, d)] = [pair[0], pair[1]];
        if t <= y {
            let a = ((t - x) / (y - x)).clamp(0., 1.);
            let l = c.to_be_bytes();
            let r = d.to_be_bytes();
            return std::array::from_fn(|i| l[i] as f64 * (1. - a) + r[i] as f64 * a);
        }
    }
    stops.last().unwrap().1.to_be_bytes().map(f64::from)
}
fn noise(seed: &mut u64) -> f64 {
    *seed = *seed * 16807 % 2147483647;
    *seed as f64 / 2147483647. - 0.5
}
pub fn canister(stock: &str, k: usize) -> Pixels {
    let l = label(stock, k);
    let mut c = Canvas::new(240 * k, 375 * k, k as f64);
    c.fill(rect(201., 51., 37., 297.), 0x1e1e1eff, 5.);
    c.fill(rect(231., 56., 5., 286.), 0x090909ff, 0.);
    c.fill(rect(10., 53., 218., 299.), 0x101010ff, 0.);
    let mut seed = 987654;
    for i in 0..240 * k {
        let x = (i as f64 + 0.5) / k as f64;
        let u = (x - 119.) / 109.;
        let bow = (1. - u * u).max(0.).sqrt();
        let sx = ((172. + 109. * u.clamp(-1., 1.).asin()) * k as f64) as usize;
        let tone = blend(
            (x - 10.) / 218.,
            &[
                (0., 0x150e05a0),
                (0.025, 0x28130050),
                (0.08, 0x140b001a),
                (0.15, 0xffebce11),
                (0.24, 0xfffadd26),
                (0.38, 0xfffdf503),
                (0.5, 0x41140000),
                (0.7, 0x18080015),
                (0.84, 0x1b0e003c),
                (0.91, 0x150a005a),
                (0.96, 0x08060481),
                (1., 0x0b0804b8),
            ],
        );
        let (a, b) = if (80. ..157.).contains(&x) {
            (80., 157.)
        } else {
            (6., 231.)
        };
        let metal = |t| {
            blend(
                t,
                &[
                    (0., 0x090909ff),
                    (0.025, 0x323232ff),
                    (0.047, 0x181818ff),
                    (0.13, 0x343434ff),
                    (0.19, 0x565654ff),
                    (0.235, 0x41413fff),
                    (0.29, 0x292928ff),
                    (0.41, 0x181818ff),
                    (0.61, 0x101010ff),
                    (0.78, 0x050505ff),
                    (0.86, 0x151515ff),
                    (0.91, 0x282828ff),
                    (0.97, 0x090909ff),
                    (1., 0x080808ff),
                ],
            )
        };
        let rim = metal((x - 6.) / 225.);
        let spindle = metal((x - a) / (b - a));
        let curve = (1. - ((x - 118.5) / 112.5).powi(2)).max(0.);
        for j in 0..375 * k {
            let y = (j as f64 + 0.5) / k as f64;
            let mut rgb = if (80. ..157.).contains(&x)
                && y >= 7.
                && y < 46. + 6. * (1. - ((x - 118.5) / 38.5).powi(2))
            {
                spindle
            } else if curve > 0.
                && ((y >= 45. && y < 58. + 14.25 * curve) || (y >= 337. && y < 355. + 15. * curve))
            {
                rim
            } else {
                continue;
            };
            let n = noise(&mut seed) * 12.;
            if (y - 54. - 15. * curve).abs() < 0.6 || (y - 352. - 15. * curve).abs() < 0.55 {
                for q in &mut rgb[..3] {
                    *q += 17.
                }
            }
            let idx = (j * 240 * k + i) * 4;
            let p = &mut c.pixels.bytes[idx..idx + 4];
            for z in 0..3 {
                p[z] = (rgb[2 - z] + n) as u8
            }
            p[3] = 255;
        }
        if u.abs() >= 1. {
            continue;
        }
        for j in 50 * k..353 * k {
            let y = (j as f64 + 0.5) / k as f64;
            if y < 59. + 14.25 * curve || y > 338. + 12.75 * (1. - u * u) {
                continue;
            }
            let sy = (((y - 48. - bow * 15.) / (293. + bow * 1.2)).clamp(0., 0.99999) * l.h as f64)
                as usize;
            let si = (sy * l.w + sx) * 4;
            let idx = (j * 240 * k + i) * 4;
            let p = &mut c.pixels.bytes[idx..idx + 4];
            let n = noise(&mut seed) * if l.bytes[si + 2] < 60 { 12. } else { 21. };
            let shadow = if y < 59. + 18. * curve {
                0.78
            } else if y > 332. + 13. * curve {
                0.92
            } else {
                1.
            };
            for z in 0..3 {
                let ink = l.bytes[si + z] as f64;
                p[z] = ((ink + (tone[2 - z] - ink) * tone[3] / 255.) * shadow + n) as u8
            }
            p[3] = 255;
        }
    }
    for (y, rx, ry, col) in [
        (45., 112.5, 14.5, 0x373737ff),
        (45.4, 111.9, 14.1, 0x101010ff),
        (46.2, 104., 11.8, 0x252526ff),
        (46.5, 102., 11.3, 0x080808ff),
        (48.6, 96., 9.3, 0x171718ff),
        (48., 59., 7.2, 0x080808ff),
        (47.6, 44., 6., 0x232323ff),
        (47.8, 42., 5.5, 0x0a0a0aff),
    ] {
        c.save();
        for r in [
            rect(0., 0., 80., 80.),
            rect(157., 0., 83., 80.),
            rect(80., 52., 77., 28.),
        ] {
            c.save();
            c.clip(r, 0.);
            c.ellipse(rect(118.5 - rx, y - ry, 2. * rx, 2. * ry), col);
            c.restore()
        }
        c.restore();
    }
    for (y, rx, ry, col) in [
        (7.4, 38.6, 6.4, 0x444444ff),
        (7.9, 38.1, 6.1, 0x242424ff),
        (7.8, 31.2, 4.85, 0x070707ff),
        (9.3, 25., 3., 0x111111ff),
    ] {
        c.ellipse(rect(118.5 - rx, y - ry, 2. * rx, 2. * ry), col)
    }
    c.finish()
}
pub fn leader(mono: bool) -> Pixels {
    let k = 18.;
    let mut c = Canvas::new(855, 630, k);
    let outline = [
        0., 0., 0., 1., 24., 0., 3., 33., 0., 40., 0.35, 45.9, 1.25, 2., 46.64, 1.39, 46.64, 2.08,
        1., 46.64, 4.1, 1., 47.46, 4.8, 1., 47.46, 18.95, 2., 47.48, 20.35, 46.1, 20.11, 3., 40.8,
        19.25, 33., 18.86, 23., 18.86, 3., 17.3, 18.86, 15.75, 21.55, 14.75, 27.85, 3., 14., 32.57,
        12.14, 35., 8., 35., 1., 0., 35., 4.,
    ];
    c.path(&outline, 0xffffffff, 0.);
    let mut seed = 71;
    for x in 0..c.pixels.w {
        let t = x as f64 / c.pixels.w as f64;
        let mut base = blend(
            t,
            &[
                (0., 0x211d1aff),
                (0.1, 0x291e1bff),
                (0.23, 0x3a241dff),
                (0.39, 0x573125ff),
                (0.52, 0x46291fff),
                (0.7, 0x69442fff),
                (0.82, 0x90694bff),
                (0.92, 0x693e27ff),
                (1., 0x41251aff),
            ],
        );
        if mono {
            base = [base[1], base[1], base[1] + 4., 255.]
        }
        for y in 0..c.pixels.h {
            let i = (y * c.pixels.w + x) * 4;
            let a = c.pixels.bytes[i + 3] as f64 / 255.;
            if a == 0. {
                continue;
            }
            let n = noise(&mut seed) * 16.
                + (1. - ((t - 0.79) / 0.14).abs()).max(0.) * 23.
                + (1. - y as f64 / 80.).max(0.) * 28.;
            for z in 0..3 {
                c.pixels.bytes[i + z] = ((base[2 - z] + n) * a) as u8
            }
        }
    }
    for i in 0..10 {
        let x = 4.75 * (i as f64 + 0.5);
        let bend = 1.28 * ((x - 24.).max(0.) / 23.5).powi(2);
        c.erase(rect(x - 1.01, 1.22 + bend, 2.02, 2.52), 0.44);
        if i < 3 {
            c.erase(rect(x - 1.01, 31.26, 2.02, 2.52), 0.44)
        }
    }
    c.finish()
}
pub fn shadow() -> Pixels {
    let mut c = Canvas::new(480, 100, 1.);
    for (i, p) in c.pixels.bytes.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let x = (i % 480) as f64 / 240. - 1.;
        let y = (i / 480) as f64 / 50. - 1.;
        let d = x * x + y * y;
        p[3] = (75. * (-3.5 * d).exp() + 95. * (-5. * x * x - 36. * y * y).exp()) as u8
    }
    c.finish()
}
