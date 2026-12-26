import AppKit
import WebKit
@main struct Smoke {
    static var host:Host!
    static var window:NSWindow!
    static var checks=0
    static var base:URL!
    static func main() throws {
        let app = NSApplication.shared
        app.setActivationPolicy(.accessory)
        base = FileManager.default.temporaryDirectory.appendingPathComponent("Rollcase-QA-"+UUID().uuidString)
        let archive = try Archive(base)
        let resources = URL(fileURLWithPath:CommandLine.arguments[1],isDirectory:true)
        host = Host(archive,resources)
        let early = "window.issues=[];window.addEventListener('error',e=>issues.push([e.message,e.filename,e.lineno]));window.addEventListener('unhandledrejection',e=>issues.push(String(e.reason)));"
        host.view.configuration.userContentController.addUserScript(WKUserScript(source:early,injectionTime:.atDocumentStart,forMainFrameOnly:true))
        window = NSWindow(contentRect:host.view.frame,styleMask:[.borderless],backing:.buffered,defer:false)
        window.contentView = host.view
        host.load()
        poll()
        DispatchQueue.main.asyncAfter(deadline:.now()+35) { print("Timeout");exit(1) }
        app.run()
    }
    static func poll(){
        DispatchQueue.main.asyncAfter(deadline:.now()+0.25) {
            checks += 1
            host.view.evaluateJavaScript("JSON.stringify([document.body?.dataset?.ready,window.issues,document.body?.innerText.slice(0,200)])") {result,error in
                if let result = result as? String,result.hasPrefix("[\"true\"") {
                    print(result); runTest();return
                }
                if checks>=20 {print(result ?? "nil",error ?? "");exit(1)}
                poll()
            }
        }
    }
    static func runTest(){
        let js = (try? String(contentsOfFile:"Tests/ui.js",encoding:.utf8)) ?? "return [rolls.length, document.querySelectorAll('.roll').length];"
        host.view.callAsyncJavaScript(js,arguments:[:],in:nil,in:.page) { result in
            print(result)
            try? FileManager.default.removeItem(at:base)
            switch result {case .success:exit(0);case .failure:exit(1)}
        }
    }
}
