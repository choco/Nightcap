import AppKit
import NightcapCore
import UserNotifications
import os

/// Reports what macOS observes to the core, as facts (ADR-0002): the front app, Night Shift's
/// status and strength, the sun times, the login item, the grants, waking, the session and the
/// time zone, each read again whenever it may have changed and reported only when it did. The
/// adapters' own news, a host read or a wakeup come due, reaches the core here too. It asks for
/// notifications as well, since each ask is followed by a read of the answer.
final class Reporter {
    private let log = Logger(subsystem: Bundle.main.bundleIdentifier!, category: "app")
    private let core: Core
    private let nightShift: NightShiftAdapter?
    private let accessibility: AccessibilityPermission
    private let loginItem: LoginItemAdapter
    /// Re-reads the permissions every second while a window that shows them is open, and in the
    /// background otherwise: macOS posts nothing when notifications are switched in System
    /// Settings.
    private var permissionsPoll: Timer?
    /// An app switch and the menu opening re-read them too, so this only catches what changes
    /// while the user stays in one app.
    private static let backgroundPoll: TimeInterval = 5 * 60
    /// What the core last heard, so an unchanged re-read sends nothing.
    private var reportedPermissions: (browsers: AllowedBrowsers, notifications: NotificationPermission?)?
    private var reportedLoginItem: LoginItem?
    private var reportedStrength: UInt8?
    private var observers: [NSObjectProtocol] = []

    /// `nightShift` is nil where CoreBrightness isn't as the adapter expects, so there's nothing to
    /// read again.
    init(
        core: Core, nightShift: NightShiftAdapter?, accessibility: AccessibilityPermission, loginItem: LoginItemAdapter
    ) {
        self.core = core
        self.nightShift = nightShift
        self.accessibility = accessibility
        self.loginItem = loginItem
    }

    /// Notifications as the core last heard of them; not asked for until the first read, as the
    /// core starts.
    var notificationPermission: NotificationPermission { reportedPermissions?.notifications ?? .notRequested }

    /// The launch's facts, then the launch itself, whose outcome can open onboarding.
    func launch() {
        // The browsers macOS lets Nightcap read before the app in front, so that the core watches
        // it, or knows it can't, from the start. Reading notifications takes a wait.
        reportPermissions(notifications: nil)
        // The context next, so a force still in place after a crash holds without a flash.
        reportFrontmostApp(NSWorkspace.shared.frontmostApplication)
        // Sun times first, so the core can place the schedule the moment it learns it.
        reportSunTimes()
        if reportNightShift() {
            reportStrength()
            nightShift?.repairPeek()
        } else {
            log.fault("Night Shift is unavailable")
        }
        // Onboarding, which the launch can open, asks about opening at login only where Nightcap
        // opens itself, and starts from where the login item stands.
        reportLoginItem()
        // Before the launch, which can open onboarding, whose permissions are read every second.
        pollPermissions(every: Self.backgroundPoll)
        core.report(fact: .launched)
        // Once now, so status is right while the notification prompt waits for an answer.
        Task { await reportSystemState() }
        watchSystem()
    }

    /// `closely` while onboarding, Settings or the permission guide, which show the permissions,
    /// is open: they're read at once, then every second.
    func watchPermissions(closely: Bool) {
        if closely { Task { await reportSystemState() } }
        pollPermissions(every: closely ? 1 : Self.backgroundPoll)
    }

    /// The macOS prompt, which shows only while notifications were never asked for, then a read
    /// of the answer.
    func askForNotifications() {
        Task {
            do {
                _ = try await UNUserNotificationCenter.current().requestAuthorization(options: [.alert, .sound])
            } catch {
                log.error("couldn't request notification permission: \(error, privacy: .public)")
            }
            await reportSystemState()
        }
    }

    /// The login item, the strength and the permissions, each reported only when it changed:
    /// macOS posts nothing when the user switches the login item or notifications in System
    /// Settings. Notifications are read here alone.
    func reportSystemState() async {
        accessibility.recheck()
        reportLoginItem()
        reportStrength()
        let settings = await UNUserNotificationCenter.current().notificationSettings()
        let read: NotificationPermission =
            switch settings.authorizationStatus {
            case .notDetermined: .notRequested
            case .denied: .denied
            default: .granted
            }
        reportPermissions(notifications: read)
    }

    /// The browsers macOS lets Nightcap read, as a grant comes or goes, with notifications as last
    /// read.
    func reportBrowsers() {
        reportPermissions(notifications: reportedPermissions?.notifications)
    }

    private func reportPermissions(notifications: NotificationPermission?) {
        let permissions = (browsers: accessibility.allowed, notifications: notifications)
        if let reportedPermissions, reportedPermissions == permissions { return }
        reportedPermissions = permissions
        core.report(fact: .permissionsChanged(browsers: permissions.browsers, notifications: notifications))
    }

    /// Night Shift as CoreBrightness reports it, and whose write the status is the first to show,
    /// or that it can't say, for which this returns false.
    @discardableResult func reportNightShift() -> Bool {
        guard let nightShift else { return false }
        guard let (status, switchedBy) = nightShift.report() else {
            core.report(fact: .statusUnavailable)
            return false
        }
        core.report(
            fact: .statusChanged(
                enabled: status.enabled, schedule: status.schedule, sunScheduleSetAside: status.sunScheduleSetAside,
                writtenAt: status.writtenAt, switchedBy: switchedBy))
        return true
    }

