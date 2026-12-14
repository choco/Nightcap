import { watchInView } from "../lib/inView";

type Move = "tap" | "hold";

/** What the keys and cards show: the keys down, the card lit, the hold card peeking, and the tap
 *  card's Night Shift. */
interface Frame {
	down: boolean;
	lit: Move | null;
	holding: boolean;
	tapOn: boolean;
}

// The keys acting out a tap, a tap back and a hold, each frame for its milliseconds, round and
// round.
const DEMO: [Frame, number][] = [
	[{ down: true, lit: null, holding: false, tapOn: true }, 140],
	[{ down: false, lit: "tap", holding: false, tapOn: false }, 1560],
	[{ down: true, lit: "tap", holding: false, tapOn: false }, 140],
	[{ down: false, lit: "tap", holding: false, tapOn: true }, 1460],
	[{ down: true, lit: "hold", holding: true, tapOn: true }, 2200],
	[{ down: false, lit: "hold", holding: false, tapOn: true }, 1300],
];

function one<T extends Element>(root: ParentNode, selector: string): T {
	const element = root.querySelector<T>(selector);
	if (!element) throw new Error(`the shortcut has no ${selector}`);
	return element;
}

/** `<nightcap-shortcut>` (`Shortcut`): until its keys are pressed, they act out a tap, a tap back
 *  and a hold on the cards, while the cards can be seen. Pressed, the press lifts the page's
 *  warmth at once, and a release within 0.3 s was a tap, which switches the page's Night Shift as
 *  the nav's switch does. The card for the move that happened lights, and the tap card shows the
 *  page's Night Shift. */
export class Shortcut extends HTMLElement {
	#page?: HTMLElementTagNameMap["nightcap-night-shift"];
	#keys?: HTMLButtonElement;
	#unwatch?: () => void;
	#holding = false;
	#lit: Move | null = null;
	#down = false;
	#demo: Frame | null = null;
	#demoTimer?: ReturnType<typeof setTimeout>;
	#pressedAt: number | null = null;
	#peeking = false;
	#lastMove: Move | null = null;
	#pressedOnce = false;

	connectedCallback() {
		const page = this.closest("nightcap-night-shift");
		if (!page)
			throw new Error("the shortcut is outside the page's Night Shift");
		this.#page = page;
		page.addEventListener("shift", this.#show);
		this.#keys = one<HTMLButtonElement>(this, "button");
		this.#keys.addEventListener("pointerdown", this.#pointerDown);
		this.#keys.addEventListener("pointerup", this.#release);
		this.#keys.addEventListener("pointercancel", this.#release);
		this.#keys.addEventListener("keydown", this.#keyDown);
		this.#keys.addEventListener("keyup", this.#keyUp);
		// A key let go after the focus moved on never reaches the keys.
		this.#keys.addEventListener("blur", this.#release);
		this.#keys.addEventListener("click", this.#click);
		this.#unwatch = watchInView(one(this, "[data-cards]"), (inView) => {
			if (!inView) this.#stopDemo();
			else if (
				!this.#pressedOnce &&
				!window.matchMedia("(prefers-reduced-motion: reduce)").matches
			)
				this.#play(0);
		});
	}

	disconnectedCallback() {
		this.#unwatch?.();
		clearTimeout(this.#demoTimer);
		this.#page?.removeEventListener("shift", this.#show);
		const keys = this.#keys;
		if (!keys) return;
		keys.removeEventListener("pointerdown", this.#pointerDown);
		keys.removeEventListener("pointerup", this.#release);
		keys.removeEventListener("pointercancel", this.#release);
		keys.removeEventListener("keydown", this.#keyDown);
		keys.removeEventListener("keyup", this.#keyUp);
		keys.removeEventListener("blur", this.#release);
		keys.removeEventListener("click", this.#click);
	}

	#play(index: number) {
		const [frame, ms] = DEMO[index];
		this.#demo = frame;
		this.#show();
		this.#demoTimer = setTimeout(
			() => this.#play((index + 1) % DEMO.length),
			ms,
		);
	}

	#stopDemo() {
		clearTimeout(this.#demoTimer);
		this.#demo = null;
		this.#show();
	}

	#pointerDown = (event: PointerEvent) => {
		event.preventDefault();
		this.#keys?.setPointerCapture(event.pointerId);
		this.#press();
	};

	#keyDown = (event: KeyboardEvent) => {
		if ((event.key === " " || event.key === "Enter") && !event.repeat) {
			event.preventDefault();
			this.#press();
		}
	};

	#keyUp = (event: KeyboardEvent) => {
		if (event.key === " " || event.key === "Enter") this.#release();
	};

	#click = (event: MouseEvent) => event.preventDefault();

	#press() {
		const page = this.#page;
		if (!page || this.#pressedAt !== null) return;
		this.#pressedOnce = true;
		this.#stopDemo();
		this.#pressedAt = performance.now();
		this.#down = true;
		if (page.on) {
			this.#holding = true;
			this.#peeking = true;
			page.peek = "peeking";
			this.#hint(
				"True colour while you hold. Let go and the warmth comes back.",
			);
		}
		this.#show();
	}

	#release = () => {
		const page = this.#page;
		if (!page || this.#pressedAt === null) return;
		const held = performance.now() - this.#pressedAt;
		this.#pressedAt = null;
		this.#down = false;
		this.#holding = false;
		const peeked = this.#peeking;
		this.#peeking = false;
		page.peek = null;
		if (held < 300) {
			const on = !page.on;
			page.switch();
			this.#lit = "tap";
			this.#hint(
				on
					? "A tap: Night Shift is back on. Now hold the keys."
					: "A tap: Night Shift is off, page and all. Tap again to turn it back on.",
			);
			this.#lastMove = "tap";
		} else if (peeked) {
			page.peek = "returning";
			this.#lit = "hold";
			this.#hint(
				this.#lastMove === "tap"
					? "A hold: a peek, and Night Shift stayed on."
					: "A hold: a peek. Now tap the keys instead.",
			);
			this.#lastMove = "hold";
		} else {
			this.#hint(
				"Night Shift is off, so there was nothing to peek past. Tap to turn it back on.",
			);
		}
		this.#show();
	};

	// Only a change of words, so the live region doesn't say the same again.
	#hint(words: string) {
		const hint = one(this, "[aria-live]");
		if (hint.textContent !== words) hint.textContent = words;
	}

	#show = () => {
		const page = this.#page;
		if (!page) return;
		const shown = this.#demo ?? {
			down: this.#down,
			lit: this.#lit,
			holding: this.#holding,
			tapOn: page.on,
		};
		for (const cap of this.querySelectorAll("[data-cap]"))
			cap.toggleAttribute("data-down", shown.down);
		const tap = one(this, '[data-move="tap"]');
		const hold = one(this, '[data-move="hold"]');
		tap.toggleAttribute("data-lit", shown.lit === "tap");
		hold.toggleAttribute("data-lit", shown.lit === "hold");
		one(tap, "[data-tint]").toggleAttribute("data-on", shown.tapOn);
		one(tap, '[data-moon="on"]').toggleAttribute("hidden", !shown.tapOn);
		one(tap, '[data-moon="off"]').toggleAttribute("hidden", shown.tapOn);
		one(hold, "[data-tint]").toggleAttribute("data-on", !shown.holding);
	};
}
