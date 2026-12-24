import Testing

/// Per-browser accessibility scope and the floating permission guide's state on macOS 27.3 and
/// later.
struct PermissionGuideFlowTests {
    private let safari = BrowserAccess(bundleId: "com.apple.Safari", name: "Safari", allowed: false, isDefault: true)
    private let chrome = BrowserAccess(bundleId: "com.google.Chrome", name: "Chrome", allowed: false, isDefault: false)
    private let safariAllowed = BrowserAccess(
        bundleId: "com.apple.Safari", name: "Safari", allowed: true, isDefault: true)
    private let chromeAllowed = BrowserAccess(
        bundleId: "com.google.Chrome", name: "Chrome", allowed: true, isDefault: false)

    @Test func scopeTreatsAnyAllowedBrowserOrFullMacOverrideAsGranted() {
        let none = AccessibilityScope.perApp(browsers: [safari, chrome], allApps: false)
        #expect(!none.granted)
        #expect(!none.allBrowsersAllowed)
        #expect(none.nextBrowserToAllow == safari)

        let one = AccessibilityScope.perApp(browsers: [safariAllowed, chrome], allApps: false)
        #expect(one.granted)
        #expect(!one.allBrowsersAllowed)
        #expect(one.isAllowed("com.apple.Safari"))
        #expect(!one.isAllowed("com.google.Chrome"))
        #expect(one.nextBrowserToAllow == chrome)

        let allBrowsers = AccessibilityScope.perApp(browsers: [safariAllowed, chromeAllowed], allApps: false)
        #expect(allBrowsers.granted)
        #expect(allBrowsers.allBrowsersAllowed)
        #expect(allBrowsers.nextBrowserToAllow == nil)

        let global = AccessibilityScope.perApp(browsers: [safari, chrome], allApps: true)
        #expect(global.granted)
        #expect(global.allBrowsersAllowed)
        #expect(global.isAllowed("com.google.Chrome"))
        #expect(global.nextBrowserToAllow == nil)
    }

    @Test func generalGuideAllowsFinishingAfterOneBrowserAndCompletesWhenAllAreAllowed() {
        let words = Wording.stagedPerApp
        var guide = PermissionGuideFlow(scope: .perApp(browsers: [safari, chrome], allApps: false))

        #expect(guide.title(words: words) == "Allow Nightcap for your browsers")
        #expect(guide.sampleBrowser == safari)
        #expect(!guide.alreadyInList)
        #expect(!guide.canFinish)
        #expect(!guide.isComplete)

        guide.update(scope: .perApp(browsers: [safariAllowed, chrome], allApps: false))
        #expect(guide.alreadyInList)
        #expect(guide.canFinish)
        #expect(!guide.isComplete)
        #expect(guide.sampleBrowser == chrome)

        guide.update(scope: .perApp(browsers: [safariAllowed, chromeAllowed], allApps: false))
        #expect(guide.isComplete)
        #expect(guide.title(words: words) == "All browsers are allowed")
    }

    @Test func targetedGuideOrdersTargetFirstAndCompletesOnceTargetIsAllowed() {
        let words = Wording.stagedPerApp
        var guide = PermissionGuideFlow(
            scope: .perApp(browsers: [safari, chrome], allApps: false), targetBundleId: chrome.bundleId)

        #expect(guide.focusedBrowser == chrome)
        #expect(guide.browsers == [chrome, safari])
        #expect(guide.title(words: words) == "Allow Nightcap for Chrome")
        #expect(!guide.isComplete)

        // Allowing a different browser unlocks Done without completing the targeted browser.
        guide.update(scope: .perApp(browsers: [safariAllowed, chrome], allApps: false))
        #expect(guide.alreadyInList)
        #expect(guide.canFinish)
        #expect(!guide.isComplete)
        #expect(guide.focusedBrowser == chrome)

        // Allowing the targeted browser completes the guide immediately, even if another remains.
        guide.update(scope: .perApp(browsers: [safari, chromeAllowed], allApps: false))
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
