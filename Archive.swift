import Foundation
import SQLite3
import ImageIO
import UniformTypeIdentifiers

typealias Row = [String:Any]
struct Problem: LocalizedError {
    let errorDescription: String?
    init(_ message: String) { errorDescription = message }
}

// All mutations run in order on a single queue. Only complete rolls enter the catalogue.
final class Archive {
    let root: URL
    private var db: OpaquePointer?
    private let fm = FileManager.default
    private var stage: URL?
    private var photos: [Row] = []
    private var handle: FileHandle?
    private var pending: URL?
    private var rolls: URL { root.appendingPathComponent("Rolls") }
    private var inbox: URL { root.appendingPathComponent("Importing") }
    private var removed: URL { root.appendingPathComponent("Recently Removed") }

    init(_ root: URL) throws {
        self.root = root
        for dir in [rolls, inbox, removed] { try fm.createDirectory(at: dir, withIntermediateDirectories: true) }
        guard sqlite3_open(root.appendingPathComponent("Library.sqlite3").path, &db) == SQLITE_OK else {
            sqlite3_close(db); db = nil
            throw Problem("Could not open the Rollcase library.")
        }
        sqlite3_busy_timeout(db, 4000)
        try run("CREATE TABLE IF NOT EXISTS rolls(id TEXT PRIMARY KEY, metadata TEXT NOT NULL, frames TEXT NOT NULL)")
        try run("CREATE TABLE IF NOT EXISTS preferences(key TEXT PRIMARY KEY, value TEXT NOT NULL)")
        try run("CREATE TABLE IF NOT EXISTS stars(roll TEXT, frame INTEGER, PRIMARY KEY(roll,frame))")
        // A crash during a copy can only leave uncommitted copies here.
        for url in (try? fm.contentsOfDirectory(at: inbox, includingPropertiesForKeys: nil)) ?? [] {
            if UUID(uuidString:url.lastPathComponent) != nil { try? fm.removeItem(at:url) }
        }
    }
    deinit { abort(); sqlite3_close(db) }

    @discardableResult private func run(_ sql:String,_ args:[String] = []) throws -> [[String]] {
        var st: OpaquePointer?
        defer { sqlite3_finalize(st) }
        func failure() -> Problem { Problem("Library error. " + String(cString: sqlite3_errmsg(db))) }
        guard sqlite3_prepare_v2(db,sql,-1,&st,nil) == SQLITE_OK else { throw failure() }
        for (i,arg) in args.enumerated() {
            guard sqlite3_bind_text(st,Int32(i+1),arg,-1,unsafeBitCast(-1,to:sqlite3_destructor_type.self)) == SQLITE_OK else { throw failure() }
        }
        var rows = [[String]]()
        while true {
            switch sqlite3_step(st) {
            case SQLITE_ROW: rows.append((0..<sqlite3_column_count(st)).map { String(cString:sqlite3_column_text(st,$0)) })
            case SQLITE_DONE: return rows
            default: throw failure()
            }
        }
    }
    private func encode(_ value: Any) throws -> String {
        String(decoding:try JSONSerialization.data(withJSONObject:value),as:UTF8.self)
    }
    private func metadata(_ args: Row) throws -> Row {
        guard let data = args["fields"] as? Row, let stock = data["stock"] as? String, !stock.isEmpty else {throw Problem("Enter a film stock.")}
        var result:Row = [:]
        for key in ["stock","title","camera","lens","date","location","development","notes"] {
            result[key] = data[key] as? String ?? ""
        }
        return result
    }
    private func snapshot() throws -> Row {
        var saved = [Row](), settings = [String:String]()
        for entry in try run("SELECT id,metadata,frames FROM rolls ORDER BY rowid") {
            guard var roll = try JSONSerialization.jsonObject(with:Data(entry[1].utf8)) as? Row,
                  let frames = try JSONSerialization.jsonObject(with:Data(entry[2].utf8)) as? [Row] else {throw Problem("Invalid roll data.")}
            roll["id"] = entry[0]; roll["photos"] = frames
            saved.append(roll)
        }
        for entry in try run("SELECT key,value FROM preferences") { settings[entry[0]] = entry[1] }
        return ["rolls":saved,"preferences":settings,"stars":try run("SELECT roll,frame FROM stars").map { $0.joined(separator:":") }]
    }

