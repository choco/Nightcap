import { useState } from "react";
import { nightShift, placeRow, separator } from "../data/menus";
import { MOMENTS } from "../data/moments";
import { cx } from "../lib/cx";
import motion from "../styles/motion.module.css";
import styles from "./Evening.module.css";
import { Menu } from "./Menu";
import { Section, SplitHeading } from "./Section";

/** One evening: what each moment does to the screen and the menu. */
export function Evening() {
	const [index, setIndex] = useState(3);
	const moment = MOMENTS[index];
	return (
		<Section id="evening" className={styles.evening}>
			<SplitHeading title="Overrule it anytime">
				Snooze a rule from its app's row in the menu, for half an hour or until
				morning. Or turn Night Shift on in Control Center while a rule holds it
				off: Nightcap goes along with you, and snoozes that rule until the
				schedule's next change instead of fighting you.
			</SplitHeading>
			<div className={styles.sky} aria-hidden="true" data-doodle-clear="12">
				{MOMENTS.map((m, i) => (
					<span
						key={m.time}
						className={cx(styles.marker, i === index && styles.on)}
						style={{ left: `${10 + i * 20}%` }}
					/>
				))}
			</div>
			<fieldset
				className={styles.moments}
				aria-label="Moments of one evening"
				data-lens-area
				data-doodle-clear="12"
			>
				{MOMENTS.map((m, i) => (
					<button
						key={m.time}
						className={styles.moment}
						type="button"
						aria-pressed={i === index}
						onClick={() => setIndex(i)}
					>
						<span className={styles.time}>
							<span
								className={cx(
									styles.dot,
									m.moon === "on" ? styles.warm : styles.trueColour,
								)}
								role="img"
								aria-label={m.moon === "on" ? "Warm screen" : "True colour"}
							/>
							{m.time}
						</span>
						<span className={styles.title}>{m.title}</span>
					</button>
				))}
			</fieldset>
			<div className={styles.row} data-doodle-clear="12">
				<p key={index} className={cx("body", motion.swap, styles.body)}>
					{moment.body}
				</p>
				<Menu
					className={styles.menu}
					look="night"
					entries={[
						nightShift(moment),
						separator,
						placeRow(moment.item, moment.app, moment.note),
					]}
					role="img"
					aria-label={`Nightcap's menu. Night Shift: ${moment.reason.join(" ")}. ${moment.item}${moment.note ? `: ${moment.note.join(" ")}` : ""}.`}
				/>
			</div>
		</Section>
	);
}
