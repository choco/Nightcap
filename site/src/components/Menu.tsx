import type { JSX } from "@solidjs/web";
import { omit } from "solid-js";
import { APPS, KEYS, type MenuEntry } from "../data/menus";
import { Chevron, GlyphIcon, MoonIcon, Sun } from "./icons";
import styles from "./Menu.module.css";

export type MenuProps = JSX.HTMLAttributes<HTMLDivElement> & {
	entries: MenuEntry[];
	look: "mac" | "night";
};

/** Nightcap's menu, with the rows the app would show: in macOS's own look (`mac`), sized in em of
 *  the text its parent sets, 13px at the real menu's size, or as a night panel in the site's
 *  colours (`night`). */
export function Menu(props: MenuProps) {
	const rest = omit(props, "entries", "look", "class");
	return (
		<div
			class={[
				styles[props.look],
				props.look === "night" && "night",
				props.class,
			]}
			{...rest}
		>
			{props.entries.map((entry) => (
				<Entry entry={entry} />
			))}
		</div>
	);
}

function Entry(props: { entry: MenuEntry }) {
	const entry = props.entry;
	switch (entry.kind) {
		case "separator":
			return <div class={styles.separator} />;
		case "strength":
			return (
				<div class={styles.slider}>
					<span class={[styles.sun, styles.less]}>
						<Sun />
					</span>
					<span class={styles.track} style={{ "--value": String(entry.value) }}>
						<span class={styles.fill} />
						<span class={styles.knob} />
					</span>
					<span class={[styles.sun, styles.more]}>
						<Sun large />
					</span>
				</div>
			);
		case "nightShift":
			return (
				<Item
					checked={entry.moon !== "off"}
					image={<MoonIcon moon={entry.moon} />}
					title="Night Shift"
					subtitle={entry.reason}
					end={KEYS}
				/>
			);
		case "item": {
			const { image } = entry;
			const picture =
				"app" in image ? (
					<span class={styles.app} style={{ "--tile": APPS[image.app].tile }}>
						{APPS[image.app].letter}
					</span>
				) : (
					<GlyphIcon glyph={image.glyph} />
				);
			return (
				<Item
					image={picture}
					title={entry.title}
					subtitle={entry.subtitle}
					end={entry.submenu ? <Chevron /> : entry.key}
					indented={entry.indented}
				/>
			);
		}
	}
}

function Item(props: {
	checked?: boolean;
	image: JSX.Element;
	title: string;
	subtitle?: string[];
	end?: JSX.Element;
	indented?: boolean;
}) {
	return (
		<div class={[styles.item, props.indented && styles.indented]}>
			<span class={styles.check}>{props.checked ? "✓" : ""}</span>
			<span class={styles.image}>{props.image}</span>
			<span class={styles.text}>
				<span>{props.title}</span>
				{props.subtitle && (
					<span class={styles.subtitle}>{props.subtitle.join("\n")}</span>
				)}
			</span>
			<span class={styles.key}>{props.end}</span>
		</div>
	);
}
