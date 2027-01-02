//! Input regression tests run against the real state machine, not user files.
use crate::{
    art,
    browser::{Action as A, Browser, Effect, Panel},
    mac::*,
    render::Scene,
};
use std::collections::{HashMap, HashSet};
fn browser() -> Browser {
    crate::qa::fixture_browser().unwrap()
}
fn advance(b: &mut Browser, duration: f64) {
    let end = b.now + duration;
    while b.now < end {
        b.advance((b.now + 8.).min(end));
    }
}
#[test]
fn arrow_glide_viewer_rewind() {
    let _p = Pool::new();
    let mut b = browser();
    assert_eq!(b.current().stock(), "Kodak Gold 200");
    assert_eq!(b.track().len, 7);
    b.key(36, "", false);
    assert!(b.strip.is_some());
    assert!(matches!(b.effects.last(), Some(Effect::Wind(false, 990.))));
    advance(&mut b, 495.);
    assert!((b.opened - 0.5).abs() < 1e-8);
    advance(&mut b, 505.);
    b.key(124, "", false);
    b.key(124, "", true);
    b.key(124, "", true);
    assert_eq!(b.track().index, 3);
    assert!(b.track().active());
    advance(&mut b, 900.);
    assert_eq!(b.track().pos, 3.);
    b.key(36, "", false);
    advance(&mut b, 350.);
    assert_eq!(b.viewer.unwrap().progress(b.now), 1.);
    b.wheel(570., 2., true);
    advance(&mut b, 50.);
    assert!(b.track().sliding());
    let n = b.track().index;
    b.key(123, "", false);
    b.wheel(120., 0., true);
    advance(&mut b, 800.);
    assert_eq!(b.track().index, n - 1);
    assert!(!b.track().sliding());
    b.perform(A::Zoom);
    assert_eq!(b.viewer.unwrap().scale, 2.3);
    b.key(53, "", false);
    assert!(b.strip.is_some());
    b.key(53, "", false);
    assert!(matches!(b.effects.last(), Some(Effect::Wind(true, _))));
    let hold = b.track().index;
    b.key(124, "", false);
    assert_eq!(b.track().index, hold);
    advance(&mut b, 1800.);
    assert!(b.strip.is_none());
    assert_eq!(b.opened, 0.);
    assert_eq!(b.shelf.index, 3)
}
#[test]
fn wheel_axes_and_drag() {
    let _p = Pool::new();
    let mut b = browser();
    let spacing = b.layout.spacing;
    b.wheel(-spacing, 15., true);
    advance(&mut b, 400.);
    assert_eq!(b.shelf.index, 2);
    b.wheel(0., 4., false);
    advance(&mut b, 400.);
    assert_eq!(b.shelf.index, 3);
    b.down(400., 300.);
    b.dragging(640., 300.);
    b.up(640., 300.);
    advance(&mut b, 1000.);
    assert_eq!(b.shelf.index, 2);
    b.perform(A::Open);
    advance(&mut b, 1000.);
    b.wheel(0., 20000., true);
    advance(&mut b, 1000.);
    assert_eq!(b.track().index, b.track().len - 1);
    b.wheel(-20000., 0., true);
    advance(&mut b, 1000.);
    assert_eq!(b.track().pos, 0.);
    b.perform(A::Sheet);
    b.wheel(0., 500., true);
    advance(&mut b, 1000.);
    assert_eq!(b.track().index, 0);
}
#[test]
fn panels_filter_favorites_and_empty_library() {
    let _p = Pool::new();
    let mut b = browser();
    b.perform(A::Filter);
    b.form[0] = "nikon 200".into();
    b.perform(A::Apply);
    assert_eq!(b.visible.len(), 1);
    b.perform(A::Filter);
    b.form[0] = "unknown camera".into();
    b.perform(A::Apply);
    assert!(b.visible.is_empty());
    b.perform(A::Next);
    b.perform(A::Open);
    assert!(b.strip.is_none());
    b.perform(A::Clear);
    assert_eq!(b.visible.len(), 7);
    b.perform(A::Grid);
    b.perform(A::Card(3));
    advance(&mut b, 1000.);
    b.perform(A::Sheet);
    b.perform(A::Cell(3, 5));
    assert_eq!(b.track().index, 5);
    assert!(b.viewer.is_some());
    b.key(3, "f", false);
    assert!(matches!(b.effects.last(),Some(Effect::Favorite(id,5,true)) if id=="sample-3"));
    b.perform(A::Back);
    assert_eq!(b.panel, Panel::Sheet);
    b.perform(A::Close);
    b.perform(A::Back);
    advance(&mut b, 2000.);
    assert!(b.grid);
    b.perform(A::Favorites);
    b.perform(A::Cell(2, 1));
    assert_eq!(b.current().id, "sample-2");
    b.perform(A::Back);
    assert_eq!(b.panel, Panel::None);
    b.perform(A::Back);
    advance(&mut b, 2000.);
    b.perform(A::Help);
    assert_eq!(b.visible.len(), 7);
    b.perform(A::Theme);
    assert!(b.dark);
    b.perform(A::Sound);
    b.perform(A::Close);
    assert!(!b.sounds);
    b.perform(A::Import);
    b.perform(A::Browse);
    b.perform(A::Stock(0));
    assert_eq!(b.panel, Panel::Details);
    assert_eq!(b.form[0], "CineStill 400D");
}
#[test]
fn reduced_motion_and_muting() {
    let _p = Pool::new();
    let mut b = browser();
    b.reduce = true;
    b.sounds = false;
    b.perform(A::Open);
    assert_eq!(b.opened, 1.);
    b.perform(A::Next);
    advance(&mut b, 12.);
    assert_eq!(b.track().pos, 1.);
    b.perform(A::Back);
    advance(&mut b, 12.);
    assert!(b.strip.is_none());
    assert!(!b
        .effects
        .iter()
        .any(|v| matches!(v, Effect::Wind(..) | Effect::Tick)));
}
#[test]
fn art_and_sample_assets() {
    let _p = Pool::new();
    assert_eq!(art::stocks().len(), 31);
    for name in art::stocks().into_iter().chain(["Custom Δ 800"]) {
        let image = art::canister(name, 1);
        assert_eq!(image.bytes.len(), 240 * 375 * 4);
        assert_eq!(image.bytes[3], 0);
        assert_eq!(image.bytes[(200 * 240 + 110) * 4 + 3], 255)
    }
    let b = browser();
    assert_eq!(b.all.iter().map(|r| r.photos.len()).sum::<usize>(), 60);
    for roll in &b.all {
        for p in &roll.photos {
            assert!(p.preview.is_file());
            assert!(p.full.is_file())
        }
    }
}
#[test]
fn hit_targets_and_layout() {
    let _p = Pool::new();
    let mut b = browser();
    let mut s = Scene::new(None, true);
    for (w, h) in [(820., 600.), (1190., 772.), (1700., 1080.)] {
        s.begin(w, h);
        b.paint(&mut s);
        s.end();
        assert_eq!(
            b.hit(w * 0.5 - b.layout.roll * 0.11, h * 0.42),
            A::Select(3)
        );
        for a in [
            A::Import,
            A::Theme,
            A::Filter,
            A::Next,
            A::Prev,
            A::Favorites,
            A::Help,
            A::Grid,
        ] {
            let r = b.hits.iter().find(|p| p.1 == a).unwrap().0;
            let (x, y) = r.center();
            assert_eq!(b.hit(x, y), a)
        }
        b.perform(A::Import);
        s.begin(w, h);
        b.paint(&mut s);
        s.end();
        assert_eq!(b.inputs.len(), 8);
        for field in &b.inputs {
            assert!(
                field.r.x >= 0.
                    && field.r.y >= 0.
                    && field.r.x + field.r.w <= w
                    && field.r.y + field.r.h <= h
            )
        }
        b.perform(A::Close);
    }
}
#[test]
fn objc_selectors_present() {
    let _p = Pool::new();
    for (name,methods) in [
 ("MTKView","initWithFrame:device: setAutoResizeDrawable: setPreferredFramesPerSecond: setPaused: setEnableSetNeedsDisplay: currentRenderPassDescriptor currentDrawable"),
 ("NSWindow","setCollectionBehavior: setFrameAutosaveName: setContentMinSize:"),
 ("NSMenu","setAutoenablesItems: addItemWithTitle:action:keyEquivalent:"),
 ("NSMenuItem","isEnabled setEnabled:"),
 ("NSTextField","setBezeled: setDrawsBackground: setAccessibilityLabel: setPlaceholderString:"),
 ("NSTextView","setTextContainerInset: setAccessibilityLabel:"),
 ("NSPopUpButton","setBordered: setAccessibilityLabel:"),
 ("NSWorkspace","accessibilityDisplayShouldReduceMotion"),
 ("NSScreen","maximumFramesPerSecond"),
 ("AVAudioPlayer","setEnableRate: setRate: initWithContentsOfURL:error:"),
 ("NSFileManager","URLsForDirectory:inDomains:"),

 ("NSOpenPanel","setAllowedFileTypes: setAllowsMultipleSelection:"),
 ]{
 let class=cls(name);assert!(!class.is_null(),"Missing {name}");
 for method in methods.split_whitespace(){assert!(m!(class,"instancesRespondToSelector:",sel(method)=>Id;bool),"{name} {method}")}
 }
    // Metal's descriptors are class clusters. Ask the concrete instance.
    let desc = Owned::new("MTLRenderPipelineDescriptor");
    let color = m!(m!(desc.0,"colorAttachments"),"objectAtIndexedSubscript:",0=>usize);
    assert!(!color.is_null());
    set!(color,"setPixelFormat:",80=>usize);
    assert_eq!(m!(color,"pixelFormat";usize), 80);
    assert_eq!(std::mem::size_of::<crate::metal::Instance>(), 64);
}

