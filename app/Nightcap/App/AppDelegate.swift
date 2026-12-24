import AppKit
import KeyboardShortcuts
import NightcapCore
import os

/// The composition root: it starts the core, wires the reporter, which tells the core what macOS
/// observes, and the executor, which sends the UI's commands to the core and carries out what the
/// core decides through the adapters that drive macOS (ADR-0002).
@main
final class AppDelegate: NSObject, NSApplicationDelegate {
    private let log = Logger(subsystem: Bundle.main.bundleIdentifier!, category: "app")
    /// The core, whose reads answer from the snapshot it published after its last input.
    private var core: Core?
    private var reporter: Reporter?
    private var executor: Executor?
    private var accessibilityAsk: AccessibilityAsk?
    private let onboardingRecord = OnboardingRecord(defaults: .standard)
    private lazy var notifications = Notifications()
    private lazy var nightShift = NightShiftAdapter(
        onChange: { [weak self] in self?.reporter?.reportNightShift() },
        onStrength: { [weak self] value in self?.reporter?.reportStrength(value) })
    private lazy var accessibility = AccessibilityPermission { [weak self] in
        self?.accessibilityChanged()
    }
    private lazy var updater = Updater(dockIcon: dockIcon, notifications: notifications)
    private var terminationSignal: DispatchSourceSignal?
    private var statusMenu: StatusMenu?
    private var settingsWindow: SettingsWindow?
    private var permissionGuide: PermissionGuide?
    private var browserWatch: BrowserWatch?
    private let siteIcons = SiteIcons()
    private var onboarding: Onboarding?
    private var shortcut: Shortcut?
    private var tour: Tour?
    private let dockIcon = DockIcon()

    static func main() {
        let app = NSApplication.shared
        let delegate = AppDelegate()
        app.delegate = delegate
        app.mainMenu = MainMenu.make()
        withExtendedLifetime(delegate) { app.run() }
    }

    func applicationDidFinishLaunching(_ notification: Notification) {
        #if DEBUG
        SnapshotRenderer.runIfAsked()
        #endif
        quitOnTerminationSignal()
        siteIcons.onArrival = { [weak self] site in
            self?.statusMenu?.iconArrived(site)
            self?.settingsWindow?.iconArrived(site)
            self?.onboarding?.iconArrived(site)
        }
        let inbox = Inbox()
        let core: Core
        do {
            let bundleFolder = Bundle.main.bundleURL.deletingLastPathComponent().path
            core = try Core.start(
                bundleId: Bundle.main.bundleIdentifier!,
                bundleWritable: FileManager.default.isWritableFile(atPath: bundleFolder),
                timeZone: TimeZone.current.identifier,
                listener: inbox)
        } catch CoreError.AlreadyRunning(let path) {
            log.notice("another Nightcap is already running at \(path, privacy: .public); quitting")
            NSApp.terminate(nil)
            return
        } catch {
            log.fault("the core couldn't start: \(String(describing: error), privacy: .public)")
            NSApp.terminate(nil)
            return
        }
        log.info("Nightcap started")
        siteIcons.deleteOld()
        let loginItem = LoginItemAdapter { [weak self] item in self?.reporter?.reportLoginItem(item) }
        let reporter = Reporter(core: core, nightShift: nightShift, accessibility: accessibility, loginItem: loginItem)
        let browserWatch = BrowserWatch(
            isAllowed: { [weak self] bundleId in self?.accessibility.scope.isAllowed(bundleId) ?? false },
            onHost: { generation, host in reporter.reportHost(generation: generation, host: host) })
        let executor = Executor(
            core: core, inbox: inbox, nightShift: nightShift, loginItem: loginItem, updater: updater,
            wakeups: WakeupTimer { reporter.wakeupCameDue() },
            browser: browserWatch,
            accessibility: self,
            notifications: reporter, systemSettings: SystemSettings(),
            telling: notifications)
        self.core = core
        self.reporter = reporter
        self.browserWatch = browserWatch
        self.executor = executor
        accessibilityAsk = AccessibilityAsk(core.snapshot())
        let onboardingRecord = onboardingRecord
        let whatsNew = WhatsNew(defaults: .standard, words: .system)
        let announcer = Announcer(defaults: .standard, words: .system)
        executor.onChange { [notifications] cause, snapshot in
            if cause == .launch, let notice = whatsNew.launched(snapshot.about()) { notifications.post(notice) }
            // Onboarding asks for notifications in a step of its own, so problems wait for it to
            // finish rather than bringing macOS's prompt up first; the next fact tells them.
            guard onboardingRecord.finished else { return }
            announcer.heard(cause, snapshot).forEach { notifications.post($0) }
        }
        executor.onChange { [weak self] cause, snapshot in
            if cause == .launch, onboardingRecord.launched(snapshot) { self?.showOnboarding(snapshot) }
            self?.refresh(snapshot)
        }
        reporter.launch()
        listenForShortcut()
    }

