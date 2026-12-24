import AppKit
import KeyboardShortcuts
import NightcapCore

/// Nightcap's menu-bar item. `Menu` decides what it shows from the core's snapshot; this only
/// draws it, rebuilding the menu each time it opens, and sends the chosen command to the core.
final class StatusMenu: NSObject, NSMenuDelegate {
    private let item = NSStatusBar.system.statusItem(withLength: NSStatusItem.squareLength)
    /// The core's latest snapshot, which the menu takes as it opens.
    private let current: () -> Snapshot
    private let accessibilityScope: () -> AccessibilityScope
    private let icons: SiteIcons
    private let words = Wording.system
    private let choose: (Command) -> Void
    private let allowBrowser: (_ bundleId: String) -> Void
    /// Opens Settings: on the problem's tab for the problem line, on the last tab otherwise.
    private let openSettings: (_ onProblem: Bool) -> Void
    private let onOpen: () -> Void
    private let onClose: () -> Void
    /// What the open menu shows, so `refresh(_:)` redraws it only when that changed.
    private var shown: Menu?
    /// What the icon shows, so `refresh(_:)` redraws it only when that changed.
    private var drawn: (moon: Menu.Moon, problem: Bool)?
    /// The open menu's strength slider, moved in place when only the strength changed.
    private weak var slider: NSSlider?
    /// From `pointOut(takeTour:onShown:)` until OK.
    private var pointing: Pointing?
    /// Custom…'s window, while it shows.
    private var picking: TimePicker?
    /// The open menu's site row, which takes the site's icon if it arrives while it shows.
    private var siteRow: (site: String, item: NSMenuItem)?
    /// The mockup's orange dot, over the template moon so the moon still follows the menu
    /// bar's appearance while the dot keeps its colour.
    private let dot = NSView()

    /// Boxes a command for `NSMenuItem.representedObject`, which takes only objects.
    private final class CommandBox: NSObject {
        let command: Command
        init(_ command: Command) { self.command = command }
    }

    /// Boxes what Custom… asks for, likewise.
    private final class Pick: NSObject {
        let pick: Menu.PickTime
        init(_ pick: Menu.PickTime) { self.pick = pick }
    }

    private struct Pointing {
        /// Watches the moon's window, which macOS moves as it places the moon.
        let follow: NSObjectProtocol
        /// Runs once macOS has had `placementWait` to place the moon.
        let placement: DispatchWorkItem
        let takeTour: () -> Void
        let onShown: () -> Void
        /// Nothing while macOS places the moon.
        var pointer: Pointer?
    }

    /// "Nightcap is up here", hanging from the moon, or the panel saying the menu bar has no room
    /// for it.
    private enum Pointer {
        case popover(NSPopover)
        /// The panel holds only the view, so its controller stays here.
        case panel(FloatingPanel, PointOut)

        func close() {
            switch self {
            case .popover(let popover): popover.close()
            case .panel(let panel, _): panel.close()
            }
        }
    }

    /// The item, drawn first from `snapshot`.
    init(
        _ snapshot: Snapshot,
        current: @escaping () -> Snapshot,
        accessibilityScope: @escaping () -> AccessibilityScope,
        icons: SiteIcons,
        choose: @escaping (Command) -> Void,
        allowBrowser: @escaping (_ bundleId: String) -> Void,
        openSettings: @escaping (_ onProblem: Bool) -> Void,
        onOpen: @escaping () -> Void,
        onClose: @escaping () -> Void
    ) {
        self.current = current
        self.accessibilityScope = accessibilityScope
        self.icons = icons
        self.choose = choose
        self.allowBrowser = allowBrowser
        self.openSettings = openSettings
        self.onOpen = onOpen
        self.onClose = onClose
        super.init()
        let menu = NSMenu()
        menu.delegate = self
        menu.autoenablesItems = false
        item.menu = menu
        if let button = item.button {
            dot.wantsLayer = true
            dot.layer?.backgroundColor = NSColor.systemOrange.cgColor
            dot.layer?.cornerRadius = MenuArt.dotSize / 2
            dot.translatesAutoresizingMaskIntoConstraints = false
            button.addSubview(dot)
            NSLayoutConstraint.activate([
                dot.widthAnchor.constraint(equalToConstant: MenuArt.dotSize),
                dot.heightAnchor.constraint(equalToConstant: MenuArt.dotSize),
                dot.centerXAnchor.constraint(equalTo: button.centerXAnchor, constant: MenuArt.dotOffset.x),
                dot.centerYAnchor.constraint(equalTo: button.centerYAnchor, constant: -MenuArt.dotOffset.y),
            ])
        }
        refresh(snapshot)
    }

