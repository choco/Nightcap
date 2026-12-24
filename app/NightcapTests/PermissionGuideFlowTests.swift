import NightcapCore
import Testing

/// The grants as the app shows them and the floating permission guide's state on macOS 27.3 and
/// later, from a staged core's snapshot.
struct PermissionGuideFlowTests {
    private let safari = InstalledBrowser(bundleId: "com.apple.Safari", name: "Safari", isDefault: true)
    private let chrome = InstalledBrowser(bundleId: "com.google.Chrome", name: "Chrome", isDefault: false)
    private var installed: [InstalledBrowser] { [safari, chrome] }

    /// The core once macOS lets Nightcap read `browsers`.
    private func allowing(_ browsers: AllowedBrowsers) throws -> Snapshot {
        try atNoon(permissions(browsers, .granted)).snapshot()
    }

    private func allowing(_ browsers: InstalledBrowser...) throws -> Snapshot {
        try allowing(.only(browsers.map(\.bundleId)))
    }

    @Test func anyAllowedBrowserOrTheWholeMacCountsAsGranted() throws {
        let none = BrowserGrants(try allowing(), installed: installed)
        #expect(!none.granted)
        #expect(!none.allBrowsersAllowed)
        #expect(none.nextBrowserToAllow == BrowserAccess(browser: safari, allowed: false))

        let one = BrowserGrants(try allowing(safari), installed: installed)
        #expect(one.granted)
        #expect(!one.allBrowsersAllowed)
        #expect(one.browsers.map(\.allowed) == [true, false])
        #expect(one.nextBrowserToAllow == BrowserAccess(browser: chrome, allowed: false))

        let both = BrowserGrants(try allowing(safari, chrome), installed: installed)
        #expect(both.granted)
        #expect(both.allBrowsersAllowed)
        #expect(both.nextBrowserToAllow == nil)

        let wholeMac = BrowserGrants(try allowing(.allApps), installed: installed)
        #expect(wholeMac.granted)
        #expect(wholeMac.allApps)
        #expect(wholeMac.allBrowsersAllowed)
        #expect(wholeMac.nextBrowserToAllow == nil)
    }

    @Test func generalGuideAllowsFinishingAfterOneBrowserAndCompletesWhenAllAreAllowed() throws {
        let words = Wording.stagedPerApp
        var guide = PermissionGuideFlow(try allowing(), installedBrowsers: installed)

        #expect(guide.title(words: words) == "Allow Nightcap for your browsers")
        #expect(guide.sampleBrowser?.browser == safari)
        #expect(!guide.alreadyInList)
        #expect(!guide.canFinish)
        #expect(!guide.isComplete)

        guide.update(try allowing(safari), installedBrowsers: installed)
        #expect(guide.alreadyInList)
        #expect(guide.canFinish)
        #expect(!guide.isComplete)
        #expect(guide.sampleBrowser?.browser == chrome)

        guide.update(try allowing(safari, chrome), installedBrowsers: installed)
        #expect(guide.isComplete)
        #expect(guide.title(words: words) == "All browsers are allowed")
    }

    @Test func targetedGuideOrdersTargetFirstAndCompletesOnceTargetIsAllowed() throws {
        let words = Wording.stagedPerApp
        var guide = PermissionGuideFlow(
            try allowing(), installedBrowsers: installed, targetBundleId: chrome.bundleId)

        #expect(guide.focusedBrowser?.browser == chrome)
        #expect(guide.browsers.map(\.browser) == [chrome, safari])
        #expect(guide.title(words: words) == "Allow Nightcap for Chrome")
        #expect(!guide.isComplete)

        // Allowing a different browser unlocks Done without completing the targeted browser.
        guide.update(try allowing(safari), installedBrowsers: installed)
        #expect(guide.alreadyInList)
        #expect(guide.canFinish)
        #expect(!guide.isComplete)
        #expect(guide.focusedBrowser?.browser == chrome)

        // Allowing the targeted browser completes the guide immediately, even if another remains.
        guide.update(try allowing(chrome), installedBrowsers: installed)
        #expect(guide.isComplete)
        #expect(guide.canFinish)
        #expect(guide.focusedBrowser == nil)
        #expect(guide.title(words: words) == "Chrome is allowed")
        #expect(guide.body(words: words) == "Nightcap can now read the front tab’s site name in Chrome.")
    }

    @Test func guideWordingAdaptsToExistingGrantAndCallsOutAskFirstToAlways() {
        let firstSteps = Wording.stagedPerApp.permissionGuideSteps(alreadyInList: false)
        #expect(firstSteps[0] == "Click + › Recently Requested, pick Nightcap, then Choose Apps.")
        #expect(firstSteps[1] == "Click + to add browsers, or drag one below straight onto the picker.")
        #expect(firstSteps[2].contains("Ask First"))
        #expect(firstSteps[2].contains("Always"))

        let nextSteps = Wording.stagedPerApp.permissionGuideSteps(alreadyInList: true)
        #expect(nextSteps[0] == "Click ⓘ next to Nightcap in System & App Protection Override.")
    }
}
