import type { Moon } from "../data/menus";
import { Clock } from "./Clock";
import { MoonIcon } from "./icons";
import styles from "./Mini.module.css";
import { Poster } from "./Poster";
import { Tint } from "./Tint";

/** A small Mac with Figma in front, warm or in true colour, its moon `on` or `off`: each moon is
 *  drawn, as `data-moon`, and all but the one showing hidden. */
export function Mini(props: { warm: boolean; moon: Moon }) {
	return (
		<div class={styles.mini} aria-hidden="true">
			<div class={styles.bar}>
				<span class={styles.app}>Figma</span>
				<span class={styles.spacer} />
				{(["on", "off"] as const).map((moon) => (
					<span
						class={styles.moon}
						data-moon={moon}
						hidden={moon !== props.moon}
					>
						<MoonIcon moon={moon} />
					</span>
				))}
				<Clock timeOnly />
			</div>
			<div class={styles.win}>
				<Poster />
			</div>
			<Tint on={props.warm} />
		</div>
	);
}