    /// Where items' titles start, in the slider's view, which puts its small sun there as the
    /// mockup does.
    private static let titleInset: CGFloat = 46

    /// Redraws the icon from `snapshot`, and the menu too while it's open and what it shows
    /// changed. A new strength alone moves the slider in place, since rebuilding the menu would
    /// end a drag.
    func refresh(_ snapshot: Snapshot) {
        guard let shown, let menu = item.menu else {
            draw(Menu.icon(snapshot))
            return
        }
        let decided = decide(snapshot)
        draw(decided.icon)
        guard decided != shown else { return }
        if let slider, Self.apartFromStrength(decided) == Self.apartFromStrength(shown),
            let strength = Self.strength(in: decided)
        {
            self.shown = decided
            if NSEvent.pressedMouseButtons == 0 { slider.doubleValue = Double(strength) }
        } else {
            rebuild(menu, showing: decided)
        }
    }

    private func draw(_ icon: (moon: Menu.Moon, problem: Bool)) {
        if let drawn, drawn == icon { return }
        drawn = icon
        let image = MenuArt.moon(for: icon.moon)
        if icon.problem { image?.accessibilityDescription = words.needingAttention(icon.moon) }
        item.button?.image = image
        item.button?.appearsDisabled = icon.moon == .unavailable
        dot.isHidden = !icon.problem
    }

    /// The menu `snapshot` decides as it's drawn, with the front app by its name.
    private func decide(_ snapshot: Snapshot) -> Menu {
        Menu(
            snapshot, now: Date(), appName: Apps.runningName(of:), words: words,
            accessibilityScope: accessibilityScope())
    }

    private static func strength(in menu: Menu) -> UInt8? {
        for entry in menu.entries {
            if case .strength(let value) = entry { return value }
        }
        return nil
    }

    private static func apartFromStrength(_ menu: Menu) -> Menu {
        var menu = menu
        menu.entries.removeAll { if case .strength = $0 { true } else { false } }
        return menu
    }

    /// Whether macOS has put the moon in the menu bar. A new status item's button waits at the
    /// screen's origin, with no height, then below the screen, until macOS slides it into the menu
    /// bar, a little over two seconds after it's made in testing. A moon the menu bar has no room
    /// for stays below the screen, so only the wait tells the two apart.
    private var inMenuBar: Bool {
        guard let window = item.button?.window, window.frame.height > 0, let screen = window.screen else {
            return false
        }
        return window.frame.maxY >= screen.frame.maxY - 1
    }

    /// About twice the time macOS took to place the moon in testing.
    private static let placementWait: TimeInterval = 5

