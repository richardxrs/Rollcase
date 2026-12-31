//! Small, arm64-only AppKit / Core Foundation bindings. All Cocoa objects are
//! borrowed inside the current autorelease pool unless wrapped in Owned.
use std::{
    ffi::{c_char, c_void, CStr, CString},
    path::{Path, PathBuf},
    ptr::null_mut,
};

pub type Id = *mut c_void;
pub const NIL: Id = null_mut();
#[repr(C)]
#[derive(Default, Clone, Copy, Debug)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}
#[repr(C)]
#[derive(Default, Clone, Copy, Debug)]
pub struct Size {
    pub w: f64,
    pub h: f64,
}
#[repr(C)]
#[derive(Default, Clone, Copy, Debug)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}
pub fn rect(x: f64, y: f64, w: f64, h: f64) -> Rect {
    Rect { x, y, w, h }
}
impl Rect {
    pub fn contains(self, x: f64, y: f64) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }
    pub fn center(self) -> (f64, f64) {
        (self.x + self.w / 2., self.y + self.h / 2.)
    }
    pub fn inset(self, d: f64) -> Self {
        rect(self.x + d, self.y + d, self.w - d * 2., self.h - d * 2.)
    }
    pub fn intersect(self, b: Rect) -> Self {
        let (x, y) = (self.x.max(b.x), self.y.max(b.y));
        rect(
            x,
            y,
            (self.x + self.w).min(b.x + b.w) - x,
            (self.y + self.h).min(b.y + b.h) - y,
        )
    }
    pub fn fit(self, aspect: f64, cover: bool) -> Self {
        let (w, h) = if (self.w / self.h > aspect) == cover {
            (self.w, self.w / aspect)
        } else {
            (self.h * aspect, self.h)
        };
        let (x, y) = self.center();
        rect(x - w / 2., y - h / 2., w, h)
    }
}
#[link(name = "objc")]
extern "C" {
    pub fn objc_msgSend();
    fn objc_getClass(name: *const c_char) -> Id;
    pub fn sel_registerName(name: *const c_char) -> Id;
    pub fn objc_allocateClassPair(superclass: Id, name: *const c_char, extra: usize) -> Id;
    pub fn objc_registerClassPair(c: Id);
    pub fn objc_getProtocol(name: *const c_char) -> Id;
    pub fn class_addProtocol(class: Id, protocol: Id) -> bool;
    pub fn class_addMethod(c: Id, s: Id, imp: *const (), enc: *const c_char) -> bool;
    fn objc_autoreleasePoolPush() -> Id;
    fn objc_autoreleasePoolPop(pool: Id);
}
#[link(name = "AppKit", kind = "framework")]
extern "C" {}
#[link(name = "Foundation", kind = "framework")]
extern "C" {}
#[link(name = "AVFoundation", kind = "framework")]
extern "C" {}
#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    pub fn CFRelease(obj: Id);
}
pub struct Pool(Id);
impl Pool {
    pub fn new() -> Self {
        Self(unsafe { objc_autoreleasePoolPush() })
    }
}
impl Drop for Pool {
    fn drop(&mut self) {
        unsafe { objc_autoreleasePoolPop(self.0) }
    }
}
pub fn cls(name: &str) -> Id {
    unsafe { objc_getClass(CString::new(name).unwrap().as_ptr()) }
}
pub fn sel(name: &str) -> Id {
    unsafe { sel_registerName(CString::new(name).unwrap().as_ptr()) }
}
// Each call site supplies the exact parameter and return ABI, including structs.
// On Apple silicon there is just one objc_msgSend entry point.
macro_rules! m{
 ($obj:expr,$sel:literal $(,$v:expr => $t:ty)* ; $ret:ty)=>{
 {let receiver:$crate::mac::Id=$obj;
 let f:extern "C" fn($crate::mac::Id,$crate::mac::Id,$($t),*)->$ret=unsafe{std::mem::transmute($crate::mac::objc_msgSend as *const ())};
 let selector=unsafe{$crate::mac::sel_registerName(concat!($sel,"\0").as_ptr().cast())};
 f(receiver,selector,$($v),*)}
 };
 ($obj:expr,$sel:literal $(,$v:expr => $t:ty)*)=>{m!($obj,$sel $(,$v=>$t)* ; $crate::mac::Id)};
}
macro_rules! set {($obj:expr,$sel:literal $(,$v:expr => $t:ty)*)=>{m!($obj,$sel $(,$v=>$t)* ; ())}}
pub struct Owned(pub Id);
impl Owned {
    pub fn new(name: &str) -> Self {
        Self(m!(cls(name), "new"))
    }
}
impl Drop for Owned {
    fn drop(&mut self) {
        set!(self.0, "release");
    }
}
pub fn ns(s: &str) -> Id {
    m!(
        m!(m!(cls("NSString"),"alloc"),"initWithBytes:length:encoding:",s.as_ptr()=>*const u8,s.len()=>usize,4=>usize),
        "autorelease"
    )
}
pub fn string(v: Id) -> String {
    let s = m!(v,"UTF8String";*const c_char);
    if s.is_null() {
        String::new()
    } else {
        unsafe { CStr::from_ptr(s) }.to_string_lossy().into_owned()
    }
}
pub fn file(p: &Path) -> Id {
    m!(cls("NSURL"),"fileURLWithPath:",ns(&p.to_string_lossy())=>Id)
}
pub fn url_path(u: Id) -> PathBuf {
    PathBuf::from(string(m!(u, "path")))
}
pub fn num(f: f64) -> Id {
    m!(cls("NSNumber"),"numberWithDouble:",f=>f64)
}
pub fn dict() -> Id {
    m!(cls("NSMutableDictionary"), "dictionary")
}
pub fn put(d: Id, k: Id, v: Id) {
    set!(d,"setObject:forKey:",v=>Id,k=>Id)
}
pub fn get(d: Id, k: &str) -> Id {
    m!(d,"objectForKey:",ns(k)=>Id)
}
pub fn item(a: Id, i: usize) -> Id {
    m!(a,"objectAtIndex:",i=>usize)
}
pub fn count(a: Id) -> usize {
    m!(a,"count";usize)
}
pub fn array(v: &[Id]) -> Id {
    m!(cls("NSArray"),"arrayWithObjects:count:",v.as_ptr()=>*const Id,v.len()=>usize)
}
pub fn describe(e: Id) -> String {
    string(m!(e, "localizedDescription"))
}
pub fn resources() -> PathBuf {
    let p = PathBuf::from(string(m!(
        m!(cls("NSBundle"), "mainBundle"),
        "resourcePath"
    )));
    if p.join("photos").is_dir() {
        p
    } else {
        PathBuf::from("Resources")
    }
}
