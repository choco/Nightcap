import type { JSX } from "@solidjs/web";
import { omit } from "solid-js";
import styles from "./Section.module.css";

/** One of the page's sections, ruled off from the one above. */
export function Section(props: JSX.HTMLAttributes<HTMLElement>) {
	const section = omit(props, "class");
	return (
		<section
			class={[styles.section, props.class]}
			data-lens-section
			{...section}
		/>
	);
}

export function SectionText(props: { class?: string; children: JSX.Element }) {
	return <p class={["body", styles.text, props.class]}>{props.children}</p>;
}

/** A section's headline beside its text, the text dropping under it where they don't fit. */
export function SplitHeading(props: { title: string; children: JSX.Element }) {
	return (
		<div class={styles.split} data-doodle-clear="12">
			<h2 class={styles.splitTitle}>{props.title}</h2>
			<SectionText class={styles.splitText}>{props.children}</SectionText>
		</div>
	);
}