    /// Points at the moon once onboarding is done: the only way into Nightcap from then on. It
    /// stays until OK: on macOS 27, a status item's click never arrives while a popover hangs
    /// from it. A popover, since on macOS 27 the system draws the status item, and only AppKit
    /// knows where it is. It offers the tour, which then starts knowing where the moon is. A moon
    /// macOS hasn't placed by `placementWait` gets a panel saying the menu bar has no room for it,
    /// under the menu bar at the right, until the moon arrives after all. `onShown` runs once the
    /// first is up and focused.
    func pointOut(takeTour: @escaping () -> Void, onShown: @escaping () -> Void) {
        stopPointing()
        let follow = NotificationCenter.default.addObserver(
            forName: NSWindow.didMoveNotification, object: item.button?.window, queue: .main
        ) { [weak self] _ in
            MainActor.assumeIsolated { self?.moonMoved() }
        }
        let placement = DispatchWorkItem { [weak self] in self?.placementRanOut() }
        pointing = Pointing(follow: follow, placement: placement, takeTour: takeTour, onShown: onShown)
        moonMoved()
        DispatchQueue.main.asyncAfter(deadline: .now() + Self.placementWait, execute: placement)
    }

    /// Hangs "Nightcap is up here" from the moon while it's in the menu bar, in place of the panel
    /// if that shows. A popover follows its view only within the view's window, and the moon has a
    /// window of its own, which moves as macOS places the moon, as the user ⌘-drags it, and as
    /// other items come and go: showing the popover again anchors it anew.
    private func moonMoved() {
        guard let pointing, inMenuBar, let button = item.button else { return }
        if case .popover(let popover) = pointing.pointer {
            popover.show(relativeTo: button.bounds, of: button, preferredEdge: .minY)
            return
        }
        let content = pointOutContent(hidden: false)
        let popover = NSPopover()
        popover.behavior = .applicationDefined
        popover.contentViewController = content
        popover.contentSize = content.size
        point(with: .popover(popover))
    }

    /// Says the menu bar has no room for the moon, unless something already points at it.
    private func placementRanOut() {
        guard let pointing, pointing.pointer == nil else { return }
        let content = pointOutContent(hidden: true)
        let panel = FloatingPanel()
        panel.setContent(content.view)
        panel.setContentSize(content.size)
        panel.moveUnderMenuBar()
        point(with: .panel(panel, content))
    }

    /// Puts `pointer` up in place of what shows, focused, as a popover the user opened would be:
    /// without it the popover's glass washes out. The first activates Nightcap, which is still the
    /// active app from the click on Done, so nothing else loses the focus to it. A popover that
    /// takes the panel's place, which can be much later, leaves the focus where it is.
    private func point(with pointer: Pointer) {
        guard let pointing, let button = item.button else { return }
        let first = pointing.pointer == nil
        pointing.pointer?.close()
        if first { NSApp.activate() }
        switch pointer {
        case .popover(let popover):
            popover.show(relativeTo: button.bounds, of: button, preferredEdge: .minY)
            popover.contentViewController?.view.window?.makeKey()
        case .panel(let panel, _):
            panel.makeKeyAndOrderFront(nil)
        }
        self.pointing?.pointer = pointer
        if first { pointing.onShown() }
    }

    private func pointOutContent(hidden: Bool) -> PointOut {
        PointOut(
            hidden: hidden,
            onOK: { [weak self] in self?.stopPointing() },
            takeTour: { [weak self] in
                guard let self, let takeTour = pointing?.takeTour else { return }
                stopPointing()
                takeTour()
            })
    }

    private func stopPointing() {
        guard let pointing else { return }
        NotificationCenter.default.removeObserver(pointing.follow)
        pointing.placement.cancel()
        pointing.pointer?.close()
        self.pointing = nil
    }

    /// Puts a site's icon that just arrived in the open menu's site row.
    func iconArrived(_ site: String) {
        guard let siteRow, siteRow.site == site, let icon = icons.icon(for: site) else { return }
        siteRow.item.image = Self.menuSized(icon)
    }

    /// `onOpen` can learn something the menu should show, which then redraws it in place.
    func menuWillOpen(_ menu: NSMenu) {
        stopPointing()
        onOpen()
    }

    func menuDidClose(_ menu: NSMenu) {
        shown = nil
        onClose()
    }

