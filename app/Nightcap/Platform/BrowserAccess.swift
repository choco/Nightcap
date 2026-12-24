import NightcapCore

/// A supported browser on this Mac, as the app shows it.
struct InstalledBrowser: Equatable {
    let bundleId: String
    let name: String
    let isDefault: Bool
    /// On-disk path to the `.app` bundle, used by the floating permission guide to drag the
    /// browser onto System Settings' picker or copy its path.
    var path: String? = nil
}

/// A supported browser on this Mac and whether macOS lets Nightcap read its front tab (ADR-0012).
struct BrowserAccess: Equatable {
    let browser: InstalledBrowser
    let allowed: Bool

    var bundleId: String { browser.bundleId }
    var name: String { browser.name }
    var isDefault: Bool { browser.isDefault }
    var path: String? { browser.path }
}

/// Browser access as the app shows it (ADR-0012): the grants a snapshot of the core has, over the
/// supported browsers on this Mac.
struct BrowserGrants: Equatable {
    private let allowed: AllowedBrowsers
    let browsers: [BrowserAccess]

    init(_ snapshot: Snapshot, installed: [InstalledBrowser]) {
        let allowed = snapshot.checks().permissions.browsers
        self.allowed = allowed
        browsers = installed.map { BrowserAccess(browser: $0, allowed: allowed.allows(bundleId: $0.bundleId)) }
    }

    /// True once Nightcap can watch at least one browser, or any app.
    var granted: Bool { allowed.allowsAny() }

    /// True where the grant covers every app: before macOS 27.3 whenever it's there, or the whole
    /// Mac from then on.
    var allApps: Bool { allowed == .allApps }

    /// True once every installed supported browser is allowed, or all apps are.
    var allBrowsersAllowed: Bool { allApps || (!browsers.isEmpty && browsers.allSatisfy(\.allowed)) }

    /// The first browser to ask for when the user hasn't picked one: the default browser if
    /// installed and not yet allowed, else the first unallowed browser.
    var nextBrowserToAllow: BrowserAccess? {
        browsers.first { $0.isDefault && !$0.allowed } ?? browsers.first { !$0.allowed }
    }
}
