import { Desk } from "./Desk";
import styles from "./How.module.css";
import { Section, SectionText } from "./Section";

export function How({ shiftOn }: { shiftOn: boolean }) {
	return (
		<Section id="how" className={styles.how}>
			<div className={styles.intro} data-lens-area data-doodle-clear="12">
				<h2>It follows what's in front</h2>
				<SectionText>
					Pick the apps, and the websites in Safari, Chrome, Firefox and more,
					that need true colour. While one is in front, Night Shift stays off.
					Switch away and it comes back, and your schedule carries on as before.
					Rules work the other way too: keep Night Shift on for the app you read
					in at night, even with it off everywhere else.
				</SectionText>
			</div>
			<Desk shiftOn={shiftOn} />
		</Section>
	);
}
