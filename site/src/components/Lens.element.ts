import { phoneQuery } from "../lib/phone";

// The sway, across and down at different paces, so the circle traces a slow figure.
const SWAY = [
	{ axis: "X", share: "width", duration: 5700 },
	{ axis: "Y", share: "height", duration: 7850 },
] as const;

/** How much of its way to the pointer the circle still has to go after `ms`: it covers a tenth of
 *  what's left each sixtieth of a second. */
const left = (ms: number) => 0.9 ** ((ms / 1000) * 60);

// How far ahead of each frame the circle's way to the pointer is given to the browser, in ms, and
// in how many straight stretches.
const AHEAD = 100;
const STRETCHES = 8;

function part(lens: HTMLElement, selector: string): HTMLElement {
	const element = lens.querySelector<HTMLElement>(selector);
	if (!element) throw new Error(`the lens has no ${selector}`);
	return element;
}

/** `<nightcap-lens>` (`Lens`): moves the true-colour circle and its ring over the page.
 *
 *  The circle follows the pointer, staying under it through scrolling. After 2.5 s still, it
 *  wanders over the lens area (`data-lens-area`) of the section (`data-lens-section`) most in
 *  view, or, on phones, which have no pointer to steer it, over the page's first lens area, the
 *  hero's scene. Following, the circle eases towards the pointer: Safari runs the page's frames at
 *  60 a second, so each gives the browser the way ahead as an animation, which it draws at the
 *  screen's own rate and through a late frame. Wandering, it glides there and sways, 32% of the area either side, as animations the
 *  browser runs by itself, so a page at rest does no work for it. While the page's Night Shift is
 *  off, and on phones while the scene is out of view, there's nothing to see, and the lens
 *  rests. */
export class Lens extends HTMLElement {
	#stop?: () => void;

	connectedCallback() {
		// Where the circle goes is the page's layout and its phone breakpoint, from the stylesheets,
		// which the page's script can run ahead of.
		if (document.readyState === "complete") this.#start();
		else window.addEventListener("load", this.#start, { once: true });
	}

	#start = () => {
		const root = this.closest("nightcap-night-shift");
		if (!root) throw new Error("the lens is outside the page's Night Shift");
		const tinted = part(this, "[data-tint]");
		const ringed = part(this, "[data-ring]");
		const cutout = part(this, "[data-hole]");
		const circles = [tinted, ringed];
		const firstArea = root.querySelector("[data-lens-area]");
		if (!firstArea) throw new Error("the lens has no area");
		const phone = phoneQuery();
		const reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)");
		const written = new Map<string, string>();
		const set = (values: Record<string, number>) => {
			for (const [name, number] of Object.entries(values)) {
				const value = `${number.toFixed(1)}px`;
				if (written.get(name) === value) continue;
				written.set(name, value);
				for (const circle of circles) circle.style.setProperty(name, value);
			}
		};
		// Steered, the circles move only as the lens moves them, without a glide (Lens.module.css).
		const steer = (on: boolean) => {
			for (const circle of circles) circle.toggleAttribute("data-steered", on);
		};
		// Where a box's centre is on the page, and its size.
		const centre = (element: Element) => {
			const box = root.getBoundingClientRect();
			const r = element.getBoundingClientRect();
			return {
				x: r.left + r.width / 2 - box.left,
				y: r.top + r.height / 2 - box.top,
				width: r.width,
				height: r.height,
			};
		};
		const where = () => centre(cutout);

		// Whether there's anything to see: the page's Night Shift on, and on phones the scene in view.
		let nightShift = root.on;
		let sceneSeen = true;
		let sways: Animation[] = [];
		const follows = circles.map((circle) => {
			const way = new KeyframeEffect(circle, null, {
				duration: AHEAD,
				fill: "both",
			});
			return { way, animation: new Animation(way) };
		});
		const seen = () => {
			const showing = nightShift && (!phone.matches || sceneSeen);
			for (const sway of sways) {
				if (showing) sway.play();
				else sway.pause();
			}
		};
		const still = () => {
			for (const sway of sways) sway.cancel();
			sways = [];
			for (const { animation } of follows) animation.cancel();
		};
		const sway = (size: { width: number; height: number }) => {
			still();
			if (reducedMotion.matches) return;
			for (const circle of circles) {
				let element: HTMLElement = circle;
				for (const { axis, share, duration } of SWAY) {
					const child = element.firstElementChild;
					if (!(child instanceof HTMLElement))
						throw new Error("the lens has no sway");
					element = child;
					const reach = size[share] * 0.32;
					sways.push(
						element.animate(
							[
								{ transform: `translate${axis}(${-reach}px)` },
								{ transform: `translate${axis}(${reach}px)` },
							],
							{
								duration,
								// Halfway, where the sway passes the middle, so it starts there.
								delay: -duration / 2,
								iterations: Number.POSITIVE_INFINITY,
								direction: "alternate",
								easing: "cubic-bezier(0.37, 0, 0.63, 1)",
							},
						),
					);
				}
			}
			seen();
		};

