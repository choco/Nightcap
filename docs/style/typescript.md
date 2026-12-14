# TypeScript, React and CSS

## Tooling

- **Type checking:** TypeScript runs in strict mode, with `tsc -b` in CI.
- **Lint and format:** Biome, with its recommended rules. CI runs `biome ci`.
- **Dependencies** are pinned to exact versions at least two weeks old.
  - pnpm's `minimumReleaseAge` enforces the age for transitive dependencies too.

## React

- **Hydration:** a prerendered page hydrates into the same markup it was built with.
- **The visitor's clock, locale and window** apply after hydration, by changing text or transforms, never layout.

## CSS

- **Styles:** a component keeps its layout, type and measures in a CSS module beside it, over modern-normalize and the reset in `src/styles/main.css`.
- **Tokens:** a measure the design tokens name is their variable: `--space-<n>`, `--radius-<name>`, `--shadow-<name>`, `--font-<family>`.
- **Type:** a text style is a global class of its name, such as `lead` or `display-l`, in the components layer so a module sets over it. A module setting a style itself, as at a breakpoint, sets `font: var(--text-<style>)` and `letter-spacing: var(--tracking-<style>)`.
- **Breakpoints** are media queries on the width as it is: phones are narrower than `561px`.

## Motion

WebKit's compositor runs `transform` and `opacity` keyframe animations off the main thread. These all run on the main thread instead, restyling every animated element on the page, every frame:

- any other animated property, such as `box-shadow`, a mask or a colour;
- a `reverse` direction;
- a script loop;
- a listener for animation events;
- a moving layer the page's size that has pixels to draw.

A transition keeps that main thread busy for as long as it runs, even one of opacity.

So:

- **Animate with `transform` and `opacity` keyframes,** and leave animation events unlistened.
- **After the first paint, move things only by transform.** A box that changes its size or place is a layout shift, which Lighthouse scores.
- **Check a change's idle CPU in Safari and its CLS in Lighthouse.** Safari is where the cost shows.

## Accessibility

An illustration that changes when clicked says what happened in a polite live region, in the words it shows.
