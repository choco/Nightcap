import { MENUS } from "../data/menus";
import { Clock } from "./Clock";
import { AppleLogo, MoonIcon } from "./icons";
import { Menu } from "./Menu";
import { Poster } from "./Poster";
import styles from "./Scene.module.css";

/** Nightcap in the menu bar with its menu open, while a rule keeps Night Shift off in Figma. */
export function Scene() {
	return (
		<figure
			class={styles.scene}
			data-lens-area
			data-doodle-clear="26"
			role="img"
			aria-label="Nightcap in the Mac menu bar with its menu open: a rule keeps Night Shift off while Figma is in front"
		>
			<div class={styles.bar} aria-hidden="true">
				<AppleLogo class={styles.apple} />
				<span class={styles.app}>Figma</span>
				<span class={styles.menus}>
					<span>File</span>
					<span>Edit</span>
					<span>View</span>
					<span>Object</span>
					<span>Plugins</span>
				</span>
				<span class={styles.spacer} />
				<span class={styles.status}>
					<span class={styles.moon}>
						<MoonIcon moon="forced" />
					</span>
					<Clock class={styles.clock} />
				</span>
			</div>
			<div class={styles.window} aria-hidden="true">
				<div class={styles.titlebar}>
					<span class={styles.lights}>
						<i />
						<i />
						<i />
					</span>
					Poster v3
				</div>
				<div class={styles.canvas}>
					<Poster />
				</div>
			</div>
			<Menu
				class={styles.menu}
				entries={MENUS.figma}
				look="mac"
				aria-hidden="true"
			/>
		</figure>
	);
}
