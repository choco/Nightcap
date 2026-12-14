/** Marks the body `at-end` while the page's second half is in view (`<nightcap-body-edge>`), so
 *  the browser's edges past it take the ground's colour instead of the sky's (main.css). */
export function BodyEdge() {
	return <nightcap-body-edge hidden />;
}
