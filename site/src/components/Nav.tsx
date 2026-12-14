import type { JSX } from "@solidjs/web";
import { REPO } from "../data/repo";
import { Outline } from "./icons";
import styles from "./Nav.module.css";
import { Wordmark } from "./Wordmark";

export function Nav() {
	return (
		<nav class={styles.nav} aria-label="Main" data-doodle-clear="12">
			<Wordmark href="#top" compact />
			<div class={styles.grow} />
			<div class={styles.links}>
				<NavLink href="#how" wide>
					How it works
				</NavLink>
				<span class={styles.divider} aria-hidden="true" />
				<NavLink href={REPO}>
					GitHub
					<Outline width="13" height="13" stroke-width="2.2">
						<path d="M8 16 16 8M9.5 8H16v6.5" />
					</Outline>
				</NavLink>
			</div>
			<nightcap-switch class={styles.host}>
				<button class={styles.switch} type="button" aria-pressed="true">
					<span class={styles.track}>
						<span class={styles.knob} />
					</span>
					<span data-label>Night Shift: On</span>
				</button>
			</nightcap-switch>
		</nav>
	);
}

function NavLink(props: {
	href: string;
	wide?: boolean;
	children: JSX.Element;
}) {
	return (
		<a class={[styles.link, props.wide && styles.wide]} href={props.href}>
			{props.children}
		</a>
	);
}