    private func abort() {
        try? handle?.close(); handle = nil; pending = nil
        if let stage = stage { try? fm.removeItem(at:stage) }
        stage = nil; photos = []
    }
    private func preview(_ source:CGImageSource, maxPixels:Int, to destination: URL, quality:Double) throws {
        let options: [CFString:Any] = [kCGImageSourceCreateThumbnailWithTransform:true,
            kCGImageSourceCreateThumbnailFromImageAlways:true,kCGImageSourceThumbnailMaxPixelSize:maxPixels]
        guard let img = CGImageSourceCreateThumbnailAtIndex(source,0,options as CFDictionary),
              let dest = CGImageDestinationCreateWithURL(destination as CFURL,UTType.jpeg.identifier as CFString,1,nil) else {
            throw Problem("Could not read the image.")
        }
        CGImageDestinationAddImage(dest,img,[kCGImageDestinationLossyCompressionQuality:quality] as CFDictionary)
        guard CGImageDestinationFinalize(dest) else {throw Problem("Could not save the preview. Check available disk space.")}
    }
    private func finishImage(_ name:String) throws {
        guard let url = pending, let dir = stage, let file = handle else { throw Problem("Missing scan.") }
        try file.synchronize(); try file.close(); handle = nil; pending = nil
        guard let src = CGImageSourceCreateWithURL(url as CFURL,[kCGImageSourceShouldCache:false] as CFDictionary),
              let identifier = CGImageSourceGetType(src) as String?,
              let type = UTType(identifier), [UTType.png,.jpeg,.tiff,.heic,.heif,.webP].contains(where:{ type.conforms(to:$0) }) else {
            throw Problem("Could not open \(name). Choose a JPEG, PNG, HEIC, WebP or TIFF scan.")
        }
        let number = String(format:"%03d",photos.count+1)
        let original = number + "." + (type.preferredFilenameExtension ?? "jpg")
        let thumb = number + "-preview.jpg"
        try preview(src,maxPixels:1024,to:dir.appendingPathComponent(thumb),quality:0.85)
        var display = original
        if type.conforms(to:.tiff) || type.conforms(to:.heic) || type.conforms(to:.heif) {
            display = number + "-display.jpg"
            try preview(src,maxPixels:5200,to:dir.appendingPathComponent(display),quality:0.96)
        }
        try fm.moveItem(at:url,to:dir.appendingPathComponent(original))
        let prefix = "rollcase://library/" + dir.lastPathComponent + "/"
        photos.append(["name":name,"src":prefix+thumb,"full":prefix+display,"original":original])
    }
    private func commit(_ data:Row) throws -> Row {
        guard let dir = stage, !photos.isEmpty, handle == nil else {throw Problem("Select at least one scan.")}
        let id = dir.lastPathComponent, dest = rolls.appendingPathComponent(id)
        var value = data
        value["id"] = id; value["photos"] = photos
        try encode(value).write(to:dir.appendingPathComponent("Roll.json"),atomically:true,encoding:.utf8)
        try fm.moveItem(at:dir,to:dest)
        do { try run("INSERT INTO rolls VALUES(?,?,?)",[id,try encode(data),try encode(photos)]) }
        catch {try? fm.moveItem(at:dest,to:dir); throw error}
        stage = nil; photos = []
        return value
    }

    func perform(_ args:Row) throws -> Any {
        let id = args["id"] as? String ?? ""
        switch args["op"] as? String {
        case "load": return try snapshot()
        case "pref":
            guard let key = args["key"] as? String, let value = args["value"] as? String else {throw Problem("Invalid preference.")}
            try run("INSERT OR REPLACE INTO preferences VALUES(?,?)",[key,value])
        case "star":
            guard let frame = args["frame"] as? Int, frame >= 0 else {throw Problem("Unknown frame.")}
            try run(args["on"] as? Bool == true ? "INSERT OR IGNORE INTO stars VALUES(?,?)" : "DELETE FROM stars WHERE roll=? AND frame=?",[id,String(frame)])
        case "begin":
            abort()
            let dir = inbox.appendingPathComponent(UUID().uuidString)
            try fm.createDirectory(at:dir,withIntermediateDirectories:false)
            stage = dir
        case "chunk":
            guard let dir = stage, let encoded = args["data"] as? String, let bytes = Data(base64Encoded:encoded), !bytes.isEmpty else {throw Problem("Incomplete scan.")}
            if handle == nil {
                let url = dir.appendingPathComponent("original.part")
                try Data().write(to:url,options:.withoutOverwriting)
                handle = try FileHandle(forWritingTo:url); pending = url
            }
            try handle?.write(contentsOf:bytes)
        case "finish": try finishImage(args["name"] as? String ?? "Scan")
        case "commit": return try commit(metadata(args))
        case "abort": abort()
        case "edit","remove":
            guard UUID(uuidString:id) != nil, let frames = try run("SELECT frames FROM rolls WHERE id=?",[id]).first?.first else {throw Problem("Roll not found.")}
            let dir = rolls.appendingPathComponent(id)
            if args["op"] as? String == "edit" {
                var value = try metadata(args)
                try run("UPDATE rolls SET metadata=? WHERE id=?",[try encode(value),id])
                value["id"] = id; value["photos"] = try JSONSerialization.jsonObject(with:Data(frames.utf8))
                try? encode(value).write(to:dir.appendingPathComponent("Roll.json"),atomically:true,encoding:.utf8)
            } else {
                let dest = removed.appendingPathComponent(id)
                try run("BEGIN IMMEDIATE")
                var moved = false
                do {
                    try run("DELETE FROM rolls WHERE id=?",[id]); try run("DELETE FROM stars WHERE roll=?",[id])
                    if fm.fileExists(atPath:dir.path) { try fm.moveItem(at:dir,to:dest); moved = true }
                    try run("COMMIT")
                } catch {
                    _ = try? run("ROLLBACK")
                    if moved {try? fm.moveItem(at:dest,to:dir)}
                    throw error
                }
            }
        default: throw Problem("Unsupported library operation.")
        }
        return true
    }

    // The view can read scans only through identifiers generated above.
    func resource(_ request:URL) -> URL? {
        let parts = request.pathComponents
        guard request.scheme == "rollcase", request.host == "library", parts.count == 3,
              UUID(uuidString:parts[1]) != nil,
              parts[2].range(of:#"^[0-9]{3,}(-preview|-display)?\.(jpg|jpeg|png|webp)$"#,options:.regularExpression) != nil else { return nil }
        let path = rolls.appendingPathComponent(parts[1]).appendingPathComponent(parts[2]).resolvingSymlinksInPath()
        return path.path.hasPrefix(rolls.resolvingSymlinksInPath().path+"/") ? path : nil
    }
}
