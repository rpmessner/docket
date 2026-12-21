import AppKit
import ApplicationServices
import ImageIO
import ScreenCaptureKit
import UniformTypeIdentifiers

private struct Refusal: LocalizedError {
    let errorDescription: String?
    init(_ message: String) { errorDescription = message }
}

private func attribute<T>(_ item: AXUIElement, _ name: String) -> T? {
    var value: CFTypeRef?
    guard AXUIElementCopyAttributeValue(item, name as CFString, &value) == .success else { return nil }
    return value as? T
}

private func frame(_ item: AXUIElement) -> CGRect? {
    guard let position: AXValue = attribute(item, kAXPositionAttribute),
          let size: AXValue = attribute(item, kAXSizeAttribute) else { return nil }
    var origin = CGPoint.zero
    var extent = CGSize.zero
    guard AXValueGetValue(position, .cgPoint, &origin), AXValueGetValue(size, .cgSize, &extent),
          (16...256).contains(extent.width), (16...256).contains(extent.height),
          origin.x.isFinite, origin.y.isFinite else { return nil }
    return CGRect(origin: origin, size: extent).integral
}

private func descendants(_ item: AXUIElement, depth: Int) -> [AXUIElement] {
    guard depth > 0, let children: [AXUIElement] = attribute(item, kAXChildrenAttribute) else { return [] }
    return children + children.flatMap { descendants($0, depth: depth - 1) }
}

private func names(_ item: AXUIElement, _ title: String) -> Bool {
    (attribute(item, kAXTitleAttribute) as String?) == title
        || (attribute(item, kAXDescriptionAttribute) as String?) == title
}

private func dockList(_ dock: AXUIElement) throws -> AXUIElement {
    let roots = (attribute(dock, kAXChildrenAttribute) as [AXUIElement]?) ?? []
    let lists = roots.filter { (attribute($0, kAXRoleAttribute) as String?) == kAXListRole }
    guard lists.count == 1, let list = lists.first else { throw Refusal("Could not identify the Dock list.") }
    return list
}

private func dockTile(_ list: AXUIElement, _ title: String) throws -> CGRect {
    let matches = descendants(list, depth: 2).filter {
        (attribute($0, kAXSubroleAttribute) as String?) == "AXApplicationDockItem" && names($0, title)
    }
    guard matches.count == 1, let tile = matches.first, let rect = frame(tile) else {
        throw Refusal("Could not identify the scratch Dock tile. Make sure the Dock is showing and retry.")
    }
    return rect
}

private func switcherTile(_ dock: AXUIElement, excluding list: AXUIElement, title: String) -> CGRect? {
    let roots = (attribute(dock, kAXChildrenAttribute) as [AXUIElement]?) ?? []
    let matches = roots.filter { !CFEqual($0, list) }.flatMap { [$0] + descendants($0, depth: 4) }
        .filter { names($0, title) && (attribute($0, kAXSelectedAttribute) as Bool?) == true }
    guard matches.count == 1, let icon = matches.first else { return nil }
    return frame(icon)
}

struct BadgeCaptureWindow {
    let id: CGWindowID
    let owner: pid_t
    let layer: Int
    let frame: CGRect
}

func badgeCaptureWindow(
    _ windows: [BadgeCaptureWindow], owner: pid_t, tile: CGRect, excluding dockTile: CGRect?
) -> CGWindowID? {
    let dockLayer = Int(CGWindowLevelForKey(.dockWindow))
    let candidates = windows.filter { window in
        guard window.owner == owner, window.frame.contains(tile) else { return false }
        if let dockTile {
            return !window.frame.contains(dockTile)
        }
        // The Dock can use a display-sized host window even though its tiles are small.
        return window.layer == dockLayer
    }
    return candidates.count == 1 ? candidates.first?.id : nil
}

@available(macOS 14.2, *)
private func captureIcon(_ rect: CGRect, owner: pid_t, excluding excluded: CGRect?, to path: URL) async throws {
    let content = try await SCShareableContent.excludingDesktopWindows(true, onScreenWindowsOnly: true)
    let displays = content.displays.filter { $0.frame.contains(rect) }
    guard displays.count == 1, let display = displays.first else {
        if excluded == nil && displays.isEmpty {
            throw Refusal("The scratch Dock tile is off-screen. Make sure the Dock is showing and retry.")
        }
        throw Refusal("Could not locate the icon on one display.")
    }
    let windows = content.windows.compactMap { window -> BadgeCaptureWindow? in
        guard let app = window.owningApplication else { return nil }
        return BadgeCaptureWindow(id: window.windowID, owner: app.processID,
                                  layer: window.windowLayer, frame: window.frame)
    }
    guard let id = badgeCaptureWindow(windows, owner: owner, tile: rect, excluding: excluded),
          let window = content.windows.first(where: { $0.windowID == id }) else {
        throw Refusal("Could not isolate the icon in one Dock-owned window.")
    }
    let filter = SCContentFilter(display: display, including: [window])
    let scale = CGFloat(filter.pointPixelScale)
    let width = Int((rect.width * scale).rounded())
    let height = Int((rect.height * scale).rounded())
    guard (16...768).contains(width), (16...768).contains(height) else {
        throw Refusal("Refusing an image larger than an icon.")
    }
    let config = SCStreamConfiguration()
    config.sourceRect = rect.offsetBy(dx: -display.frame.minX, dy: -display.frame.minY)
    config.width = width
    config.height = height
    config.showsCursor = false
    let image = try await SCScreenshotManager.captureImage(contentFilter: filter, configuration: config)
    guard image.width == width, image.height == height,
          let png = CGImageDestinationCreateWithURL(path as CFURL, UTType.png.identifier as CFString, 1, nil) else {
        throw Refusal("The capture did not have the expected icon dimensions.")
    }
    CGImageDestinationAddImage(png, image, nil)
    guard CGImageDestinationFinalize(png) else { throw Refusal("Could not save the icon crop.") }
}

