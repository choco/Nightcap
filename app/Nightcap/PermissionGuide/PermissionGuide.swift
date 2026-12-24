import AppKit
import NightcapCore
import os

/// A floating panel that stays visible beside System Settings while the user allows Nightcap for
/// their browsers on macOS 27.3 and later (ADR-0012). Built on `FloatingPanel`, so it floats over
/// System Settings without taking its focus, displays all three lookalike System Settings steps at
/// once, and lets the user drag any installed browser straight onto System Settings' file picker or
/// copy its path for ⌘⇧G.
final class PermissionGuide {
    private static let width: CGFloat = 356
    private static let padding: CGFloat = 16

    private let panel = FloatingPanel()
    private let words = Wording.system
    /// The supported browsers on this Mac, as it has them now.
    private let installedBrowsers: () -> [InstalledBrowser]
    private let openSystemSettings: () -> Void
    private let onClose: () -> Void
    private var flow: PermissionGuideFlow
    private var drawn: PermissionGuideFlow?

    init(
        _ snapshot: Snapshot,
        installedBrowsers: @escaping () -> [InstalledBrowser],
        openSystemSettings: @escaping () -> Void,
        onClose: @escaping () -> Void
    ) {
        flow = PermissionGuideFlow(snapshot, installedBrowsers: installedBrowsers())
        self.installedBrowsers = installedBrowsers
        self.openSystemSettings = openSystemSettings
        self.onClose = onClose
    }

    var isVisible: Bool { panel.isVisible }

    /// Shows the guide at the top right of the screen, out of System Settings' way.
    func show(_ snapshot: Snapshot, targetBundleId: String?) {
        flow.update(snapshot, installedBrowsers: installedBrowsers())
        flow.retarget(targetBundleId)
        let wasVisible = panel.isVisible
        draw()
        if !wasVisible { panel.moveUnderMenuBar() }
        panel.orderFrontRegardless()
    }

    /// Updates the guide to the grants as `snapshot` has them.
    func refresh(_ snapshot: Snapshot) {
        guard panel.isVisible else { return }
        flow.update(snapshot, installedBrowsers: installedBrowsers())
        guard flow != drawn else { return }
        draw()
    }

    func close() {
        guard panel.isVisible else { return }
        panel.close()
        onClose()
    }

    private func draw() {
        drawn = flow
        let view = content()
        panel.setContent(view)
        panel.fit(view.fittingSize)
    }

    private func content() -> NSView {
        let inner = Self.width - 2 * Self.padding
        let complete = flow.isComplete

        let eyebrow = NSTextField.label(
            flow.eyebrow(words: words), size: 11, weight: .semibold, color: .nightcapMoon, width: inner)
        eyebrow.setContentHuggingPriority(.required, for: .horizontal)
        var header: [NSView] = [eyebrow, NSView()]
        if !complete {
            header.append(
                NSButton.link(words.closeGuide, color: .secondaryLabelColor, actsOnFirstClick: true) { [weak self] in
                    self?.close()
                })
        }
        let top = NSStackView(.horizontal, header, distribution: .fill)

        let titleText = flow.title(words: words)
        let titleView: NSView =
            if complete {
                NSStackView(
                    .horizontal,
                    [
                        StateMark.ok.view(),
                        NSTextField.label(
                            titleText, size: 15, weight: .semibold, color: .labelColor, width: inner - 26),
                    ], spacing: 8)
            } else {
                NSTextField.label(titleText, size: 15, weight: .semibold, color: .labelColor, width: inner)
            }

        var views: [NSView] = [
            top,
            titleView,
            NSTextField.label(
                flow.body(words: words), size: 12, weight: .regular, color: .secondaryLabelColor, width: inner),
        ]

        if !complete {
            let steps = words.permissionGuideSteps(alreadyInList: flow.alreadyInList)
            let rows = zip(PermissionGuideFlow.Step.allCases, steps).map { step, text in
                stepRow(step: step, text: text, browser: flow.sampleBrowser, width: inner)
            }
            views.append(Group(rows: rows))

            if !flow.browsers.isEmpty {
                let sectionTitle = NSTextField.label(
                    words.yourBrowsersHelper, size: 11, weight: .semibold, color: .secondaryLabelColor, width: inner)
                let browserRows = flow.browsers.map { browser in
                    browserHelperRow(browser, showDefault: flow.browsers.count > 1)
                }
                let helper = NSStackView(.vertical, [sectionTitle, Group(rows: browserRows)], alignment: .leading)
                helper.spacing = 6
                helper.views.forEach { $0.widthAnchor.constraint(equalTo: helper.widthAnchor).isActive = true }
                views.append(helper)
            }
        }

        let aboveFooter = views.last!
        views.append(footer(complete: complete))

        let stack = NSStackView(
            .vertical, views, alignment: .leading,
            edgeInsets: NSEdgeInsets(top: 14, left: Self.padding, bottom: 14, right: Self.padding))
        stack.widthAnchor.constraint(equalToConstant: Self.width).isActive = true
        for view in views {
            view.widthAnchor.constraint(equalTo: stack.widthAnchor, constant: -2 * Self.padding).isActive = true
        }
        stack.setCustomSpacing(10, after: views[2])
        if views.count > 4 { stack.setCustomSpacing(12, after: views[3]) }
        stack.setCustomSpacing(12, after: aboveFooter)
        return stack
    }

