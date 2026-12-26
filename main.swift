import AppKit
import WebKit

final class RollcaseApp:NSObject,NSApplicationDelegate {
    private var host: Host!
    private var window: NSWindow!
    private func menus() {
        let main = NSMenu()
        func menu(_ title:String) -> NSMenu {
            let m = NSMenu(title:title)
            let item = NSMenuItem()
            item.submenu = m; main.addItem(item)
            return m
        }
        let app = menu("Rollcase")
        app.addItem(withTitle:"About Rollcase",action:#selector(NSApplication.orderFrontStandardAboutPanel(_:)),keyEquivalent:"")
        app.addItem(.separator())
        app.addItem(withTitle:"Settings…",action:#selector(settings),keyEquivalent:",").target = self
        app.addItem(withTitle:"Show Library in Finder",action:#selector(folder),keyEquivalent:"").target = self
        app.addItem(.separator())
        app.addItem(withTitle:"Hide Rollcase",action:#selector(NSApplication.hide(_:)),keyEquivalent:"h")
        app.addItem(withTitle:"Quit Rollcase",action:#selector(NSApplication.terminate(_:)),keyEquivalent:"q")
        let file = menu("File")
        file.addItem(withTitle:"Import Roll…",action:#selector(startImport),keyEquivalent:"i").target = self
        file.addItem(withTitle:"Close Window",action:#selector(NSWindow.performClose(_:)),keyEquivalent:"w")
        let edit = menu("Edit")
        for (title,key,selector) in [("Undo","z","undo:"),("Redo","Z","redo:"),("Cut","x","cut:"),("Copy","c","copy:"),("Paste","v","paste:"),("Select All","a","selectAll:")] {
            edit.addItem(withTitle:title,action:NSSelectorFromString(selector),keyEquivalent:key)
        }
        let view = menu("View")
        for (title,key,id) in [("Darkroom Mode","d","theme"),("Filter Rolls…","f","filter"),("Contact Sheet…","k","sheet"),("Favorite Frames…","l","favorites")] {
            let item = view.addItem(withTitle:title,action:#selector(control(_:)),keyEquivalent:key)
            item.target = self; item.representedObject = id
        }
        view.addItem(withTitle:"Enter Full Screen",action:#selector(NSWindow.toggleFullScreen(_:)),keyEquivalent:"f").keyEquivalentModifierMask = [.control,.command]
        let win = menu("Window")
        win.addItem(withTitle:"Minimize",action:#selector(NSWindow.performMiniaturize(_:)),keyEquivalent:"m")
        win.addItem(withTitle:"Zoom",action:#selector(NSWindow.performZoom(_:)),keyEquivalent:"")
        NSApp.windowsMenu = win; NSApp.mainMenu = main
    }
    @objc private func folder(){ NSWorkspace.shared.open(host.archive.root) }
    @objc private func settings(){ send("help") }
    @objc private func startImport(){ send("import") }
    @objc private func control(_ sender:NSMenuItem){ if let id = sender.representedObject as? String {send(id)} }
    private func send(_ id:String) {
        window.makeKeyAndOrderFront(nil)
        host.view.evaluateJavaScript("window.command?.('\(id)')",completionHandler:nil)
    }
    func applicationDidFinishLaunching(_ notification:Notification) {
        do {
            let folder = try FileManager.default.url(for:.applicationSupportDirectory,in:.userDomainMask,appropriateFor:nil,create:true).appendingPathComponent("Rollcase",isDirectory:true)
            guard let resources = Bundle.main.resourceURL else {throw Problem("Missing Rollcase interface.")}
            host = Host(try Archive(folder),resources)
            menus()
            window = NSWindow(contentRect:host.view.frame,styleMask:[.titled,.resizable,.closable,.miniaturizable],backing:.buffered,defer:false)
            window.title = "Rollcase"; window.isReleasedWhenClosed = false
            window.contentMinSize = NSSize(width:820,height:600)
            window.contentView = host.view
            window.collectionBehavior = [.fullScreenPrimary]
            window.center(); window.setFrameAutosaveName("RollcaseLibrary")
            window.makeKeyAndOrderFront(nil); window.makeFirstResponder(host.view)
            host.load()
            NSApp.activate(ignoringOtherApps:true)
        } catch {
            NSAlert(error:error).runModal(); NSApp.terminate(nil)
        }
    }
    func applicationShouldHandleReopen(_ sender:NSApplication,hasVisibleWindows:Bool)->Bool {
        if !hasVisibleWindows {window?.makeKeyAndOrderFront(nil)}
        return true
    }
}
let app = NSApplication.shared
let delegate = RollcaseApp()
app.setActivationPolicy(.regular); app.delegate = delegate; app.run()