    /// The watched browser's host, read under `generation`.
    func reportHost(generation: UInt64, host: String?) {
        core.report(fact: .hostChanged(generation: generation, host: host))
    }

    /// The sun times, then Night Shift's status, whenever a change to them may have gone unheard:
    /// on waking, before each wakeup and as the menu opens. A callback can be lost, and none is
    /// known to say that CoreBrightness stopped answering or answers again (ADR-0004).
    func readNightShiftAgain() {
        reportSunTimes()
        reportNightShift()
    }

    /// Night Shift read again, then the wakeup itself, as one comes due.
    func wakeupCameDue() {
        readNightShiftAgain()
        core.report(fact: .timerFired)
    }

    /// CoreBrightness announces no strength change, so the strength is read whenever something
    /// may be about to show it: at launch, with every re-read of the permissions (the menu
    /// opening, a window that shows them open, an app switch, and every five minutes otherwise),
    /// and after each saved write. A read costs under a millisecond.
    private func reportStrength() {
        guard let strength = nightShift?.strength else { return }
        reportStrength(strength)
    }

    /// A strength read by the adapter after a committed write, or by the periodic poll.
    func reportStrength(_ strength: UInt8) {
        guard strength != reportedStrength else { return }
        reportedStrength = strength
        core.report(fact: .strengthChanged(value: strength))
    }

    /// CoreBrightness reports sun times only a day either side of now, so they're re-read
    /// whenever time may have moved on: at launch, as the session comes back and with each
    /// `readNightShiftAgain()`.
    private func reportSunTimes() {
        guard let sunTimes = nightShift?.sunTimes else { return }
        core.report(fact: .sunTimesChanged(sunrises: sunTimes.sunrises, sunsets: sunTimes.sunsets))
    }

    private func reportFrontmostApp(_ app: NSRunningApplication?) {
        let bundleId = app?.bundleIdentifier
        let browser = app.flatMap { app in
            app.bundleIdentifier.map(BrowserWatcher.browsers.contains) == true ? app : nil
        }
        core.report(fact: .appActivated(bundleId: bundleId, browserPid: browser?.processIdentifier))
    }

    private func reportLoginItem() {
        reportLoginItem(loginItem.item)
    }

    /// A login-item status read by the adapter after a change, or by the periodic poll.
    func reportLoginItem(_ item: LoginItem) {
        guard item != reportedLoginItem else { return }
        reportedLoginItem = item
        core.report(fact: .loginItemChanged(item: item))
    }

    private func watchSystem() {
        observers.append(
            NSWorkspace.shared.notificationCenter.addObserver(
                forName: NSWorkspace.didActivateApplicationNotification, object: nil, queue: .main
            ) { [weak self] notification in
                let app = notification.userInfo?[NSWorkspace.applicationUserInfoKey] as? NSRunningApplication
                MainActor.assumeIsolated {
                    self?.reportFrontmostApp(app)
                    // macOS posts nothing when notifications are switched in System Settings, so
                    // they're re-read whenever the user moves on to another app.
                    Task { await self?.reportSystemState() }
                }
            })
        observers.append(
            NSWorkspace.shared.notificationCenter.addObserver(
                forName: NSWorkspace.didWakeNotification, object: nil, queue: .main
            ) { [weak self] _ in
                MainActor.assumeIsolated {
                    self?.readNightShiftAgain()
                    self?.core.report(fact: .woke)
                }
            })
        // Fast user switching: while another user is in front, the core writes nothing and
        // ignores status callbacks, then waits for a fresh read once this session is back.
        observers.append(
            NSWorkspace.shared.notificationCenter.addObserver(
                forName: NSWorkspace.sessionDidResignActiveNotification, object: nil, queue: .main
            ) { [weak self] _ in
                MainActor.assumeIsolated {
                    self?.core.report(fact: .sessionChanged(active: false))
                }
            })
        observers.append(
            NSWorkspace.shared.notificationCenter.addObserver(
                forName: NSWorkspace.sessionDidBecomeActiveNotification, object: nil, queue: .main
            ) { [weak self] _ in
                MainActor.assumeIsolated {
                    guard let self else { return }
                    self.reportSunTimes()
                    self.core.report(fact: .sessionChanged(active: true))
                    self.reportNightShift()
                }
            })
        observers.append(
            NotificationCenter.default.addObserver(
                forName: .NSSystemTimeZoneDidChange, object: nil, queue: .main
            ) { [weak self] _ in
                MainActor.assumeIsolated {
                    // TimeZone.current caches the zone it first read.
                    NSTimeZone.resetSystemTimeZone()
                    self?.core.report(fact: .timeZoneChanged(ianaId: TimeZone.current.identifier))
                }
            })
    }

    private func pollPermissions(every interval: TimeInterval) {
        permissionsPoll?.invalidate()
        let timer = Timer(timeInterval: interval, repeats: true) { [weak self] _ in
            MainActor.assumeIsolated {
                _ = Task { await self?.reportSystemState() }
            }
        }
        // Lets macOS fold the background poll into other wakeups.
        timer.tolerance = interval / 4
        RunLoop.main.add(timer, forMode: .common)
        permissionsPoll = timer
    }
}

extension Reporter: NotificationsAsking {
    /// The macOS prompt while notifications were never asked for; it never shows again after
    /// that, so then Nightcap's page in Notification settings.
    func allowNotifications() {
        Task {
            await reportSystemState()
            guard notificationPermission == .notRequested else {
                SystemSettings().open(.notifications)
                return
            }
            askForNotifications()
        }
    }
}
