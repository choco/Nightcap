import AppKit

/// Shared row for an installed browser on macOS 27.3 and later (ADR-0012): icon, name, optional
/// Default chip, and trailing status or action. Used by onboarding, Settings and the floating
/// permission guide.
enum BrowserAccessRow {
    /// The browser's `.app` URL on disk, from its cached path or Launch Services.
    static func url(for browser: BrowserAccess) -> URL? {
        browser.path.map(URL.init(fileURLWithPath:))
            ?? NSWorkspace.shared.urlForApplication(withBundleIdentifier: browser.bundleId)
    }

    /// Standard `✓ Allowed` / `⊖ Not allowed` status view.
    static func statusView(allowed: Bool, color: NSColor = .nightcapSecondary, words: Wording = .system) -> NSView {
        let label = NSTextField(labelWithString: allowed ? words.allowed : words.notAllowed)
        label.font = .systemFont(ofSize: 12)
        label.textColor = color
        return NSStackView(.horizontal, [(allowed ? StateMark.ok : .off).view(), label], spacing: 6)
    }

    /// Builds a padded browser row with an optional `leading` view (such as a drag grip) and a
    /// custom `trailing` view (defaulting to the live Allowed / Not allowed status).
    static func view(
        _ browser: BrowserAccess,
        showDefault: Bool,
        iconSide: CGFloat = 20,
        nameSize: CGFloat = 13,
        nameWeight: NSFont.Weight = .regular,
        spacing: CGFloat = 8,
        insets: NSEdgeInsets = NSEdgeInsets(top: 8, left: 12, bottom: 8, right: 12),
        leading: NSView? = nil,
        trailing: NSView? = nil,
        words: Wording = .system
    ) -> NSView {
        let icon: NSView =
            if let url = url(for: browser) {
                NSImageView(icon: Apps.icon(at: url, side: iconSide), side: iconSide)
            } else {
                Tile(symbol: "globe")
            }
        let name = NSTextField(labelWithString: browser.name)
        name.font = .systemFont(ofSize: nameSize, weight: nameWeight)
        name.textColor = .labelColor
        name.lineBreakMode = .byTruncatingTail

        var parts: [NSView] = []
        if let leading { parts.append(leading) }
        parts.append(icon)
        parts.append(name)
        if showDefault, browser.isDefault {
            parts.append(Chip(words.defaultBrowser, tinted: false))
        }
        let spacer = NSView()
        spacer.setContentHuggingPriority(.defaultLow, for: .horizontal)
        parts.append(spacer)
        parts.append(trailing ?? statusView(allowed: browser.allowed, words: words))

        let line = NSStackView(.horizontal, parts, distribution: .fill, spacing: spacing)
        return Padded(line, top: insets.top, left: insets.left, bottom: insets.bottom, right: insets.right)
    }
}
