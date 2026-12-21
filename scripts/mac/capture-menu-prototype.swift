// Throwaway docket-e8q helper; only the frontmost scratch PID is driven.
import AppKit
import ApplicationServices
import ImageIO
import ScreenCaptureKit
import UniformTypeIdentifiers

private struct Refusal: LocalizedError {
    let errorDescription: String?
    init(_ message: String) { errorDescription = message }
}

private let menus = [
    ("docket-menu", "docket", ["Hide docket", "Quit docket"]),
    ("edit-menu", "Edit", ["Cut", "Copy", "Paste", "Select All"]),
    ("window-menu", "Window", ["Minimize", "Close Window"]),
]

private func attribute<T>(_ element: AXUIElement, _ name: String) -> T? {
    var value: CFTypeRef?
    guard AXUIElementCopyAttributeValue(element, name as CFString, &value) == .success else { return nil }
    return value as? T
}

private func frame(_ element: AXUIElement) -> CGRect? {
    guard let position: AXValue = attribute(element, kAXPositionAttribute),
          let size: AXValue = attribute(element, kAXSizeAttribute) else { return nil }
    var origin = CGPoint.zero
    var extent = CGSize.zero
    guard AXValueGetValue(position, .cgPoint, &origin),
          AXValueGetValue(size, .cgSize, &extent), extent.width > 0, extent.height > 0 else { return nil }
    return CGRect(origin: origin, size: extent)
}

@main
struct CaptureMenuPrototype {
    @MainActor
    static func main() async {
        do {
            guard #available(macOS 14.2, *) else { throw Refusal("Requires macOS 14.2 or later.") }
            guard AXIsProcessTrusted(), CGPreflightScreenCaptureAccess() else {
                throw Refusal("Requires existing Accessibility and Screen Recording access; no settings were changed.")
            }
            let args = CommandLine.arguments
            if args.count == 2, args[1] == "--preflight" {
                let style = UserDefaults.standard.string(forKey: "AppleInterfaceStyle")
                print(style == "Dark" ? "dark" : "light")
                return
            }
            guard args.count == 5, let pid = pid_t(args[1]), pid > 1,
                  let (_, name, expectedRows) = menus.first(where: { $0.0 == args[3] }) else {
                throw Refusal("Expected a scratch PID, executable, menu slug and PNG path.")
            }
            let executable = URL(fileURLWithPath: args[2]).resolvingSymlinksInPath()
            try await capture(pid, executable, name, expectedRows, URL(fileURLWithPath: args[4]))
        } catch {
            FileHandle.standardError.write(Data("\(error.localizedDescription)\n".utf8))
            exit(1)
        }
    }

