/** A peek past the page's Night Shift: `peeking` while the shortcut is held, then `returning` for
 *  the 300 ms its tint takes to come back. */
export type Peek = "peeking" | "returning";

/** `<nightcap-night-shift>` (`App`): the home page, under its own Night Shift, on or off as
 *  `data-shift` says, with any peek past it as `data-peek`, which the lens and the body's edge
 *  follow in CSS. The nav's switch and the shortcut's tap turn it over with `switch()`, after
 *  which it dispatches `shift`. */
export class NightShift extends HTMLElement {
	#returning?: ReturnType<typeof setTimeout>;

	disconnectedCallback() {
		clearTimeout(this.#returning);
	}

	get on(): boolean {
		return this.dataset.shift === "on";
	}

	switch() {
		this.dataset.shift = this.on ? "off" : "on";
		this.dispatchEvent(new Event("shift"));
	}

	set peek(peek: Peek | null) {
		clearTimeout(this.#returning);
		if (peek === null) delete this.dataset.peek;
		else this.dataset.peek = peek;
		if (peek === "returning")
			this.#returning = setTimeout(() => {
				this.peek = null;
			}, 300);
	}
}
