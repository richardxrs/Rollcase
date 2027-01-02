//! All AppKit calls run on the main thread. I/O workers only return owned
//! data to the render loop. Playback and rendering stop when idle.
use crate::{
    archive::{self, Archive, Staged},
    audio::Audio,
    browser::{Action as A, Browser, Effect, Panel},
    controls::{self, Controls},
    mac::*,
    metal::Metal,
    panels,
    render::Scene,
};
use std::{cell::RefCell, path::PathBuf, sync::mpsc, time::Instant};
enum Job {
    Progress(usize, usize),
    Imported(Result<Box<Staged>, String>),
    Exported(Result<(), String>),
}
struct App {
    window: Owned,
    view: Owned,
    delegate: Owned,
    archive: Archive,
    b: Browser,
    scene: Scene,
    controls: Controls,
    audio: Option<Audio>,
    start: Instant,
    job: Option<mpsc::Receiver<Job>>,
    dark: Option<bool>,
    delete_item: Id,
}
thread_local! {static APP:RefCell<Option<App>>=const{RefCell::new(None)};}
fn access(f: impl FnOnce(&mut App)) {
    APP.with(|slot| {
        // Modal system panels may run a nested AppKit loop. Do not process an
        // additional input/draw until the previous main-thread transaction ends.
        if let Ok(mut guard) = slot.try_borrow_mut() {
            if let Some(app) = guard.as_mut() {
                f(app)
            }
        }
    })
}
fn input(f: impl FnOnce(&mut Browser)) {
    access(|app| {
        app.controls.read(&mut app.b);
        app.b.now = app.start.elapsed().as_secs_f64() * 1000.;
        f(&mut app.b);
        app.effects();
        app.wake()
    })
}
impl App {
    fn new() -> Result<Self, String> {
        let metal = Metal::new()?;
        let archive = Archive::preview()?;
        let reduce = m!(m!(cls("NSWorkspace"),"sharedWorkspace"),"accessibilityDisplayShouldReduceMotion";bool);
        let b = Browser::from_archive(&archive, reduce)?;
        let (view_class, delegate_class) = classes();
        let delegate = Owned(m!(delegate_class, "new"));
        let screen = m!(cls("NSScreen"), "mainScreen");
        if screen.is_null() {
            return Err("No graphical session available.".into());
        }
        let available = m!(screen,"visibleFrame";Rect);
        let frame = rect(
            0.,
            0.,
            1190f64.min(available.w),
            772f64.min(available.h - 38.),
        );
        let view = Owned(
            m!(m!(view_class,"alloc"),"initWithFrame:device:",frame=>Rect,metal.device.0=>Id),
        );
        if view.0.is_null() {
            return Err("Could not initialize the Metal view.".into());
        }
        set!(view.0,"setPaused:",true=>bool);
        set!(view.0,"setEnableSetNeedsDisplay:",false=>bool);
        set!(view.0,"setColorPixelFormat:",80=>usize);
        set!(view.0,"setAutoResizeDrawable:",true=>bool);
        set!(view.0,"setPreferredFramesPerSecond:",m!(screen,"maximumFramesPerSecond";isize).clamp(60,120)=>isize);
        set!(view.0,"setDelegate:",delegate.0=>Id);
        set!(view.0,"registerForDraggedTypes:",array(&[ns("public.file-url")])=>Id);
        let tracking = Owned(
            m!(m!(cls("NSTrackingArea"),"alloc"),"initWithRect:options:owner:userInfo:",Rect::default()=>Rect,0x223=>usize,view.0=>Id,NIL=>Id),
        );
        set!(view.0,"addTrackingArea:",tracking.0=>Id);
        let window = Owned(
            m!(m!(cls("NSWindow"),"alloc"),"initWithContentRect:styleMask:backing:defer:",frame=>Rect,15=>usize,2=>usize,false=>bool),
        );
        set!(window.0,"setReleasedWhenClosed:",false=>bool);
        set!(window.0,"setContentMinSize:",Size{w:820.,h:600.}=>Size);
        set!(window.0,"setTitle:",ns("Rollcase Metal Preview")=>Id);
        set!(window.0,"setContentView:",view.0=>Id);
        set!(window.0,"setDelegate:",delegate.0=>Id);
        set!(window.0,"setCollectionBehavior:",128=>usize);
        set!(window.0,"setAcceptsMouseMovedEvents:",true=>bool);
        set!(window.0, "center");
        m!(window.0,"setFrameAutosaveName:",ns("RollcaseMetalWindow")=>Id;bool);
        Ok(Self {
            window,
            view,
            delegate,
            archive,
            b,
            scene: Scene::new(Some(metal), false),
            controls: Controls::default(),
            audio: None,
            start: Instant::now(),
            job: None,
            dark: None,
            delete_item: NIL,
        })
    }
    fn appearance(&mut self) {
        if self.dark != Some(self.b.dark) {
            self.dark = Some(self.b.dark);
            let name = if self.b.dark {
                "NSAppearanceNameDarkAqua"
            } else {
                "NSAppearanceNameAqua"
            };
            set!(self.window.0,"setAppearance:",m!(cls("NSAppearance"),"appearanceNamed:",ns(name)=>Id)=>Id)
        }
    }
    fn wake(&self) {
        if m!(self.view.0,"isPaused";bool) {
            set!(self.view.0,"setPaused:",false=>bool)
        }
    }
    fn effect(&mut self, e: Effect) -> Result<(), String> {
        match e {
            Effect::Pref(k, v) => {
                if k == "sound" && v == "0" {
                    if let Some(a) = &mut self.audio {
                        a.stop()
                    }
                }
                self.archive.pref(k, &v)?
            }
            Effect::Favorite(id, i, on) => {
                self.archive.star(&id, i, on)?;
                if on {
                    self.b.stars.insert((id, i));
                } else {
                    self.b.stars.remove(&(id, i));
                }
            }
            Effect::Tick => self.audio.get_or_insert_with(Audio::new).tick(self.b.now),
            Effect::Wind(reverse, duration) => self
                .audio
                .get_or_insert_with(Audio::new)
                .wind(self.b.now, reverse, duration),
            Effect::Folder => {
                m!(m!(cls("NSWorkspace"),"sharedWorkspace"),"openURL:",file(&self.archive.root)=>Id;bool);
            }
            Effect::RemovedFolder => {
                let folder = self.archive.root.join("Recently Removed");
                m!(m!(cls("NSWorkspace"),"sharedWorkspace"),"openURL:",file(&folder)=>Id;bool);
            }
            Effect::Choose => {
                let mut files = controls::choose_files();
                if !files.is_empty() {
                    archive::sort(&mut files);
                    self.b.files = files
                }
            }
            Effect::Save => {
                let fields = self.b.form.clone().map(|s| s.trim().to_string());
                if self.b.editing {
                    let mut r = self.b.current().clone();
                    r.data = fields;
                    self.archive.edit(&r)?;
                    self.b.changed(r, true)
                } else {
                    let files = self.b.files.clone();
                    let count = files.len();
                    let root = self.archive.root.clone();
                    let (tx, rx) = mpsc::channel();
                    self.job = Some(rx);
                    self.b.busy = Some("Preparing scans…".into());
                    std::thread::spawn(move || {
                        let result = archive::stage(&root, fields, files, |i| {
                            let _ = tx.send(Job::Progress(i, count));
                        });
                        let _ = tx.send(Job::Imported(result.map(Box::new)));
                    });
                }
            }
            Effect::Delete(id) => {
                self.b.delete_roll(&id, &self.archive)?;
                self.scene
                    .forget_roll(&self.archive.root.join("Rolls").join(&id));
            }
            Effect::Export => {
                if let Some(path) = controls::save_panel() {
                    let roll = self.b.current().clone();
                    let stars = self.b.stars.clone();
                    let (tx, rx) = mpsc::channel();
                    self.job = Some(rx);
                    self.b.busy = Some("Preparing…".into());
                    std::thread::spawn(move || {
                        let _ = tx.send(Job::Exported(panels::export(&roll, &stars, &path)));
                    });
                }
            }
        }
        Ok(())
    }
    fn effects(&mut self) {
        for e in std::mem::take(&mut self.b.effects) {
            if let Err(err) = self.effect(e) {
                self.b.note(err)
            }
        }
        self.appearance();
        self.update_delete_menu();
    }
    fn update_delete_menu(&self) {
        // Leave Command-Delete to the text editor while a field is active.
        let enabled = self.b.panel == Panel::None && self.b.can_delete();
        if m!(self.delete_item,"isEnabled";bool) != enabled {
            set!(self.delete_item,"setEnabled:", enabled=>bool);
        }
    }
    fn jobs(&mut self) {
        while let Some(rx) = &self.job {
            let msg = match rx.try_recv() {
                Ok(m) => m,
                Err(mpsc::TryRecvError::Empty) => return,
                Err(_) => {
                    self.job = None;
                    self.b.busy = None;
                    self.b.note("The file operation stopped.");
                    return;
                }
            };
            if let Job::Progress(n, total) = msg {
                self.b.busy = Some(format!("Saving scan {n} of {total}…"));
                continue;
            }
            self.job = None;
            self.b.busy = None;
            match msg {
                Job::Imported(result) => match result.and_then(|s| self.archive.commit(*s)) {
                    Ok(r) => self.b.changed(r, false),
                    Err(e) => self.b.note(e),
                },
                Job::Exported(Err(e)) => self.b.note(e),
                Job::Exported(Ok(())) => self.b.note("Contact sheet saved."),
                _ => {}
            }
        }
    }
    fn draw(&mut self) {
        let _pool = Pool::new();
        let t = self.start.elapsed().as_secs_f64() * 1000.;
        self.jobs();
        let moving = self.b.advance(t);
        self.effects();
        let sound = self.audio.as_mut().is_some_and(|a| a.advance(t));
        let bounds = m!(self.view.0,"bounds";Rect);
        if bounds.w < 1. || bounds.h < 1. {
            return;
        }
        self.scene.begin(bounds.w, bounds.h);
        if let Some(e) = self.scene.warning.take() {
            self.b.note(e)
        }
        self.b.paint(&mut self.scene);
        self.controls.update(&self.b, self.view.0, self.delegate.0);
        let loading = self.scene.end();
        self.scene.present(self.view.0);
        if !moving
            && !self.b.animating_hover()
            && !loading
            && !sound
            && self.job.is_none()
            && self.b.toast.is_none()
        {
            set!(self.view.0,"setPaused:",true=>bool)
        }
    }
}
extern "C" fn draw(_: Id, _: Id, _view: Id) {
    access(App::draw)
}
extern "C" fn resize(_: Id, _: Id, _view: Id, _size: Size) {
    access(|a| a.wake())
}
extern "C" fn yes(_: Id, _: Id) -> bool {
    true
}
extern "C" fn reopen(_: Id, _: Id, _app: Id, _visible: bool) -> bool {
    access(|a| {
        set!(a.window.0,"makeKeyAndOrderFront:",NIL=>Id);
        a.wake()
    });
    true
}
extern "C" fn key(_: Id, _: Id, e: Id) {
    let code = m!(e,"keyCode";u16);
    let chars = string(m!(e, "charactersIgnoringModifiers"));
    let repeat = m!(e,"isARepeat";bool);
    let modifiers = m!(e,"modifierFlags";usize);
    input(|b| route_key(b, code, &chars, repeat, modifiers));
}
fn route_key(b: &mut Browser, code: u16, chars: &str, repeat: bool, modifiers: usize) {
    let command = 1 << 20;
    let shortcuts = modifiers & ((1 << 18) | (1 << 19) | command);
    if shortcuts == 0 {
        b.key(code, chars, repeat);
    } else if shortcuts == command && code == 51 && !repeat && b.panel == Panel::None {
        // Some input sources send the hardware Delete key to the Metal view.
        b.perform(A::Delete);
    }
}
extern "C" fn key_in_field(_: Id, _: Id, _control: Id, _text: Id, cmd: Id) -> bool {
    if cmd == sel("cancelOperation:") {
        input(|b| b.perform(A::Close));
        return true;
    }
    if cmd == sel("insertNewline:") {
        input(|b| {
            if b.panel == Panel::Filters {
                b.perform(A::Apply)
            }
        });
        return true;
    }
    false
}
extern "C" fn key_notes(_: Id, _: Id, _text: Id, cmd: Id) -> bool {
    if cmd == sel("cancelOperation:") {
        input(|b| b.perform(A::Close));
        return true;
    }
    false
}
extern "C" fn update(_: Id, _: Id, _notification: Id) {
    input(|_| {})
}
extern "C" fn wheel(_: Id, _: Id, e: Id) {
    let precise = m!(e,"hasPreciseScrollingDeltas";bool);
    let dx = -m!(e,"scrollingDeltaX";f64);
    let dy = -m!(e,"scrollingDeltaY";f64);
    input(|b| b.wheel(dx, dy, precise))
}
extern "C" fn pointer(view: Id, selector: Id, e: Id) {
    let loc = m!(view,"convertPoint:fromView:",m!(e,"locationInWindow";Point)=>Point,NIL=>Id;Point);
    let (x, y) = (loc.x, m!(view,"bounds";Rect).h - loc.y);
    if selector == sel("mouseMoved:")
        || selector == sel("mouseExited:")
        || selector == sel("mouseEntered:")
    {
        access(|a| {
            a.b.pointer = (x, y);
            let target = a.b.hit(x, y);
            if a.b.hover != target {
                a.b.now = a.start.elapsed().as_secs_f64() * 1000.;
                a.b.set_hover(target);
                let cur = if target == A::None {
                    m!(cls("NSCursor"), "arrowCursor")
                } else {
                    m!(cls("NSCursor"), "pointingHandCursor")
                };
                set!(cur, "set");
                a.wake()
            }
        });
        return;
    }
    input(|b| {
        if selector == sel("mouseDown:") {
            b.down(x, y)
        } else if selector == sel("mouseDragged:") {
            b.dragging(x, y)
        } else {
            b.up(x, y)
        }
    })
}
extern "C" fn drag_enter(_: Id, _: Id, _sender: Id) -> usize {
    let mut ok = 0;
    access(|a| {
        if a.b.busy.is_none() && a.b.panel == Panel::Details && !a.b.editing {
            ok = 1
        }
    });
    ok
}
extern "C" fn drop_files(_: Id, _: Id, sender: Id) -> bool {
    if drag_enter(NIL, NIL, sender) == 0 {
        return false;
    }
    let urls = m!(m!(sender,"draggingPasteboard"),"readObjectsForClasses:options:",array(&[cls("NSURL")])=>Id,dict()=>Id);
    let mut files: Vec<PathBuf> = (0..count(urls))
        .map(|i| item(urls, i))
        .filter(|&u| m!(u,"isFileURL";bool))
        .map(url_path)
        .collect();
    if files.is_empty() {
        return false;
    }
    archive::sort(&mut files);
    input(|b| b.files = files);
    true
}
extern "C" fn menu_action(_: Id, _: Id, sender: Id) {
    let tag = m!(sender,"tag";isize);
    if tag == 1 || tag == 9 {
        access(|app| {
            let _ = app.effect(if tag == 1 {
                Effect::Folder
            } else {
                Effect::RemovedFolder
            });
        });
        return;
    }
    let a = match tag {
        2 => A::Help,
        3 => A::Import,
        4 => A::Theme,
        5 => A::Filter,
        6 => A::Sheet,
        7 => A::Favorites,
        8 => A::Delete,
        _ => return,
    };
    input(|b| {
        if b.panel == Panel::None {
            b.perform(a)
        }
    })
}
fn classes() -> (Id, Id) {
    // NSView input and MTKViewDelegate callbacks all execute on the main run loop.
    unsafe {
        let view = objc_allocateClassPair(cls("MTKView"), c"RollcaseMetalView".as_ptr(), 0);
        let delegate =
            objc_allocateClassPair(cls("NSObject"), c"RollcaseMetalController".as_ptr(), 0);
        assert!(!view.is_null() && !delegate.is_null());
        let add = |class: Id, name: &str, func: *const (), signature: &str| {
            let types = std::ffi::CString::new(signature).unwrap();
            assert!(
                class_addMethod(class, sel(name), func, types.as_ptr()),
                "Cannot register {name}"
            )
        };
        add(view, "acceptsFirstResponder", yes as _, "B@:");
        add(view, "keyDown:", key as _, "v@:@");
        add(view, "scrollWheel:", wheel as _, "v@:@");
        for s in [
            "mouseMoved:",
            "mouseDragged:",
            "mouseDown:",
            "mouseUp:",
            "mouseEntered:",
            "mouseExited:",
        ] {
            add(view, s, pointer as _, "v@:@")
        }
        add(view, "draggingEntered:", drag_enter as _, "Q@:@");
        add(view, "performDragOperation:", drop_files as _, "B@:@");
        add(delegate, "drawInMTKView:", draw as _, "v@:@");
        add(
            delegate,
            "mtkView:drawableSizeWillChange:",
            resize as _,
            "v@:@{CGSize=dd}",
        );
        add(delegate, "windowDidResize:", update as _, "v@:@");
        add(delegate, "windowDidBecomeKey:", update as _, "v@:@");
        add(
            delegate,
            "applicationShouldHandleReopen:hasVisibleWindows:",
            reopen as _,
            "B@:@B",
        );
        add(delegate, "fieldUpdated:", update as _, "v@:@");
        add(delegate, "controlTextDidChange:", update as _, "v@:@");
        add(delegate, "textDidChange:", update as _, "v@:@");
        add(
            delegate,
            "control:textView:doCommandBySelector:",
            key_in_field as _,
            "B@:@@:",
        );
        add(
            delegate,
            "textView:doCommandBySelector:",
            key_notes as _,
            "B@:@:",
        );
        add(delegate, "rollcaseMenu:", menu_action as _, "v@:@");
        for (class, name) in [
            (view, c"NSDraggingDestination"),
            (delegate, c"NSApplicationDelegate"),
            (delegate, c"NSWindowDelegate"),
            (delegate, c"MTKViewDelegate"),
            (delegate, c"NSTextFieldDelegate"),
            (delegate, c"NSTextViewDelegate"),
        ] {
            let proto = objc_getProtocol(name.as_ptr());
            if !proto.is_null() {
                class_addProtocol(class, proto);
            }
        }
        objc_registerClassPair(view);
        objc_registerClassPair(delegate);
        (view, delegate)
    }
}
fn menus(app: Id, delegate: Id) -> Id {
    let bar = Owned::new("NSMenu");
    let menu = |name: &str| {
        let m = m!(
            m!(m!(cls("NSMenu"),"alloc"),"initWithTitle:",ns(name)=>Id),
            "autorelease"
        );
        let entry = Owned::new("NSMenuItem");
        set!(entry.0,"setSubmenu:",m=>Id);
        set!(bar.0,"addItem:",entry.0=>Id);
        set!(m,"setAutoenablesItems:",false=>bool);
        m
    };
    let add = |m: Id, title: &str, key: &str, action: &str, tag: isize| {
        let item = m!(m,"addItemWithTitle:action:keyEquivalent:",ns(title)=>Id,sel(action)=>Id,ns(key)=>Id);
        if tag > 0 {
            set!(item,"setTag:",tag=>isize);
            set!(item,"setTarget:",delegate=>Id)
        }
        item
    };
    let ours = |m: Id, title: &str, key: &str, tag: isize| {
        add(m, title, key, "rollcaseMenu:", tag);
    };
    let sep = |m: Id| set!(m,"addItem:",m!(cls("NSMenuItem"),"separatorItem")=>Id);
    let about = menu("Rollcase Metal Preview");
    add(
        about,
        "About Rollcase Metal Preview",
        "",
        "orderFrontStandardAboutPanel:",
        0,
    );
    sep(about);
    ours(about, "Settings…", ",", 2);
    ours(about, "Show Preview Library in Finder", "", 1);
    sep(about);
    add(about, "Hide Rollcase Metal Preview", "h", "hide:", 0);
    add(about, "Quit Rollcase Metal Preview", "q", "terminate:", 0);
    let file = menu("File");
    ours(file, "Import Roll…", "i", 3);
    let delete = add(file, "Delete Roll…", "\u{8}", "rollcaseMenu:", 8);
    ours(file, "Show Recently Removed in Finder", "", 9);
    sep(file);
    add(file, "Close Window", "w", "performClose:", 0);
    let edit = menu("Edit");
    for (title, key, op) in [
        ("Undo", "z", "undo:"),
        ("Redo", "Z", "redo:"),
        ("Cut", "x", "cut:"),
        ("Copy", "c", "copy:"),
        ("Paste", "v", "paste:"),
        ("Select All", "a", "selectAll:"),
    ] {
        add(edit, title, key, op, 0);
    }
    let view = menu("View");
    ours(view, "Darkroom Mode", "d", 4);
    ours(view, "Filter Rolls…", "f", 5);
    ours(view, "Contact Sheet…", "k", 6);
    ours(view, "Favorite Frames…", "l", 7);
    sep(view);
    let full = add(view, "Enter Full Screen", "f", "toggleFullScreen:", 0);
    set!(full,"setKeyEquivalentModifierMask:",(1<<18)|(1<<20)=>usize);
    let win = menu("Window");
    add(win, "Minimize", "m", "performMiniaturize:", 0);
    add(win, "Zoom", "", "performZoom:", 0);
    set!(app,"setWindowsMenu:",win=>Id);
    set!(app,"setMainMenu:",bar.0=>Id);
    delete
}
pub fn run() -> Result<(), String> {
    let app = m!(cls("NSApplication"), "sharedApplication");
    m!(app,"setActivationPolicy:",0=>isize;bool);
    if m!(cls("NSScreen"), "mainScreen").is_null() {
        return Err("Launch Rollcase Metal Preview in a macOS graphical session.".into());
    }
    let mut main = match App::new() {
        Ok(v) => v,
        Err(err) => {
            let alert = Owned::new("NSAlert");
            set!(alert.0,"setMessageText:",ns("Couldn’t open Rollcase Metal Preview")=>Id);
            set!(alert.0,"setInformativeText:",ns(&err)=>Id);
            m!(alert.0,"runModal";isize);
            return Err(err);
        }
    };
    let (window, view, delegate) = (main.window.0, main.view.0, main.delegate.0);
    main.appearance();
    main.delete_item = menus(app, delegate);
    main.update_delete_menu();
    set!(app,"setDelegate:",delegate=>Id);
    APP.with(|slot| slot.replace(Some(main)));
    set!(window,"makeKeyAndOrderFront:",NIL=>Id);
    m!(window,"makeFirstResponder:",view=>Id;bool);
    set!(app,"activateIgnoringOtherApps:",true=>bool);
    set!(view,"setPaused:",false=>bool);
    set!(app, "run");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn command_delete_opens_confirmation_only_for_a_selected_roll() {
        let _pool = Pool::new();
        let mut b = crate::qa::fixture_browser().unwrap();
        let command = 1 << 20;
        route_key(&mut b, 51, "", false, 0);
        route_key(&mut b, 51, "", true, command);
        assert_eq!(b.panel, Panel::None);
        route_key(&mut b, 51, "", false, command);
        assert!(matches!(b.panel, Panel::Delete { index: 3, .. }));
        route_key(&mut b, 51, "", false, command);
        assert!(b.effects.is_empty());
        route_key(&mut b, 53, "", false, 0);
        b.perform(A::Open);
        b.perform(A::Edit);
        route_key(&mut b, 51, "", false, command);
        assert_eq!(b.panel, Panel::Details);
        b.perform(A::Close);
        route_key(&mut b, 51, "", false, command);
        assert!(matches!(b.panel, Panel::Delete { index: 3, .. }));
    }
    #[test]
    fn cocoa_class_registration() {
        let _p = Pool::new();
        let (view, delegate) = classes();
        for (c, name) in [
            (view, "mouseDragged:"),
            (view, "scrollWheel:"),
            (view, "keyDown:"),
            (delegate, "drawInMTKView:"),
            (delegate, "rollcaseMenu:"),
        ] {
            assert!(m!(c,"instancesRespondToSelector:",sel(name)=>Id;bool));
        }
    }
}
