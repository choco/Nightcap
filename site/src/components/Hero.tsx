import { cx } from "../lib/cx";
import type { Doodle } from "../lib/doodles";
import motion from "../styles/motion.module.css";
import { Celestial } from "./Celestial";
import { Doodles } from "./Doodles";
import { DownloadButton, WhatsNew } from "./Download";
import styles from "./Hero.module.css";
import { Outline } from "./icons";
import { Nav } from "./Nav";
import { Scene } from "./Scene";

interface Props {
	doodles: Doodle[];
	shiftOn: boolean;
	onShift: () => void;
}

export function Hero({ doodles, shiftOn, onShift }: Props) {
	return (
		<section className={styles.hero} data-lens-section data-hero>
			<Doodles doodles={doodles} />
			<Celestial />
			<div className={styles.column}>
				<Nav shiftOn={shiftOn} onShift={onShift} />
				<header id="top" className={styles.header}>
					<div className={styles.content} data-doodle-clear="26">
						<span className={cx("label", styles.label)}>
							For Mac · free and open source
						</span>
						<h1 className={styles.title}>
							<span className={motion.rise}>Night Shift,</span>{" "}
							<span className={cx(motion.rise, styles.later)}>made yours.</span>
						</h1>
						<p className={cx("lead", motion.fadeIn, styles.intro)}>
							Nightcap brings Night Shift to your menu bar. Set how warm it
							gets, switch it or peek past it with a shortcut, and keep it off
							while the apps and websites you choose are in front.
						</p>
						<div className={styles.actions}>
							<DownloadButton showVersion />
							<span className={styles.requirements}>
								<span>macOS 15 or later, Apple silicon</span>
								<WhatsNew />
							</span>
						</div>
					</div>
					<Scene />
				</header>
			</div>
			<a className={styles.down} href="#how" data-doodle-clear="20">
				How it works
				<Outline className={motion.nudge} width="18" height="18">
					<path d="m6 9 6 6 6-6" />
				</Outline>
			</a>
		</section>
	);
}
