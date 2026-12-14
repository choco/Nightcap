import json from "../../../design/tokens.json";
import { lead, type Tokens } from "./tokens";

const tokens: Tokens = json;

/** A page's title and, for a page search engines list, its address and what a link to it shows.
 *  A page that isn't listed is kept out of search results. */
export interface Head {
	title: string;
	listed?: { path: string; description: string; cardTitle: string };
}

/** The site's pages, as their heads show them. */
export const PAGES = {
	home: {
		title: "Nightcap",
		listed: {
			path: "/",
			description:
				"Nightcap brings Night Shift to your menu bar: set how warm it gets, switch it or peek past it with a shortcut, and keep it off for the apps and websites you choose.",
			cardTitle: "Nightcap: Night Shift, made yours",
		},
	},
	notFound: { title: "Not found · Nightcap" },
	privacy: {
		title: "Privacy policy · Nightcap",
		listed: {
			path: "/privacy/",
			description:
				"Nightcap collects nothing about you: what it keeps stays on your Mac. What it asks the internet, and why.",
			cardTitle: "Nightcap's privacy policy",
		},
	},
	terms: {
		title: "Terms of service · Nightcap",
		listed: {
			path: "/terms/",
			description:
				"The terms for using Nightcap, a free and open-source Mac app, and its site: free to use, provided as it is.",
			cardTitle: "Nightcap's terms of service",
		},
	},
	changelog: {
		title: "Changelog · Nightcap",
		listed: {
			path: "/changelog/",
			description:
				"What changed in each version of Nightcap, the Mac app that switches Night Shift off, or on, for the apps and websites you choose.",
			cardTitle: "Nightcap's changelog",
		},
	},
} satisfies Record<string, Head>;

/** What the social card, public/og.png, shows. */
export const CARD_ALT =
	"Night Shift, made yours: Nightcap's menu open in the Mac menu bar, keeping Night Shift off while Figma is in front";

/** The sky's colour in each appearance, for the browser's bars. */
export const SKY = (() => {
	const sky = tokens.color.tokens.find((token) => token.name === "sky");
	if (!sky || typeof sky.value === "string")
		throw new Error(
			"design/tokens.json: the sky needs a light and a dark value",
		);
	const { light, dark } = sky.value;
	return [
		{ theme: "light", color: light },
		{ theme: "dark", color: dark },
	];
})();

// The design system's faces, as the build serves them.
const served = import.meta.glob<string>("../../../design/fonts/*.woff2", {
	query: "?url",
	import: "default",
	eager: true,
});

/** The first screen's faces, the headline's and the text's, for the page to preload. */
export const FIRST_FACES = (["display", "text"] as const).map((key) => {
	const stack = tokens.type.families[key];
	if (!stack) throw new Error(`design/tokens.json has no ${key} family`);
	const family = lead(stack);
	const font = tokens.type.fonts.find(
		(font) => font.family === family && font.style === "normal",
	);
	if (!font) throw new Error(`design/tokens.json has no upright ${family}`);
	const url = served[`../../../design/${font.file}`];
	if (!url) throw new Error(`design/ has no ${font.file}`);
	return url;
});
