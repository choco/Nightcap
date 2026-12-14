import type { ReactNode } from "react";
import { cx } from "../lib/cx";
import styles from "./Button.module.css";

export interface ButtonProps {
	href: string;
	primary?: boolean;
	large?: boolean;
	children: ReactNode;
}

/** A capsule link that springs on hover: `primary`, in moon with a gold edge, for the one action a
 *  view is about, and outlined for the rest. `large` is for the download button in the hero. */
export function Button({ href, primary, large, children }: ButtonProps) {
	return (
		<a
			className={cx(
				styles.button,
				large ? styles.large : styles.regular,
				primary ? styles.primary : styles.secondary,
			)}
			href={href}
		>
			{children}
		</a>
	);
}
