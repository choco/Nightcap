import {
	type Box,
	type Doodle,
	type DoodleKind,
	type DoodleMotion,
	placeDoodles,
} from "../lib/doodles";
import { phoneQuery } from "../lib/phone";
import motion from "../styles/motion.module.css";
import styles from "./Doodles.module.css";

const MOTIONS: Record<DoodleMotion, string> = {
	twinkle: motion.twinkle,
	drift: motion.drift,
	sway: motion.sway,
	spin: motion.spin,
};

const box = (r: DOMRect, origin: DOMRect, margin: number): Box => ({
	left: r.left - origin.left - margin,
	right: r.right - origin.left + margin,
	top: r.top - origin.top - margin,
	bottom: r.bottom - origin.top + margin,
});

/** The boxes marked `data-doodle-clear` among `nodes`, each with the margin it gives. */
const cleared = (nodes: HTMLElement[], origin: DOMRect) =>
	nodes.map((node) =>
		box(node.getBoundingClientRect(), origin, Number(node.dataset.doodleClear)),
	);

/** `<nightcap-doodles>` (`Doodles`): places the doodles for the page's layer
 *  (`data-page-doodles`) and the hero's (`data-hero-doodles`), clear of the boxes marked `data-doodle-clear` with the margin
 *  to keep: the hero's of those in the hero, the page's of the rest. It places them once the page
 *  is laid out, and again when its width changes or the web fonts reflow the hero; when only the
 *  page's height changes, the ones that would now touch content or fall past its end are left out.
 *  On phones, only those marked to keep are drawn. A doodle out of view is marked `data-away`,
 *  which pauses its motion: Safari works on every running animation, on screen or not, each time
 *  one ends an iteration and every frame while anything transitions. */
export class Doodles extends HTMLElement {
	#away = new IntersectionObserver((entries) => {
		for (const entry of entries)
			entry.target.toggleAttribute("data-away", !entry.isIntersecting);
	});
	#reflow?: ResizeObserver;
	#timer?: ReturnType<typeof setTimeout>;
	// The doodles as last placed, and the hero they were placed around.
	#placed: { around: string; doodles: Doodle[] } | null = null;
	// Each doodle drawn, by its kind and place, so one that stays keeps its node, and its motion
	// runs on.
	#drawn = new Map<string, HTMLElement>();

	connectedCallback() {
		// Where the doodles go is the page's layout and its phone breakpoint, from the stylesheets,
		// which the page's script can run ahead of.
		if (document.readyState === "complete") this.#start();
		else window.addEventListener("load", this.#start, { once: true });
	}

	#start = () => {
		const root = this.parentElement;
		if (!root) throw new Error("the doodles have no page");
		const hero = root.querySelector<HTMLElement>("[data-hero]");
		if (!hero) throw new Error("the doodles have no hero");
		const heroLayer = hero.querySelector<HTMLElement>("[data-hero-doodles]");
		if (!heroLayer) throw new Error("the hero has no layer for doodles");
		const pageLayer = this.querySelector<HTMLElement>("[data-page-doodles]");
		if (!pageLayer) throw new Error("the page has no layer for doodles");
		const marked = [
			...root.querySelectorAll<HTMLElement>("[data-doodle-clear]"),
		];
		const heroMarked = marked.filter((node) => hero.contains(node));
		const pageMarked = marked.filter((node) => !hero.contains(node));
		const phone = phoneQuery();
		const draw = () => {
			const heroBox = hero.getBoundingClientRect();
			const heroHeight = hero.offsetHeight;
			const pageHeight = root.offsetHeight;
			const clear = cleared(heroMarked, heroBox);
			const around = JSON.stringify([heroBox.width, heroHeight, clear]);
			if (this.#placed?.around !== around)
				this.#placed = {
					around,
					doodles: placeDoodles(pageHeight, {
						width: heroBox.width,
						height: heroHeight,
						clear,
					}),
				};
			const pageBox = root.getBoundingClientRect();
			const content = cleared(pageMarked, pageBox);
			const offContent = (d: Doodle) => {
				const x = (d.x / 100) * pageBox.width;
				return !content.some(
					(r) =>
						x + d.size > r.left &&
						x < r.right &&
						d.y + d.size > r.top &&
						d.y < r.bottom,
				);
			};
			const all = phone.matches
				? this.#placed.doodles.filter((d) => d.keep)
				: this.#placed.doodles;
			const inHero = all.filter((d) => d.y + d.size < heroHeight);
			const inPage = all.filter(
				(d) =>
					d.y > heroHeight && d.y + d.size < pageHeight - 24 && offContent(d),
			);
			const kept = new Set([...inHero, ...inPage].map(key));
			for (const [drawn, node] of this.#drawn)
				if (!kept.has(drawn)) {
					this.#away.unobserve(node);
					node.remove();
					this.#drawn.delete(drawn);
				}
			this.#show(heroLayer, inHero);
			this.#show(pageLayer, inPage);
		};
		draw();
		const redraw = () => {
			clearTimeout(this.#timer);
			this.#timer = setTimeout(draw, 200);
		};
		// The page resizing, or the web fonts reflowing the hero's content.
		this.#reflow = new ResizeObserver(redraw);
		for (const node of heroMarked) this.#reflow.observe(node);
		this.#reflow.observe(root);
	};

	disconnectedCallback() {
		window.removeEventListener("load", this.#start);
		clearTimeout(this.#timer);
		this.#reflow?.disconnect();
		this.#away.disconnect();
	}

	// The layer's doodles, in order, moving only those out of place.
	#show(layer: HTMLElement, doodles: Doodle[]) {
		let next: Element | null = null;
		for (const d of doodles.toReversed()) {
			let node = this.#drawn.get(key(d));
			if (!node) {
				node = this.#draw(d.kind);
				this.#drawn.set(key(d), node);
			}
			style(node, d);
			if (node.parentElement !== layer || node.nextElementSibling !== next)
				layer.insertBefore(node, next);
			this.#away.observe(node);
			next = node;
		}
	}

	#draw(kind: DoodleKind): HTMLElement {
		const template = this.querySelector<HTMLTemplateElement>(
			`template[data-kind="${kind}"]`,
		);
		if (!template) throw new Error(`the doodles have no ${kind}`);
		const doodle = document.createElement("span");
		doodle.className = styles.doodle;
		const moving = document.createElement("span");
		moving.append(template.content.cloneNode(true));
		doodle.append(moving);
		return doodle;
	}
}

const key = (d: Doodle) => `${d.kind}-${d.x}-${d.y}`;

function style(doodle: HTMLElement, d: Doodle) {
	Object.assign(doodle.style, {
		left: `${d.x.toFixed(2)}%`,
		top: `${Math.round(d.y)}px`,
		width: `${d.size}px`,
		height: `${d.size}px`,
		transform: `rotate(${d.rot}deg)`,
		color: `var(${d.gold ? "--doodle-gold" : "--doodle"})`,
	});
	const moving = doodle.firstElementChild;
	if (!(moving instanceof HTMLElement))
		throw new Error("a doodle has no motion");
	moving.className = `${styles.motion} ${MOTIONS[d.motion]}`;
	moving.style.animationDelay = `${d.delay.toFixed(2)}s`;
	moving.style.setProperty("--cycle", `${d.duration.toFixed(1)}s`);
}
