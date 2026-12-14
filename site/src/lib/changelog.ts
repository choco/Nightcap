import { Marked, Parser, type Token } from "marked";
import markdown from "../../../CHANGELOG.md?raw";

// A version's heading: "1.1.0 · 25 October 2026".
const heading = /^(\d+\.\d+\.\d+) · (\d{1,2} [A-Z][a-z]+ \d{4})$/;

const marked = new Marked({
	renderer: {
		heading({ depth, text }) {
			if (depth !== 2) return false;
			const match = heading.exec(text);
			if (!match)
				throw new Error(
					`CHANGELOG.md: "## ${text}" isn't a version and its day, as "## 1.1.0 · 25 October 2026"`,
				);
			const [, version, day] = match;
			return `<h2 id="v${version}"><span class="version">${version}</span> <span class="day">${day}</span></h2>\n`;
		},
	},
});

const tokens: Token[] = marked
	.lexer(markdown)
	.filter((token) => token.type !== "space");
const [first, second] = tokens;
if (
	first?.type !== "heading" ||
	first.depth !== 1 ||
	second?.type !== "paragraph" ||
	!second.tokens
)
	throw new Error("CHANGELOG.md doesn't open with its title and a paragraph");
const parser = new Parser();

/** The repo's CHANGELOG.md, rendered as the site is built: its title, the paragraph under it as
 *  plain text, and its versions as HTML, each version's heading anchored as `v<version>`, which
 *  the app links to after an update. */
export const title: string = first.text;
export const lead = parser.parseInline(second.tokens, parser.textRenderer);
export const html = marked.parser(tokens.slice(2));
