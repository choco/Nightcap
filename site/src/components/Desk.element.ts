import { APP_NAMES, type AppName, CYCLE, NIGHT_SHIFT } from "../data/menus";
import { watchInView } from "../lib/inView";

const isApp = (name: string): name is AppName =>
	(APP_NAMES as string[]).includes(name);

/** `<nightcap-desk>` (`Desk`): brings an app to the front, every 3.2 s by the cycle while the desk
 *  can be seen, until a dock button (`data-pick`) picks one. It shows the front app's name, moon,
 *  window and menus (`data-app`), the warmth while the front app's moon is on and the page's Night
 *  Shift too, and says what a pick does. */
export class Desk extends HTMLElement {
	#page?: HTMLElementTagNameMap["nightcap-night-shift"];
	#unwatch?: () => void;
	#timer?: ReturnType<typeof setInterval>;
	#step = 0;
	#picked: AppName | null = null;

	connectedCallback() {
		const page = this.closest("nightcap-night-shift");
		if (!page) throw new Error("the desk is outside the page's Night Shift");
		this.#page = page;
		page.addEventListener("shift", this.#show);
		this.addEventListener("click", this.#clicked);
		const desk = this.firstElementChild;
		if (!desk) throw new Error("the desk has nothing to show");
		this.#unwatch = watchInView(desk, (inView) => {
			clearInterval(this.#timer);
			if (!inView || this.#picked) return;
			this.#timer = setInterval(() => {
				this.#step = (this.#step + 1) % CYCLE.length;
				this.#show();
			}, 3200);
		});
	}

	disconnectedCallback() {
		clearInterval(this.#timer);
		this.#unwatch?.();
		this.#page?.removeEventListener("shift", this.#show);
		this.removeEventListener("click", this.#clicked);
	}

	#clicked = (event: MouseEvent) => {
		if (!(event.target instanceof Element)) return;
		const pick = event.target.closest<HTMLElement>("[data-pick]")?.dataset.pick;
		if (pick === undefined) return;
		if (!isApp(pick)) throw new Error(`"${pick}" isn't one of the desk's apps`);
		this.#picked = pick;
		clearInterval(this.#timer);
		this.#show();
		// Only a change of words, so the live region doesn't say the same again.
		const spoken = this.querySelector("[aria-live]");
		if (!spoken)
			throw new Error("the desk has nowhere to say what a pick does");
		const words = `Night Shift: ${NIGHT_SHIFT[pick].reason.join(" ")}`;
		if (spoken.textContent !== words) spoken.textContent = words;
	};

	#show = () => {
		const front = this.#picked ?? CYCLE[this.#step];
		for (const part of this.querySelectorAll<HTMLElement>("[data-app]"))
			part.toggleAttribute("hidden", part.dataset.app !== front);
		for (const button of this.querySelectorAll<HTMLElement>("[data-pick]"))
			button.setAttribute(
				"aria-pressed",
				String(button.dataset.pick === front),
			);
		for (const menu of this.querySelectorAll<HTMLElement>("[data-below]"))
			menu.toggleAttribute("data-unseen", menu.dataset.below !== front);
		const tint = this.querySelector("[data-tint]");
		if (!tint) throw new Error("the desk has no tint");
		tint.toggleAttribute(
			"data-on",
			NIGHT_SHIFT[front].moon === "on" && Boolean(this.#page?.on),
		);
	};
}
