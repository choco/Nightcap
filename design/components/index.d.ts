// The Nightcap components' types, from the site's source (pnpm --dir site bundle).
import { JSX, render } from "@solidjs/web";
import h from "@solidjs/h";
/** A peek past the page's Night Shift: `peeking` while the shortcut is held, then `returning` for
 *  the 300 ms its tint takes to come back. */
type Peek = "peeking" | "returning";
/** `<nightcap-night-shift>` (`App`): the home page, under its own Night Shift, on or off as
 *  `data-shift` says, with any peek past it as `data-peek`, which the lens and the body's edge
 *  follow in CSS. The nav's switch and the shortcut's tap turn it over with `switch()`, after
 *  which it dispatches `shift`. */
declare class NightShift$1 extends HTMLElement {
  #private;
  disconnectedCallback(): void;
  get on(): boolean;
  switch(): void;
  set peek(peek: Peek | null);
}
/** `<nightcap-body-edge>` (`BodyEdge`): marks the body `at-end` while the page's second half is in
 *  view. */
declare class BodyEdge extends HTMLElement {
  #private;
  connectedCallback(): void;
  disconnectedCallback(): void;
}
/** `<nightcap-clock>` (`Clock`): the visitor's time, in their locale's format, as each minute
 *  turns; with `data-time-only`, without the weekday. */
declare class Clock extends HTMLElement {
  #private;
  connectedCallback(): void;
  disconnectedCallback(): void;
}
/** `<nightcap-desk>` (`Desk`): brings an app to the front, every 3.2 s by the cycle while the desk
 *  can be seen, until a dock button (`data-pick`) picks one. It shows the front app's name, moon,
 *  window and menus (`data-app`), the warmth while the front app's moon is on and the page's Night
 *  Shift too, and says what a pick does. */
declare class Desk extends HTMLElement {
  #private;
  connectedCallback(): void;
  disconnectedCallback(): void;
}
/** `<nightcap-doodles>` (`Doodles`): places the doodles for the page's layer
 *  (`data-page-doodles`) and the hero's (`data-hero-doodles`), clear of the boxes marked `data-doodle-clear` with the margin
 *  to keep: the hero's of those in the hero, the page's of the rest. It places them once the page
 *  is laid out, and again when its width changes or the web fonts reflow the hero; when only the
 *  page's height changes, the ones that would now touch content or fall past its end are left out.
 *  On phones, only those marked to keep are drawn. A doodle out of view is marked `data-away`,
 *  which pauses its motion: Safari works on every running animation, on screen or not, each time
 *  one ends an iteration and every frame while anything transitions. */
declare class Doodles extends HTMLElement {
  #private;
  connectedCallback(): void;
  disconnectedCallback(): void;
}
/** `<nightcap-evening>` (`Evening`): picks the moment whose button (`data-pick`) is pressed, and
 *  shows its marker on the sky (`data-marker`), its words and its menu (`data-moment`). */
declare class Evening extends HTMLElement {
  #private;
  connectedCallback(): void;
  disconnectedCallback(): void;
}
/** `<nightcap-year>` (`Footer`): the current year, in place of the one the page was built in. */
declare class Year extends HTMLElement {
  connectedCallback(): void;
}
/** `<nightcap-lens>` (`Lens`): moves the true-colour circle and its ring over the page.
 *
 *  The circle follows the pointer, staying under it through scrolling. After 2.5 s still, it
 *  wanders over the lens area (`data-lens-area`) of the section (`data-lens-section`) most in
 *  view, or, on phones, which have no pointer to steer it, over the page's first lens area, the
 *  hero's scene. Following, the circle eases towards the pointer: Safari runs the page's frames at
 *  60 a second, so each gives the browser the way ahead as an animation, which it draws at the
 *  screen's own rate and through a late frame. Wandering, it glides there and sways, 32% of the area either side, as animations the
 *  browser runs by itself, so a page at rest does no work for it. While the page's Night Shift is
 *  off, and on phones while the scene is out of view, there's nothing to see, and the lens
 *  rests. */
declare class Lens extends HTMLElement {
  #private;
  connectedCallback(): void;
  disconnectedCallback(): void;
}
/** `<nightcap-switch>` (`Nav`): the page's Night Shift switch, a button pressed while it's on,
 *  which says so. */
declare class Switch extends HTMLElement {
  #private;
  connectedCallback(): void;
  disconnectedCallback(): void;
}
/** `<nightcap-shortcut>` (`Shortcut`): until its keys are pressed, they act out a tap, a tap back
 *  and a hold on the cards, while the cards can be seen. Pressed, the press lifts the page's
 *  warmth at once, and a release within 0.3 s was a tap, which switches the page's Night Shift as
 *  the nav's switch does. The card for the move that happened lights, and the tap card shows the
 *  page's Night Shift. */