		// The pointer while it moves, and for 2.5 s after; and where the circle is while it follows,
		// and is on its way to.
		let pointer: { x: number; y: number } | null = null;
		let at = { x: 0, y: 0 };
		let target = at;
		let resting: ReturnType<typeof setTimeout> | undefined;
		let frame = 0;
		let last = 0;
		const step = (now: number) => {
			frame = 0;
			if (!pointer) return;
			const towards = (share: number) => ({
				x: target.x + (at.x - target.x) * share,
				y: target.y + (at.y - target.y) * share,
			});
			at = towards(left(now - last));
			last = now;
			const box = root.getBoundingClientRect();
			target = { x: pointer.x - box.left, y: pointer.y - box.top };
			if (reducedMotion.matches) at = target;
			const ahead = Array.from({ length: STRETCHES + 1 }, (_, i) => {
				const { x, y } = towards(left((AHEAD * i) / STRETCHES));
				return { transform: `translate(${x.toFixed(1)}px, ${y.toFixed(1)}px)` };
			});
			for (const { way, animation } of follows) {
				way.setKeyframes(ahead);
				animation.startTime = document.timeline.currentTime;
			}
			if (Math.hypot(target.x - at.x, target.y - at.y) > 0.5)
				frame = requestAnimationFrame(step);
		};
		const chase = () => {
			if (frame) return;
			target = at;
			last = performance.now();
			frame = requestAnimationFrame(step);
		};

		const mostVisibleArea = () => {
			const height = window.innerHeight;
			let best: Element | null = null;
			let bestShare = 0;
			for (const section of root.querySelectorAll("[data-lens-section]")) {
				const r = section.getBoundingClientRect();
				const shown = Math.max(
					0,
					Math.min(r.bottom, height) - Math.max(r.top, 0),
				);
				const share = r.height > 0 ? shown / r.height : 0;
				if (share > bestShare + 0.001) {
					bestShare = share;
					best = section.matches("[data-lens-area]")
						? section
						: section.querySelector("[data-lens-area]");
				}
			}
			return best;
		};
		const areaInView = () => (phone.matches ? firstArea : mostVisibleArea());

		// The area the circle wanders over, once it does, and where it was when the circle got there.
		let area: Element | null = null;
		let spot = { x: 0, y: 0, width: 0, height: 0 };
		const wander = (glide: boolean) => {
			if (!nightShift) return;
			const next = areaInView();
			if (!next) return;
			area = next;
			spot = centre(next);
			steer(true);
			if (glide) {
				// From where the sway has it now, so stilling the sway doesn't move it.
				const from = where();
				still();
				set({ "--lx": from.x, "--ly": from.y });
				getComputedStyle(tinted).transform;
				steer(false);
			}
			set({ "--lx": spot.x, "--ly": spot.y });
			sway(spot);
			if (!glide) {
				getComputedStyle(tinted).transform;
				steer(false);
			}
		};
		const rest = () => {
			clearTimeout(resting);
			cancelAnimationFrame(frame);
			frame = 0;
			pointer = null;
			wander(true);
		};
		const move = (event: PointerEvent) => {
			if (event.pointerType !== "mouse" || !nightShift) return;
			if (!pointer) {
				at = where();
				area = null;
				steer(true);
				still();
				set({ "--lx": at.x, "--ly": at.y });
			}
			pointer = { x: event.clientX, y: event.clientY };
			chase();
			clearTimeout(resting);
			resting = setTimeout(rest, 2500);
		};
		const scroll = () => {
			if (pointer) chase();
			else if (areaInView() !== area) wander(true);
		};
		const shift = () => {
			if (root.on === nightShift) return;
			nightShift = root.on;
			if (nightShift) wander(true);
			else {
				clearTimeout(resting);
				cancelAnimationFrame(frame);
				frame = 0;
				pointer = null;
			}
			seen();
		};

		// The first place is taken at once, rather than glided to from the one it's drawn at.
		wander(false);

		// A page that changes size may have moved the area, or changed which one is in view.
		const resize = new ResizeObserver(() => {
			if (pointer) return chase();
			const next = areaInView();
			if (!next) return;
			const now = centre(next);
			const moved = (["x", "y", "width", "height"] as const).some(
				(key) => Math.abs(now[key] - spot[key]) > 0.5,
			);
			if (next !== area || moved) wander(true);
		});
		resize.observe(root);
		const scene = new IntersectionObserver(([entry]) => {
			sceneSeen = entry.isIntersecting;
			seen();
		});
		scene.observe(firstArea);
		root.addEventListener("shift", shift);
		root.addEventListener("pointermove", move);
		root.addEventListener("pointerleave", rest);
		window.addEventListener("scroll", scroll, { passive: true });
		this.#stop = () => {
			clearTimeout(resting);
			cancelAnimationFrame(frame);
			still();
			resize.disconnect();
			scene.disconnect();
			root.removeEventListener("shift", shift);
			root.removeEventListener("pointermove", move);
			root.removeEventListener("pointerleave", rest);
			window.removeEventListener("scroll", scroll);
		};
	};

	disconnectedCallback() {
		window.removeEventListener("load", this.#start);
		this.#stop?.();
	}
}
