import type { ReactNode } from "react";
import { cx } from "../lib/cx";
import { useBodyEdge } from "../lib/edge";
import layout from "../styles/layout.module.css";
import { Footer } from "./Footer";
import styles from "./Legal.module.css";
import { Wordmark } from "./Wordmark";

// Fixed, so the prerendered date and the hydrated one match wherever the page is read.
const day = new Intl.DateTimeFormat("en-GB", {
	dateStyle: "long",
	timeZone: "UTC",
});

/** A page of text beside the home page, such as the privacy policy, the terms or the changelog:
 *  the wordmark, the title and its lead under the sky, then the text on the ground, and the
 *  footer. `updated` is the day the text last changed, as YYYY-MM-DD, for a page that says so. */
export function Legal({
	title,
	lead,
	updated,
	children,
}: {
	title: string;
	lead: string;
	updated?: string;
	children: ReactNode;
}) {
	useBodyEdge();
	return (
		<div className={styles.page}>
			<header className={styles.sky}>
				<div className={layout.column}>
					<div className={styles.nav}>
						<Wordmark href="/" />
					</div>
					<div className={styles.heading}>
						<h1 className={cx("display-l", styles.title)}>{title}</h1>
						<p className={cx("lead", styles.lead)}>{lead}</p>
						{updated && (
							<p className={styles.updated}>
								Last updated{" "}
								<time dateTime={updated}>{day.format(new Date(updated))}</time>
							</p>
						)}
					</div>
				</div>
			</header>
			<main className={layout.column}>
				<article className={styles.text}>{children}</article>
				<Footer />
			</main>
		</div>
	);
}
