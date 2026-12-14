/** `<nightcap-switch>` (`Nav`): the page's Night Shift switch, a button pressed while it's on,
 *  which says so. */
export class Switch extends HTMLElement {
	#page?: HTMLElementTagNameMap["nightcap-night-shift"];

	connectedCallback() {
		const page = this.closest("nightcap-night-shift");
		if (!page) throw new Error("the switch is outside the page's Night Shift");
		this.#page = page;
		page.addEventListener("shift", this.#show);
		this.addEventListener("click", this.#clicked);
	}

	disconnectedCallback() {
		this.#page?.removeEventListener("shift", this.#show);
		this.removeEventListener("click", this.#clicked);
	}

	#clicked = () => this.#page?.switch();

	#show = () => {
		const on = Boolean(this.#page?.on);
		const button = this.querySelector("button");
		const label = this.querySelector("[data-label]");
		if (!button || !label) throw new Error("the switch has no button to show");
		button.setAttribute("aria-pressed", String(on));
		label.textContent = on ? "Night Shift: On" : "Night Shift: Off";
	};
}