    /// One numbered step with its compact lookalike macOS 27.3 visual directly underneath, always
    /// visible so the user can scan all three steps while working in System Settings.
    private func stepRow(
        step: PermissionGuideFlow.Step, text: String, browser: BrowserAccess?, width: CGFloat
    ) -> NSView {
        let badge = StepNumber(step.rawValue + 1)
        let label = NSTextField.label(
            text, size: 12, weight: .regular, color: .labelColor, width: width - 24 - 18 - 10)
        let header = NSStackView(.horizontal, [badge, label], alignment: .top, spacing: 10)
        let art = PermissionGuideArt.view(for: step, alreadyInList: flow.alreadyInList, browser: browser)
        let column = NSStackView(.vertical, [header, art], alignment: .leading, spacing: 8)
        return Padded(column, top: 9, left: 12, bottom: 9, right: 12)
    }

    /// One installed browser in the helper list: draggable onto System Settings' picker with a
    /// Copy Path button while unallowed, flipping live to Allowed once set to Always.
    private func browserHelperRow(_ browser: BrowserAccess, showDefault: Bool) -> NSView {
        let url = BrowserAccessRow.url(for: browser)
        var leading: NSView?
        if !browser.allowed, url != nil {
            let grip = NSImageView(
                image: NSImage(systemSymbolName: "line.3.horizontal", accessibilityDescription: nil)!
                    .withSymbolConfiguration(.init(pointSize: 10, weight: .regular))!)
            grip.contentTintColor = .tertiaryLabelColor
            grip.widthAnchor.constraint(equalToConstant: 12).isActive = true
            leading = grip
        }

        var copyButton: NSView?
        let trailing: NSView
        if browser.allowed {
            trailing = BrowserAccessRow.statusView(allowed: true, color: .secondaryLabelColor, words: words)
        } else if let path = url?.path {
            let copy = CapsuleButton(words.copyPath, .small) {}
            copy.actsOnFirstClick = true
            copy.toolTip = words.copyPathTooltip
            copy.onAction { [words, weak copy] in
                NSPasteboard.general.clearContents()
                NSPasteboard.general.setString(path, forType: .string)
                copy?.title = words.copied
                DispatchQueue.main.asyncAfter(deadline: .now() + 1.2) { [weak copy] in
                    copy?.title = words.copyPath
                }
            }
            copyButton = copy
            trailing = copy
        } else {
            trailing = BrowserAccessRow.statusView(allowed: false, color: .secondaryLabelColor, words: words)
        }

        let padded = BrowserAccessRow.view(
            browser, showDefault: showDefault, iconSide: 20, nameSize: 12, nameWeight: .medium,
            insets: NSEdgeInsets(top: 7, left: 10, bottom: 7, right: 10),
            leading: leading, trailing: trailing, words: words)
        guard !browser.allowed, let url else { return padded }
        return DraggableBrowserRow(url: url, content: padded, excludedFromDrag: copyButton)
    }

    /// System Settings opens automatically alongside the guide, so Open System Settings… stays a
    /// quiet fallback link at the left while Done takes the primary slot once a browser is allowed.
    private func footer(complete: Bool) -> NSView {
        var views: [NSView] = []
        if !complete {
            views.append(
                NSButton.link(words.openSystemSettings, color: .controlAccentColor, actsOnFirstClick: true) {
                    [openSystemSettings] in openSystemSettings()
                })
        }
        views.append(NSView())
        if flow.canFinish {
            let done = CapsuleButton(words.done, .primary) { [weak self] in self?.close() }
            done.actsOnFirstClick = true
            views.append(done)
        }
        return NSStackView(.horizontal, views, distribution: .fill, spacing: 8)
    }

