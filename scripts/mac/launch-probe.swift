// Window metadata only. Never ask for pixels or automate another app's UI.
import AppKit

let args = CommandLine.arguments
if args[1] == "running" {
    print(NSRunningApplication.runningApplications(withBundleIdentifier: args[2]).count)
} else if let pid = pid_t(args[2]), let app = NSRunningApplication(processIdentifier: pid) {
    if args[1] == "quit" {
        exit(app.terminate() ? 0 : 1)
    }
    guard let windows = CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements],
                                                   kCGNullWindowID) as? [[String: Any]] else { exit(1) }
    let visible = windows.filter {
        ($0[kCGWindowOwnerPID as String] as? Int32) == pid &&
        ($0[kCGWindowLayer as String] as? Int) == 0
    }
    print(NSWorkspace.shared.frontmostApplication?.processIdentifier ?? -1, visible.count)
} else {
    print("gone")
}
