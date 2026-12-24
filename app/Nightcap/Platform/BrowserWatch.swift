import AppKit

/// The watch the core asks for (ADR-0012): the browser, found by its running process, whose host
/// `BrowserWatcher` reads on a thread of its own, and the host last read. On macOS 27.3 and later,
/// unallowed browsers aren't watched until granted, and `recheck()` starts or stops the current
/// watch as per-browser access changes.
final class BrowserWatch: BrowserWatching {
    private(set) var host: String?
    private let isAllowed: (String) -> Bool
    private let onHost: (UInt64, String?) -> Void
    private var watcher: BrowserWatcher?
    private var requested: (bundleId: String, generation: UInt64)?
    private var watching = false

    /// `onHost` runs on the main thread with each host read under a generation, and at once with
    /// nil when the browser isn't running or isn't allowed.
    init(
        isAllowed: @escaping (String) -> Bool = { _ in true },
        onHost: @escaping (UInt64, String?) -> Void
    ) {
        self.isAllowed = isAllowed
        self.onHost = onHost
        watcher = BrowserWatcher { [weak self] generation, host in self?.read(generation, host) }
    }

    func watch(bundleId: String, generation: UInt64) {
        requested = (bundleId, generation)
        startOrStop()
    }

    func stop() {
        requested = nil
        watching = false
        host = nil
        watcher?.stop()
    }

    /// Starts or stops the current watch if per-browser access flipped while a browser is in front.
    func recheck() {
        guard let requested else { return }
        if isAllowed(requested.bundleId) != watching {
            startOrStop()
        }
    }

    private func startOrStop() {
        host = nil
        guard let requested else { return }
        guard isAllowed(requested.bundleId),
            let pid = NSRunningApplication.runningApplications(withBundleIdentifier: requested.bundleId)
                .first?.processIdentifier
        else {
            watching = false
            watcher?.stop()
            read(requested.generation, nil)
            return
        }
        watching = true
        watcher?.watch(pid: pid, generation: requested.generation)
    }

    private func read(_ generation: UInt64, _ host: String?) {
        self.host = host
        onHost(generation, host)
    }
}
