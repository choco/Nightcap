import type { JSX } from "@solidjs/web";
import layout from "../styles/layout.module.css";
import { BodyEdge } from "./BodyEdge";
import { Footer } from "./Footer";
import styles from "./Legal.module.css";
import { Wordmark } from "./Wordmark";

const day = new Intl.DateTimeFormat("en-GB", {
	dateStyle: "long",
	timeZone: "UTC",
});

/** A page of text beside the home page, such as the privacy policy, the terms or the changelog:
 *  the wordmark, the title and its lead under the sky, then the text on the ground, and the
 *  footer. `updated` is the day the text last changed, as YYYY-MM-DD, for a page that says so. */
export function Legal(props: {
	title: string;
	lead: string;
	updated?: string;
	children: JSX.Element;
}) {
	return (
		<div class={styles.page}>
			<BodyEdge />
			<header class={styles.sky}>
				<div class={layout.column}>
					<div class={styles.nav}>
						<Wordmark href="/" />
					</div>
					<div class={styles.heading}>
						<h1 class={["display-l", styles.title]}>{props.title}</h1>
						<p class={["lead", styles.lead]}>{props.lead}</p>
						{props.updated && (
							<p class={styles.updated}>
								Last updated{" "}
								<time datetime={props.updated}>
									{day.format(new Date(props.updated))}
								</time>
							</p>
						)}
					</div>
				</div>
			</header>
			<main class={layout.column}>
				<article class={styles.text}>{props.children}</article>
				<Footer />
			</main>
		</div>
	);
}
