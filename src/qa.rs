// Offline demonstrations are restricted to bundled artwork and example scans.
use crate::{archive, browser::*, mac::*, metal::Metal, render::Scene};
use std::{
    collections::{HashMap, HashSet},
    path::Path,
};
pub fn render(gpu: bool, out: &Path) -> Result<(), String> {
    let mut b = Browser::new(
        archive::samples(&resources()),
        HashMap::new(),
        HashSet::new(),
        false,
    );
    let mut scene = Scene::new(if gpu { Some(Metal::new()?) } else { None }, true);
    let mut save = |b: &mut Browser, name: &str| -> Result<(), String> {
        let _p = Pool::new();
        scene.begin(1190., 772.);
        b.paint(&mut scene);
        scene.end();
        if let Some(e) = scene.warning.take() {
            return Err(format!("{name}: {e}"));
        }
        let px = scene.snapshot()?;
        let first = &px.bytes[..4];
        if px
            .bytes
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|q| *q != first)
            .take(4096)
            .count()
            < 4096
        {
            return Err(format!("Empty output in {name}"));
        }
        // Explicitly fail on missing images or stale library data.
        if name == "shelf" {
            let pixel = |x: usize, y: usize| &px.bytes[(y * px.w + x) * 4..(y * px.w + x) * 4 + 4];
            let bg = pixel(10, 10);
            let pointer = pixel(562, 140);
            let gold = pixel(530, 360);
            if bg[0] < 230 || pointer[2] < 180 || pointer[0] > 100 || gold[2] < 150 || gold[0] > 110
            {
                return Err("Missing shelf artwork or color channels out of order".into());
            }
        }
        px.save(&out.join(format!("{name}.png")), false)
    };
    b.perform(Action::Import);
    save(&mut b, "import")?;
    b.perform(Action::Browse);
    save(&mut b, "stocks")?;
    b.perform(Action::Close);
    b.perform(Action::Close);
    b.perform(Action::Help);
    save(&mut b, "settings")?;
    b.perform(Action::Close);
    save(&mut b, "shelf")?;
    b.perform(Action::Tick(0));
    b.perform(Action::Open);
    b.advance(495.);
    save(&mut b, "opening")?;
    b.advance(1000.);
    b.perform(Action::Next);
    for i in 1..=125 {
        b.advance(1000. + i as f64 * 8.);
    }
    assert_eq!(b.track().pos, 1.);
    save(&mut b, "strip")?;
    b.perform(Action::Sheet);
    save(&mut b, "contact")?;
    b.perform(Action::Cell(0, 2));
    save(&mut b, "viewer-start")?;
    b.advance(3400.);
    save(&mut b, "viewer")?;
    b.perform(Action::Back);
    b.perform(Action::Close);
    crate::panels::export(b.current(), &b.stars, &out.join("sheet.jpg"))?;
    b.perform(Action::Theme);
    b.perform(Action::Back);
    b.advance(5000.);
    save(&mut b, "dark")?;
    b.perform(Action::Grid);
    save(&mut b, "grid")?;
    b.perform(Action::Filter);
    save(&mut b, "filters")?;
    b.perform(Action::Close);
    b.perform(Action::Shelf);
    b.perform(Action::Tick(1));
    b.perform(Action::Open);
    b.advance(6200.);
    save(&mut b, "monochrome")?;
    println!("Verified demo renders and JPEG export in {}", out.display());
    Ok(())
}
