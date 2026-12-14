import type { HTMLAttributes, ReactNode } from "react";
import { cx } from "../lib/cx";
import styles from "./Section.module.css";

/** One of the page's sections, ruled off from the one above. */
export function Section({ className, ...rest }: HTMLAttributes<HTMLElement>) {
	return (
		<section
			className={cx(styles.section, className)}
			data-lens-section
			{...rest}
		/>
	);
}

export function SectionText({
	className,
	children,
}: {
	className?: string;
	children: ReactNode;
}) {
	return <p className={cx("body", styles.text, className)}>{children}</p>;
}

/** A section's headline beside its text, the text dropping under it where they don't fit. */
export function SplitHeading({
	title,
	children,
}: {
	title: string;
	children: ReactNode;
}) {
	return (
		<div className={styles.split} data-doodle-clear="12">
			<h2 className={styles.splitTitle}>{title}</h2>
			<SectionText className={styles.splitText}>{children}</SectionText>
		</div>
	);
}
