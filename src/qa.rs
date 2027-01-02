//! Reference renders read test scans from the source checkout only.
use crate::{
    archive::{Photo, Roll},
    browser::*,
    mac::*,
    metal::Metal,
    render::Scene,
};
use std::{
    collections::{HashMap, HashSet},
    path::Path,
};
pub fn fixture_browser() -> Result<Browser, String> {
    let root = resources();
    let list = include_str!("../Resources/samples.tsv");
    let mut rolls: Vec<Roll> = Vec::new();
    for line in list.lines() {
        let columns = line.split('\t').collect::<Vec<_>>();
        let [id, stock, camera, date, file, credit] = columns.as_slice() else {
            return Err("Invalid sample entry".into());
        };
        let path = root.join(file);
        if !credit.starts_with("https://unsplash.com/") || !path.is_file() {
            return Err(format!("Missing scan or credit for {file}"));
        }
        if rolls.last().is_none_or(|r| r.id != *id) {
            let mut roll = Roll {
                id: id.to_string(),
                ..Roll::default()
            };
            roll.data[0] = stock.to_string();
            roll.data[2] = camera.to_string();
            roll.data[5] = date.to_string();
            rolls.push(roll);
        }
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        rolls.last_mut().unwrap().photos.push(Photo {
            name: name.clone(),
            original: name,
            preview: path.clone(),
            full: path,
        });
    }
    if rolls.is_empty() {
        return Err("No reference scans found.".into());
    }
    Ok(Browser::new(
        rolls,
        HashMap::from([("latest".into(), "sample-3".into())]),
        HashSet::new(),
        false,
    ))
}
pub fn render(gpu: bool, out: &Path) -> Result<(), String> {
    let mut b = fixture_browser()?;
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
    let mut empty = Browser::new(vec![], HashMap::new(), HashSet::new(), false);
    save(&mut empty, "empty")?;
    empty.perform(Action::Theme);
    save(&mut empty, "empty-dark")?;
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
    b.perform(Action::Delete);
    save(&mut b, "delete")?;
    b.perform(Action::Close);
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
    b.perform(Action::Edit);
    save(&mut b, "details")?;
    b.perform(Action::Close);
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
    b.perform(Action::DeleteCard(2));
    save(&mut b, "delete-dark")?;
    b.perform(Action::Close);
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
