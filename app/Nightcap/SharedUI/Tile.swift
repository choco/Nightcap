import AppKit

/// A 26-point rounded tile for what has no app icon of its own: a site, by its own icon or the
/// globe, or an app that isn't installed.
final class Tile: NSView {
    private let picture = NSImageView()

    convenience init(symbol: String) {
        self.init(
            image: NSImage(systemSymbolName: symbol, accessibilityDescription: nil)!
                .withSymbolConfiguration(NSImage.SymbolConfiguration(pointSize: 14, weight: .regular))!,
            tinted: true)
    }

    /// A site's own icon, or the globe until it has arrived (ADR-0019).
    convenience init(site icon: NSImage?) {
        if let icon {
            self.init(image: icon)
        } else {
            self.init(symbol: "globe")
        }
    }

    /// A symbol in the secondary colour, at its own size, or a picture, such as a site's icon,
    /// at 16 points.
    private init(image: NSImage, tinted: Bool = false) {
        super.init(frame: .zero)
        picture.translatesAutoresizingMaskIntoConstraints = false
        addSubview(picture)
        NSLayoutConstraint.activate([
            widthAnchor.constraint(equalToConstant: 26),
            heightAnchor.constraint(equalToConstant: 26),
            picture.centerXAnchor.constraint(equalTo: centerXAnchor),
            picture.centerYAnchor.constraint(equalTo: centerYAnchor),
        ])
        if tinted {
            picture.image = image
            picture.contentTintColor = .nightcapSecondary
        } else {
            show(image)
        }
    }

    /// Puts a site's icon that just arrived in place of the globe.
    func show(_ icon: NSImage) {
        picture.contentTintColor = nil
        picture.show(icon: icon, side: 16)
    }

    required init?(coder: NSCoder) {
        fatalError("not built from a nib")
    }

    override var wantsUpdateLayer: Bool { true }

    override func updateLayer() {
        layer?.cornerRadius = 7
        effectiveAppearance.performAsCurrentDrawingAppearance {
            layer?.backgroundColor = NSColor.nightcapTile.cgColor
        }
    }
}
