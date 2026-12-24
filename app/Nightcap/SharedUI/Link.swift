import AppKit

extension NSButton {
    /// Text that runs `run` when clicked, like onboarding's "Choose Another App…" or a floating
    /// panel's quiet actions.
    static func link(
        _ title: String, size: CGFloat = 12, color: NSColor = .linkColor, actsOnFirstClick: Bool = false,
        _ run: @escaping () -> Void
    ) -> NSButton {
        let button = LinkButton(title: title, target: nil, action: nil)
        button.actsOnFirstClick = actsOnFirstClick
        button.isBordered = false
        button.attributedTitle = NSAttributedString(
            string: title, attributes: [.font: NSFont.systemFont(ofSize: size), .foregroundColor: color])
        button.onAction(run)
        return button
    }
}

private final class LinkButton: NSButton {
    var actsOnFirstClick = false

    override func acceptsFirstMouse(for event: NSEvent?) -> Bool {
        actsOnFirstClick || super.acceptsFirstMouse(for: event)
    }
}
