// Builds the design system's components from the site's, into design/components/: bundle.js, the
// components its previews mount, with the custom elements that give them their behaviour, Solid
// and its hyperscript `h`, as `window.Nightcap` (src/bundle.tsx); bundle.css, the site's own
// stylesheet with its faces inline, so a preview draws exactly as the site does; and index.d.ts,
// their types, for the design system to show their props.
import { readFile, rm, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import solid from "@solidjs/vite-plugin";
import { build as rolldown } from "rolldown";
import { dts } from "rolldown-plugin-dts";
import { build } from "vite";
import { design } from "./plugins/design.ts";

const root = fileURLToPath(new URL(".", import.meta.url));
const out = new URL("../build/design/", import.meta.url);
const target = new URL("../design/components/", import.meta.url);

// The names, in order, that the design system lists as components, each with a card of its own.
const CARDS = ["Button", "Menu", "Scene", "Terminal"];

await rm(out, { recursive: true, force: true });
await build({
	root,
	configFile: false,
	publicDir: false,
	logLevel: "warn",
	plugins: [solid(), design()],
	define: { "process.env.NODE_ENV": JSON.stringify("production") },
	build: {
		// The site's, as Astro builds it, so the bundle's CSS and JavaScript are the site's.
		target: "esnext",
		cssMinify: "lightningcss",
		outDir: fileURLToPath(out),
		emptyOutDir: false,
		assetsInlineLimit: () => true,
		lib: {
			entry: "src/bundle.tsx",
			name: "Nightcap",
			formats: ["iife"],
			fileName: () => "bundle.js",
			cssFileName: "bundle",
		},
	},
});

// The components' types in one module, as the bundle's entry exports them.
await rolldown({
	cwd: root,
	input: { index: "src/bundle.tsx" },
	external: [/^@solidjs\//, /^solid-js(\/|$)/],
	plugins: [dts({ dtsOnly: true })],
	output: { dir: fileURLToPath(out), format: "es" },
	logLevel: "warn",
});

for (const file of ["bundle.js", "bundle.css"]) {
	const text = await readFile(new URL(file, out), "utf8");
	// The design system inlines its scripts and stylesheet, which one of these would end early.
	if (/<\/script|<!--|<\/style/i.test(text))
		throw new Error(
			`${file} has text that would end the element it's inlined in`,
		);
	await writeFile(
		new URL(file, target),
		file === "bundle.js"
			? `/* @ds-bundle: ${JSON.stringify({ format: 4, namespace: "Nightcap", components: CARDS.map((name) => ({ name })) })} */\n${text}`
			: text,
	);
}
await writeFile(
	new URL("index.d.ts", target),
	`// The Nightcap components' types, from the site's source (pnpm --dir site bundle).\n${await readFile(new URL("index.d.ts", out), "utf8")}`,
);
