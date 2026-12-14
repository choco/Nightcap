import styles from "./Tint.module.css";

/** Night Shift's warmth over a drawn screen, while `data-on` (`on`, as first drawn). */
export function Tint(props: { on: boolean }) {
	return (
		<div class={styles.tint} data-tint data-on={props.on} aria-hidden="true">
			<span />
			<span />
		</div>
	);
}
