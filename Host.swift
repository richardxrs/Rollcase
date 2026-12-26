import AppKit
@preconcurrency import WebKit
import AVFoundation
import UniformTypeIdentifiers

// Use short local macOS feedback samples, with volume set per player.
final class Transport {
    private let clicks: [AVAudioPlayer]
    private let pawls: [AVAudioPlayer]
    private let rub: [AVAudioPlayer]
    private var generation = 0
    private var last = 0.0
    init() {
        func players(_ files:[String], _ volume:Float) -> [AVAudioPlayer] {
            let base = "/System/Library/PrivateFrameworks/ScreenReader.framework/Versions/A/Resources/Sounds/"
            for name in files {
                let url = URL(fileURLWithPath:name.hasPrefix("/") ? name : base+name+".aiff")
                let results = (0..<3).compactMap { _ -> AVAudioPlayer? in
                    guard let player = try? AVAudioPlayer(contentsOf:url) else {return nil}
                    player.enableRate = true; player.volume = volume; player.prepareToPlay()
                    return player
                }
                if !results.isEmpty {return results}
            }
            return []
        }
        clicks = players(["ClickFast","SingleClick","/System/Library/Sounds/Pop.aiff"],0.12)
        pawls = players(["ClickFast","BrailleChordClockTick","/System/Library/Sounds/Pop.aiff"],0.065)
        rub = players(["DragShort","ScrollPage","/System/Library/Sounds/Morse.aiff"],0.24)
    }
    private func play(_ group:[AVAudioPlayer], _ rate:Float) {
        guard let p = group.first(where:{!$0.isPlaying}) else {return}
        p.currentTime = 0; p.rate = rate; p.play()
    }
    func trigger(_ event:String, _ length:Double) {
        if event == "tick" {
            let now = ProcessInfo.processInfo.systemUptime
            if now-last > 0.055 { play(clicks,0.90); last = now }
            return
        }
        generation += 1
        if event == "stop" { for p in clicks+pawls+rub {p.stop()}; return }
        let current = generation, reverse = event == "rewind"
        let n = max(6,min(34,Int(length/(reverse ? 54 : 72))))
        for i in 0..<n {
            let fraction = Double(i)/Double(n-1)
            let at = 0.5 + asin(2*fraction-1)/Double.pi
            DispatchQueue.main.asyncAfter(deadline:.now() + (0.035+at*0.90)*length/1000) { [weak self] in
                guard let self = self, self.generation == current else {return}
                let speed = Float(sin(at * .pi))
                self.play(self.pawls,(reverse ? 0.94 : 0.7)+speed*0.37+(i%2 == 0 ? 0.04 : 0))
                if i%3 == 0 && i<n-1 { self.play(self.rub,0.78+speed*0.35) }
                if i == n-1 { self.play(self.clicks,0.74) }
            }
        }
    }
}
final class Assets: NSObject, WKURLSchemeHandler {
    let archive:Archive
    private var active = Set<ObjectIdentifier>()
    private let queue = DispatchQueue(label:"rollcase.images",qos:.userInitiated,attributes:.concurrent)
    init(_ archive:Archive) {self.archive = archive}
    func webView(_ webView:WKWebView, start task:WKURLSchemeTask) {
        guard let url = task.request.url, let file = archive.resource(url) else {
            task.didFailWithError(URLError(.badURL)); return
        }
        let key = ObjectIdentifier(task)
        active.insert(key)
        queue.async {
            let data = try? Data(contentsOf:file,options:.mappedIfSafe)
            DispatchQueue.main.async {
                guard self.active.remove(key) != nil else { return }
                guard let data = data else { task.didFailWithError(URLError(.fileDoesNotExist)); return }
                let mime = UTType(filenameExtension:file.pathExtension)?.preferredMIMEType ?? "image/jpeg"
                task.didReceive(URLResponse(url:url,mimeType:mime,expectedContentLength:data.count,textEncodingName:nil))
                task.didReceive(data); task.didFinish()
            }
        }
    }
    func webView(_ webView:WKWebView, stop task:WKURLSchemeTask) { active.remove(ObjectIdentifier(task)) }
}
final class Host: NSObject, WKUIDelegate, WKNavigationDelegate, WKScriptMessageHandlerWithReply {
    let archive: Archive
    private let queue = DispatchQueue(label:"rollcase.catalogue",qos:.userInitiated)
    private lazy var transport = Transport()
    var view: WKWebView!
    let resources:URL
    init(_ archive:Archive,_ resources:URL) {
        self.archive = archive; self.resources = resources
        super.init()
        let config = WKWebViewConfiguration()
        config.setURLSchemeHandler(Assets(archive),forURLScheme:"rollcase")
        config.websiteDataStore = .nonPersistent()
        config.userContentController.addScriptMessageHandler(self,contentWorld:.page,name:"library")
        view = WKWebView(frame:.init(x:0,y:0,width:1190,height:772),configuration:config)
        view.uiDelegate = self; view.navigationDelegate = self
        view.allowsBackForwardNavigationGestures = false
        view.allowsMagnification = false
    }
    func load() { view.loadFileURL(resources.appendingPathComponent("index.html"),allowingReadAccessTo:resources) }
    func userContentController(_ userContentController:WKUserContentController,didReceive message:WKScriptMessage,replyHandler:@escaping (Any?,String?)->Void) {
        guard message.frameInfo.isMainFrame, let args = message.body as? Row, let op = args["op"] as? String else {
            replyHandler(nil,"Unsupported message.");return
        }
        switch op {
        case "sound":
            transport.trigger(args["event"] as? String ?? "tick", args["duration"] as? Double ?? 0)
            replyHandler(true,nil)
        case "folder":
            NSWorkspace.shared.open(archive.root); replyHandler(true,nil)
        case "appearance":
            let dark = args["dark"] as? Bool == true
            view.window?.appearance = NSAppearance(named:dark ? .darkAqua : .aqua)
            view.underPageBackgroundColor = dark ? NSColor(calibratedRed:0.085,green:0.065,blue:0.059,alpha:1) : .white
            replyHandler(true,nil)
        case "saveSheet":
            guard let base64 = args["jpeg"] as? String, let image = Data(base64Encoded:base64), let window = view.window else {
                replyHandler(nil,"Unable to create contact sheet.");return
            }
            let panel = NSSavePanel()
            panel.allowedContentTypes = [.jpeg]; panel.nameFieldStringValue = "Contact Sheet.jpg"
            panel.beginSheetModal(for:window) { answer in
                guard answer == .OK, let dest = panel.url else {replyHandler(false,nil);return}
                do {try image.write(to:dest,options:.atomic);replyHandler(true,nil)}
                catch {replyHandler(nil,error.localizedDescription)}
            }
        case "preview":
            guard let text = args["src"] as? String, let url = URL(string:text) else {replyHandler(nil,"Invalid preview.");return}
            let file:URL?
            if url.isFileURL && url.resolvingSymlinksInPath().path.hasPrefix(resources.appendingPathComponent("photos").resolvingSymlinksInPath().path+"/") && url.pathExtension == "jpg" {file = url}
            else {file = archive.resource(url)}
            guard let file = file, let data = try? Data(contentsOf:file) else {replyHandler(nil,"Unreadable preview.");return}
            replyHandler(data.base64EncodedString(),nil)
        default:
            queue.async { [archive] in
                do {
                    let result = try autoreleasepool { try archive.perform(args) }
                    DispatchQueue.main.async { replyHandler(result,nil) }
                } catch { DispatchQueue.main.async { replyHandler(nil,error.localizedDescription) } }
            }
        }
    }
    func webView(_ webView:WKWebView,runOpenPanelWith parameters:WKOpenPanelParameters,initiatedByFrame frame:WKFrameInfo,completionHandler:@escaping ([URL]?)->Void) {
        guard let window = webView.window else {completionHandler(nil);return}
        let panel = NSOpenPanel()
        panel.allowsMultipleSelection = parameters.allowsMultipleSelection
        panel.allowedContentTypes = [.jpeg,.png,.webP,.tiff,.heic,.heif]
        panel.canChooseDirectories = false; panel.prompt = "Select scans"
        panel.beginSheetModal(for:window) {answer in completionHandler(answer == .OK ? panel.urls : nil)}
    }
    func webView(_ webView:WKWebView,decidePolicyFor action:WKNavigationAction,decisionHandler:@escaping (WKNavigationActionPolicy)->Void) {
        if let url = action.request.url {
            if url.isFileURL && url.standardizedFileURL == resources.appendingPathComponent("index.html").standardizedFileURL {decisionHandler(.allow);return}
            if action.navigationType == .linkActivated && url.scheme == "https" && url.host == "unsplash.com" { NSWorkspace.shared.open(url) }
        }
        decisionHandler(.cancel)
    }
    private var lastCrash:Date?
    func webViewWebContentProcessDidTerminate(_ webView: WKWebView) {
        if let crash = lastCrash, Date().timeIntervalSince(crash)<8 {
            showError("The interface stopped unexpectedly. Quit Rollcase and reopen it.")
            return
        }
        lastCrash = Date()
        load()
    }
    private func showError(_ text:String) {
        guard let window = view.window, window.isVisible, window.attachedSheet == nil else {return}
        let alert = NSAlert()
        alert.messageText = "Rollcase couldn’t open the library view"
        alert.informativeText = text
        alert.beginSheetModal(for:window,completionHandler:nil)
    }
    func webView(_ webView:WKWebView,didFailProvisionalNavigation navigation:WKNavigation!,withError error:Error) {
        showError(error.localizedDescription)
    }
}
