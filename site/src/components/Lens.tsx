import styles from "./Lens.module.css";

/** The page's Night Shift tint and the ring around the true-colour circle cut out of it, which
 *  `<nightcap-lens>` moves. */
export function Lens() {
	return (
		<nightcap-lens class={styles.host}>
			<div class={styles.tint} data-tint aria-hidden="true">
				<div class={styles.sway}>
					<div class={[styles.sway, styles.pieces]}>
						<div class={styles.hole} data-hole />
						<div class={styles.above} />
						<div class={styles.below} />
						<div class={styles.left} />
						<div class={styles.right} />
					</div>
				</div>
			</div>
			<div class={styles.ring} data-ring aria-hidden="true">
				<div class={styles.sway}>
					<div class={styles.sway}>
						<div class={styles.circle} />
					</div>
				</div>
			</div>
		</nightcap-lens>
	);
}
