import Foundation
import ImageIO
import UniformTypeIdentifiers
@main struct Test {
    static func main() throws {
        let fm = FileManager.default
        let root = fm.temporaryDirectory.appendingPathComponent("Rollcase-Tests-"+UUID().uuidString)
        defer {try? fm.removeItem(at:root)}
        var a: Archive! = try Archive(root)
        let bytes = try Data(contentsOf:URL(fileURLWithPath:"Resources/photos/0-0.jpg"))
        let chunks = [bytes.prefix(2323),bytes.dropFirst(2323)]
        let image = CGImageSourceCreateWithData(bytes as CFData,nil)!
        func convert(_ type:UTType)->Data? {
            let data = NSMutableData()
            guard let dest = CGImageDestinationCreateWithData(data,type.identifier as CFString,1,nil) else {return nil}
            CGImageDestinationAddImageFromSource(dest,image,0,nil)
            return CGImageDestinationFinalize(dest) ? data as Data : nil
        }
        @discardableResult func call(_ op:String,_ arguments:Row = [:]) throws -> Any {
            var input = arguments;input["op"]=op
            return try a.perform(input)
        }
        func state() throws -> Row {try call("load") as! Row}
        let files:[(String,Data)] = [("jpg",bytes),("png",convert(.png)!),("tiff",convert(.tiff)!)]
        try call("begin")
        for (ext,data) in files {
            for chunk in [data.prefix(133),data.dropFirst(133)] {
                try call("chunk",["data":chunk.base64EncodedString()])
            }
            try call("finish",["name":"a / beautiful 图.\(ext)"])
        }
        let meta:Row = ["stock":"Kodak ColorPlus 200","title":"杭州","camera":"Nikon FM2n","lens":"35mm","date":"2026-12-26","location":"Hangzhou","development":"C-41","notes":"a's\n'photo'"]
        let row = try call("commit",["fields":meta]) as! Row
        let id = row["id"] as! String
        try call("star",["id":id,"frame":1,"on":true])
        try call("pref",["key":"dark","value":"1"])
        let dir = root.appendingPathComponent("Rolls").appendingPathComponent(id)
        var revised = meta;revised["title"]="Botanical Garden"
        try call("edit",["id":id,"fields":revised])
        a=nil;a=try Archive(root)
        let library = try state()
        let restored = (library["rolls"] as! [Row])[0]
        precondition(restored["title"] as! String == "Botanical Garden")
        precondition(restored["notes"] as! String == "a's\n'photo'")
        precondition((library["preferences"] as! [String:String])["dark"]=="1")
        precondition((library["stars"] as! [String])==[id+":1"])
        for (i,item) in (restored["photos"] as! [Row]).enumerated() {
            let data = try Data(contentsOf:dir.appendingPathComponent(item["original"] as! String))
            precondition(data==files[i].1)
            for key in ["src","full"] {
                let url = a.resource(URL(string:item[key] as! String)!)!
                let src = CGImageSourceCreateWithURL(url as CFURL,nil)!
                let cg = CGImageSourceCreateImageAtIndex(src,0,nil)!
                if key=="src" {precondition(max(cg.width,cg.height)<=1024)}
            }
        }
        print("PASS  Original bytes, thumbnails, TIFF display, edit, favorites and settings through SQLite reopen")
        try call("begin")
        for chunk in chunks {try call("chunk",["data":chunk.base64EncodedString()])}
        try call("finish",["name":"good.jpg"])
        try call("chunk",["data":Data("no image".utf8).base64EncodedString()])
        do {try call("finish",["name":"bad.jpg"]);fatalError("accepted invalid image")} catch {try call("abort")}
        let intact=try state()
        precondition((intact["rolls"] as! [Row]).count==1)
        precondition(a.resource(URL(string:"rollcase://library/\(id)/Roll.json")!)==nil)
        try call("remove",["id":id]);a=nil;a=try Archive(root)
        let removed=try state()
        precondition((removed["rolls"] as! [Row]).isEmpty && (removed["stars"] as! [String]).isEmpty)
        precondition(fm.fileExists(atPath:root.appendingPathComponent("Recently Removed/\(id)/Roll.json").path))
        print("PASS  Failed import rollback, resource restrictions, safe removal and reopening")
    }
}
