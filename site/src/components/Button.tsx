import type { JSX } from "@solidjs/web";
import styles from "./Button.module.css";

export interface ButtonProps {
	href: string;
	primary?: boolean;
	large?: boolean;
	children: JSX.Element;
}

/** A capsule link that springs on hover: `primary`, in moon with a gold edge, for the one action a
 *  view is about, and outlined for the rest. `large` is for the download button in the hero. */
export function Button(props: ButtonProps) {
	return (
		<a
			class={[
				styles.button,
				props.large ? styles.large : styles.regular,
				props.primary ? styles.primary : styles.secondary,
			]}
			href={props.href}
		>
			{props.children}
		</a>
	);
}
