/** `<nightcap-evening>` (`Evening`): picks the moment whose button (`data-pick`) is pressed, and
 *  shows its marker on the sky (`data-marker`), its words and its menu (`data-moment`). */
export class Evening extends HTMLElement {
	connectedCallback() {
		this.addEventListener("click", this.#clicked);
	}

	disconnectedCallback() {
		this.removeEventListener("click", this.#clicked);
	}

	#clicked = (event: MouseEvent) => {
		if (!(event.target instanceof Element)) return;
		const pick = event.target.closest<HTMLElement>("[data-pick]")?.dataset.pick;
		if (pick === undefined) return;
		for (const button of this.querySelectorAll<HTMLElement>("[data-pick]"))
			button.setAttribute("aria-pressed", String(button.dataset.pick === pick));
		for (const marker of this.querySelectorAll<HTMLElement>("[data-marker]"))
			marker.toggleAttribute("data-on", marker.dataset.marker === pick);
		for (const part of this.querySelectorAll<HTMLElement>("[data-moment]"))
			part.toggleAttribute("hidden", part.dataset.moment !== pick);
	};
}
