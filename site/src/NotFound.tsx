import { Button } from "./components/Button";
import { Celestial } from "./components/Celestial";
import { Doodles, HeroDoodles } from "./components/Doodles";
import { Footer } from "./components/Footer";
import { Wordmark } from "./components/Wordmark";
import { REPO } from "./data/repo";
import styles from "./NotFound.module.css";
import layout from "./styles/layout.module.css";
import motion from "./styles/motion.module.css";

/** The page Pages serves for a path that isn't there: the hero's sky, and the way back. The sky
 *  is the whole page, so its doodles are all the hero's. */
export function NotFound() {
	return (
		<div class={styles.page}>
			<Doodles />
			<div class={styles.sky} data-hero>
				<HeroDoodles />
				<Celestial />
				<div class={[layout.column, styles.column]}>
					<div class={styles.nav} data-doodle-clear="12">
						<Wordmark href="/" />
					</div>
					<main class={styles.main}>
						<div class={styles.content} data-doodle-clear="26">
							<span class={["label", styles.label]}>404 · Not found</span>
							<h1 class={["display-l", motion.rise, styles.title]}>
								Nothing at this address.
							</h1>
							<p class={["lead", motion.fadeIn, styles.intro]}>
								The link may be mistyped, or out of date. Everything about
								Nightcap is on its home page.
							</p>
							<div class={styles.actions}>
								<Button href="/" primary>
									Back to Nightcap
								</Button>
								<Button href={REPO}>View on GitHub</Button>
							</div>
						</div>
					</main>
					<Footer />
				</div>
			</div>
		</div>
	);
}
