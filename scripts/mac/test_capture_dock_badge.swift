import CoreGraphics

@main
struct BadgeCaptureSelectionTest {
    static func main() {
        let display = CGRect(x: 0, y: 0, width: 1512, height: 982)
        let tile = CGRect(x: 690, y: 910, width: 64, height: 64)
        let windows = [20, 18, 0, -2147483624].enumerated().map { index, layer in
            BadgeCaptureWindow(id: CGWindowID(index + 1), owner: 101, layer: layer, frame: display)
        }
        let otherApp = BadgeCaptureWindow(id: 5, owner: 102, layer: 20, frame: display)
        precondition(badgeCaptureWindow(windows + [otherApp], owner: 101, tile: tile, excluding: nil) == 1,
                     "The full-screen Dock host should win over other layers and owners.")
        precondition(badgeCaptureWindow(Array(windows.dropFirst()), owner: 101, tile: tile, excluding: nil) == nil,
                     "Other layers must not substitute for the Dock host.")
        let hiddenTile = tile.offsetBy(dx: 0, dy: display.height)
        precondition(badgeCaptureWindow(windows, owner: 101, tile: hiddenTile, excluding: nil) == nil,
                     "A tile outside the host must not be captured.")
        let duplicate = BadgeCaptureWindow(id: 6, owner: 101, layer: 20, frame: display)
        precondition(badgeCaptureWindow(windows + [duplicate], owner: 101, tile: tile, excluding: nil) == nil,
                     "Ambiguous hosts must be refused.")
    }
}
