import styles from "./Wordmark.module.css";

/** The app icon beside "Nightcap" in Caprasimo, linking to `href`. `compact`, as in the nav, keeps
 *  to a smaller icon alone on phones, leaving the row to the Night Shift switch. */
export function Wordmark(props: { href: string; compact?: boolean }) {
	return (
		<a
			class={[styles.wordmark, props.compact && styles.compact]}
			href={props.href}
		>
			<img src="/icon.svg" alt="Nightcap" width="44" height="44" />
			<span aria-hidden="true">Nightcap</span>
		</a>
	);
}