    /// Clicking the Dock icon brings onboarding forward; opening Nightcap again once it's done
    /// opens Settings.
    func applicationShouldHandleReopen(_ sender: NSApplication, hasVisibleWindows flag: Bool) -> Bool {
        if let onboarding {
            onboarding.present()
        } else {
            showSettings()
        }
        return false
    }

    /// The app menu's "Settings…".
    @objc func openSettings(_ sender: Any?) {
        showSettings()
    }

    func applicationWillTerminate(_ notification: Notification) {
        guard let executor else { return }
        nightShift?.endPeek()
        permissionGuide?.close()
        tour?.end()
        executor.stop()
        nightShift?.leaveTint()
    }

    /// launchd stops the app with SIGTERM, whose default action would skip
    /// applicationWillTerminate and leave any force in place (ADR-0008).
    private func quitOnTerminationSignal() {
        signal(SIGTERM, SIG_IGN)
        let source = DispatchSource.makeSignalSource(signal: SIGTERM, queue: .main)
        source.setEventHandler { NSApp.terminate(nil) }
        source.resume()
        terminationSignal = source
    }

    /// The press peeks at once, so a tap that turns Night Shift off shows no flash of warmth:
    /// switching it ends the peek. A tap that leaves it on, as when CoreBrightness refuses the
    /// switch, ends the peek once the toggle's own outcome is carried out (ADR-0015).
    private func listenForShortcut() {
        shortcut = Shortcut(
            press: { [weak self] in
                self?.nightShift?.peek()
                self?.tour?.shortcutPressed()
            },
            tap: { [weak self] in
                guard let self, let executor else { return }
                executor.send(.toggle) { [weak self] _ in self?.nightShift?.endPeek() }
                tour?.shortcutTapped()
            },
            release: { [weak self] in
                self?.nightShift?.endPeek()
                self?.tour?.shortcutReleased()
            })
    }

    /// From "Nightcap is up here" or Settings, once the popover or window is gone, as the click
    /// that started the tour ends: the panel then keeps the focus. `onShown` runs once it's up.
    private func startTour(onShown: () -> Void = {}) {
        if let tour {
            tour.reveal()
            return
        }
        guard let core, let executor else { return }
        let snapshot = core.snapshot()
        let tour = Tour(
            shortcut: KeyboardShortcuts.getShortcut(for: .nightShift),
            browser: tourBrowser(snapshot),
            press: { [weak self] time in self?.shortcut?.press(at: time) },
            release: { [weak self] time in self?.shortcut?.release(at: time) },
            begin: { executor.send($0) },
            onEnd: { [weak self] begun in
                guard let self else { return }
                self.tour = nil
                if begun { executor.send(AppCommand.endTrial) }
            })
        self.tour = tour
        tour.start(snapshot)
        onShown()
    }

    /// The default browser's name, for the tour's site step, while website checking can watch
    /// it, as `snapshot` has it.
    private func tourBrowser(_ snapshot: Snapshot) -> String? {
        guard snapshot.preferences().websiteChecking.state == .on, snapshot.checks().permissions.accessibility,
            let url = Apps.defaultBrowserURL(),
            let bundleId = Bundle(url: url)?.bundleIdentifier, BrowserWatcher.browsers.contains(bundleId),
            accessibility.scope.isAllowed(bundleId)
        else { return nil }
        return Apps.name(at: url)
    }

