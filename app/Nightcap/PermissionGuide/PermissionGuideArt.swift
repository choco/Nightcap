import AppKit

/// Compact lookalike macOS 27.3 System Settings visuals shown inline under every step of the
/// floating permission guide, drawn in the system's own colours (light and dark) using `Paint` and
/// `Ring` (design/README.md, "In the app").
enum PermissionGuideArt {
    private static var words: Wording { .system }
    private static let width: CGFloat = 296

    /// The app's display name as macOS lists it in System Settings ("Nightcap" or "Nightcap Dev").
    private static var appName: String {
        Bundle.main.object(forInfoDictionaryKey: "CFBundleDisplayName") as? String ?? "Nightcap"
    }

    static func view(
        for step: PermissionGuideFlow.Step,
        alreadyInList: Bool,
        browser: BrowserAccess?
    ) -> NSView {
        switch step {
        case .openApp:
            alreadyInList ? openInfoButton() : addFromRecentlyRequested()
        case .addBrowsers:
            addBrowsers(browser: browser)
        case .setAlways:
            changeAskFirstToAlways(browser: browser)
        }
    }

    // MARK: Step 1 (first time): + › Recently Requested › Nightcap → Choose Apps

    private static func addFromRecentlyRequested() -> NSView {
        let size = NSSize(width: width, height: 74)
        let menu = NSRect(x: 6, y: 20, width: 148, height: 50)
        let nightcapItem = NSRect(x: menu.minX + 5, y: menu.maxY - 21, width: menu.width - 10, height: 17)
        let chooseApps = NSRect(x: 184, y: 30, width: 102, height: 22)
        let view = Drawn(size) { bounds in
            // Bottom + | - bar of System & App Protection Override.
            let bar = NSRect(x: 0, y: 0, width: bounds.width, height: 22)
            Paint.rounded(bar, 7, .nightcapWindow, stroke: .nightcapSeparator)
            Paint.glyph("plus", 9.5, .labelColor, centredAt: NSPoint(x: 16, y: 11))
            NSColor.nightcapSeparator.setFill()
            NSRect(x: 27, y: 6, width: 0.5, height: 10).fill()
            Paint.glyph("minus", 9.5, .nightcapGrey, centredAt: NSPoint(x: 38, y: 11))

            // Popover menu under +.
            Paint.lifted { Paint.rounded(menu, 8, Paint.menu, stroke: .nightcapSeparator) }
            Paint.text(
                words.recentlyRequestedLabel, .systemFont(ofSize: 8.5, weight: .medium), .nightcapSecondary,
                at: NSPoint(x: menu.minX + 9, y: menu.minY + 6))
            Paint.rounded(nightcapItem, 5, NSColor.controlAccentColor.withAlphaComponent(0.14))
            NSApp.applicationIconImage.draw(
                in: NSRect(x: nightcapItem.minX + 4, y: nightcapItem.minY + 1.5, width: 14, height: 14))
            Paint.text(
                appName, .systemFont(ofSize: 9.5, weight: .semibold), .labelColor,
                at: NSPoint(x: nightcapItem.minX + 22, y: nightcapItem.minY + 2))

            // Arrow to Choose Apps pill.
            Paint.glyph("arrow.right", 10, .nightcapSecondary, centredAt: NSPoint(x: 169, y: chooseApps.midY))
            Paint.lifted { Paint.rounded(chooseApps, 11, .controlAccentColor) }
            Paint.text(
                words.chooseAppsLabel, .systemFont(ofSize: 10, weight: .semibold), .white,
                centredAt: NSPoint(x: chooseApps.midX, y: chooseApps.midY))
            Paint.text(
                words.notYourWholeMac, .systemFont(ofSize: 9), .nightcapSecondary,
                centredAt: NSPoint(x: chooseApps.midX, y: chooseApps.maxY + 10))
        }
        view.addSubview(Ring(around: nightcapItem.insetBy(dx: -2, dy: -2), radius: 6))
        return view
    }

    // MARK: Step 1 (already in list): Click ⓘ next to Nightcap

    private static func openInfoButton() -> NSView {
        let size = NSSize(width: width, height: 42)
        let infoRect = NSRect(x: size.width - 28, y: 11, width: 20, height: 20)
        let view = Drawn(size) { bounds in
            let row = NSRect(x: 0, y: 2, width: bounds.width, height: 38)
            Paint.rounded(row, 8, .nightcapWindow, stroke: .nightcapSeparator)
            NSApp.applicationIconImage.draw(in: NSRect(x: 10, y: 9, width: 24, height: 24))
            Paint.text(appName, .systemFont(ofSize: 11, weight: .medium), .labelColor, at: NSPoint(x: 40, y: 9))
            Paint.text(
                words.chooseAppsLabel, .systemFont(ofSize: 9.5), .nightcapSecondary, at: NSPoint(x: 40, y: 23))
            Paint.glyph(
                "info.circle", 13, .controlAccentColor,
                centredAt: NSPoint(x: infoRect.midX, y: infoRect.midY))
        }
        view.addSubview(Ring(around: infoRect.insetBy(dx: -2, dy: -2), radius: 12))
        return view
    }

