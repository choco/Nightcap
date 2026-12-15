/** Watches whether `element` is on screen, calling `seen` each time that changes, starting from
 *  out of view. Returns what stops the watch. A demo runs only while it's on screen: while
 *  anything transitions, Safari works on every running animation on the page, every frame. */
export function watchInView(
	element: Element,
	seen: (inView: boolean) => void,
): () => void {
	let inView = false;
	const observer = new IntersectionObserver((entries) => {
		for (const entry of entries) {
			if (entry.isIntersecting === inView) continue;
			inView = entry.isIntersecting;
			seen(inView);
		}
	});
	observer.observe(element);
	return () => observer.disconnect();
}
