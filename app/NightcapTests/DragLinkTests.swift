import Foundation
import Testing

/// The link the permission guide drags in a browser's place (ADR-0012).
struct DragLinkTests {
    private let folder = FileManager.default.temporaryDirectory.appending(path: UUID().uuidString)

    @Test func theLinkHasTheAppsNameAndLeadsToIt() throws {
        let app = URL(fileURLWithPath: "/Applications/Google Chrome.app", isDirectory: true)

        let link = try DragLink.to(app, in: folder)

        #expect(link.lastPathComponent == "Google Chrome.app")
        #expect(link.deletingLastPathComponent().path == folder.path)
        #expect(try FileManager.default.destinationOfSymbolicLink(atPath: link.path) == app.path)
    }

    @Test func aLaterDragLeadsToWhereTheAppIsNow() throws {
        _ = try DragLink.to(URL(fileURLWithPath: "/Applications/Arc.app"), in: folder)

        let link = try DragLink.to(URL(fileURLWithPath: "/Users/me/Applications/Arc.app"), in: folder)

        #expect(
            try FileManager.default.destinationOfSymbolicLink(atPath: link.path) == "/Users/me/Applications/Arc.app")
    }
}
