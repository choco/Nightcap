import Foundation
import Testing

/// Sites' icons (ADR-0019), short of asking a site for one.
struct SiteIconsTests {
    private let folder = FileManager.default.temporaryDirectory.appending(path: UUID().uuidString)
    private let home = URL(string: "https://figma.com/")!

    init() throws {
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
    }

    private func write(_ text: String, to name: String, daysOld: Double = 0) throws -> URL {
        let file = folder.appending(path: name)
        try Data(text.utf8).write(to: file)
        try FileManager.default.setAttributes(
            [.modificationDate: Date() - daysOld * 24 * 60 * 60], ofItemAtPath: file.path)
        return file
    }

    @Test func aPagesIconsCanBeOnAnotherHost() {
        let page = #"<html><head><link rel="icon" href="https://cdn.example.com/icon.png"></head></html>"#

        let icons = SiteIcons.declaredIcons(in: Data(page.utf8), at: home)

        #expect(icons.map(\.absoluteString) == ["https://cdn.example.com/icon.png"])
    }

    @Test func aPageCannotHaveALocalFileRead() throws {
        let file = try write(#"<link rel="icon" href="https://figma.com/from-the-file.png"/>"#, to: "local")
        let page = """
            <?xml version="1.0"?><!DOCTYPE html [<!ENTITY local SYSTEM "\(file.absoluteString)">]>
            <html><head><link rel="icon" href="/own.png"/></head><body>&local;</body></html>
            """

        let icons = SiteIcons.declaredIcons(in: Data(page.utf8), at: home)

        #expect(icons.map(\.absoluteString) == ["https://figma.com/own.png"])
    }

    @Test func aDownloadStopsAtTheLimit() async throws {
        let file = try write(String(repeating: "x", count: 1000), to: "page")

        let short = try await SiteIcons.load(file, from: .shared, limit: 999)
        let whole = try await SiteIcons.load(file, from: .shared, limit: 1000)

        #expect(short.data.count == 999)
        #expect(!short.whole)
        #expect(whole.data.count == 1000)
        #expect(whole.whole)
    }

    @Test func iconsAndMarkersOverAMonthOldAreDeleted() async throws {
        _ = try write("", to: "old.com.png", daysOld: 31)
        _ = try write("", to: "old.net.none", daysOld: 31)
        _ = try write("", to: "new.com.png", daysOld: 29)
        _ = try write("", to: "new.net.none", daysOld: 29)

        try await SiteIcons.deleteOld(in: folder, now: Date())

        let left = try FileManager.default.contentsOfDirectory(atPath: folder.path)
        #expect(Set(left) == ["new.com.png", "new.net.none"])
    }

    @Test func withNoIconsKeptThereIsNothingToDelete() async throws {
        try await SiteIcons.deleteOld(in: folder.appending(path: "none"), now: Date())
    }
}
