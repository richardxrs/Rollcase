import CoreGraphics
import ImageIO
import Foundation
import UniformTypeIdentifiers

let output = URL(fileURLWithPath:CommandLine.arguments[1])
let space = CGColorSpace(name:CGColorSpace.sRGB)!
for size in [16,32,128,256,512] {
    for scale in [1,2] {
        let n = size*scale
        let ctx = CGContext(data:nil,width:n,height:n,bitsPerComponent:8,bytesPerRow:0,space:space,bitmapInfo:CGImageAlphaInfo.premultipliedLast.rawValue)!
        let step = CGFloat(n)/1024
        ctx.scaleBy(x:step,y:step)
        let shape = CGPath(roundedRect:CGRect(x:96,y:96,width:832,height:832),cornerWidth:192,cornerHeight:192,transform:nil)
        ctx.saveGState()
        ctx.setShadow(offset:CGSize(width:0,height:-10*step),blur:18*step,color:CGColor(gray:0,alpha:0.26))
        ctx.setFillColor(CGColor(gray:0.14,alpha:1));ctx.addPath(shape);ctx.fillPath()
        ctx.restoreGState()
        ctx.addPath(shape);ctx.clip()
        func shade(_ colors:[CGFloat],_ top:CGFloat,_ bottom:CGFloat) {
            let gradient = CGGradient(colorSpace:space,colorComponents:colors,locations:[0,1],count:2)!
            ctx.drawLinearGradient(gradient,start:CGPoint(x:512,y:top),end:CGPoint(x:512,y:bottom),options:[.drawsBeforeStartLocation,.drawsAfterEndLocation])
        }
        shade([0.25,0.23,0.21,1, 0.065,0.059,0.055,1],924,100)
        ctx.setLineWidth(8);ctx.setStrokeColor(CGColor(gray:1,alpha:0.18))
        ctx.addPath(shape);ctx.strokePath()
        ctx.translateBy(x:512,y:512);ctx.concatenate(CGAffineTransform(a:1,b:0,c:0.234,d:1,tx:0,ty:0))
        for i in 0...2 {
            let x = CGFloat(i-1)*164-64
            ctx.addPath(CGPath(roundedRect:CGRect(x:x,y:-230,width:128,height:460),cornerWidth:24,cornerHeight:24,transform:nil))
            if i==2 {
                for j in 0..<5 {
                    ctx.addPath(CGPath(roundedRect:CGRect(x:x+37,y:-185+CGFloat(j)*82,width:54,height:42),cornerWidth:9,cornerHeight:9,transform:nil))
                }
            }
        }
        ctx.clip(using:.evenOdd)
        shade([1,0.52,0.23,1, 0.95,0.20,0.058,1],230,-230)
        let url = output.appendingPathComponent("icon_\(size)x\(size)"+(scale==1 ? "" : "@2x")+".png")
        let dest = CGImageDestinationCreateWithURL(url as CFURL,UTType.png.identifier as CFString,1,nil)!
        CGImageDestinationAddImage(dest,ctx.makeImage()!,nil);precondition(CGImageDestinationFinalize(dest))
    }
}
let names = ["icp4","ic11","icp5","ic12","ic07","ic13","ic08","ic14","ic09","ic10"]
func block(_ type:String,_ payload:Data) -> Data {
    var bytes = Data(type.utf8)
    var length = UInt32(payload.count+8).bigEndian
    withUnsafeBytes(of:&length) {bytes.append(contentsOf:$0)}
    bytes.append(payload);return bytes
}
var chunks = Data()
for (index,size) in [16,32,128,256,512].enumerated() {
    for scale in [1,2] {
        let url = output.appendingPathComponent("icon_\(size)x\(size)"+(scale==1 ? "" : "@2x")+".png")
        chunks.append(block(names[2*index+scale-1],try Data(contentsOf:url)))
    }
}
try block("icns",chunks).write(to:output.appendingPathComponent("Rollcase.icns"))
