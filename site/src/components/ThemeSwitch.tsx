import type { JSX } from "@solidjs/web";
import type { Choice } from "../lib/theme";
import { Outline } from "./icons";
import { MOON, RAYS } from "./outlines";
import styles from "./ThemeSwitch.module.css";

const CHOICES: { choice: Choice; label: string; glyph: () => JSX.Element }[] = [
	{
		choice: "system",
		label: "Match the system",
		glyph: () => (
			<>
				<circle cx="12" cy="12" r="8" />
				<path d="M12 4a8 8 0 0 1 0 16z" fill="currentColor" />
			</>
		),
	},
	{
		choice: "light",
		label: "Light",
		glyph: () => (
			<>
				<circle cx="12" cy="12" r="4.2" />
				<path d={RAYS} />
			</>
		),
	},
	{ choice: "dark", label: "Dark", glyph: () => <path d={MOON} /> },
];

/** The appearance: the system's, unless this switch chose one, remembered on this device. Each
 *  page applies a remembered choice before its first paint (src/layouts/Base.astro). The page
 *  arrives showing the system's, since only the visitor's browser knows theirs, and
 *  `<nightcap-theme-switch>` shows theirs. */
export function ThemeSwitch(props: { class?: string }) {
	return (
		<nightcap-theme-switch
			class={[styles.switch, props.class]}
			role="group"
			aria-label="Appearance"
		>
			{CHOICES.map((option) => (
				<button
					class={styles.theme}
					type="button"
					aria-label={option.label}
					title={option.label}
					aria-pressed={option.choice === "system" ? "true" : "false"}
					data-choice={option.choice}
				>
					<Outline width="17" height="17" stroke-width="1.7">
						{option.glyph()}
					</Outline>
				</button>
			))}
		</nightcap-theme-switch>
	);
}