    /// Onboarding, drawn first from `snapshot`, the launch's.
    private func showOnboarding(_ snapshot: Snapshot) {
        guard let core, let reporter, let executor else { return }
        let onboarding = Onboarding(
            snapshot,
            icons: siteIcons,
            sun: nightShift?.sunTimes.flatMap { times in
                guard let sunset = times.sunsets.first, let sunrise = times.sunrises.first else { return nil }
                return Sun(sunset: sunset, sunrise: sunrise)
            },
            now: { Date() },
            shortcut: KeyboardShortcuts.getShortcut(for: .nightShift),
            accessibilityScope: accessibility.scope,
            askForAccessibility: { [weak self] in self?.askForAccessibility(bundleId: nil) },
            onLeaveAccessibility: { [weak self] in self?.permissionGuide?.close() },
            choose: { command in executor.send(command) },
            askForNotifications: { reporter.askForNotifications() },
            onFinish: { [weak self] websites in
                guard let self else { return }
                log.info("onboarding finished")
                if websites == .on { accessibilityAsk?.onboardingTurnedOn() }
                onboardingRecord.finish()
                self.onboarding = nil
                permissionGuide?.close()
                updatePermissionPolling()
                showStatusMenu(core.snapshot())
                // The Dock icon goes once the popover is up, while Nightcap stays active with it.
                statusMenu?.pointOut(
                    takeTour: { [weak self] in DispatchQueue.main.async { self?.startTour() } },
                    onShown: { [weak self] in self?.dockIcon.hide(for: .onboarding) })
            })
        self.onboarding = onboarding
        dockIcon.show(for: .onboarding)
        onboarding.present()
        reporter.watchPermissions(closely: true)
    }

    /// The menu-bar item, drawn first from `snapshot`.
    private func showStatusMenu(_ snapshot: Snapshot) {
        guard let core, let reporter, let executor else { return }
        statusMenu = StatusMenu(
            snapshot,
            current: { core.snapshot() },
            accessibilityScope: { [weak self] in self?.accessibility.scope ?? .legacy(granted: false) },
            icons: siteIcons,
            choose: { command in executor.send(command) },
            allowBrowser: { [weak self] bundleId in self?.askForAccessibility(bundleId: bundleId) },
            openSettings: { [weak self] onProblem in
                self?.showSettings(onProblem ? Settings.tab(for: core.snapshot().checks().checks) : nil)
            },
            onOpen: { [weak self] in
                self?.tour?.menuOpened()
                self?.askForSiteIcons()
                Task { await reporter.reportSystemState() }
            },
            onClose: { [weak self] in self?.tour?.menuClosed() })
    }

    /// Made as Settings first opens, by when the launch's outcome has started Sparkle, if it ever
    /// runs: the item that opens it appears only as the core's first outcomes are carried out.
    private func makeSettingsWindow(core: Core, reporter: Reporter, executor: Executor) -> SettingsWindow {
        SettingsWindow(
            current: { core.snapshot() },
            accessibilityScope: { [weak self] in self?.accessibility.scope ?? .legacy(granted: false) },
            icons: siteIcons,
            choose: { command in executor.send(command) },
            perform: { fix in executor.perform(fix) },
            checkForUpdates: updater.running ? { executor.send(.checkForUpdates) } : nil,
            export: { core.snapshot().export(format: $0) },
            takeTour: { [weak self] in
                guard let self else { return }
                settingsWindow?.close()
                DispatchQueue.main.async { [weak self] in
                    self?.startTour { [weak self] in self?.dockIcon.hide(for: .settings) }
                }
            },
            onClose: { [weak self] in
                self?.dockIcon.hide(for: .settings)
                self?.updatePermissionPolling()
            })
    }

