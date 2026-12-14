import type { JSX } from "@solidjs/web";
import { omit } from "solid-js";
import styles from "./Terminal.module.css";

export type TerminalProps = JSX.HTMLAttributes<HTMLElement> & {
	children: JSX.Element;
};

/** A terminal session with the `nightcap` command: a night panel in either theme, glowing gold.
 *  Each line is a `Command` or its `Output`, and long ones wrap, as a terminal window's would. */
export function Terminal(props: TerminalProps) {
	const figure = omit(props, "class", "children");
	return (
		<figure class={["night", "code", styles.terminal, props.class]} {...figure}>
			{props.children}
		</figure>
	);
}

/** A command line: the prompt, `nightcap` and what follows it. */
export const Command = (props: { children: JSX.Element }) => (
	<div class={styles.line}>
		<span class={styles.prompt}>$ </span>
		<span class={styles.command}>nightcap</span>
		{props.children}
	</div>
);

/** What a command printed. */
export const Output = (props: { children: JSX.Element }) => (
	<div class={[styles.line, styles.output]}>{props.children}</div>
);

/** An argument, in gold. It stays whole: a line breaks between arguments, never at a flag's
 *  hyphens. */
export const Arg = (props: { children: JSX.Element }) => (
	<span class={styles.arg}>{props.children}</span>
);

/** Night Shift's state in output: "off" warm, "on" in the check mark's green. */
export const State = (props: { on?: boolean }) =>
	props.on ? (
		<span class={styles.on}>on</span>
	) : (
		<span class={styles.off}>off</span>
	);
