/** `<nightcap-body-edge>` (`BodyEdge`): marks the body `at-end` while the page's second half is in
 *  view. */
export class BodyEdge extends HTMLElement {
	connectedCallback() {
		// The page's height is its layout, from the stylesheets, which the page's script can run
		// ahead of.
		if (document.readyState === "complete") this.#start();
		else window.addEventListener("load", this.#start, { once: true });
	}

	#start = () => {
		this.#mark();
		window.addEventListener("scroll", this.#mark, { passive: true });
		window.addEventListener("resize", this.#mark);
	};

	disconnectedCallback() {
		window.removeEventListener("load", this.#start);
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
