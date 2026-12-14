import type { ReactNode } from "react";
import { REPO } from "../data/repo";
import { cx } from "../lib/cx";
import { Outline } from "./icons";
import styles from "./Nav.module.css";
import { Wordmark } from "./Wordmark";

export function Nav({
	shiftOn,
	onShift,
}: {
	shiftOn: boolean;
	onShift: () => void;
}) {
	return (
		<nav className={styles.nav} aria-label="Main" data-doodle-clear="12">
			<Wordmark href="#top" compact />
			<div className={styles.grow} />
			<div className={styles.links}>
				<NavLink href="#how" wide>
					How it works
				</NavLink>
				<span className={styles.divider} aria-hidden="true" />
				<NavLink href={REPO}>
					GitHub
					<Outline width="13" height="13" strokeWidth="2.2">
						<path d="M8 16 16 8M9.5 8H16v6.5" />
					</Outline>
				</NavLink>
			</div>
			<button
				className={styles.switch}
				type="button"
				aria-pressed={shiftOn}
				onClick={onShift}
			>
				<span className={styles.track}>
					<span className={styles.knob} />
				</span>
				<span>{shiftOn ? "Night Shift: On" : "Night Shift: Off"}</span>
			</button>
		</nav>
	);
}

function NavLink({
	href,
	wide,
	children,
}: {
	href: string;
	wide?: boolean;
	children: ReactNode;
}) {
	return (
		<a className={cx(styles.link, wide && styles.wide)} href={href}>
			{children}
		</a>
	);
}