#[test]
fn large_catalogue_is_virtualized() {
    let _p = Pool::new();
    let mut b = browser();
    let template = b.all[3].clone();
    b.all = (0..10_000)
        .map(|i| {
            let mut r = template.clone();
            r.id = format!("local-{i}");
            r.photos.truncate(1);
            r
        })
        .collect();
    b.refresh("local-5000");
    assert_eq!(b.shelf.index, 5000);
    let mut s = Scene::new(None, true);
    s.begin(1190., 772.);
    b.paint(&mut s);
    s.end();
    let rolls = b
        .hits
        .iter()
        .filter(|v| matches!(v.1, A::Select(_)))
        .count();
    assert!((3..=7).contains(&rolls));
    assert_eq!(
        b.hits.iter().filter(|v| matches!(v.1, A::Tick(_))).count(),
        15
    );
    b.perform(A::Grid);
    s.begin(1190., 772.);
    b.paint(&mut s);
    s.end();
    assert!(b.hits.iter().filter(|v| matches!(v.1, A::Card(_))).count() < 20);
    b.wheel(0., 1e8, true);
    s.begin(1190., 772.);
    b.paint(&mut s);
    s.end();
    assert!(b.hits.iter().any(|v| v.1 == A::Card(9999)));
}
#[test]
fn background_loading_reaches_idle() {
    let _p = Pool::new();
    let mut b = browser();
    let mut scene = Scene::new(None, false);
    for stage in 0..3 {
        if stage > 0 {
            b.perform(A::Open);
            advance(&mut b, 1100.);
        }
        let start = std::time::Instant::now();
        loop {
            scene.begin(1190., 772.);
            b.paint(&mut scene);
            if !scene.end() {
                break;
            }
            assert!(start.elapsed().as_secs() < 10);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(scene.warning.is_none());
        let picture = scene.snapshot().unwrap();
        assert_eq!(picture.bytes.len(), 1190 * 772 * 4);
    }
}

#[test]
fn opening_is_prefetched_before_the_leader_moves() {
    let _p = Pool::new();
    let mut b = browser();
    let mut s = Scene::new(None, true);
    s.begin(1190., 772.);
    b.paint(&mut s);
    s.end();
    for p in &b.current().photos[..3] {
        assert!(s.ratio(&p.preview, 1024).is_some());
    }
    assert!(s.ratio(&b.current().photos[10].preview, 1024).is_none());
    b.perform(A::Next);
    b.perform(A::Open);
    assert_eq!(b.opened, 0.);
    s.begin(1190., 772.);
    b.paint(&mut s);
    s.end();
    for p in &b.current().photos[..3] {
        assert!(s.ratio(&p.preview, 1024).is_some());
    }
}

#[test]
fn side_frame_enlarges_from_its_place_on_the_strip() {
    let _pool = Pool::new();
    let mut b = browser();
    b.perform(A::Open);
    advance(&mut b, 1000.);
    b.perform(A::Frame(1));
    let z = b.viewer.unwrap();
    assert_eq!(z.origin_x, b.layout.pitch);
    assert_eq!(z.progress(b.now), 0.);
    assert_eq!(b.track().pos, 1.);
    advance(&mut b, 320.);
    assert_eq!(z.progress(b.now), 1.);
    b.perform(A::Back);
    b.perform(A::Frame(0));
    assert_eq!(b.viewer.unwrap().origin_x, -b.layout.pitch);
    b.perform(A::Next);
    assert_eq!(b.viewer.unwrap().progress(b.now), 1.);
}

#[test]
fn hover_reverses_without_a_jump_and_respects_reduced_motion() {
    let _pool = Pool::new();
    let mut b = browser();
    let card = A::Card(2);
    b.perform(A::Grid);
    advance(&mut b, 300.);
    b.set_hover(card);
    assert_eq!(b.hover_weight(card), 0.);
    advance(&mut b, 125.);
    let lift = b.hover_weight(card);
    assert!((lift - 0.8024).abs() < 0.001);
    b.set_hover(A::Card(1));
    assert_eq!(b.hover_weight(card), lift);
    advance(&mut b, 255.);
    assert_eq!(b.hover_weight(card), 0.);
    assert_eq!(b.hover_weight(A::Card(1)), 1.);
    assert!(!b.advance(b.now + 1.));
    b.reduce = true;
    b.set_hover(card);
    assert_eq!(b.hover_weight(card), 1.);
    assert_eq!(b.hover_weight(A::Card(1)), 0.);
}

#[test]
fn contact_sheet_decodes_only_visible_retina_thumbnails() {
    let _pool = Pool::new();
    let mut b = browser();
    for r in &b.all {
        for i in 0..r.photos.len() {
            b.stars.insert((r.id.clone(), i));
        }
    }
    b.stars.insert(("missing".into(), 0));
    b.stars.insert(("sample-0".into(), usize::MAX));
    b.perform(A::Favorites);
    assert_eq!(b.cells.len(), 60);
    assert!(b.cells.is_sorted());
    let mut s = Scene::new(None, true);
    s.begin(1190., 772.);
    b.paint(&mut s);
    s.end();
    let visible = b.hits.iter().filter(|h| matches!(h.1, A::Cell(..))).count();
    let max = crate::render::SHEET_PIXELS;
    let bytes = s.image_bytes(max);
    assert!(visible > 0 && visible < 60);
    assert!(bytes > 0 && bytes <= visible * max * max * 4);
    assert_eq!(s.image_bytes(1024), 0);
    println!(
        "{visible} visible cells, {bytes} bytes of sheet thumbnails, {} KiB upper bound",
        visible * max * max * 4 / 1024
    );
    b.wheel(0., 100_000., true);
    s.begin(1190., 772.);
    b.paint(&mut s);
    s.end();
    let &(last, i) = b.cells.last().unwrap();
    assert!(b.hits.iter().any(|h| h.1 == A::Cell(last, i)));
    b.perform(A::Close);
    b.perform(A::Filter);
    b.form[0] = "nikon 200".into();
    b.perform(A::Apply);
    b.perform(A::Favorites);
    assert_eq!(b.cells.len(), b.current().photos.len());
    assert!(b.cells.iter().all(|&(vi, _)| vi == 0));
}

#[test]
fn contact_sheet_click_returns_to_the_same_selected_portrait() {
    let _pool = Pool::new();
    let mut b = browser();
    b.perform(A::Open);
    advance(&mut b, 1100.);
    b.perform(A::Sheet);
    let mut scene = Scene::new(None, true);
    scene.begin(1190., 772.);
    b.paint(&mut scene);
    scene.end();
    // Center of the portrait in the fourth column, in AppKit points.
    let (x, y) = (688., 199.5);
    assert_eq!(b.hit(x, y), A::Cell(3, 3));
    b.down(x, y);
    b.up(x, y);
    advance(&mut b, 340.);
    scene.begin(1190., 772.);
    b.paint(&mut scene);
    scene.end();
    assert!(b.viewer.is_some());
    assert_eq!(b.track().index, 3);
    let portrait = &b.current().photos[3].preview;
    assert!(scene.ratio(portrait, 1024).unwrap() < 1.);
    b.key(53, "", false);
    assert_eq!(b.panel, Panel::Sheet);
    assert_eq!(b.track().index, 3);
    b.key(53, "", false);
    assert!(b.viewer.is_none());
    assert_eq!(b.track().index, 3);
}
fn render(b: &mut Browser, scene: &mut Scene, w: f64, h: f64) {
    scene.begin(w, h);
    b.paint(scene);
    scene.end();
    assert!(scene.warning.is_none());
}
fn click(b: &mut Browser, action: A) {
    let (x, y) = b
        .hits
        .iter()
        .rev()
        .find(|(_, a)| *a == action)
        .expect("missing action")
        .0
        .center();
    assert_eq!(b.hit(x, y), action);
    b.down(x, y);
    b.up(x, y);
}

#[test]
fn first_launch_and_old_sample_preferences_are_empty() {
    let _pool = Pool::new();
    let mut s = Scene::new(None, true);
    for prefs in [
        HashMap::new(),
        HashMap::from([
            ("latest".into(), "sample-3".into()),
            ("demo".into(), "1".into()),
        ]),
    ] {
        let mut b = Browser::new(
            vec![],
            prefs,
            HashSet::from([("sample-3".into(), 1)]),
            false,
        );
        assert!(b.visible.is_empty());
        for a in [
            A::Open,
            A::Delete,
            A::ConfirmDelete,
            A::DeleteCard(0),
            A::Edit,
            A::Card(0),
        ] {
            b.perform(a);
        }
        assert!(b.effects.is_empty());
        assert_eq!(b.panel, Panel::None);
        b.perform(A::Favorites);
        assert!(b.cells.is_empty());
        b.perform(A::Close);
        for (w, h) in [(820., 600.), (1190., 772.)] {
            render(&mut b, &mut s, w, h);
            assert!(!b.can_delete());
            assert!(b.hits.iter().all(|(_, a)| !matches!(
                a,
                A::Delete | A::DeleteCard(_) | A::Select(_) | A::Card(_)
            )));
            assert_eq!(s.image_bytes(1024), 0);
            assert_eq!(b.hit(w / 2., h / 2. + 94.), A::Import);
            click(&mut b, A::Import);
            render(&mut b, &mut s, w, h);
            assert_eq!(b.inputs.len(), 8);
            b.perform(A::Delete);
            assert_eq!(b.panel, Panel::Details);
            b.perform(A::Close);
            b.perform(A::Theme);
        }
    }
}

#[test]
fn delete_requires_explicit_confirmation_and_cancel_preserves_edits() {
    let _pool = Pool::new();
    let mut s = Scene::new(None, true);
    for (w, h) in [(820., 600.), (1190., 772.), (1700., 1080.)] {
        let mut b = browser();
        let id = b.id();
        for open in [false, true] {
            if open {
                b.perform(A::Open);
                advance(&mut b, 1100.);
            }
            render(&mut b, &mut s, w, h);
            click(&mut b, A::Delete);
            assert_eq!(
                b.panel,
                Panel::Delete {
                    index: 3,
                    from_details: false
                }
            );
            render(&mut b, &mut s, w, h);
            assert!(b.inputs.is_empty());
            assert_eq!(b.hit(w * 0.5 + 106., h * 0.5 + 94.), A::ConfirmDelete);
            b.perform(A::Delete);
            b.key(36, "", false);
            b.key(124, "", false);
            assert_eq!(b.id(), id);
            assert!(!b.effects.iter().any(|e| matches!(e, Effect::Delete(_))));
            click(&mut b, A::Close);
            assert_eq!(b.panel, Panel::None);
            assert_eq!(b.strip.is_some(), open);
            assert!(!b.effects.iter().any(|e| matches!(e, Effect::Delete(_))));
        }
        b.perform(A::Edit);
        b.form[1] = "A draft".into();
        render(&mut b, &mut s, w, h);
        click(&mut b, A::Delete);
        assert_eq!(
            b.panel,
            Panel::Delete {
                index: 3,
                from_details: true
            }
        );
        b.key(53, "", false);
        assert_eq!(b.panel, Panel::Details);
        assert_eq!(b.form[1], "A draft");
        b.perform(A::Close);
        b.perform(A::Open);
        assert!(b.viewer.is_some());
        b.perform(A::Delete);
        assert_eq!(b.panel, Panel::None);
        b.perform(A::Back);
        b.perform(A::Back);
        b.perform(A::Delete);
        assert!(b.rewinding());
        assert_eq!(b.panel, Panel::None);
    }
}

#[test]
fn deleting_a_grid_card_targets_that_roll_only() {
    let _pool = Pool::new();
    let mut s = Scene::new(None, true);
    let mut b = browser();
    b.perform(A::Grid);
    b.perform(A::Delete);
    assert_eq!(b.panel, Panel::None);
    let before = b.id();
    render(&mut b, &mut s, 820., 600.);
    click(&mut b, A::DeleteCard(1));
    render(&mut b, &mut s, 820., 600.);
    assert_eq!(b.id(), before);
    assert_eq!(
        b.panel,
        Panel::Delete {
            index: 1,
            from_details: false
        }
    );
    click(&mut b, A::ConfirmDelete);
    assert!(matches!(b.effects.as_slice(), [Effect::Delete(id)] if id=="sample-1"));
    assert!(b.strip.is_none());
}
#[test]
fn deleted_roll_textures_leave_the_cache_without_dropping_other_rolls() {
    let _pool = Pool::new();
    let mut s = Scene::new(None, true);
    let source = resources().join("photos/0-0.jpg");
    let other = resources().join("photos/1-0.jpg");
    s.begin(1190., 772.);
    s.prepare_preview(&source);
    s.prepare_preview(&other);
    s.end();
    assert!(s.ratio(&source, 1024).is_some() && s.ratio(&other, 1024).is_some());
    s.forget_roll(&source);
    assert!(s.ratio(&source, 1024).is_none());
    assert!(s.ratio(&other, 1024).is_some());

    // A read that finishes after a move should not cover the success message.
    let mut loading = Scene::new(None, false);
    let absent = resources().join("moved-roll");
    loading.begin(820., 600.);
    loading.prepare_preview(&absent.join("001-preview.jpg"));
    assert!(loading.end());
    loading.forget_roll(&absent);
    loading.begin(820., 600.);
    assert!(!loading.end());
    assert!(loading.warning.is_none());
}
