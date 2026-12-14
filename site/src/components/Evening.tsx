import { nightShift, placeRow, separator } from "../data/menus";
import { MOMENTS } from "../data/moments";
import motion from "../styles/motion.module.css";
import styles from "./Evening.module.css";
import { Menu } from "./Menu";
import { Section, SplitHeading } from "./Section";

// The moment picked as the page arrives: past midnight, in Figma.
const picked = 3;

/** One evening: what each moment does to the screen and the menu. Each moment's words and menu
 *  are drawn, as `data-moment`, and `<nightcap-evening>` shows the picked one's. */
export function Evening() {
	return (
		<Section id="evening" class={styles.evening}>
			<SplitHeading title="Overrule it anytime">
				Snooze a rule from its app's row in the menu, for half an hour or until
				morning. Or turn Night Shift on in Control Center while a rule holds it
				off: Nightcap goes along with you, and snoozes that rule until the
				schedule's next change instead of fighting you.
			</SplitHeading>
			<nightcap-evening class={styles.host}>
				<div class={styles.sky} aria-hidden="true" data-doodle-clear="12">
					{MOMENTS.map((_, i) => (
						<span
							class={styles.marker}
							data-marker={i}
							data-on={i === picked}
							style={{ left: `${10 + i * 20}%` }}
						/>
					))}
				</div>
				<fieldset
					class={styles.moments}
					aria-label="Moments of one evening"
					data-lens-area
					data-doodle-clear="12"
				>
					{MOMENTS.map((m, i) => (
						<button
							class={styles.moment}
							type="button"
							aria-pressed={i === picked ? "true" : "false"}
							data-pick={i}
						>
							<span class={styles.time}>
								<span
									class={[
										styles.dot,
										m.moon === "on" ? styles.warm : styles.trueColour,
									]}
									role="img"
									aria-label={m.moon === "on" ? "Warm screen" : "True colour"}
								/>
								{m.time}
							</span>
							<span class={styles.title}>{m.title}</span>
						</button>
					))}
				</fieldset>
				<div class={styles.row} data-doodle-clear="12">
					{MOMENTS.map((m, i) => (
						<p
							class={["body", motion.swap, styles.body]}
							data-moment={i}
							hidden={i !== picked}
						>
							{m.body}
						</p>
					))}
					{MOMENTS.map((m, i) => (
						<Menu
							class={styles.menu}
							look="night"
							entries={[
								nightShift(m),
								separator,
								placeRow(m.item, m.app, m.note),
							]}
							role="img"
							aria-label={`Nightcap's menu. Night Shift: ${m.reason.join(" ")}. ${m.item}${m.note ? `: ${m.note.join(" ")}` : ""}.`}
							data-moment={i}
							hidden={i !== picked}
						/>
					))}
				</div>
			</nightcap-evening>
		</Section>
	);
}
