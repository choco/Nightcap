import solid from "@astrojs/solid-js";
import { defineConfig, envField } from "astro/config";
import { design, licences } from "./plugins/design.ts";

export default defineConfig({
	site: "https://nightcap.choco.me",
	outDir: "../build/site",
	integrations: [licences(), solid()],
	// No code is highlighted: Shiki colours code with inline styles of its own, which the policy
	// below would have to allow.
	markdown: { syntaxHighlight: false },
	security: {
		// A page loads only its own files, frames and posts nothing, and no script writes HTML. Style
		// attributes are the components' own: positions and colours set as they render.
		csp: {
			directives: [
				"default-src 'none'",
				"font-src 'self'",
				"img-src 'self'",
				"base-uri 'none'",
				"form-action 'none'",
				"require-trusted-types-for 'script'",
				"trusted-types 'none'",
			],
			styleDirective: {
				resources: [
					{ resource: "'self'", kind: "element" },
					{ resource: "'unsafe-inline'", kind: "attribute" },
				],
			},
		},
	},
	env: {
		schema: {
			// The newest release, which the Pages deploy builds the site with (release/site): its
			// version, and the address of its DMG, or the zip of a release that has none.
			RELEASE_VERSION: envField.string({
				context: "server",
				access: "public",
				optional: true,
			}),
			RELEASE_URL: envField.string({
				context: "server",
				access: "public",
				optional: true,
				url: true,
			}),
		},
	},
	vite: {
		plugins: [design()],
		build: {
			// Vite's own default target, baseline-widely-available, rather than Astro's esnext: for
			// it, Lightning CSS lowers the tokens' light-dark() to variables, since its Safari
			// predates light-dark().
			cssTarget: [
				"chrome111",
				"edge111",
				"firefox114",
				"safari16.4",
				"ios16.4",
			],
			cssMinify: "lightningcss",
		},
	},
});