    /// While website checking is on, the icons of the site in front and every site with a rule,
    /// indefinite or temporary, which the menu and the Rules tab show (ADR-0019).
    private func askForSiteIcons() {
        guard let core else { return }
        let snapshot = core.snapshot()
        guard snapshot.preferences().websiteChecking.state == .on else { return }
        let front = snapshot.front().site.map { [$0] } ?? []
        let rules = snapshot.rules()
        let ruled = rules.rules.compactMap { listed -> String? in
            guard case .domain(let domain) = listed.rule.place else { return nil }
            switch listed.rule.setBy {
            case .config, .you: return domain
            case .trial: return nil
            // An app's or a site's indefinite rule is never an outside change's.
            case .outsideChange: return nil
            }
        }
        let forNow = rules.temporary.compactMap { rule -> String? in
            guard case .domain(let domain) = rule.place else { return nil }
            return domain
        }
        siteIcons.ask(front + ruled + forNow)
    }

    /// On `tab`, or on the tab last shown.
    private func showSettings(_ tab: SettingsWindow.Tab? = nil) {
        guard let core, let reporter, let executor, statusMenu != nil else { return }
        let settingsWindow =
            self.settingsWindow ?? makeSettingsWindow(core: core, reporter: reporter, executor: executor)
        self.settingsWindow = settingsWindow
        dockIcon.show(for: .settings)
        settingsWindow.show(tab)
        reporter.watchPermissions(closely: true)
    }

    /// After each outcome, whichever fact or command it answers, the CLI's included, from the
    /// snapshot its input left, so the menu, Settings, onboarding and the tour all show the same
    /// input's answers, those of the outcome just carried out. Accessibility is asked for as
    /// website checking turns on without it, which each outcome's own snapshot shows even when
    /// another input followed at once. The menu-bar item appears once onboarding is finished;
    /// onboarding asks for notifications itself, and without it they're asked for as the item
    /// first appears.
    private func refresh(_ snapshot: Snapshot) {
        guard let reporter, let executor else { return }
        if accessibilityAsk?.isDue(after: snapshot) == true { executor.perform(.askForAccessibility) }
        if statusMenu == nil, onboarding == nil, onboardingRecord.finished {
            showStatusMenu(snapshot)
            reporter.askForNotifications()
        }
        statusMenu?.refresh(snapshot)
        settingsWindow?.refresh(snapshot, accessibilityScope: accessibility.scope)
        onboarding?.refresh(snapshot, accessibilityScope: accessibility.scope)
        permissionGuide?.refresh(accessibility.scope)
        tour?.refresh(snapshot)
    }

    /// Triggers macOS's permission request and, on macOS 27.3 and later, floats the step-by-step
    /// guide beside System Settings so the user knows to choose their browser instead of overriding
    /// protections for the whole Mac (ADR-0012).
    private func askForAccessibility(bundleId: String?) {
        accessibility.ask(for: bundleId)
        guard accessibility.scope.isPerApp else { return }
        let guide =
            permissionGuide
            ?? PermissionGuide(
                scope: accessibility.scope,
                targetBundleId: bundleId,
                openSystemSettings: { SystemSettings().open(.accessibility) },
                onClose: { [weak self] in
                    self?.permissionGuide = nil
                    self?.updatePermissionPolling()
                })
        permissionGuide = guide
        guide.show(scope: accessibility.scope, targetBundleId: bundleId)
        updatePermissionPolling()
    }

    private func accessibilityChanged() {
        browserWatch?.recheck()
        Task { await reporter?.reportSystemState() }
        permissionGuide?.refresh(accessibility.scope)
        if let snapshot = core?.snapshot() {
            statusMenu?.refresh(snapshot)
            settingsWindow?.refresh(snapshot, accessibilityScope: accessibility.scope)
            onboarding?.refresh(snapshot, accessibilityScope: accessibility.scope)
        }
    }

    private func updatePermissionPolling() {
        let closely = onboarding != nil || settingsWindow?.isVisible == true || permissionGuide?.isVisible == true
        reporter?.watchPermissions(closely: closely)
    }
}

extension AppDelegate: AccessibilityAsking {
    func ask() {
        askForAccessibility(bundleId: nil)
    }
}
