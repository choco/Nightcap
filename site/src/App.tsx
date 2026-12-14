import { useRef, useState } from "react";
import styles from "./App.module.css";
import { Cli } from "./components/Cli";
import { Doodles, useDoodles } from "./components/Doodles";
import { Dusk } from "./components/Dusk";
import { Evening } from "./components/Evening";
import { Footer } from "./components/Footer";
import { Hero } from "./components/Hero";
import { How } from "./components/How";
import { Lens } from "./components/Lens";
import { type Peek, Shortcut } from "./components/Shortcut";
import { cx } from "./lib/cx";
import { useBodyEdge } from "./lib/edge";
import layout from "./styles/layout.module.css";

/** The page, under its own Night Shift, which the nav's switch and the shortcut's tap turn off
 *  and the shortcut's hold peeks past. */
export function App() {
	const page = useRef<HTMLDivElement>(null);
	const [shiftOn, setShiftOn] = useState(true);
	const [peek, setPeek] = useState<Peek>(null);
	const doodles = useDoodles(page);
	useBodyEdge();

	const toggleShift = () => setShiftOn((on) => !on);
	return (
		<div
			ref={page}
			className={styles.page}
			data-shift={shiftOn ? "on" : "off"}
			data-peek={peek ?? undefined}
		>
			<Doodles doodles={doodles.page} />
			<Hero doodles={doodles.hero} shiftOn={shiftOn} onShift={toggleShift} />
			<main className={cx(layout.column, styles.main)}>
				<How shiftOn={shiftOn} />
				<Shortcut shiftOn={shiftOn} onShift={toggleShift} onPeek={setPeek} />
				<Evening />
				<Cli />
				<Dusk />
				<Footer />
			</main>
			<Lens page={page} shiftOn={shiftOn} />
		</div>
	);
}
