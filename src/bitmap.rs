//! Core Graphics is used for static artwork, text glyphs, Image I/O and export.
//! Metal receives premultiplied BGRA textures. All coordinates use a top-left origin.
use crate::mac::*;
use std::{path::Path, ptr::null_mut};
#[repr(C)]
#[derive(Clone, Copy)]
struct Transform(f64, f64, f64, f64, f64, f64);
#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {}
#[link(name = "CoreText", kind = "framework")]
extern "C" {}
#[link(name = "ImageIO", kind = "framework")]
extern "C" {
    static kCGColorSpaceSRGB: Id;
    static kCTFontAttributeName: Id;
    static kCTKernAttributeName: Id;
    static kCTForegroundColorFromContextAttributeName: Id;
    static kCGImageSourceCreateThumbnailFromImageAlways: Id;
    static kCGImageSourceCreateThumbnailWithTransform: Id;
    static kCGImageSourceThumbnailMaxPixelSize: Id;
    static kCGImageDestinationLossyCompressionQuality: Id;
    fn CGColorSpaceCreateWithName(n: Id) -> Id;
    fn CGBitmapContextCreate(
        data: *mut u8,
        w: usize,
        h: usize,
        bits: usize,
        stride: usize,
        space: Id,
        flags: u32,
    ) -> Id;
    fn CGBitmapContextCreateImage(ctx: Id) -> Id;
    fn CGContextScaleCTM(c: Id, x: f64, y: f64);
    fn CGContextTranslateCTM(c: Id, x: f64, y: f64);
    fn CGContextConcatCTM(c: Id, t: Transform);
    fn CGContextSetTextMatrix(c: Id, t: Transform);
    fn CGContextSetTextPosition(c: Id, x: f64, y: f64);
    fn CGContextSetTextDrawingMode(c: Id, mode: i32);
    fn CGContextSaveGState(c: Id);
    fn CGContextRestoreGState(c: Id);
    fn CGContextSetRGBFillColor(c: Id, r: f64, g: f64, b: f64, a: f64);
    fn CGContextSetRGBStrokeColor(c: Id, r: f64, g: f64, b: f64, a: f64);
    fn CGContextSetLineCap(c: Id, mode: i32);
    fn CGContextSetLineJoin(c: Id, mode: i32);
    fn CGContextSetLineWidth(c: Id, w: f64);
    fn CGContextFillRect(c: Id, r: Rect);
    fn CGContextFillEllipseInRect(c: Id, r: Rect);
    #[cfg(any(test, feature = "qa"))]
    fn CGContextSetAlpha(c: Id, a: f64);
    fn CGContextSetBlendMode(c: Id, mode: i32);
    fn CGContextMoveToPoint(c: Id, x: f64, y: f64);
    fn CGContextAddLineToPoint(c: Id, x: f64, y: f64);
    fn CGContextAddCurveToPoint(c: Id, x1: f64, y1: f64, x2: f64, y2: f64, x: f64, y: f64);
    fn CGContextAddQuadCurveToPoint(c: Id, x1: f64, y1: f64, x: f64, y: f64);
    fn CGContextClosePath(c: Id);
    fn CGContextFillPath(c: Id);
    fn CGContextStrokePath(c: Id);
    fn CGContextAddPath(c: Id, p: Id);
    fn CGContextClip(c: Id);
    fn CGContextClipToRect(c: Id, r: Rect);
    fn CGPathCreateWithRoundedRect(r: Rect, x: f64, y: f64, t: *const Transform) -> Id;
    fn CGContextDrawImage(c: Id, r: Rect, img: Id);
    fn CGImageGetWidth(img: Id) -> usize;
    fn CGImageGetHeight(img: Id) -> usize;
    fn CGImageSourceCreateWithURL(url: Id, options: Id) -> Id;
    fn CGImageSourceCreateThumbnailAtIndex(s: Id, i: usize, options: Id) -> Id;
    fn CGImageSourceGetType(s: Id) -> Id;
    fn CGImageDestinationCreateWithURL(url: Id, kind: Id, n: usize, options: Id) -> Id;
    fn CGImageDestinationAddImage(d: Id, i: Id, options: Id);
    fn CGImageDestinationFinalize(d: Id) -> bool;
    fn CTFontCreateWithName(name: Id, size: f64, t: *const Transform) -> Id;
    fn CTLineCreateWithAttributedString(s: Id) -> Id;
    fn CTLineGetTypographicBounds(l: Id, a: *mut f64, d: *mut f64, leading: *mut f64) -> f64;
    fn CTLineDraw(l: Id, c: Id);
}
struct Ref(Id);
impl Drop for Ref {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { CFRelease(self.0) }
        }
    }
}
pub fn rgba(col: u32) -> [f64; 4] {
    col.to_be_bytes().map(|v| v as f64 / 255.)
}
pub fn color(s: &str) -> u32 {
    let s = s.trim_start_matches('#');
    let v = u32::from_str_radix(s, 16).unwrap();
    if s.len() == 6 {
        (v << 8) | 255
    } else {
        v
    }
}
pub struct Pixels {
    pub bytes: Vec<u8>,
    pub w: usize,
    pub h: usize,
}
fn context(bytes: &mut [u8], w: usize, h: usize) -> Ref {
    assert_eq!(bytes.len(), w * h * 4);
    unsafe {
        let space = Ref(CGColorSpaceCreateWithName(kCGColorSpaceSRGB));
        let ctx = Ref(CGBitmapContextCreate(
            bytes.as_mut_ptr(),
            w,
            h,
            8,
            w * 4,
            space.0,
            0x2002,
        )); // little endian, premultiplied first
        assert!(!ctx.0.is_null());
        ctx
    }
}
impl Pixels {
    pub fn ratio(&self) -> f64 {
        self.w as f64 / self.h as f64
    }
    fn cg(&self) -> Ref {
        // A detached snapshot keeps Quartz from borrowing shared storage after return.
        let mut data = self.bytes.clone();
        let ctx = context(&mut data, self.w, self.h);
        unsafe { Ref(CGBitmapContextCreateImage(ctx.0)) }
    }
    pub fn save(&self, path: &Path, jpeg: bool) -> Result<(), String> {
        let img = self.cg();
        write_image(img.0, path, if jpeg { Some(0.94) } else { None })
    }
}
pub struct Canvas {
    ctx: Ref,
    pub pixels: Pixels,
}
impl Canvas {
    pub fn new(w: usize, h: usize, scale: f64) -> Self {
        let mut bytes = vec![0; w * h * 4];
        let ctx = context(&mut bytes, w, h);
        unsafe {
            CGContextTranslateCTM(ctx.0, 0., h as f64);
            CGContextScaleCTM(ctx.0, scale, -scale);
        }
        Self {
            ctx,
            pixels: Pixels { bytes, w, h },
        }
    }
    pub fn finish(self) -> Pixels {
        self.pixels
    }
    pub fn save(&self) {
        unsafe { CGContextSaveGState(self.ctx.0) }
    }
    pub fn restore(&self) {
        unsafe { CGContextRestoreGState(self.ctx.0) }
    }
    #[cfg(any(test, feature = "qa"))]
    pub fn alpha(&self, a: f64) {
        unsafe { CGContextSetAlpha(self.ctx.0, a) }
    }
    pub fn affine(&self, a: f64, b: f64, c: f64, d: f64, x: f64, y: f64) {
        unsafe { CGContextConcatCTM(self.ctx.0, Transform(a, b, c, d, x, y)) }
    }
    fn ink(&self, col: u32) {
        let [r, g, b, a] = rgba(col);
        unsafe {
            CGContextSetRGBFillColor(self.ctx.0, r, g, b, a);
            CGContextSetRGBStrokeColor(self.ctx.0, r, g, b, a)
        }
    }
    pub fn fill(&self, r: Rect, col: u32, radius: f64) {
        self.ink(col);
        unsafe {
            if radius > 0. {
                self.round(r, radius);
                CGContextFillPath(self.ctx.0)
            } else {
                CGContextFillRect(self.ctx.0, r)
            }
        }
    }
    pub fn ellipse(&self, r: Rect, col: u32) {
        self.ink(col);
        unsafe { CGContextFillEllipseInRect(self.ctx.0, r) }
    }
    pub fn erase(&self, r: Rect, radius: f64) {
        self.save();
        unsafe { CGContextSetBlendMode(self.ctx.0, 16) };
        self.fill(r, 0xffffffff, radius);
        self.restore()
    }
    fn round(&self, r: Rect, radius: f64) {
        let d = radius.min(r.w * 0.5).min(r.h * 0.5);
        unsafe {
            let path = Ref(CGPathCreateWithRoundedRect(r, d, d, std::ptr::null()));
            CGContextAddPath(self.ctx.0, path.0)
        }
    }
    pub fn clip(&self, r: Rect, radius: f64) {
        unsafe {
            if radius > 0. {
                self.round(r, radius);
                CGContextClip(self.ctx.0)
            } else {
                CGContextClipToRect(self.ctx.0, r)
            }
        }
    }
    pub fn path(&self, cmd: &[f64], col: u32, width: f64) {
        // Compact vector path. 0 move, 1 line, 2 quadratic, 3 cubic, 4 close.
        let mut s = cmd.iter().copied();
        let c = self.ctx.0;
        unsafe {
            while let Some(op) = s.next() {
                let mut n = || s.next().unwrap();
                match op as i32 {
                    0 => CGContextMoveToPoint(c, n(), n()),
                    1 => CGContextAddLineToPoint(c, n(), n()),
                    2 => CGContextAddQuadCurveToPoint(c, n(), n(), n(), n()),
                    3 => CGContextAddCurveToPoint(c, n(), n(), n(), n(), n(), n()),
                    _ => CGContextClosePath(c),
                }
            }
            self.ink(col);
            if width > 0. {
                CGContextSetLineWidth(c, width);
                CGContextSetLineJoin(c, 1);
                CGContextSetLineCap(c, 1);
                CGContextStrokePath(c)
            } else {
                CGContextFillPath(c)
            }
        }
    }
    pub fn text(
        &self,
        s: &str,
        x: f64,
        y: f64,
        size: f64,
        font: &str,
        col: u32,
        kern: f64,
        width: f64,
        stroke: f64,
    ) -> f64 {
        let line = Line::new(s, size, font, kern);
        let w = line.width();
        let sx = if width > 0. && w > 0. { width / w } else { 1. };
        self.save();
        self.ink(col);
        unsafe {
            let c = self.ctx.0;
            CGContextTranslateCTM(c, x, y);
            CGContextScaleCTM(c, sx, -1.);
            CGContextSetTextMatrix(c, Transform(1., 0., 0., 1., 0., 0.));
            CGContextSetTextPosition(c, 0., 0.);
            if stroke > 0. {
                CGContextSetTextDrawingMode(c, 2);
                CGContextSetLineJoin(c, 1);
                CGContextSetLineWidth(c, stroke)
            }
            CTLineDraw(line.0 .0, c);
        }
        self.restore();
        w * sx
    }
    fn draw(&self, img: Id, r: Rect) {
        self.save();
        unsafe {
            CGContextTranslateCTM(self.ctx.0, r.x, r.y + r.h);
            CGContextScaleCTM(self.ctx.0, 1., -1.);
            CGContextDrawImage(self.ctx.0, rect(0., 0., r.w, r.h), img)
        }
        self.restore()
    }
    pub fn image(&self, px: &Pixels, r: Rect) {
        let img = px.cg();
        self.draw(img.0, r)
    }
}
pub struct Line(Ref);
impl Line {
    pub fn new(s: &str, size: f64, font: &str, kern: f64) -> Self {
        let attrs = dict();
        unsafe {
            let font = Ref(CTFontCreateWithName(ns(font), size, std::ptr::null()));
            put(attrs, kCTFontAttributeName, font.0);
            put(attrs, kCTForegroundColorFromContextAttributeName, num(1.));
            if kern != 0. {
                put(attrs, kCTKernAttributeName, num(kern))
            }
        }
        let attr = Owned(
            m!(m!(cls("NSAttributedString"),"alloc"),"initWithString:attributes:",ns(s)=>Id,attrs=>Id),
        );
        Self(unsafe { Ref(CTLineCreateWithAttributedString(attr.0)) })
    }
    pub fn width(&self) -> f64 {
        unsafe { CTLineGetTypographicBounds(self.0 .0, null_mut(), null_mut(), null_mut()) }
    }
}
fn source(path: &Path) -> Result<Ref, String> {
    let raw = unsafe { CGImageSourceCreateWithURL(file(path), NIL) };
    if raw.is_null() {
        Err(format!(
            "Unreadable scan: {}",
            path.file_name().unwrap_or_default().to_string_lossy()
        ))
    } else {
        Ok(Ref(raw))
    }
}
fn thumb(src: &Ref, max: usize) -> Result<Ref, String> {
    unsafe {
        let opt = dict();
        put(opt, kCGImageSourceCreateThumbnailFromImageAlways, num(1.));
        put(opt, kCGImageSourceCreateThumbnailWithTransform, num(1.));
        put(opt, kCGImageSourceThumbnailMaxPixelSize, num(max as f64));
        let img = CGImageSourceCreateThumbnailAtIndex(src.0, 0, opt);
        if img.is_null() {
            Err("Could not decode the scan.".into())
        } else {
            Ok(Ref(img))
        }
    }
}
fn write_image(img: Id, path: &Path, quality: Option<f64>) -> Result<(), String> {
    unsafe {
        let kind = if quality.is_some() {
            "public.jpeg"
        } else {
            "public.png"
        };
        let dst = Ref(CGImageDestinationCreateWithURL(
            file(path),
            ns(kind),
            1,
            NIL,
        ));
        let opts = dict();
        if let Some(q) = quality {
            put(opts, kCGImageDestinationLossyCompressionQuality, num(q))
        }
        if !dst.0.is_null() {
            CGImageDestinationAddImage(dst.0, img, opts);
            if CGImageDestinationFinalize(dst.0) {
                return Ok(());
            }
        }
        Err("Could not write image. Check available space and permissions.".into())
    }
}
pub fn read(path: &Path, max: usize) -> Result<Pixels, String> {
    let img = thumb(&source(path)?, max)?;
    let (w, h) = unsafe { (CGImageGetWidth(img.0), CGImageGetHeight(img.0)) };
    if w == 0 || h == 0 || w > max || h > max {
        return Err("Image is too large".into());
    }
    let c = Canvas::new(w, h, 1.);
    c.draw(img.0, rect(0., 0., w as f64, h as f64));
    Ok(c.finish())
}
pub fn previews(input: &Path, dir: &Path, stem: &str) -> Result<(&'static str, bool), String> {
    let src = source(input)?;
    let kind = unsafe { string(CGImageSourceGetType(src.0)) };
    let ext = match kind.as_str() {
        "public.jpeg" => "jpg",
        "public.png" => "png",
        "public.tiff" => "tiff",
        "public.heic" => "heic",
        "public.heif" => "heif",
        "org.webmproject.webp" => "webp",
        _ => return Err("Choose JPEG, PNG, TIFF, HEIC or WebP scans.".into()),
    };
    let extra = matches!(ext, "tiff" | "heic" | "heif");
    for (suffix, max, quality) in [("preview", 1024, 0.85), ("display", 5200, 0.96)] {
        if suffix == "display" && !extra {
            break;
        }
        let img = thumb(&src, max)?;
        write_image(
            img.0,
            &dir.join(format!("{stem}-{suffix}.jpg")),
            Some(quality),
        )?;
    }
    Ok((ext, extra))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn image_types() {
        let _p = Pool::new();
        let dir = std::env::temp_dir().join(format!("RollcaseFormats-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let image = read(&resources().join("photos/0-0.jpg"), 1024).unwrap();
        let src = image.cg();
        for (kind, ext, extra) in [
            ("public.png", "png", false),
            ("public.tiff", "tiff", true),
            ("public.jpeg", "jpg", false),
        ] {
            let path = dir.join(format!("scan.{ext}"));
            let dst = unsafe {
                Ref(CGImageDestinationCreateWithURL(
                    file(&path),
                    ns(kind),
                    1,
                    NIL,
                ))
            };
            assert!(!dst.0.is_null());
            unsafe {
                CGImageDestinationAddImage(dst.0, src.0, NIL);
                assert!(CGImageDestinationFinalize(dst.0))
            }
            let original = std::fs::read(&path).unwrap();
            let (found, display) = previews(&path, &dir, ext).unwrap();
            assert_eq!(found, ext);
            assert_eq!(display, extra);
            let preview = read(&dir.join(format!("{ext}-preview.jpg")), 1024).unwrap();
            assert!(preview.w <= 1024 && preview.h <= 1024);
            assert_eq!(dir.join(format!("{ext}-display.jpg")).is_file(), extra);
            assert_eq!(original, std::fs::read(&path).unwrap());
        }
        std::fs::remove_dir_all(dir).unwrap()
    }
}
