import { type Choice, isChoice, THEME_KEY } from "../lib/theme";

/** `<nightcap-theme-switch>` (`ThemeSwitch`): its buttons, each with the choice it makes as
 *  `data-choice`, show the page's appearance choice and make it. */
export class ThemeSwitch extends HTMLElement {
	connectedCallback() {
		const saved = document.documentElement.dataset.theme;
		if (saved === "light" || saved === "dark") this.#show(saved);
		this.addEventListener("click", this.#clicked);
	}

	disconnectedCallback() {
		this.removeEventListener("click", this.#clicked);
	}

	#clicked = (event: MouseEvent) => {
		if (!(event.target instanceof Element)) return;
		const choice =
			event.target.closest<HTMLElement>("[data-choice]")?.dataset.choice;
		if (choice === undefined) return;
		if (!isChoice(choice)) throw new Error(`"${choice}" isn't a choice`);
		if (choice === "system") delete document.documentElement.dataset.theme;
		else document.documentElement.dataset.theme = choice;
		this.#show(choice);
		// Last, so storage refused (blocked site data) still leaves the choice for this visit.
		if (choice === "system") localStorage.removeItem(THEME_KEY);
		else localStorage.setItem(THEME_KEY, choice);
	};

	#show(choice: Choice) {
		for (const button of this.querySelectorAll<HTMLElement>("[data-choice]"))
			button.setAttribute(
				"aria-pressed",
				String(button.dataset.choice === choice),
			);
	}
}
