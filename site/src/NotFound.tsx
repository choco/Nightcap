import { useRef } from "react";
import { Button } from "./components/Button";
import { Celestial } from "./components/Celestial";
import { Doodles, useDoodles } from "./components/Doodles";
import { Footer } from "./components/Footer";
import { Wordmark } from "./components/Wordmark";
import { REPO } from "./data/repo";
import { cx } from "./lib/cx";
import styles from "./NotFound.module.css";
import layout from "./styles/layout.module.css";
import motion from "./styles/motion.module.css";

/** The page Pages serves for a path that isn't there: the hero's sky, and the way back. */
export function NotFound() {
	const page = useRef<HTMLDivElement>(null);
	const doodles = useDoodles(page);
	return (
		<div ref={page} className={styles.page}>
			<div className={styles.sky} data-hero>
				<Doodles doodles={doodles.hero} />
				<Celestial />
				<div className={cx(layout.column, styles.column)}>
					<div className={styles.nav} data-doodle-clear="12">
						<Wordmark href="/" />
					</div>
					<main className={styles.main}>
						<div className={styles.content} data-doodle-clear="26">
							<span className={cx("label", styles.label)}>404 · Not found</span>
							<h1 className={cx("display-l", motion.rise, styles.title)}>
								Nothing at this address.
							</h1>
							<p className={cx("lead", motion.fadeIn, styles.intro)}>
								The link may be mistyped, or out of date. Everything about
								Nightcap is on its home page.
							</p>
							<div className={styles.actions}>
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
