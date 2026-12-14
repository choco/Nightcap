import motion from "../styles/motion.module.css";
import { Celestial } from "./Celestial";
import { HeroDoodles } from "./Doodles";
import { DownloadButton, WhatsNew } from "./Download";
import styles from "./Hero.module.css";
import { Outline } from "./icons";
import { Nav } from "./Nav";
import { Scene } from "./Scene";

export function Hero() {
	return (
		<section class={styles.hero} data-lens-section data-hero>
			<HeroDoodles />
			<Celestial />
			<div class={styles.column}>
				<Nav />
				<header id="top" class={styles.header}>
					<div class={styles.content} data-doodle-clear="26">
						<span class={["label", styles.label]}>
							For Mac · free and open source
						</span>
						<h1 class={styles.title}>
							<span class={motion.rise}>Night Shift,</span>{" "}
							<span class={[motion.rise, styles.later]}>made yours.</span>
						</h1>
						<p class={["lead", motion.fadeIn, styles.intro]}>
							Nightcap brings Night Shift to your menu bar. Set how warm it
							gets, switch it or peek past it with a shortcut, and keep it off
							while the apps and websites you choose are in front.
						</p>
						<div class={styles.actions}>
							<DownloadButton showVersion />
							<span class={styles.requirements}>
								<span>macOS 15 or later, Apple silicon</span>
								<WhatsNew />
							</span>
						</div>
					</div>
					<Scene />
				</header>
			</div>
			<a class={styles.down} href="#how" data-doodle-clear="20">
				How it works
				<Outline class={motion.nudge} width="18" height="18">
					<path d="m6 9 6 6 6-6" />
				</Outline>
			</a>
		</section>
	);
}
