import type { HTMLAttributes, ReactNode } from "react";
import { cx } from "../lib/cx";
import styles from "./Terminal.module.css";

export type TerminalProps = HTMLAttributes<HTMLElement> & {
	children: ReactNode;
};

/** A terminal session with the `nightcap` command: a night panel in either theme, glowing gold.
 *  Each line is a `Command` or its `Output`, and long ones wrap, as a terminal window's would. */
export function Terminal({ className, children, ...figure }: TerminalProps) {
	return (
		<figure
			className={cx("night", "code", styles.terminal, className)}
			{...figure}
		>
			{children}
		</figure>
	);
}

/** A command line: the prompt, `nightcap` and what follows it. */
export const Command = ({ children }: { children: ReactNode }) => (
	<div className={styles.line}>
		<span className={styles.prompt}>$ </span>
		<span className={styles.command}>nightcap</span>
		{children}
	</div>
);

/** What a command printed. */
export const Output = ({ children }: { children: ReactNode }) => (
	<div className={cx(styles.line, styles.output)}>{children}</div>
);

/** An argument, in gold. It stays whole: a line breaks between arguments, never at a flag's
 *  hyphens. */
export const Arg = ({ children }: { children: ReactNode }) => (
	<span className={styles.arg}>{children}</span>
);

/** Night Shift's state in output: "off" warm, "on" in the check mark's green. */
export const State = ({ on }: { on?: boolean }) =>
	on ? (
		<span className={styles.on}>on</span>
	) : (
		<span className={styles.off}>off</span>
	);
