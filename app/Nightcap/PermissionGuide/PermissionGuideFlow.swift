import NightcapCore

/// The floating permission guide's state and copy decisions on macOS 27.3 and later, apart from
/// its AppKit drawing (ADR-0012).
struct PermissionGuideFlow: Equatable {
    enum Step: Int, CaseIterable, Equatable {
        case openApp = 0
        case addBrowsers = 1
        case setAlways = 2
    }

    private(set) var targetBundleId: String?
    private var grants: BrowserGrants

    /// The guide for the grants as `snapshot` has them, with `installedBrowsers`, the supported
    /// browsers on this Mac.
    init(_ snapshot: Snapshot, installedBrowsers: [InstalledBrowser], targetBundleId: String? = nil) {
        grants = BrowserGrants(snapshot, installed: installedBrowsers)
        self.targetBundleId = targetBundleId
    }

    /// The browser the guide was opened for, if a specific one was targeted (such as from the menu).
    var targetBrowser: BrowserAccess? {
        guard let targetBundleId else { return nil }
        return grants.browsers.first { $0.bundleId == targetBundleId }
    }

    /// The targeted browser while it still needs permission.
    var focusedBrowser: BrowserAccess? {
        guard let target = targetBrowser, !target.allowed else { return nil }
        return target
    }

    /// Installed browsers shown in the guide's drag-and-copy helper, with a targeted browser first.
    var browsers: [BrowserAccess] {
        var list = grants.browsers
        if let targetBundleId, let index = list.firstIndex(where: { $0.bundleId == targetBundleId }), index > 0 {
            let focused = list.remove(at: index)
            list.insert(focused, at: 0)
        }
        return list
    }

    /// The browser illustrated in Steps 2 and 3's lookalike System Settings visuals.
    var sampleBrowser: BrowserAccess? {
        focusedBrowser ?? browsers.first { !$0.allowed } ?? browsers.first
    }

    /// True once the targeted browser (when opened for one) or every installed supported browser
    /// is allowed, or all apps are.
    var isComplete: Bool {
        if targetBundleId != nil {
            return grants.allApps || targetBrowser?.allowed == true
        }
        return grants.allBrowsersAllowed
    }

    /// True once Done can finish the guide: either complete, or at least one browser is allowed.
    var canFinish: Bool {
        isComplete || grants.granted
    }

    /// True once at least one browser is allowed, so Nightcap already appears in System Settings'
    /// list with an ⓘ button rather than only under + › Recently Requested.
    var alreadyInList: Bool {
        grants.granted
    }

    private var singleBrowserName: String? {
        browsers.count == 1 ? browsers.first?.name : nil
    }

    private var doneBrowserName: String? {
        targetBrowser?.name ?? singleBrowserName
    }

    func eyebrow(words: Wording) -> String {
        isComplete ? words.permissionGuideDoneEyebrow : words.permissionGuideEyebrow
    }

    func title(words: Wording) -> String {
        if isComplete {
            if let browser = doneBrowserName { return words.browserAllowedTitle(browser) }
            return words.allBrowsersAllowedTitle
        }
        if let browser = focusedBrowser?.name ?? singleBrowserName {
            return words.allowNightcapFor(browser)
        }
        return words.allowNightcapForYourBrowsers
    }

    func body(words: Wording) -> String {
        if isComplete {
            return words.permissionGuideDoneBody(browser: doneBrowserName)
        }
        return words.permissionGuideReassurance(browser: focusedBrowser?.name ?? singleBrowserName)
    }

    mutating func update(_ snapshot: Snapshot, installedBrowsers: [InstalledBrowser]) {
        grants = BrowserGrants(snapshot, installed: installedBrowsers)
    }

    mutating func retarget(_ bundleId: String?) {
        targetBundleId = bundleId
    }
}
