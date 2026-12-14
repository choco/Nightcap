import type { JSX } from "@solidjs/web";
import type { DoodleKind } from "../lib/doodles";
import styles from "./Doodles.module.css";
import { Outline } from "./icons";
import { MOON, SPARKLE, STAR } from "./outlines";

const PATHS: Record<DoodleKind, () => JSX.Element> = {
	star: () => <path d={STAR} />,
	sparkle: () => <path d={SPARKLE} />,
	dot: () => <circle cx="12" cy="12" r="9" fill="currentColor" stroke="none" />,
	moon: () => <path d={MOON} />,
	sun: () => (
		<>
			<circle cx="12" cy="12" r="4.4" />
			<path d="M12 2.6v2.6M12 18.8v2.6M2.6 12h2.6M18.8 12h2.6M5.4 5.4l1.9 1.9M16.7 16.7l1.9 1.9M5.4 18.6l1.9-1.9M16.7 7.3l1.9-1.9" />
		</>
	),
};

/** The page's doodles: a layer behind its content, and one behind the hero's (`HeroDoodles`).
 *  `<nightcap-doodles>` places them once the page is laid out, from each kind's drawing
 *  (`data-kind`). */
export function Doodles() {
	return (
		<nightcap-doodles class={styles.host}>
			<div class={styles.layer} aria-hidden="true" data-page-doodles />
			{(Object.keys(PATHS) as DoodleKind[]).map((kind) => (
				<template data-kind={kind}>
					<Outline class={styles.drawing} stroke-width="1.5">
						{PATHS[kind]()}
					</Outline>
				</template>
			))}
		</nightcap-doodles>
	);
}

/** The hero's layer of doodles, which the page's (`Doodles`) fills. */
export function HeroDoodles() {
	return <div class={styles.layer} aria-hidden="true" data-hero-doodles />;
}
