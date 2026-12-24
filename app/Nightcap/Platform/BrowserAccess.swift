/// A supported browser on this Mac and whether macOS lets Nightcap read its front tab on
/// macOS 27.3 and later (ADR-0012).
struct BrowserAccess: Equatable {
    let bundleId: String
    let name: String
    let allowed: Bool
    let isDefault: Bool
    /// On-disk path to the `.app` bundle, used by the floating permission guide to drag the
    /// browser onto System Settings' picker or copy its path.
    let path: String?

    init(bundleId: String, name: String, allowed: Bool, isDefault: Bool, path: String? = nil) {
        self.bundleId = bundleId
        self.name = name
        self.allowed = allowed
        self.isDefault = isDefault
        self.path = path
    }
}

/// Where Nightcap's browser access stands: one system-wide Accessibility toggle before macOS 27.3,
/// or per-browser grants under System & App Protection Override on macOS 27.3 and later (ADR-0012).
enum AccessibilityScope: Equatable {
    case legacy(granted: Bool)
    case perApp(browsers: [BrowserAccess], allApps: Bool)

    /// True once Nightcap can watch at least one installed browser, or has a full-Mac grant.
    var granted: Bool {
        switch self {
        case .legacy(let granted): granted
        case .perApp(let browsers, let allApps): allApps || browsers.contains(where: \.allowed)
        }
    }

    var isPerApp: Bool {
        if case .perApp = self { true } else { false }
    }

    var browsers: [BrowserAccess] {
        if case .perApp(let browsers, _) = self { browsers } else { [] }
    }

    var allApps: Bool {
        switch self {
        case .legacy(let granted): granted
        case .perApp(_, let allApps): allApps
        }
    }

    /// True once every installed supported browser is allowed, or all apps are.
    var allBrowsersAllowed: Bool {
        switch self {
        case .legacy(let granted): granted
        case .perApp(let browsers, let allApps): allApps || (!browsers.isEmpty && browsers.allSatisfy(\.allowed))
        }
    }

    /// The first browser to ask for when the user hasn't picked one: the default browser if
    /// installed and not yet allowed, else the first unallowed browser.
    var nextBrowserToAllow: BrowserAccess? {
        guard case .perApp(let browsers, let allApps) = self, !allApps else { return nil }
        return browsers.first { $0.isDefault && !$0.allowed } ?? browsers.first { !$0.allowed }
    }

    func isAllowed(_ bundleId: String) -> Bool {
        switch self {
        case .legacy(let granted): granted
        case .perApp(let browsers, let allApps):
            allApps || browsers.contains { $0.bundleId == bundleId && $0.allowed }
        }
    }
}