    // MARK: Step 2: Click + or drag a browser straight onto the picker

    private static func addBrowsers(browser: BrowserAccess?) -> NSView {
        let size = NSSize(width: width, height: 46)
        let plusRect = NSRect(x: 8, y: 12, width: 22, height: 22)
        let browserName = browser?.name ?? "Safari"
        let icon = browserIcon(browser)
        let view = Drawn(size) { bounds in
            let picker = NSRect(x: 0, y: 4, width: 162, height: 38)
            Paint.rounded(picker, 8, .nightcapWindow, stroke: .nightcapSeparator)
            Paint.glyph("plus", 11, .controlAccentColor, centredAt: NSPoint(x: plusRect.midX, y: plusRect.midY))
            NSColor.nightcapSeparator.setFill()
            NSRect(x: 34, y: 12, width: 0.5, height: 22).fill()

            let dropZone = NSRect(x: 42, y: 10, width: picker.width - 50, height: 26)
            Paint.rounded(
                dropZone, 6, NSColor.controlAccentColor.withAlphaComponent(0.08),
                stroke: NSColor.controlAccentColor.withAlphaComponent(0.45))
            Paint.text(
                words.dragHereHint, .systemFont(ofSize: 9.5, weight: .medium), .controlAccentColor,
                centredAt: NSPoint(x: dropZone.midX, y: dropZone.midY))

            Paint.glyph("arrow.left", 10, .nightcapSecondary, centredAt: NSPoint(x: 177, y: 23))
            let chip = NSRect(x: 192, y: 8, width: bounds.width - 192, height: 30)
            Paint.lifted { Paint.rounded(chip, 8, .nightcapGroup, stroke: .nightcapSeparator) }
            if let icon {
                icon.draw(
                    in: NSRect(x: chip.minX + 7, y: chip.minY + 6, width: 18, height: 18), from: .zero,
                    operation: .sourceOver, fraction: 1, respectFlipped: true, hints: nil)
            } else {
                Paint.rounded(NSRect(x: chip.minX + 7, y: chip.minY + 6, width: 18, height: 18), 5, .nightcapTile)
            }
            Paint.text(
                browserName, .systemFont(ofSize: 10.5, weight: .medium), .labelColor,
                at: NSPoint(x: chip.minX + 30, y: chip.minY + 8))
        }
        view.addSubview(Ring(around: plusRect.insetBy(dx: -1, dy: -1), radius: 12))
        return view
    }

    // MARK: Step 3: Change Ask First → Always

    private static func changeAskFirstToAlways(browser: BrowserAccess?) -> NSView {
        let size = NSSize(width: width, height: 42)
        let browserName = browser?.name ?? "Safari"
        let icon = browserIcon(browser)
        let alwaysPill = NSRect(x: size.width - 74, y: 11, width: 66, height: 20)
        let askPill = NSRect(x: alwaysPill.minX - 80, y: 11, width: 62, height: 20)
        let view = Drawn(size) { bounds in
            let row = NSRect(x: 0, y: 2, width: bounds.width, height: 38)
            Paint.rounded(row, 8, .nightcapWindow, stroke: .nightcapSeparator)
            if let icon {
                icon.draw(
                    in: NSRect(x: 10, y: 11, width: 20, height: 20), from: .zero,
                    operation: .sourceOver, fraction: 1, respectFlipped: true, hints: nil)
            } else {
                Paint.rounded(NSRect(x: 10, y: 11, width: 20, height: 20), 5, .nightcapTile)
            }
            Paint.text(browserName, .systemFont(ofSize: 11, weight: .medium), .labelColor, at: NSPoint(x: 36, y: 14))

            Paint.rounded(askPill, 10, .nightcapTile)
            Paint.text(
                words.askFirstChoice, .systemFont(ofSize: 9.5), .nightcapSecondary,
                centredAt: NSPoint(x: askPill.midX, y: askPill.midY))
            Paint.glyph(
                "arrow.right", 9, .nightcapSecondary,
                centredAt: NSPoint(x: (askPill.maxX + alwaysPill.minX) / 2, y: alwaysPill.midY))
            Paint.rounded(alwaysPill, 10, .controlAccentColor)
            Paint.text(
                words.alwaysChoice, .systemFont(ofSize: 10, weight: .semibold), .white,
                centredAt: NSPoint(x: alwaysPill.midX - 5, y: alwaysPill.midY))
            Paint.glyph(
                "chevron.up.chevron.down", 7.5, .white,
                centredAt: NSPoint(x: alwaysPill.maxX - 10, y: alwaysPill.midY))
        }
        view.addSubview(Ring(around: alwaysPill.insetBy(dx: -2, dy: -2), radius: 12))
        return view
    }

    private static func browserIcon(_ browser: BrowserAccess?) -> NSImage? {
        let url =
            browser.flatMap(BrowserAccessRow.url(for:))
            ?? NSWorkspace.shared.urlForApplication(withBundleIdentifier: "com.apple.Safari")
        return url.map { Apps.icon(at: $0, side: 20) }
    }
}