    #if DEBUG
    func snapshot(target: String?) -> Data? {
        flow.retarget(target)
        let view = content()
        return SnapshotBackdrop.png(of: view, size: view.fittingSize)
    }
    #endif
}

/// An 18-point numbered circle matching `StateMark`'s size, for the guide's steps.
private final class StepNumber: NSView {
    private let number: Int

    init(_ number: Int) {
        self.number = number
        super.init(frame: .zero)
        widthAnchor.constraint(equalToConstant: 18).isActive = true
        heightAnchor.constraint(equalToConstant: 18).isActive = true
    }

    required init?(coder: NSCoder) {
        fatalError("not built from a nib")
    }

    override func draw(_ dirtyRect: NSRect) {
        effectiveAppearance.performAsCurrentDrawingAppearance {
            let circle = NSBezierPath(ovalIn: bounds.insetBy(dx: 0.5, dy: 0.5))
            NSColor.nightcapTile.setFill()
            circle.fill()
            NSColor.nightcapControlBorder.setStroke()
            circle.lineWidth = 0.5
            circle.stroke()
            let text = "\(number)" as NSString
            let attributes: [NSAttributedString.Key: Any] = [
                .font: NSFont.monospacedDigitSystemFont(ofSize: 11, weight: .semibold),
                .foregroundColor: NSColor.labelColor,
            ]
            let size = text.size(withAttributes: attributes)
            text.draw(
                at: NSPoint(x: bounds.midX - size.width / 2, y: bounds.midY - size.height / 2),
                withAttributes: attributes)
        }
    }
}

/// Wraps a browser row so dragging anywhere on it (apart from Copy Path) hands a link to its `.app`
/// directly to System Settings' `NSOpenPanel`, jumping the picker straight to that browser without
/// moving the floating panel.
private final class DraggableBrowserRow: NSView, NSDraggingSource {
    private let log = Logger(subsystem: Bundle.main.bundleIdentifier!, category: "permission-guide")
    private let url: URL
    private weak var excludedFromDrag: NSView?
    private var mouseDownPoint: NSPoint?

    init(url: URL, content: NSView, excludedFromDrag: NSView?) {
        self.url = url
        self.excludedFromDrag = excludedFromDrag
        super.init(frame: .zero)
        addPinned(content)
    }

    required init?(coder: NSCoder) {
        fatalError("not built from a nib")
    }

    override var mouseDownCanMoveWindow: Bool { false }

    override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }

    /// Captures clicks across the entire row (icon, label, grip, chip and spacing) so child views
    /// never swallow drags or trigger window movement, while letting buttons act normally.
    override func hitTest(_ point: NSPoint) -> NSView? {
        guard let hit = super.hitTest(point) else { return nil }
        var view: NSView? = hit
        while let current = view, current !== self {
            if current is NSButton { return hit }
            view = current.superview
        }
        return self
    }

    override func resetCursorRects() {
        var dragArea = bounds
        if let excluded = excludedFromDrag {
            let excludedFrame = convert(excluded.bounds, from: excluded)
            dragArea.size.width = max(0, excludedFrame.minX - dragArea.minX)
        }
        addCursorRect(dragArea, cursor: .openHand)
    }

    override func mouseDown(with event: NSEvent) {
        mouseDownPoint = convert(event.locationInWindow, from: nil)
    }

    override func mouseDragged(with event: NSEvent) {
        guard let origin = mouseDownPoint else { return }
        let current = convert(event.locationInWindow, from: nil)
        guard hypot(current.x - origin.x, current.y - origin.y) >= 3 else { return }
        mouseDownPoint = nil
        let link: URL
        do {
            link = try DragLink.to(url, in: FileManager.default.temporaryDirectory.appending(path: "Browsers"))
        } catch {
            log.error("couldn't link to \(self.url.path) to drag it: \(error)")
            return
        }
        let item = NSDraggingItem(pasteboardWriter: link as NSURL)
        let icon = Apps.icon(at: url, side: 32)
        item.setDraggingFrame(
            NSRect(x: current.x - 16, y: current.y - 16, width: 32, height: 32), contents: icon)
        beginDraggingSession(with: [item], event: event, source: self)
    }

    override func mouseUp(with event: NSEvent) {
        mouseDownPoint = nil
    }

    func draggingSession(_ session: NSDraggingSession, sourceOperationMaskFor context: NSDraggingContext)
        -> NSDragOperation
    {
        [.copy, .link]
    }
}
