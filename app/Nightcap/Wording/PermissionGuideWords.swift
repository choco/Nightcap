import Foundation

/// Words for the floating permission guide on macOS 27.3 and later (ADR-0012).
extension Wording {
    var permissionGuideEyebrow: String { text("Browser access") }
    var permissionGuideDoneEyebrow: String { text("Allowed") }
    var closeGuide: String { text("Close") }
    var openSystemSettings: String { text("Open System Settings…") }
    var copyPath: String { text("Copy Path") }
    var copyPathTooltip: String { text("Copy app path for ⌘⇧G in System Settings’ picker") }
    var yourBrowsersHelper: String { text("Your browsers — drag onto the picker or copy path") }
    var recentlyRequestedLabel: String { text("Recently Requested") }
    var askFirstChoice: String { text("Ask First") }
    var dragHereHint: String { text("Drag here") }

    func allowNightcapFor(_ browser: String) -> String {
        text("Allow Nightcap for \(browser)")
    }

    var allowNightcapForYourBrowsers: String {
        text("Allow Nightcap for your browsers")
    }

    func browserAllowedTitle(_ browser: String) -> String {
        text("\(browser) is allowed")
    }

    var allBrowsersAllowedTitle: String {
        text("All browsers are allowed")
    }

    /// Reassuring explanation of macOS 27.3's System & App Protection Override warnings before
    /// the user clicks through System Settings.
    func permissionGuideReassurance(browser: String?) -> String {
        let base = text("macOS groups this under System & App Protection Override and shows a broad warning.")
        guard let browser else {
            return base + " "
                + text("Choose only the browsers you use so protections stay on for every other app.")
        }
        return base + " "
            + text("Choosing \(browser) alone keeps protections on for every other app.")
    }

    func permissionGuideDoneBody(browser: String?) -> String {
        guard let browser else {
            return text("Nightcap can now read the front tab’s site name in your browsers.")
        }
        return text("Nightcap can now read the front tab’s site name in \(browser).")
    }

    /// The floating guide's three numbered instructions on macOS 27.3 and later.
    func permissionGuideSteps(alreadyInList: Bool) -> [String] {
        let step1 =
            alreadyInList
            ? text("Click ⓘ next to Nightcap in System & App Protection Override.")
            : text("Click + › Recently Requested, pick Nightcap, then Choose Apps.")
        let step2 = text("Click + to add browsers, or drag one below straight onto the picker.")
        let step3 = text(
            "Change each browser from Ask First to Always so macOS doesn’t ask every time you switch tabs.")
        return [step1, step2, step3]
    }
}
