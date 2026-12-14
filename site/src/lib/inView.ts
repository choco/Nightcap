/** Watches whether `element` is on screen, or within half a screen of it, so a demo that runs only
 *  while it can be seen is already running when it scrolls in: calls `seen` each time that
 *  changes, starting from out of view. Returns what stops the watch. */
export function watchInView(
	element: Element,
	seen: (inView: boolean) => void,
): () => void {
	let inView = false;
	const observer = new IntersectionObserver(
		(entries) => {
			for (const entry of entries) {
				if (entry.isIntersecting === inView) continue;
				inView = entry.isIntersecting;
				seen(inView);
			}
		},
		{ rootMargin: "50% 0px" },
	);
	observer.observe(element);
	return () => observer.disconnect();
}
