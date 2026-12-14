import type { JSX } from "@solidjs/web";
import motion from "../styles/motion.module.css";
import { DownloadButton } from "./Download";
import styles from "./Dusk.module.css";
import glow from "./Glow.module.css";
import { Outline } from "./icons";
import { MOON, SPARKLE, STAR } from "./outlines";

// The banner's sky: the moon and three stars, each swaying or twinkling.
const SKY: {
	d: string;
	at: JSX.CSSProperties;
	size: number;
	motion: string;
	strokeWidth: number;
}[] = [
	{
		d: MOON,
		at: { right: "9%", top: "18px" },
		size: 22,
		motion: motion.sway,
		strokeWidth: 1.5,
	},
	{
		d: SPARKLE,
		at: { right: "30%", top: "22px" },
		size: 14,
		motion: motion.twinkle,
		strokeWidth: 1.6,
	},
	{
		d: STAR,
		at: { right: "44%", top: "12px", "animation-delay": "1.4s" },
		size: 10,
		motion: motion.twinkle,
		strokeWidth: 1.8,
	},
	{
		d: SPARKLE,
		at: { right: "18%", top: "46px", "animation-delay": "2.6s" },
		size: 9,
		motion: motion.twinkle,
		strokeWidth: 2,
	},
];

export function Dusk() {
	return (
		<section
			class={["night", styles.dusk]}
			data-lens-section
			data-lens-area
			data-doodle-clear="12"
		>
			<span class={styles.sky} aria-hidden="true" />
			<span class={[styles.sun, glow.glow]} aria-hidden="true" />
			{SKY.map((star) => (
				<Outline
					class={[styles.star, star.motion]}
					style={star.at}
					width={star.size}
					height={star.size}
					stroke-width={star.strokeWidth}
				>
					<path d={star.d} />
				</Outline>
			))}
			<div class={styles.words}>
				<p class={["display-m", styles.title]}>Set it up before sunset.</p>
				<p class={["small", styles.note]}>
					Free and open source, for macOS 15 or later on Apple silicon.
				</p>
			</div>
			<DownloadButton />
		</section>
	);
}
