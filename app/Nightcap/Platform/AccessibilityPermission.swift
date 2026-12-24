import AppKit
import ApplicationServices
import NightcapCore
import notify

/// The Accessibility grant, kept current without a relaunch (ADR-0012).
///
/// Before macOS 27.3, Accessibility is one global grant: `tccd` posts
/// `com.apple.tcc.access.changed` right after each write to its database, and TCC's private
/// `TCCAccessCheckAuditToken` reads the result from `tccd`, already correct when the notification
/// arrives (`AXIsProcessTrusted()` reads an in-process cache refreshed before `tccd` writes, so
/// it's only the fallback).
///
/// On macOS 27.3 and later, Apple split this into System & App Protection Override with per-app
/// grants (`kTCCServiceAccessibilityPerTarget`), queried and requested per browser through
/// `kAXTrustedCheckOptionTargetBundleIdentifier`. Nightcap checks each installed supported browser
/// and listens to both TCC Darwin notifications so the UI updates as soon as a browser is allowed.
final class AccessibilityPermission {
    /// The browsers macOS lets Nightcap read, which the reporter reports to the core.
    private(set) var allowed: AllowedBrowsers
    /// The supported browsers on this Mac, the default one first, then in the browser list's order;
    /// none before macOS 27.3, where nothing shows them.
    private(set) var installed: [InstalledBrowser]
    /// From asking for a browser to opening System Settings, so that `tccd` can record Nightcap
    /// first, which puts it under Recently Requested there. A guess at `tccd`'s timing: the call
    /// that asks returns before the record is written, and nothing yet confirms which notification
    /// announces it.
    private static let recordingWait: TimeInterval = 0.15
    private let onChange: () -> Void
    private var globalToken = NOTIFY_TOKEN_INVALID
    private var perTargetToken = NOTIFY_TOKEN_INVALID

