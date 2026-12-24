# TypeScript, Solid and CSS

## Tooling

- **Type checking:** TypeScript runs in strict mode, with `pnpm typecheck` in CI.
- **Lint and format:** Biome, with its recommended rules. CI runs `biome ci`.
- **Dependencies** are pinned to exact versions at least two weeks old.
  - pnpm's `minimumReleaseAge` enforces the age for transitive dependencies too.

## Solid and custom elements

- **Rendering:** a Solid component runs once, when Astro builds the page, and nothing hydrates.
- **Props:** a component reads its props as `props.<name>`, never destructured, so they stay live where the components run in the browser, as in the design system's previews; `omit` takes some out to spread the rest.
- **Style objects** take CSS's own property names, in kebab case, and their units: `{ "margin-top": "8px" }`.
- **A drawing placed more than once** is a function returning JSX. In the browser a JSX element is a DOM node, and placing it a second time moves it.
- **Behaviour** is a custom element's, in `<Component>.element.ts` beside the component that renders it.
  - What it changes is markup: a data attribute, an ARIA state, `hidden` or text. CSS styles each state, and no element needs another module's classes.
  - The component renders every alternative an element can show, all but the one the page arrives with `hidden`, and the element shows another by toggling `hidden`.
  - A wrapper an element needs only for its behaviour is `display: contents`, so the layout is its children's.
  - The elements are defined as the page's script runs, before anything renders: WebKit never upgrades an element Solid imports from a template before the page's registry has been used.
  - An element that reads the page's styles or layout waits for the page to load: WebKit can run the page's script before the stylesheets have loaded.
- **The visitor's clock, locale and window** apply in an element, by changing text or transforms, never layout.

## CSS

- **Styles:** a component keeps its layout, type and measures in a CSS module beside it, over modern-normalize and the reset in `src/styles/main.css`.
- **Tokens:** a measure the design tokens name is their variable: `--space-<n>`, `--radius-<name>`, `--shadow-<name>`, `--font-<family>`.
- **Type:** a text style is a global class of its name, such as `lead` or `display-l`, in the components layer so a module sets over it. A module setting a style itself, as at a breakpoint, sets `font: var(--text-<style>)` and `letter-spacing: var(--tracking-<style>)`.
- **Breakpoints** are media queries on the width as it is: phones are narrower than `561px`.

## Motion

WebKit's compositor draws `transform` and `opacity` keyframe animations, but Safari still works on every one that's running, on screen or not, each time any of them ends an iteration, and every frame while anything transitions; a paused one costs nothing at rest. While a script changes styles every frame, it works through every keyframe of every loop each frame. These run on the main thread entirely:

- any other animated property, such as `box-shadow`, a mask or a colour;
- a `reverse` direction;
- a script loop;
- a listener for animation events;
- a moving layer the page's size that has pixels to draw.

A transition keeps that main thread busy for as long as it runs, even one of opacity, the more so the more animations are running.

So:

- **Animate with `transform` and `opacity` keyframes,** and leave animation events unlistened.
- **Give a loop as few keyframes as its motion takes,** as `motion.module.css` does, or whatever follows the pointer stutters.
- **Give what follows the pointer its way ahead as an animation,** as the lens does: Safari runs a page's frames at 60 a second and animations at the screen's rate.
- **Pause a loop while it's out of view,** as the doodles do (`data-away`), and run a demo only while it's on screen (`watchInView`).
- **After the first paint, move things only by transform.** A box that changes its size or place is a layout shift, which Lighthouse scores.
- **Check a change's idle CPU in Safari, how smoothly the lens follows the pointer there, and its CLS in Lighthouse.** Safari is where the cost shows.

## Accessibility

An illustration that changes when clicked says what happened in a polite live region, in the words it shows.
