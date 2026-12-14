import { cx } from "../lib/cx";
import styles from "./Wordmark.module.css";

/** The app icon beside "Nightcap" in Caprasimo, linking to `href`. `compact`, as in the nav, keeps
 *  to a smaller icon alone on phones, leaving the row to the Night Shift switch. */
export function Wordmark({
	href,
	compact,
}: {
	href: string;
	compact?: boolean;
}) {
	return (
		<a className={cx(styles.wordmark, compact && styles.compact)} href={href}>
			<img src="/icon.svg" alt="Nightcap" width="44" height="44" />
			<span aria-hidden="true">Nightcap</span>
		</a>
	);
}
