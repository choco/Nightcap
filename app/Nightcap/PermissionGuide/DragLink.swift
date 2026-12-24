import Foundation

/// A link to an app, to drag in its place. A drag that carries another developer's app bundle has
/// macOS check whether Nightcap may modify apps, refuse, and tell the user it was prevented
/// (ADR-0012).
enum DragLink {
    /// A link in `folder` with the app's own name, which System Settings shows. It takes the place
    /// of the one an earlier drag left, which can lead to where the app no longer is.
    static func to(_ app: URL, in folder: URL) throws -> URL {
        let files = FileManager.default
        try files.createDirectory(at: folder, withIntermediateDirectories: true)
        let link = folder.appending(path: app.lastPathComponent, directoryHint: .notDirectory)
        if (try? files.destinationOfSymbolicLink(atPath: link.path)) != nil { try files.removeItem(at: link) }
        try files.createSymbolicLink(at: link, withDestinationURL: app)
        return link
    }
}
