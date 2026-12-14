import styles from "./Poster.module.css";

export function Poster() {
	return (
		<div class={styles.board}>
			<div class={styles.circle} />
			<div class={styles.square} />
			<div class={styles.bar} />
		</div>
	);
}