    @available(macOS 14.2, *)
    @MainActor
    private static func capture(_ pid: pid_t, _ executable: URL, _ name: String,
                                _ expectedRows: [String], _ output: URL) async throws {
        func requireFront() throws {
            guard let front = NSWorkspace.shared.frontmostApplication,
                  front.processIdentifier == pid,
                  front.executableURL?.resolvingSymlinksInPath() == executable else {
                throw Refusal("The scratch Docket window must stay frontmost throughout capture.")
            }
        }
        try requireFront()
        let app = AXUIElementCreateApplication(pid)
        AXUIElementSetMessagingTimeout(app, 2)
        guard let window: AXUIElement = attribute(app, kAXMainWindowAttribute),
              let bar: AXUIElement = attribute(app, kAXMenuBarAttribute),
              let items: [AXUIElement] = attribute(bar, kAXChildrenAttribute),
              let screen = NSScreen.screens.first else {
            throw Refusal("No scratch window or native menu bar on the primary display.")
        }
        let itemsWithTitles = try menus.map { _, title, _ in
            guard let item = items.first(where: { (attribute($0, kAXTitleAttribute) as String?)?.lowercased() == title.lowercased() }),
                  let bounds = frame(item) else { throw Refusal("Could not find native menu \(title).") }
            return (title, item, bounds)
        }
        guard let (_, item, _) = itemsWithTitles.first(where: { $0.0 == name }),
              let titleEdge = itemsWithTitles.map({ $0.2.maxX }).max() else {
            throw Refusal("Could not locate \(name) in the menu bar.")
        }
        let barHeight = (screen.frame.maxY - screen.visibleFrame.maxY).rounded(.down)
        var origin = CGPoint(x: 0, y: barHeight)
        var size = CGSize(width: 980, height: 640)
        let region = CGRect(x: 0, y: 0, width: 540, height: 420)
        guard barHeight > 0, titleEdge < region.maxX, screen.frame.width >= size.width,
              screen.visibleFrame.height >= size.height,
              let axOrigin = AXValueCreate(.cgPoint, &origin), let axSize = AXValueCreate(.cgSize, &size),
              AXUIElementSetAttributeValue(window, kAXSizeAttribute as CFString, axSize) == .success,
              AXUIElementSetAttributeValue(window, kAXPositionAttribute as CFString, axOrigin) == .success else {
            throw Refusal("Use a primary display that fits a 980×640 pt window below a visible menu bar.")
        }
        try await Task.sleep(nanoseconds: 400_000_000)
        let content = try await SCShareableContent.excludingDesktopWindows(true, onScreenWindowsOnly: true)
        guard let display = content.displays.first(where: { $0.displayID == CGMainDisplayID() }),
              let appWindow = content.windows.first(where: { $0.owningApplication?.processID == pid && $0.windowLayer == 0 }),
              appWindow.frame == CGRect(origin: origin, size: size) else {
            throw Refusal("Could not resolve the fixed scratch window on the primary display.")
        }

        try requireFront()
        let pressed = AXUIElementPerformAction(item, kAXPressAction as CFString)
        guard pressed == .success || pressed == .cannotComplete else { throw Refusal("Could not open \(name).") }
        try await Task.sleep(nanoseconds: 400_000_000)
        guard let children: [AXUIElement] = attribute(item, kAXChildrenAttribute), let submenu = children.first,
              let rows: [AXUIElement] = attribute(submenu, kAXChildrenAttribute) else {
            throw Refusal("No accessible rows in \(name).")
        }
        let rowFrames = try expectedRows.map { title in
            guard let row = rows.first(where: { (attribute($0, kAXTitleAttribute) as String?) == title }),
                  let bounds = frame(row), region.contains(bounds), bounds.minY >= barHeight else {
                throw Refusal("\(name) is missing a visible row for \(title).")
            }
            return bounds
        }
        print("AX \(name): \(expectedRows.joined(separator: ", "))")

        let body = region.intersection(appWindow.frame)
        func requireUnobstructedMenu() throws {
            try requireFront()
            guard frame(window) == appWindow.frame else {
                throw Refusal("The scratch window moved during \(name) capture.")
            }
            guard let above = CGWindowListCopyWindowInfo([.optionOnScreenAboveWindow, .excludeDesktopElements],
                                                       appWindow.windowID) as? [[String: Any]] else {
                throw Refusal("Could not check which windows overlap the scratch capture.")
            }
            var sawPopup = false
            var blockers: [String] = []
            for metadata in above {
                guard let rect = metadata[kCGWindowBounds as String] as? [String: Any],
                      let bounds = CGRect(dictionaryRepresentation: rect as CFDictionary),
                      bounds.intersects(body),
                      (metadata[kCGWindowAlpha as String] as? Double ?? 1) > 0 else { continue }
                guard (metadata[kCGWindowOwnerPID as String] as? Int32) == pid else {
                    let owner = metadata[kCGWindowOwnerName as String] as? String ?? "unknown"
                    let layer = (metadata[kCGWindowLayer as String] as? Int).map { String($0) } ?? "unknown"
                    blockers.append("owner=\(String(reflecting: owner)) layer=\(layer) "
                                    + "bounds=(\(bounds.minX), \(bounds.minY), \(bounds.width), \(bounds.height))")
                    continue
                }
                sawPopup = sawPopup || rowFrames.allSatisfy {
                    bounds.contains(CGPoint(x: $0.midX, y: $0.midY))
                }
            }
            if !blockers.isEmpty {
                FileHandle.standardError.write(Data((blockers.joined(separator: "\n") + "\n").utf8))
                throw Refusal("Another window overlaps the scratch capture; no PNG saved for \(name).")
            }
            guard sawPopup else { throw Refusal("\(name) has rows, but its popup is not on screen.") }
        }
        try requireUnobstructedMenu()

        // A display crop preserves the system menu bar and popup in the same frame.
        // An app-only filter omits the native menu-bar layer even when its popup is present.
        let filter = SCContentFilter(display: display, excludingWindows: [])
        filter.includeMenuBar = true
        let scale = CGFloat(filter.pointPixelScale)
        let config = SCStreamConfiguration()
        config.sourceRect = region
        config.width = Int((region.width * scale).rounded())
        config.height = Int((region.height * scale).rounded())
        config.showsCursor = false
        let image = try await SCScreenshotManager.captureImage(contentFilter: filter, configuration: config)
        try requireUnobstructedMenu()
        try save(image, output: output, barHeight: barHeight * scale, titleEdge: ceil(titleEdge * scale))
    }

    private static func save(_ image: CGImage, output: URL, barHeight: CGFloat, titleEdge: CGFloat) throws {
        guard let canvas = CGContext(data: nil, width: image.width, height: image.height, bitsPerComponent: 8,
                                     bytesPerRow: 0, space: CGColorSpaceCreateDeviceRGB(),
                                     bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue) else {
            throw Refusal("Could not allocate the scratch screenshot.")
        }
        let width = CGFloat(image.width)
        let height = CGFloat(image.height)
        canvas.draw(image, in: CGRect(x: 0, y: 0, width: width, height: height))
        // Keep only the app titles in the bar, not the owner's system status items.
        canvas.clear(CGRect(x: titleEdge, y: height - barHeight, width: width - titleEdge, height: barHeight))
        guard let cropped = canvas.makeImage(),
              let png = CGImageDestinationCreateWithURL(output as CFURL, UTType.png.identifier as CFString, 1, nil) else {
            throw Refusal("Could not write \(output.lastPathComponent).")
        }
        CGImageDestinationAddImage(png, cropped, nil)
        guard CGImageDestinationFinalize(png) else { throw Refusal("Could not save \(output.lastPathComponent).") }
    }
}
