import type { CSSProperties } from "react";
import { cx } from "../lib/cx";
import motion from "../styles/motion.module.css";
import { DownloadButton } from "./Download";
import styles from "./Dusk.module.css";
import glow from "./Glow.module.css";
import { Outline } from "./icons";
import { MOON, SPARKLE, STAR } from "./outlines";

// The banner's sky: the moon and three stars, each swaying or twinkling.
const SKY: {
	d: string;
	at: CSSProperties;
	size: number;
	motion: string;
	strokeWidth: number;
}[] = [
	{
		d: MOON,
		at: { right: "9%", top: 18 },
		size: 22,
		motion: motion.sway,
		strokeWidth: 1.5,
	},
	{
		d: SPARKLE,
		at: { right: "30%", top: 22 },
		size: 14,
		motion: motion.twinkle,
		strokeWidth: 1.6,
	},
	{
		d: STAR,
		at: { right: "44%", top: 12, animationDelay: "1.4s" },
		size: 10,
		motion: motion.twinkle,
		strokeWidth: 1.8,
	},
	{
		d: SPARKLE,
		at: { right: "18%", top: 46, animationDelay: "2.6s" },
		size: 9,
		motion: motion.twinkle,
		strokeWidth: 2,
	},
];

export function Dusk() {
	return (
		<section
			className={cx("night", styles.dusk)}
			data-lens-section
			data-lens-area
			data-doodle-clear="12"
		>
			<span className={styles.sky} aria-hidden="true" />
			<span className={cx(styles.sun, glow.glow)} aria-hidden="true" />
			{SKY.map(({ d, at, size, motion: move, strokeWidth }) => (
				<Outline
					key={d + size}
					className={cx(styles.star, move)}
					style={at}
					width={size}
					height={size}
					strokeWidth={strokeWidth}
				>
					<path d={d} />
				</Outline>
			))}
			<div className={styles.words}>
				<p className={cx("display-m", styles.title)}>
					Set it up before sunset.
				</p>
				<p className={cx("small", styles.note)}>
					Free and open source, for macOS 15 or later on Apple silicon.
				</p>
			</div>
			<DownloadButton />
		</section>
	);
}
