import solid from "@astrojs/solid-js";
import { defineConfig, envField } from "astro/config";
import { design, licences } from "./plugins/design.ts";

export default defineConfig({
	site: "https://nightcap.choco.me",
	outDir: "../build/site",
	integrations: [licences(), solid()],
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
