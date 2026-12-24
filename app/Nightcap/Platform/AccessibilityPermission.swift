import AppKit
import ApplicationServices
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
    private(set) var scope: AccessibilityScope
    var granted: Bool { scope.granted }
    private let onChange: () -> Void
    private var globalToken = NOTIFY_TOKEN_INVALID
    private var perTargetToken = NOTIFY_TOKEN_INVALID

    /// `onChange` runs on the main thread whenever the grant or per-browser access changes.
    init(onChange: @escaping () -> Void) {
        scope = Self.readScope()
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

    /// Re-reads the current scope from macOS and notifies `onChange` if anything changed.
    func recheck() {
        let now = Self.readScope()
        guard now != scope else { return }
        scope = now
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
                    scope.browsers.filter { !$0.allowed }.map(\.bundleId)
                }
            if !targets.isEmpty {
                let targetValue: Any = targets.count == 1 ? targets[0] : targets
                _ = AXIsProcessTrustedWithOptions(
                    [
                        "AXTrustedCheckOptionPrompt": true,
                        kAXTrustedCheckOptionTargetBundleIdentifier as String: targetValue,
                    ] as CFDictionary)
            }
            // Brief yield so tccd records Nightcap in Recently Requested before System Settings opens.
            DispatchQueue.main.asyncAfter(deadline: .now() + 0.15) {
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

    private static func readScope() -> AccessibilityScope {
        if #available(macOS 27.3, *) {
            let allApps = checkAllApplications()
            let defaultId = Apps.defaultBrowserURL().flatMap { Bundle(url: $0)?.bundleIdentifier }
            var browsers = BrowserWatcher.browserOrder.compactMap { bundleId -> BrowserAccess? in
                guard let url = NSWorkspace.shared.urlForApplication(withBundleIdentifier: bundleId) else {
                    return nil
                }
                let allowed = allApps || checkTarget(bundleId)
                return BrowserAccess(
                    bundleId: bundleId, name: Apps.name(at: url), allowed: allowed, isDefault: bundleId == defaultId,
                    path: url.path)
            }
            if let index = browsers.firstIndex(where: \.isDefault), index > 0 {
                let first = browsers.remove(at: index)
                browsers.insert(first, at: 0)
            }
            return .perApp(browsers: browsers, allApps: allApps)
        }
        return .legacy(granted: checkLegacy())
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
