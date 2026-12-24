/** `<nightcap-year>` (`Footer`): the current year, in place of the one the page was built in. */
export class Year extends HTMLElement {
	connectedCallback() {
		this.textContent = String(new Date().getFullYear());
	}
}