declare class Shortcut extends HTMLElement {
  #private;
  connectedCallback(): void;
  disconnectedCallback(): void;
}
/** `<nightcap-theme-switch>` (`ThemeSwitch`): its buttons, each with the choice it makes as
 *  `data-choice`, make the page's appearance choice and show it, whoever made it: the root's
 *  `data-theme`, or the system's without one. */
declare class ThemeSwitch extends HTMLElement {
  #private;
  connectedCallback(): void;
  disconnectedCallback(): void;
}
/** The custom elements that give the components their behaviour, by tag: each one's class is
 *  beside the component that renders it. Every page defines them, and so does the design system's
 *  bundle. The page's Night Shift comes first, since the elements inside it read it as they
 *  connect. */
declare const ELEMENTS: {
  "nightcap-night-shift": typeof NightShift$1;
  "nightcap-body-edge": typeof BodyEdge;
  "nightcap-clock": typeof Clock;
  "nightcap-desk": typeof Desk;
  "nightcap-doodles": typeof Doodles;
  "nightcap-evening": typeof Evening;
  "nightcap-lens": typeof Lens;
  "nightcap-shortcut": typeof Shortcut;
  "nightcap-switch": typeof Switch;
  "nightcap-theme-switch": typeof ThemeSwitch;
  "nightcap-year": typeof Year;
};
type Tags = Record<keyof typeof ELEMENTS, JSX.HTMLAttributes<HTMLElement>>;
declare module "@solidjs/web" {
  namespace JSX {
    interface IntrinsicElements extends Tags {}
  }
}
declare global {
  interface HTMLElementTagNameMap {
    "nightcap-night-shift": NightShift$1;
  }
}
interface ButtonProps {
  href: string;
  primary?: boolean;
  large?: boolean;
  children: JSX.Element;
}
/** A capsule link that springs on hover: `primary`, in moon with a gold edge, for the one action a
 *  view is about, and outlined for the rest. `large` is for the download button in the hero. */
export declare function Button(props: ButtonProps): JSX.Element;
type Moon = "on" | "forced" | "off";
type AppName = "mail" | "figma" | "safari";
type Glyph = "timer" | "globe" | "gear" | "power";
/** The Night Shift item, everywhere's switch: checked while it's on everywhere, which a
 *  forced-off moon still means, and what decides the screen, warm only while the moon is on. */
interface NightShift {
  moon: Moon;
  reason: string[];
}
type MenuEntry = ({
  kind: "nightShift";
} & NightShift) | {
  kind: "strength";
  value: number;
} | {
  kind: "separator";
} | {
  kind: "item";
  title: string;
  image: {
    app: AppName;
  } | {
    glyph: Glyph;
  };
  subtitle?: string[];
  key?: string;
  submenu?: boolean;
  indented?: boolean;
};
export declare const MENUS: Record<AppName, MenuEntry[]>;
type MenuProps = JSX.HTMLAttributes<HTMLDivElement> & {
  entries: MenuEntry[];
  look: "mac" | "night";
};
/** Nightcap's menu, with the rows the app would show: in macOS's own look (`mac`), sized in em of
 *  the text its parent sets, 13px at the real menu's size, or as a night panel in the site's
 *  colours (`night`). */
export declare function Menu(props: MenuProps): JSX.Element;
/** Nightcap in the menu bar with its menu open, while a rule keeps Night Shift off in Figma. */
export declare function Scene(): import("@solidjs/web").JSX.Element;
type TerminalProps = JSX.HTMLAttributes<HTMLElement> & {
  children: JSX.Element;
};
/** A terminal session with the `nightcap` command: a night panel in either theme, glowing gold.
 *  Each line is a `Command` or its `Output`, and long ones wrap, as a terminal window's would. */
export declare function Terminal(props: TerminalProps): JSX.Element;
/** A command line: the prompt, `nightcap` and what follows it. */
export declare const Command: (props: {
  children: JSX.Element;
}) => JSX.Element;
/** What a command printed. */
export declare const Output: (props: {
  children: JSX.Element;
}) => JSX.Element;
/** An argument, in gold. It stays whole: a line breaks between arguments, never at a flag's
 *  hyphens. */
export declare const Arg: (props: {
  children: JSX.Element;
}) => JSX.Element;
/** Night Shift's state in output: "off" warm, "on" in the check mark's green. */
export declare const State: (props: {
  on?: boolean;
}) => JSX.Element;
export { h, render };