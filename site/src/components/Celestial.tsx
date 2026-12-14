import motion from "../styles/motion.module.css";
import styles from "./Celestial.module.css";
import glow from "./Glow.module.css";

export function Celestial() {
	return (
		<div class={styles.celestial} aria-hidden="true">
			<div class={styles.moon}>
				<div class={[styles.ring, styles.near, motion.spin]} />
				<div class={[styles.ring, styles.far, motion.spinBack]} />
				<div class={[styles.glow, glow.glow]} />
				<div class={styles.disc} />
			</div>
			<div class={styles.sun}>
				<div class={[styles.rays, motion.spin]}>
					<svg
						aria-hidden="true"
						viewBox="0 0 100 100"
						fill="none"
						stroke="var(--doodle-gold)"
						stroke-width="0.7"
						stroke-linecap="round"
					>
						<path d="M50 2v9M50 89v9M2 50h9M89 50h9M16 16l6.4 6.4M77.6 77.6l6.4 6.4M16 84l6.4-6.4M77.6 22.4l6.4-6.4M31.6 5.6l3.4 8.3M65 86.1l3.4 8.3M5.6 31.6l8.3 3.4M86.1 65l8.3 3.4M5.6 68.4l8.3-3.4M86.1 35l8.3-3.4M31.6 94.4l3.4-8.3M65 13.9l3.4-8.3" />
					</svg>
				</div>
				<div class={[styles.disc, glow.glow]} />
			</div>
		</div>
	);
}
