import type { JSX } from "@solidjs/web";
import { NightShift } from "./App.element";
import { BodyEdge } from "./components/BodyEdge.element";
import { Clock } from "./components/Clock.element";
import { Desk } from "./components/Desk.element";
import { Doodles } from "./components/Doodles.element";
import { Evening } from "./components/Evening.element";
import { Year } from "./components/Footer.element";
import { Lens } from "./components/Lens.element";
import { Switch } from "./components/Nav.element";
import { Shortcut } from "./components/Shortcut.element";
import { ThemeSwitch } from "./components/ThemeSwitch.element";

function define<Tag extends string>(
	elements: Record<Tag, CustomElementConstructor>,
) {
	for (const tag in elements) customElements.define(tag, elements[tag]);
}

/** The custom elements that give the components their behaviour, by tag: each one's class is
 *  beside the component that renders it. Every page defines them, and so does the design system's
 *  bundle. The page's Night Shift comes first, since the elements inside it read it as they
 *  connect. */
// Defined as this module runs, before anything renders: WebKit never upgrades an element Solid
// imports from a template before the page's registry has been used. The stylesheets can still be
// loading, so an element that reads them waits for the page to load (see Lens, Doodles and
// BodyEdge).
const ELEMENTS = {
	"nightcap-night-shift": NightShift,
	"nightcap-body-edge": BodyEdge,
	"nightcap-clock": Clock,
	"nightcap-desk": Desk,
	"nightcap-doodles": Doodles,
	"nightcap-evening": Evening,
	"nightcap-lens": Lens,
	"nightcap-shortcut": Shortcut,
	"nightcap-switch": Switch,
	"nightcap-theme-switch": ThemeSwitch,
	"nightcap-year": Year,
};

define(ELEMENTS);

type Tags = Record<keyof typeof ELEMENTS, JSX.HTMLAttributes<HTMLElement>>;

declare module "@solidjs/web" {
	namespace JSX {
		interface IntrinsicElements extends Tags {}
	}
}

declare global {
	interface HTMLElementTagNameMap {
		"nightcap-night-shift": NightShift;
	}
}
