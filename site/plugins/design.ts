import {
	copyFileSync,
	existsSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	writeFileSync,
} from "node:fs";
import { fileURLToPath } from "node:url";
import type { AstroIntegration } from "astro";
import { type Plugin, searchForWorkspaceRoot } from "vite";
import type { Token, Tokens, Value } from "../src/lib/tokens.ts";

const source = fileURLToPath(
	new URL("../../design/tokens.json", import.meta.url),
);
const licenceSource = fileURLToPath(
	new URL("../../design/licenses/", import.meta.url),
);
const fonts = fileURLToPath(new URL("../../design/fonts/", import.meta.url));
const output = fileURLToPath(
	new URL("../src/styles/tokens.css", import.meta.url),
);
const appIcon = fileURLToPath(
	new URL("../../app/icons/AppIcon.svg", import.meta.url),
);
const icon = fileURLToPath(new URL("../public/icon.svg", import.meta.url));

// A value that names another token, such as "{night}", is that token's variable.
const css = (value: string) =>
	/^\{.+\}$/.test(value) ? `var(--${value.slice(1, -1)})` : value;

// A colour with a value for each theme is both, in light-dark().
function themed({ name, value }: Token<Value>): string {
	if (typeof value === "string") return css(value);
	if (!value.light || !value.dark)
		throw new Error(
			`design/tokens.json: ${name} needs a light and a dark value`,
		);
	return `light-dark(${css(value.light)},${css(value.dark)})`;
}

// A night panel stays night in the Day theme, so inside one each themed colour is its night value.
// A reference there names a colour both themes share, or it would take the Day theme's.
function night(colours: Token<Value>[]): string {
	const shared = new Set(
		colours
			.filter(({ value }) => typeof value === "string")
			.map(({ name }) => name),
	);
	const declarations = colours.flatMap(({ name, value }) => {
		if (typeof value === "string") return [];
		const reference = /^\{(.+)\}$/.exec(value.dark)?.[1];
		if (reference && !shared.has(reference))
			throw new Error(
				`design/tokens.json: ${name}'s night value names ${reference}, which differs by theme`,
			);
		return [`--${name}:${css(value.dark)}`];
	});
	return `.night{${declarations.join(";")};color-scheme:dark}`;
}

// Each text style as the `font` it sets, in its group's family, and its tracking.
function textStyles(tokens: Tokens): string[] {
	return tokens.type.groups.flatMap(({ family, styles }) => {
		if (!Object.hasOwn(tokens.type.families, family))
			throw new Error(`design/tokens.json: no family is called ${family}`);
		return styles.flatMap((style) => [
			`--text-${style.name}:${style.fontWeight} ${style.fontSize}/${style.lineHeight} var(--font-${family})`,
			`--tracking-${style.name}:${style.letterSpacing ?? "normal"}`,
		]);
	});
}

/** The design system's tokens as CSS: the fonts, the colours as variables on :root, light-dark()
 *  picking each theme's by the colour scheme, which is dark for the dark system appearance unless
 *  the page was set to light, and for an explicit dark choice, and always on a night panel
 *  (`.night`), but light on paper, and `only light`, or Safari's Adaptive Dark Mode darkens a page
 *  set to light while the system is dark; then the spacing, radii, shadows, families and text styles as variables, and each
 *  text style as a class of its name, in the components layer, so a component's own module sets
 *  over it. */
function tokensCss(tokens: Tokens): string {
	const colours = tokens.color.tokens;
	const styles = tokens.type.groups.flatMap(({ styles }) => styles);
	return [
		"/* Generated from design/tokens.json by site/plugins/design.ts. */",
		...tokens.type.fonts.map(
			(font) =>
				`@font-face{font-family:"${font.family}";src:url("../../../design/${font.file}") format("woff2");font-weight:${font.weight};font-style:${font.style};font-display:swap}`,
		),
		`:root{${colours.map((token) => `--${token.name}:${themed(token)}`).join(";")};color-scheme:only light}`,
		"@media screen{",
		`@media (prefers-color-scheme: dark){:root:not([data-theme="light"]){color-scheme:dark}}`,
		`:root[data-theme="dark"]{color-scheme:dark}`,
		night(colours),
		"}",
		`:root{${[
			...[
				...tokens.spacing.tokens,
				...tokens.radius.tokens,
				...tokens.shadow.tokens,
			].map(({ name, value }) => `--${name}:${value}`),
			...Object.entries(tokens.type.families).map(
				([family, stack]) => `--font-${family}:${stack}`,
			),
			...textStyles(tokens),
		].join(";")}}`,
		`@layer components{${styles.map(({ name }) => `.${name}{font:var(--text-${name});letter-spacing:var(--tracking-${name})}`).join("")}}`,
		"",
	].join("\n");
}

const readTokens = (): Tokens => JSON.parse(readFileSync(source, "utf8"));

function writeTokens() {
	const css = tokensCss(readTokens());
	// Unchanged content leaves the file alone, so the dev server doesn't reload for nothing.
	if (!existsSync(output) || readFileSync(output, "utf8") !== css)
		writeFileSync(output, css);
}

const copyIcon = () => copyFileSync(appIcon, icon);

/** What the site takes from the rest of the repo: src/styles/tokens.css from the design system's
 *  tokens, and public/icon.svg, the app icon, both written before Vite reads anything and again
 *  when their sources change while serving. */
export function design(): Plugin {
	return {
		name: "nightcap:design",
		config(config) {
			writeTokens();
			copyIcon();
			// tokens.css sets the design system's faces from design/fonts/, outside the site.
			return {
				server: {
					fs: {
						allow: [
							searchForWorkspaceRoot(config.root ?? process.cwd()),
							fonts,
						],
					},
				},
			};
		},
		configureServer(server) {
			server.watcher.add([source, appIcon]);
			server.watcher.on("change", (path) => {
				if (path === source) writeTokens();
				if (path === appIcon) copyIcon();
			});
		},
	};
}

/** The licences of the fonts the site ships, under licenses/ in the built site. */
export function licences(): AstroIntegration {
	return {
		name: "nightcap:licences",
		hooks: {
			"astro:build:done": ({ dir }) => {
				const built = new URL("licenses/", dir);
				mkdirSync(built, { recursive: true });
				for (const licence of readdirSync(licenceSource).filter((name) =>
					name.endsWith(".txt"),
				))
					copyFileSync(licenceSource + licence, new URL(licence, built));
			},
		},
	};
}