    func menuNeedsUpdate(_ menu: NSMenu) {
        rebuild(menu, showing: decide(current()))
    }

    /// Fills `menu` afresh with what `decided` shows.
    private func rebuild(_ menu: NSMenu, showing decided: Menu) {
        shown = decided
        siteRow = nil
        menu.removeAllItems()
        if let problemLine = decided.problemLine {
            let line = NSMenuItem(title: problemLine.title, action: #selector(problemLineChosen), keyEquivalent: "")
            line.subtitle = MenuArt.wrapped(problemLine.subtitle)
            line.image = MenuArt.warning
            Self.showImage(line)
            menu.addItem(line)
            menu.addItem(.separator())
        }
        menu.addItem(nightShiftItem(decided))
        for entry in decided.entries {
            switch entry {
            case .strength(let value):
                menu.addItem(strengthItem(value))
            case .row(let row):
                menu.addItem(rowItem(row))
            case .allowBrowser(let browser):
                menu.addItem(allowBrowserItem(browser))
            case .separator:
                menu.addItem(.separator())
            }
        }
        menu.addItem(.separator())
        let settings = NSMenuItem(title: words.settings, action: #selector(settingsChosen), keyEquivalent: ",")
        settings.image = Self.symbol("gear")
        Self.showImage(settings)
        menu.addItem(settings)
        let quit = NSMenuItem(title: words.quitNightcap, action: #selector(quit), keyEquivalent: "q")
        quit.image = Self.symbol("power")
        Self.showImage(quit)
        menu.addItem(quit)
        menu.items.filter { $0.action != nil }.forEach { $0.target = self }
    }

    /// "Night Shift", checked while it's on everywhere, with the menu-bar moon's look: what
    /// decides the screen, and the shortcut that does the same.
    private func nightShiftItem(_ menu: Menu) -> NSMenuItem {
        let state = menu.nightShift
        let item = NSMenuItem(title: words.nightShift, action: #selector(chose(_:)), keyEquivalent: "")
        item.image = MenuArt.moon(for: menu.moon).map(Self.menuSized)
        Self.showImage(item)
        item.state = state.on ? .on : .off
        item.subtitle = state.line.map(MenuArt.wrapped)
        if let command = state.command {
            item.representedObject = CommandBox(command)
        } else {
            item.isEnabled = false
        }
        if let shortcut = KeyboardShortcuts.getShortcut(for: .nightShift) {
            // Shown only: while a menu is open, KeyboardShortcuts takes the keys before the menu.
            item.keyEquivalent = shortcut.nsMenuItemKeyEquivalent ?? ""
            item.keyEquivalentModifierMask = shortcut.modifiers
            item.allowsAutomaticKeyEquivalentLocalization = false
        }
        return item
    }

    /// macOS 27 hides menu items' images unless the system is set to show them, and an item
    /// whose image is hidden sets its title further left. Every item's shows, so the titles line
    /// up and the moon and the apps' icons say what the words don't.
    private static func showImage(_ item: NSMenuItem) {
        if #available(macOS 27, *) { item.preferredImageVisibility = .visible }
    }

    /// An SF Symbol at the menu's text size, as macOS's own menus show them.
    private static func symbol(_ name: String) -> NSImage? {
        NSImage(systemSymbolName: name, accessibilityDescription: nil)?
            .withSymbolConfiguration(.init(pointSize: NSFont.menuFont(ofSize: 0).pointSize, weight: .regular))
    }

    /// A copy at an item image's 16 points.
    private static func menuSized(_ image: NSImage) -> NSImage {
        let copy = image.copy() as! NSImage
        copy.size = NSSize(width: 16, height: 16)
        return copy
    }

    /// The image beside a place row: its symbol, or the app's own icon, running or installed.
    private static func image(for place: Place) -> NSImage? {
        guard case .app(let bundleId) = place else { return MenuArt.symbol(for: place).flatMap(symbol) }
        let icon =
            NSRunningApplication.runningApplications(withBundleIdentifier: bundleId).first?.icon
            ?? NSWorkspace.shared.urlForApplication(withBundleIdentifier: bundleId)
            .map { NSWorkspace.shared.icon(forFile: $0.path) }
        return icon.map(menuSized)
    }

    /// A place row: a submenu that turns its place the other way (ADR-0018).
    private func rowItem(_ row: Menu.PlaceRow) -> NSMenuItem {
        let item = NSMenuItem(title: row.title, action: nil, keyEquivalent: "")
        // A site's row names the site on the first line under its title, unwrapped.
        let lines = [row.site, row.subtitle.map(MenuArt.wrapped)].compactMap { $0 }
        item.subtitle = lines.isEmpty ? nil : lines.joined(separator: "\n")
        item.image = row.site.flatMap(icons.icon(for:)).map(Self.menuSized) ?? Self.image(for: row.place)
        if let site = row.site { siteRow = (site, item) }
        Self.showImage(item)
        // A site's row sits under its browser's.
        if case .domain = row.place { item.indentationLevel = 1 }
        let submenu = NSMenu(title: row.title)
        submenu.autoenablesItems = false
        for entry in row.items {
            switch entry {
            case .action(let action):
                submenu.addItem(menuItem(action))
            case .pickTime(let pick):
                let custom = NSMenuItem(title: pick.item, action: #selector(pickTime(_:)), keyEquivalent: "")
                custom.target = self
                custom.representedObject = Pick(pick)
                submenu.addItem(custom)
            case .separator:
                submenu.addItem(.separator())
            }
        }
        item.submenu = submenu
        return item
    }

    @objc private func pickTime(_ sender: NSMenuItem) {
        guard let pick = (sender.representedObject as? Pick)?.pick else { return }
        let picker = TimePicker(
            title: pick.title, place: pick.place, state: pick.state, start: pick.start, words: words,
            choose: choose,
            onClose: { [weak self] in self?.picking = nil })
        picking = picker
        // After the menu has closed, which would otherwise take the focus back.
        DispatchQueue.main.async { picker.show() }
    }

    /// The strength's slider, between a small sun where the items' titles start and a large one
    /// at the menu's edge.
    private func strengthItem(_ value: UInt8) -> NSMenuItem {
        let slider = StrengthSlider(
            value: Double(value), minValue: 0, maxValue: 100, target: self, action: #selector(strengthMoved(_:)))
        slider.isContinuous = true
        slider.onRelease = { [weak self, weak slider] in
            guard let self, let slider else { return }
            choose(.strength(UInt8(slider.doubleValue.rounded())))
        }
        slider.controlSize = .small
        slider.setAccessibilityLabel(words.strength)
        slider.translatesAutoresizingMaskIntoConstraints = false
        let view = NSView(frame: NSRect(x: 0, y: 0, width: 240, height: 26))
        view.autoresizingMask = [.width]
        let suns = [MenuArt.sun(large: false), MenuArt.sun(large: true)].map { image in
            let sun = NSImageView(image: image)
            sun.contentTintColor = .secondaryLabelColor
            sun.translatesAutoresizingMaskIntoConstraints = false
            view.addSubview(sun)
            return sun
        }
        view.addSubview(slider)
        NSLayoutConstraint.activate([
            suns[0].leadingAnchor.constraint(equalTo: view.leadingAnchor, constant: Self.titleInset),
            suns[0].centerYAnchor.constraint(equalTo: view.centerYAnchor),
            slider.leadingAnchor.constraint(equalTo: suns[0].trailingAnchor, constant: 6),
            slider.trailingAnchor.constraint(equalTo: suns[1].leadingAnchor, constant: -6),
            slider.centerYAnchor.constraint(equalTo: view.centerYAnchor),
            suns[1].trailingAnchor.constraint(equalTo: view.trailingAnchor, constant: -14),
            suns[1].centerYAnchor.constraint(equalTo: view.centerYAnchor),
        ])
        self.slider = slider
        let item = NSMenuItem()
        item.view = view
        return item
    }

    /// A drag previews the strength, and the release saves it. Moving it any other way, such as
    /// with VoiceOver, saves it at once.
    @objc private func strengthMoved(_ sender: StrengthSlider) {
        let value = UInt8(sender.doubleValue.rounded())
        choose(sender.dragging ? .previewStrength(value) : .strength(value))
    }

    private func allowBrowserItem(_ browser: Menu.AllowBrowser) -> NSMenuItem {
        let item = NSMenuItem(title: browser.title, action: #selector(allowBrowserChosen(_:)), keyEquivalent: "")
        item.image = Self.symbol("globe")
        Self.showImage(item)
        item.subtitle = MenuArt.wrapped(browser.subtitle)
        item.representedObject = browser.bundleId
        return item
    }

    @objc private func allowBrowserChosen(_ sender: NSMenuItem) {
        guard let bundleId = sender.representedObject as? String else { return }
        allowBrowser(bundleId)
    }

    private func menuItem(_ item: Menu.Action) -> NSMenuItem {
        let menuItem = NSMenuItem(title: item.title, action: #selector(chose(_:)), keyEquivalent: "")
        menuItem.target = self
        menuItem.subtitle = item.subtitle.map(MenuArt.wrapped)
        menuItem.isEnabled = item.enabled
        menuItem.representedObject = CommandBox(item.command)
        return menuItem
    }

    @objc private func chose(_ sender: NSMenuItem) {
        guard let action = sender.representedObject as? CommandBox else { return }
        choose(action.command)
    }

    @objc private func settingsChosen() {
        openSettings(false)
    }

    @objc private func problemLineChosen() {
        openSettings(true)
    }

    @objc private func quit() {
        NSApp.terminate(nil)
    }
}

/// "Nightcap is up here", under the moon once onboarding is done, at a fixed width with the
/// height its words need. With the moon hidden, it says so instead, without the tour, which
/// works through the moon.
final class PointOut: NSViewController {
    private static let width: CGFloat = 300
    private let onOK: () -> Void
    private let takeTour: () -> Void
    private(set) var size = NSSize(width: width, height: 0)

    init(hidden: Bool, onOK: @escaping () -> Void, takeTour: @escaping () -> Void) {
        self.onOK = onOK
        self.takeTour = takeTour
        super.init(nibName: nil, bundle: nil)
        let words = Wording.system
        let said = hidden ? words.noRoomForTheMoon : words.upHere
        let title = NSTextField.label(
            said.title, size: 13, weight: .semibold, color: .labelColor, width: Self.width - 32)
        // The system's label colours, which stay readable on the popover's glass.
        let text = NSTextField.label(
            said.body, size: 12, weight: .regular, color: .secondaryLabelColor, width: Self.width - 32)
        let ok = CapsuleButton(words.ok, .primary) { [weak self] in self?.onOK() }
        let tour = CapsuleButton(words.takeTheTour, .regular) { [weak self] in self?.takeTour() }
        let buttons = NSStackView(.horizontal, hidden ? [NSView(), ok] : [NSView(), tour, ok])
        let stack = NSStackView(
            .vertical, [title, text, buttons], alignment: .leading, spacing: 6,
            edgeInsets: NSEdgeInsets(top: 14, left: 16, bottom: 14, right: 16))
        stack.setCustomSpacing(12, after: text)
        stack.widthAnchor.constraint(equalToConstant: Self.width).isActive = true
        buttons.widthAnchor.constraint(equalTo: stack.widthAnchor, constant: -32).isActive = true
        size = NSSize(width: Self.width, height: stack.fittingSize.height)
        view = stack
    }

    required init?(coder: NSCoder) {
        fatalError("not built from a nib")
    }
}
