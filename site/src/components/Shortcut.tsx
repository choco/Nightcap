import type { JSX } from "@solidjs/web";
import { KEYS } from "../data/menus";
import { Outline } from "./icons";
import { Mini } from "./Mini";
import { Section, SplitHeading } from "./Section";
import styles from "./Shortcut.module.css";

/** The shortcut: one set of keys under two cards, telling a tap from a hold as the app does, which
 *  `<nightcap-shortcut>` plays out on the cards and the page. */
export function Shortcut() {
	return (
		<Section id="shortcut" class={styles.shortcut}>
			<SplitHeading title="One shortcut, two moves">
				Set a shortcut in Settings, <kbd>{KEYS}</kbd> to start with, and it
				works from any app. A tap switches Night Shift. A hold is a peek: true
				colour until you let go, then the warmth comes straight back.
			</SplitHeading>
			<nightcap-shortcut class={styles.host}>
				<div class={styles.cards} data-cards data-doodle-clear="12">
					<MoveCard
						move="tap"
						title="Tap"
						glyph={() => (
							<>
								<rect x="5" y="10" width="14" height="10.5" rx="3" />
								<path d="M12 3v3.4M6.6 4.6l1.6 2.6M17.4 4.6l-1.6 2.6" />
							</>
						)}
					>
						Night Shift turns off, and stays off until you tap again.
					</MoveCard>
					<MoveCard
						move="hold"
						title="Hold"
						glyph={() => (
							<>
								<path d="M12 2.5a9.5 9.5 0 1 1-9.5 9.5" />
								<rect x="8" y="8" width="8" height="8" rx="2" />
							</>
						)}
					>
						True colour while you hold. Night Shift stays on, and the moon says
						so.
					</MoveCard>
				</div>
				<div class={styles.press} data-doodle-clear="12">
					<button
						class={styles.keys}
						type="button"
						aria-label="Control Option Command N: tap to turn this page's Night Shift off or on, hold to see it in true colour"
					>
						<span class={styles.row} aria-hidden="true">
							{[...KEYS].map((key) => (
								<span class={styles.key}>
									<span class={styles.cap} data-cap>
										{key}
									</span>
								</span>
							))}
						</span>
					</button>
					<p class={styles.hint} aria-live="polite">
						Try the shortcut: tap the keys, then hold them.
					</p>
				</div>
			</nightcap-shortcut>
		</Section>
	);
}

/** A move's card, `data-move`, with a small Mac showing what the move does to it. */
function MoveCard(props: {
	move: "tap" | "hold";
	title: string;
	glyph: () => JSX.Element;
	children: JSX.Element;
}) {
	return (
		<figure class={styles.card} data-move={props.move}>
			<Mini warm moon="on" />
			<figcaption class={styles.caption}>
				<span class={styles.icon} aria-hidden="true">
					<Outline>{props.glyph()}</Outline>
					<span class={styles.litIcon}>
						<Outline>{props.glyph()}</Outline>
					</span>
				</span>
				<span class={styles.text}>
					<strong>{props.title}</strong>
					{props.children}
				</span>
			</figcaption>
		</figure>
	);
}
