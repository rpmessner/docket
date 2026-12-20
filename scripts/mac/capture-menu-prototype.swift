// Throwaway docket-e8q helper. Input and window capture are scoped to the scratch PID.
import AppKit
import ApplicationServices
import ImageIO
import ScreenCaptureKit
import UniformTypeIdentifiers

private struct Refusal: LocalizedError {
    let errorDescription: String?
    init(_ message: String) { errorDescription = message }
}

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

@available(macOS 14.2, *)
private func shot(_ rect: CGRect, _ filter: SCContentFilter) async throws -> CGImage {
    let config = SCStreamConfiguration()
    let scale = CGFloat(filter.pointPixelScale)
    config.sourceRect = rect
    config.width = Int((rect.width * scale).rounded())
    config.height = Int((rect.height * scale).rounded())
    config.showsCursor = false
    config.includeChildWindows = true
    return try await SCScreenshotManager.captureImage(contentFilter: filter, configuration: config)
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
            guard UserDefaults.standard.string(forKey: "AppleInterfaceStyle") != "Dark" else {
                throw Refusal("Light-only capture: the Mac is currently in Dark appearance; no settings were changed.")
            }
            let args = CommandLine.arguments
            if args.count == 2, args[1] == "--preflight" { return }
            guard args.count == 4, let pid = pid_t(args[1]), pid > 1 else {
                throw Refusal("Missing scratch PID, executable, or output directory.")
            }
            let executable = URL(fileURLWithPath: args[2]).resolvingSymlinksInPath()
            try await capture(pid, executable, URL(fileURLWithPath: args[3], isDirectory: true))
        } catch {
            FileHandle.standardError.write(Data("\(error.localizedDescription)\n".utf8))
            exit(1)
        }
    }

    @available(macOS 14.2, *)
    @MainActor
    private static func capture(_ pid: pid_t, _ executable: URL, _ output: URL) async throws {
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
        let barHeight = (screen.frame.maxY - screen.visibleFrame.maxY).rounded(.down)
        var origin = CGPoint(x: 0, y: barHeight)
        var size = CGSize(width: 980, height: 640)
        guard barHeight > 0, screen.frame.width >= size.width,
              screen.visibleFrame.height >= size.height,
              let axOrigin = AXValueCreate(.cgPoint, &origin), let axSize = AXValueCreate(.cgSize, &size),
              AXUIElementSetAttributeValue(window, kAXSizeAttribute as CFString, axSize) == .success,
              AXUIElementSetAttributeValue(window, kAXPositionAttribute as CFString, axOrigin) == .success else {
            throw Refusal("Use a primary display that fits a 980×640 pt window below a visible menu bar.")
        }
        try await Task.sleep(nanoseconds: 400_000_000)

        let content = try await SCShareableContent.excludingDesktopWindows(true, onScreenWindowsOnly: true)
        guard let display = content.displays.first(where: { $0.displayID == CGMainDisplayID() }),
              let scratch = content.applications.first(where: { $0.processID == pid }),
              let appWindow = content.windows.first(where: { $0.owningApplication?.processID == pid && $0.windowLayer == 0 }),
              appWindow.frame.size == size, appWindow.frame.origin == origin else {
            throw Refusal("Could not resolve the fixed scratch window on the primary display.")
        }
        let menus = [("docket", "docket-menu"), ("Edit", "edit-menu"), ("Window", "window-menu")]
        let targets = try menus.map { name, slug in
            guard let item = items.first(where: { (attribute($0, kAXTitleAttribute) as String?)?.lowercased() == name.lowercased() }),
                  let bounds = frame(item) else { throw Refusal("Could not find native menu \(name).") }
            return (name, slug, item, bounds)
        }
        let rightEdge = targets.map { $0.3.maxX }.max()?.rounded(.up) ?? 0
        guard rightEdge > 0, rightEdge <= size.width else { throw Refusal("Unexpected menu bar geometry.") }
        // A window-ID-only shot drops AppKit's separate menu popup. Include only the scratch app
        // and the left strip of the system menu bar; never capture full-display pixels or status items.
        let filter = SCContentFilter(display: display, including: [scratch], exceptingWindows: [])
        let barRect = CGRect(x: 0, y: 0, width: rightEdge, height: barHeight)
        for (name, slug, item, _) in targets {
            try requireFront()
            let pressed = AXUIElementPerformAction(item, kAXPressAction as CFString)
            guard pressed == .success || pressed == .cannotComplete else { throw Refusal("Could not open \(name).") }
            try await Task.sleep(nanoseconds: 400_000_000)
            guard let children: [AXUIElement] = attribute(item, kAXChildrenAttribute), let submenu = children.first,
                  let rows: [AXUIElement] = attribute(submenu, kAXChildrenAttribute),
                  let first = rows.first, frame(first) != nil else { throw Refusal("Could not confirm \(name) opened.") }
            try requireFront()
            filter.includeMenuBar = true
            let top = try await shot(barRect, filter)
            try requireFront()
            filter.includeMenuBar = false
            let body = try await shot(appWindow.frame, filter)
            try requireFront()
            let height = body.height + top.height
            guard let canvas = CGContext(data: nil, width: body.width, height: height, bitsPerComponent: 8,
                                         bytesPerRow: 0, space: CGColorSpaceCreateDeviceRGB(),
                                         bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue) else {
                throw Refusal("Could not allocate the scratch screenshot.")
            }
            canvas.draw(body, in: CGRect(x: 0, y: 0, width: body.width, height: body.height))
            canvas.draw(top, in: CGRect(x: 0, y: body.height, width: top.width, height: top.height))
            guard let image = canvas.makeImage(),
                  let png = CGImageDestinationCreateWithURL(output.appendingPathComponent("\(slug).png") as CFURL,
                                                           UTType.png.identifier as CFString, 1, nil) else {
                throw Refusal("Could not write \(slug).png.")
            }
            CGImageDestinationAddImage(png, image, nil)
            guard CGImageDestinationFinalize(png) else { throw Refusal("Could not save \(slug).png.") }
            if AXUIElementPerformAction(submenu, kAXCancelAction as CFString) != .success {
                // Escape goes only to the scratch process, never to the desktop event stream.
                CGEvent(keyboardEventSource: nil, virtualKey: 53, keyDown: true)?.postToPid(pid)
                CGEvent(keyboardEventSource: nil, virtualKey: 53, keyDown: false)?.postToPid(pid)
            }
        }
    }
}
