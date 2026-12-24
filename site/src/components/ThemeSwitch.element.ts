import { isChoice, THEME_KEY } from "../lib/theme";

/** `<nightcap-theme-switch>` (`ThemeSwitch`): its buttons, each with the choice it makes as
 *  `data-choice`, make the page's appearance choice and show it, whoever made it: the root's
 *  `data-theme`, or the system's without one. */
export class ThemeSwitch extends HTMLElement {
	#theme = new MutationObserver(() => this.#show());

	connectedCallback() {
		this.#show();
		this.#theme.observe(document.documentElement, {
			attributeFilter: ["data-theme"],
		});
		this.addEventListener("click", this.#clicked);
	}

	disconnectedCallback() {
		this.#theme.disconnect();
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
		// Last, so storage refused (blocked site data) still leaves the choice for this visit.
		if (choice === "system") localStorage.removeItem(THEME_KEY);
		else localStorage.setItem(THEME_KEY, choice);
	};

	#show() {
		const choice = document.documentElement.dataset.theme ?? "system";
		for (const button of this.querySelectorAll<HTMLElement>("[data-choice]"))
			button.setAttribute(
				"aria-pressed",
				String(button.dataset.choice === choice),
			);
	}
}
