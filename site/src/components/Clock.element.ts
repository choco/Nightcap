const weekday = new Intl.DateTimeFormat(undefined, { weekday: "short" });
const time = new Intl.DateTimeFormat(undefined, {
	hour: "numeric",
	minute: "2-digit",
});

/** `<nightcap-clock>` (`Clock`): the visitor's time, in their locale's format, as each minute
 *  turns; with `data-time-only`, without the weekday. */
export class Clock extends HTMLElement {
	#timer?: ReturnType<typeof setTimeout>;

	connectedCallback() {
		this.#tick();
	}

	disconnectedCallback() {
		clearTimeout(this.#timer);
	}

	#tick = () => {
		const now = new Date();
		this.textContent = this.hasAttribute("data-time-only")
			? time.format(now)
			: `${weekday.format(now)} ${time.format(now)}`;
		this.#timer = setTimeout(this.#tick, 60000 - (now.getTime() % 60000));
	};
}
