//! Direct Metal draw path. The view owns the swap chain. No browser,
//! CPU frame uploads, third-party window system or command-line shader compiler.
use crate::{bitmap::Pixels, mac::*};
#[link(name = "Metal", kind = "framework")]
extern "C" {}
#[link(name = "MetalKit", kind = "framework")]
extern "C" {
    pub fn MTLCreateSystemDefaultDevice() -> Id;
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Region {
    origin: [usize; 3],
    size: [usize; 3],
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Instance {
    pub area: [f32; 4],
    pub clip: [f32; 4],
    pub tint: [f32; 4],
    pub screen: [f32; 4],
}
pub struct Metal {
    pub device: Owned,
    queue: Owned,
    pipeline: Owned,
}
fn check(id: Id, err: Id, context: &str) -> Result<Owned, String> {
    if id.is_null() {
        return Err(format!("{context} {}", describe(err)));
    }
    Ok(Owned(id))
}
const BGRA: usize = 80;
impl Metal {
    pub fn new() -> Result<Self, String> {
        let device = check(
            unsafe { MTLCreateSystemDefaultDevice() },
            NIL,
            "No Metal device is available in this session.",
        )?;
        let queue = check(
            m!(device.0, "newCommandQueue"),
            NIL,
            "Could not create a Metal command queue.",
        )?;
        let mut error = NIL;
        let lib = m!(device.0,"newLibraryWithSource:options:error:",ns(include_str!("quad.metal"))=>Id,NIL=>Id,&mut error=>*mut Id);
        let lib = check(lib, error, "Compiling the Metal shaders failed.")?;
        let vertex = check(
            m!(lib.0,"newFunctionWithName:",ns("vertex_main")=>Id),
            NIL,
            "Missing vertex shader.",
        )?;
        let pixel = check(
            m!(lib.0,"newFunctionWithName:",ns("fragment_main")=>Id),
            NIL,
            "Missing fragment shader.",
        )?;
        let descriptor = Owned::new("MTLRenderPipelineDescriptor");
        set!(descriptor.0,"setVertexFunction:",vertex.0=>Id);
        set!(descriptor.0,"setFragmentFunction:",pixel.0=>Id);
        let color = m!(m!(descriptor.0,"colorAttachments"),"objectAtIndexedSubscript:",0=>usize);
        set!(color,"setPixelFormat:",BGRA=>usize);
        set!(color,"setBlendingEnabled:",true=>bool);
        set!(color,"setSourceRGBBlendFactor:",1=>usize);
        set!(color,"setDestinationRGBBlendFactor:",5=>usize);
        set!(color,"setSourceAlphaBlendFactor:",1=>usize);
        set!(color,"setDestinationAlphaBlendFactor:",5=>usize);
        error = NIL;
        let p = m!(device.0,"newRenderPipelineStateWithDescriptor:error:",descriptor.0=>Id,&mut error=>*mut Id);
        let pipeline = check(p, error, "Could not build the render pipeline.")?;
        Ok(Self {
            device,
            queue,
            pipeline,
        })
    }
    fn texture(&self, w: usize, h: usize, usage: usize) -> Owned {
        let d = m!(cls("MTLTextureDescriptor"),"texture2DDescriptorWithPixelFormat:width:height:mipmapped:",BGRA=>usize,w=>usize,h=>usize,false=>bool);
        set!(d,"setStorageMode:",0=>usize);
        set!(d,"setUsage:",usage=>usize);
        Owned(m!(self.device.0,"newTextureWithDescriptor:",d=>Id))
    }
    pub fn upload(&self, pixels: &Pixels) -> Owned {
        let tex = self.texture(pixels.w, pixels.h, 1);
        let r = Region {
            origin: [0; 3],
            size: [pixels.w, pixels.h, 1],
        };
        set!(tex.0,"replaceRegion:mipmapLevel:withBytes:bytesPerRow:",r=>Region,0=>usize,pixels.bytes.as_ptr()=>*const u8,pixels.w*4=>usize);
        tex
    }
    fn encode(
        &self,
        pass: Id,
        drawable: Id,
        instances: impl Iterator<Item = (Id, Instance)>,
    ) -> Id {
        let cmd = m!(self.queue.0, "commandBuffer");
        let encoder = m!(cmd,"renderCommandEncoderWithDescriptor:",pass=>Id);
        set!(encoder,"setRenderPipelineState:",self.pipeline.0=>Id);
        // Combine adjacent draws such as the perforations and tick marks,
        // preserving painter order. Stay below Metal's inline byte limit.
        let mut runs = instances.peekable();
        let mut buf = [Instance::default(); 60];
        while let Some((texture, first)) = runs.next() {
            if texture.is_null() {
                continue;
            }
            buf[0] = first;
            let mut n = 1;
            while n < buf.len() && runs.peek().is_some_and(|next| next.0 == texture) {
                buf[n] = runs.next().unwrap().1;
                n += 1;
            }
            set!(encoder,"setFragmentTexture:atIndex:",texture=>Id,0=>usize);
            set!(encoder,"setVertexBytes:length:atIndex:",buf.as_ptr()=>*const Instance,std::mem::size_of_val(&buf[..n])=>usize,0=>usize);
            set!(encoder,"drawPrimitives:vertexStart:vertexCount:instanceCount:",3=>usize,0=>usize,6=>usize,n=>usize);
        }
        set!(encoder, "endEncoding");
        if !drawable.is_null() {
            set!(cmd,"presentDrawable:",drawable=>Id)
        }
        set!(cmd, "commit");
        cmd
    }
    pub fn present(&self, view: Id, instances: impl Iterator<Item = (Id, Instance)>) {
        let pass = m!(view, "currentRenderPassDescriptor");
        if pass.is_null() {
            return;
        }
        let drawable = m!(view, "currentDrawable");
        if !drawable.is_null() {
            self.encode(pass, drawable, instances);
        }
    }
    #[cfg(any(test, feature = "qa"))]
    pub fn offscreen(
        &self,
        w: usize,
        h: usize,
        instances: impl Iterator<Item = (Id, Instance)>,
    ) -> Result<Pixels, String> {
        let texture = self.texture(w, h, 4);
        if texture.0.is_null() {
            return Err("Metal could not allocate a render target.".into());
        }
        let pass = m!(cls("MTLRenderPassDescriptor"), "renderPassDescriptor");
        let a = m!(m!(pass,"colorAttachments"),"objectAtIndexedSubscript:",0=>usize);
        set!(a,"setTexture:",texture.0=>Id);
        set!(a,"setLoadAction:",2=>usize);
        set!(a,"setStoreAction:",1=>usize);
        let command = self.encode(pass, NIL, instances);
        set!(command, "waitUntilCompleted");
        if m!(command,"status";usize) != 4 {
            return Err(describe(m!(command, "error")));
        }
        let mut bytes = vec![0; w * h * 4];
        set!(texture.0,"getBytes:bytesPerRow:fromRegion:mipmapLevel:",bytes.as_mut_ptr()=>*mut u8,w*4=>usize,Region{origin:[0;3],size:[w,h,1]}=>Region,0=>usize);
        Ok(Pixels { bytes, w, h })
    }
}
