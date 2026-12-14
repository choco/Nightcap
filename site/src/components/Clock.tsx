/** A menu bar's clock: the weekday and the time, or with `timeOnly` the time. It's drawn at a
 *  fixed evening, and `<nightcap-clock>` sets it to the visitor's own time, in their locale's
 *  format. */
export function Clock(props: { class?: string; timeOnly?: boolean }) {
	return (
		<nightcap-clock class={props.class} data-time-only={props.timeOnly}>
			{props.timeOnly ? "23:41" : "Wed 23:41"}
		</nightcap-clock>
	);
}
