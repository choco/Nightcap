/** `<nightcap-body-edge>` (`BodyEdge`): marks the body `at-end` while the page's second half is in
 *  view. */
export class BodyEdge extends HTMLElement {
	connectedCallback() {
		this.#mark();
		window.addEventListener("scroll", this.#mark, { passive: true });
		window.addEventListener("resize", this.#mark);
	}

	disconnectedCallback() {
		window.removeEventListener("scroll", this.#mark);
		window.removeEventListener("resize", this.#mark);
	}

	#mark = () =>
		document.body.classList.toggle(
			"at-end",
			window.scrollY + window.innerHeight / 2 >
				document.documentElement.scrollHeight / 2,
		);
}
