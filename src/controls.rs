//! AppKit text controls support the system input method, paste and selection.
//! They sit above the corresponding fields while a form is visible.
use crate::{
    browser::{Browser, Input, Panel},
    mac::*,
};
pub struct Field {
    outer: Owned,
    editor: Id,
    index: usize,
    kind: Kind,
}
enum Kind {
    Text,
    Notes,
    Choice,
}
#[derive(Default)]
pub struct Controls {
    fields: Vec<Field>,
    panel: Panel,
}
impl Field {
    fn new(input: &Input, b: &Browser, view: Id, delegate: Id) -> Self {
        let i = input.i;
        let value = &b.form[i];
        let (outer, editor, kind) = if b.panel == Panel::Filters && i > 0 {
            let popup = Owned(
                m!(m!(cls("NSPopUpButton"),"alloc"),"initWithFrame:pullsDown:",input.r=>Rect,false=>bool),
            );
            let p = popup.0;
            let mut options = b
                .all
                .iter()
                .filter(|r| !r.demo || b.show_samples)
                .map(|r| r.data[[0, 0, 2, 4][i]].clone())
                .filter(|v| !v.is_empty())
                .collect::<Vec<_>>();
            options.sort();
            options.dedup();
            set!(p,"setBordered:",false=>bool);
            set!(p,"addItemWithTitle:",ns("All")=>Id);
            for opt in options {
                set!(p,"addItemWithTitle:",ns(&opt)=>Id)
            }
            if !value.is_empty() {
                set!(p,"selectItemWithTitle:",ns(value)=>Id)
            }
            set!(p,"setTarget:",delegate=>Id);
            set!(p,"setAction:",sel("fieldUpdated:")=>Id);
            (popup, p, Kind::Choice)
        } else if input.lines {
            let scroll = Owned(m!(m!(cls("NSScrollView"),"alloc"),"initWithFrame:",input.r=>Rect));
            set!(scroll.0,"setDrawsBackground:",false=>bool);
            set!(scroll.0,"setHasVerticalScroller:",true=>bool);
            let text = Owned(
                m!(m!(cls("NSTextView"),"alloc"),"initWithFrame:",rect(0.,0.,input.r.w-12.,input.r.h-8.)=>Rect),
            );
            let v = text.0;
            set!(v,"setRichText:",false=>bool);
            set!(v,"setDrawsBackground:",false=>bool);
            set!(v,"setVerticallyResizable:",true=>bool);
            set!(v,"setHorizontallyResizable:",false=>bool);
            set!(v,"setAutoresizingMask:",2=>usize);
            set!(m!(v,"textContainer"),"setWidthTracksTextView:",true=>bool);
            set!(v,"setTextContainerInset:",Size{w:1.,h:3.}=>Size);
            set!(v,"setString:",ns(value)=>Id);
            set!(v,"setDelegate:",delegate=>Id);
            set!(scroll.0,"setDocumentView:",v=>Id);
            (scroll, v, Kind::Notes)
        } else {
            let text = Owned(m!(m!(cls("NSTextField"),"alloc"),"initWithFrame:",input.r=>Rect));
            let v = text.0;
            set!(v,"setDrawsBackground:",false=>bool);
            set!(v,"setBezeled:",false=>bool);
            set!(v,"setBordered:",false=>bool);
            set!(v,"setEditable:",true=>bool);
            set!(v,"setSelectable:",true=>bool);
            set!(v,"setFocusRingType:",1=>usize);
            set!(v,"setStringValue:",ns(value)=>Id);
            set!(v,"setPlaceholderString:",ns(input.placeholder)=>Id);
            set!(v,"setDelegate:",delegate=>Id);
            set!(m!(v,"cell"),"setUsesSingleLineMode:",true=>bool);
            (text, v, Kind::Text)
        };
        set!(editor,"setFont:",m!(cls("NSFont"),"systemFontOfSize:",15.=>f64)=>Id);
        if !matches!(kind, Kind::Choice) {
            set!(editor,"setTextColor:",m!(cls("NSColor"),"labelColor")=>Id)
        }
        let title = if b.panel == Panel::Filters {
            ["Search", "Film stock", "Camera", "Location"][i]
        } else {
            crate::archive::FIELDS[i]
        };
        set!(editor,"setAccessibilityLabel:",ns(title)=>Id);
        set!(view,"addSubview:",outer.0=>Id);
        Self {
            outer,
            editor,
            index: i,
            kind,
        }
    }
    fn position(&self, input: &Input, h: f64) {
        let r = input.r;
        let frame = match self.kind {
            Kind::Text => rect(r.x + 9., h - r.y - r.h / 2. - 10., r.w - 18., 20.),
            Kind::Notes => rect(r.x + 5., h - r.y - r.h + 4., r.w - 10., r.h - 8.),
            Kind::Choice => rect(r.x + 6., h - r.y - r.h / 2. - 14., r.w - 12., 28.),
        };
        set!(self.outer.0,"setFrame:",frame=>Rect)
    }
}
impl Controls {
    pub fn read(&self, b: &mut Browser) {
        if self.panel != b.panel {
            return;
        }
        for f in &self.fields {
            let value = match f.kind {
                Kind::Text => string(m!(f.editor, "stringValue")),
                Kind::Notes => string(m!(f.editor, "string")),
                Kind::Choice => {
                    if m!(f.editor,"indexOfSelectedItem";isize) <= 0 {
                        String::new()
                    } else {
                        string(m!(f.editor, "titleOfSelectedItem"))
                    }
                }
            };
            b.form[f.index] = value
        }
    }
    pub fn update(&mut self, b: &Browser, view: Id, delegate: Id) {
        let window = m!(view, "window");
        let rebuild = self.panel != b.panel || self.fields.len() != b.inputs.len();
        if rebuild {
            m!(window,"makeFirstResponder:",view=>Id;bool);
            for f in self.fields.drain(..) {
                set!(f.outer.0, "removeFromSuperview")
            }
            self.panel = b.panel;
            for input in &b.inputs {
                self.fields.push(Field::new(input, b, view, delegate))
            }
            for pair in self.fields.windows(2) {
                set!(pair[0].editor,"setNextKeyView:",pair[1].editor=>Id)
            }
        }
        for (f, input) in self.fields.iter().zip(&b.inputs) {
            f.position(input, b.layout.h)
        }
        if rebuild && !self.fields.is_empty() {
            let focus = if b.panel == Panel::Details && b.editing {
                1
            } else {
                0
            };
            m!(window,"makeFirstResponder:",self.fields[focus].editor=>Id;bool);
        }
    }
}
pub fn choose_files() -> Vec<std::path::PathBuf> {
    let panel = m!(cls("NSOpenPanel"), "openPanel");
    set!(panel,"setAllowsMultipleSelection:",true=>bool);
    set!(panel,"setCanChooseDirectories:",false=>bool);
    set!(panel,"setPrompt:",ns("Select scans")=>Id);
    let types = ["jpg", "jpeg", "png", "webp", "tif", "tiff", "heic", "heif"].map(ns);
    set!(panel,"setAllowedFileTypes:",array(&types)=>Id);
    if m!(panel,"runModal";isize) != 1 {
        return vec![];
    }
    let urls = m!(panel, "URLs");
    (0..count(urls)).map(|i| url_path(item(urls, i))).collect()
}
pub fn save_panel() -> Option<std::path::PathBuf> {
    let panel = m!(cls("NSSavePanel"), "savePanel");
    set!(panel,"setAllowedFileTypes:",array(&[ns("jpg"),ns("jpeg")])=>Id);
    set!(panel,"setNameFieldStringValue:",ns("Contact Sheet.jpg")=>Id);
    (m!(panel,"runModal";isize) == 1).then(|| url_path(m!(panel, "URL")))
}