    /// `onChange` runs on the main thread whenever the grants or the installed browsers change.
    init(onChange: @escaping () -> Void) {
        installed = Self.readInstalled()
        allowed = Self.readAllowed(among: installed)
        self.onChange = onChange
        notify_register_dispatch("com.apple.tcc.access.changed", &globalToken, .main) { [weak self] _ in
            MainActor.assumeIsolated { self?.recheck() }
        }
        if #available(macOS 27.3, *) {
            notify_register_dispatch(
                "com.apple.TCC.kTCCServiceAccessibilityPerTarget.authorization.changed", &perTargetToken, .main
            ) { [weak self] _ in
                MainActor.assumeIsolated { self?.recheck() }
            }
        }
    }

    /// Re-reads the grants and the installed browsers from macOS, and calls `onChange` if either
    /// changed.
    func recheck() {
        let installed = Self.readInstalled()
        let allowed = Self.readAllowed(among: installed)
        guard installed != self.installed || allowed != self.allowed else { return }
        self.installed = installed
        self.allowed = allowed
        onChange()
    }

    /// Asks macOS for access to `bundleId` on macOS 27.3 and later (or all unallowed installed
    /// browsers when `bundleId` is nil), avoiding a full-Mac override prompt. Calling
    /// `AXIsProcessTrustedWithOptions` registers Nightcap under Recently Requested; System Settings
    /// then opens straight to System & App Protection Override so the user doesn't have to click a
    /// second button. On earlier macOS, shows the legacy Accessibility prompt or opens System
    /// Settings.
    func ask(for bundleId: String? = nil) {
        if #available(macOS 27.3, *) {
            recheck()
            let targets: [String] =
                if let bundleId {
                    [bundleId]
                } else {
                    installed.map(\.bundleId).filter { !allowed.allows(bundleId: $0) }
                }
            if !targets.isEmpty {
                let targetValue: Any = targets.count == 1 ? targets[0] : targets
                _ = AXIsProcessTrustedWithOptions(
                    [
                        "AXTrustedCheckOptionPrompt": true,
                        kAXTrustedCheckOptionTargetBundleIdentifier as String: targetValue,
                    ] as CFDictionary)
            }
            DispatchQueue.main.asyncAfter(deadline: .now() + Self.recordingWait) {
                SystemSettings().open(.accessibility)
            }
            return
        }
        if Self.hasNoEntry() == true {
            _ = AXIsProcessTrustedWithOptions(["AXTrustedCheckOptionPrompt": true] as CFDictionary)
        } else {
            SystemSettings().open(.accessibility)
        }
    }

    private static func readInstalled() -> [InstalledBrowser] {
        guard #available(macOS 27.3, *) else { return [] }
        let defaultId = Apps.defaultBrowserURL().flatMap { Bundle(url: $0)?.bundleIdentifier }
        var browsers = BrowserWatcher.browserOrder.compactMap { bundleId -> InstalledBrowser? in
            guard let url = NSWorkspace.shared.urlForApplication(withBundleIdentifier: bundleId) else { return nil }
            return InstalledBrowser(
                bundleId: bundleId, name: Apps.name(at: url), isDefault: bundleId == defaultId, path: url.path)
        }
        if let index = browsers.firstIndex(where: \.isDefault), index > 0 {
            browsers.insert(browsers.remove(at: index), at: 0)
        }
        return browsers
    }

    /// The grants, in the browser list's order, whichever browser is the default.
    private static func readAllowed(among installed: [InstalledBrowser]) -> AllowedBrowsers {
        if #available(macOS 27.3, *) {
            if checkAllApplications() { return .allApps }
            let ids = Set(installed.map(\.bundleId))
            return .only(BrowserWatcher.browserOrder.filter { ids.contains($0) && checkTarget($0) })
        }
        return checkLegacy() ? .allApps : .only([])
    }

    @available(macOS 27.3, *)
    private static func checkTarget(_ bundleId: String) -> Bool {
        AXIsProcessTrustedWithOptions(
            [
                kAXTrustedCheckOptionTargetBundleIdentifier as String: bundleId,
                "AXTrustedCheckOptionPrompt": false,
            ] as CFDictionary)
    }

    @available(macOS 27.3, *)
    private static func checkAllApplications() -> Bool {
        AXIsProcessTrustedWithOptions(
            [
                kAXTrustedCheckOptionTargetBundleIdentifier as String: kAXTrustedCheckTargetAllApplications as String,
                "AXTrustedCheckOptionPrompt": false,
            ] as CFDictionary)
    }

    private static func checkLegacy() -> Bool {
        guard let symbol = tccSymbol("TCCAccessCheckAuditToken") else { return AXIsProcessTrusted() }
        typealias Check = @convention(c) (CFString, audit_token_t, CFDictionary?) -> Bool
        return unsafeBitCast(symbol, to: Check.self)("kTCCServiceAccessibility" as CFString, ownAuditToken, nil)
    }

    /// TCC's private `TCCAccessPreflight` answers 2 while the app has no entry for the service,
    /// and something else once it has one. Nil when the function is missing.
    private static func hasNoEntry() -> Bool? {
        guard let symbol = tccSymbol("TCCAccessPreflight") else { return nil }
        typealias Preflight = @convention(c) (CFString, CFDictionary?) -> Int32
        return unsafeBitCast(symbol, to: Preflight.self)("kTCCServiceAccessibility" as CFString, nil) == 2
    }

    private static func tccSymbol(_ name: String) -> UnsafeMutableRawPointer? {
        guard let tcc = dlopen("/System/Library/PrivateFrameworks/TCC.framework/TCC", RTLD_LAZY) else { return nil }
        return dlsym(tcc, name)
    }

    private static let ownAuditToken: audit_token_t = {
        var token = audit_token_t()
        var count = mach_msg_type_number_t(MemoryLayout<audit_token_t>.size / MemoryLayout<natural_t>.size)
        let result = withUnsafeMutablePointer(to: &token) {
            $0.withMemoryRebound(to: integer_t.self, capacity: Int(count)) {
                task_info(mach_task_self_, task_flavor_t(TASK_AUDIT_TOKEN), $0, &count)
            }
        }
        precondition(result == KERN_SUCCESS, "task_info couldn't read Nightcap's own audit token")
        return token
    }()
}