#if !DOCK_BADGE_SELECTION_TEST
@main
#endif
struct CaptureDockBadge {
    @MainActor
    static func main() async {
        do {
            guard #available(macOS 14.2, *) else { throw Refusal("Requires macOS 14.2 or later.") }
            try await run(CommandLine.arguments)
        } catch {
            FileHandle.standardError.write(Data("\(error.localizedDescription)\n".utf8))
            exit(1)
        }
    }

    @MainActor
    private static func restore(_ previous: pid_t, ifFront scratch: pid_t) {
        guard previous != scratch, NSWorkspace.shared.frontmostApplication?.processIdentifier == scratch else { return }
        _ = NSRunningApplication(processIdentifier: previous)?.activate(options: [])
    }

    @available(macOS 14.2, *)
    @MainActor
    private static func run(_ args: [String]) async throws {
        let workspace = NSWorkspace.shared
        if args.count == 2, args[1] == "--preflight" {
            guard AXIsProcessTrusted(), CGPreflightScreenCaptureAccess() else {
                throw Refusal("Requires existing Accessibility and Screen Recording access. No settings were changed.")
            }
            print(UserDefaults.standard.string(forKey: "AppleInterfaceStyle") == "Dark" ? "dark" : "light")
            return
        }
        if args.count == 2, args[1] == "--front", let front = workspace.frontmostApplication {
            print(front.processIdentifier)
            return
        }
        if args.count == 4, args[1] == "--restore", let previous = pid_t(args[2]), let scratch = pid_t(args[3]) {
            restore(previous, ifFront: scratch)
            return
        }
        guard args.count == 7, ["dock", "switcher"].contains(args[1]),
              let pid = pid_t(args[2]), let previous = pid_t(args[5]), pid > 1,
              let scratch = NSRunningApplication(processIdentifier: pid),
              scratch.executableURL?.resolvingSymlinksInPath() == URL(fileURLWithPath: args[3]).resolvingSymlinksInPath(),
              scratch.bundleIdentifier?.hasPrefix("org.docket.capture.") == true else {
            throw Refusal("Could not identify the scratch Docket app.")
        }
        defer { restore(previous, ifFront: pid) }
        let axApp = AXUIElementCreateApplication(pid)
        AXUIElementSetMessagingTimeout(axApp, 1)
        guard let window: AXUIElement = attribute(axApp, kAXMainWindowAttribute) else {
            throw Refusal("The scratch app has no main window.")
        }
        _ = scratch.activate(options: [])
        _ = AXUIElementPerformAction(window, kAXRaiseAction as CFString)
        try await Task.sleep(nanoseconds: 400_000_000)
        guard workspace.frontmostApplication?.processIdentifier == pid else {
            throw Refusal("The scratch window did not come to the front. No image was saved.")
        }
        let docks = NSRunningApplication.runningApplications(withBundleIdentifier: "com.apple.dock")
        guard docks.count == 1, let dock = docks.first else { throw Refusal("Could not identify the macOS Dock.") }
        let axDock = AXUIElementCreateApplication(dock.processIdentifier)
        AXUIElementSetMessagingTimeout(axDock, 1)
        let list = try dockList(axDock)
        let rect = try dockTile(list, args[4])
        let path = URL(fileURLWithPath: args[6])
        if args[1] == "dock" {
            try await captureIcon(rect, owner: dock.processIdentifier, excluding: nil, to: path)
            guard workspace.frontmostApplication?.processIdentifier == pid,
                  try dockTile(list, args[4]) == rect else {
                try? FileManager.default.removeItem(at: path)
                throw Refusal("The scratch tile moved or lost focus during capture.")
            }
            return
        }
        for _ in 0..<35 {
            if let icon = switcherTile(axDock, excluding: list, title: args[4]) {
                do {
                    try await captureIcon(icon, owner: dock.processIdentifier, excluding: rect, to: path)
                    if switcherTile(axDock, excluding: list, title: args[4]) == icon {
                        print("captured")
                        return
                    }
                    try? FileManager.default.removeItem(at: path)
                } catch {
                    print("The switcher icon could not be isolated. Badge visibility is unknown.")
                    return
                }
            }
            try await Task.sleep(nanoseconds: 200_000_000)
        }
        print("The switcher did not expose a selected scratch icon. Badge visibility is unknown.")
    }
}
