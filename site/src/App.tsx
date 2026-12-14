import styles from "./App.module.css";
import { BodyEdge } from "./components/BodyEdge";
import { Cli } from "./components/Cli";
import { Doodles } from "./components/Doodles";
import { Dusk } from "./components/Dusk";
import { Evening } from "./components/Evening";
import { Footer } from "./components/Footer";
import { Hero } from "./components/Hero";
import { How } from "./components/How";
import { Lens } from "./components/Lens";
import { Shortcut } from "./components/Shortcut";
import layout from "./styles/layout.module.css";

/** The page, under its own Night Shift (`<nightcap-night-shift>`), which the nav's switch and the
 *  shortcut's tap turn off and the shortcut's hold peeks past. */
export function App() {
	return (
		<nightcap-night-shift class={styles.page} data-shift="on">
			<Doodles />
			<Hero />
			<main class={[layout.column, styles.main]}>
				<How />
				<Shortcut />
				<Evening />
				<Cli />
				<Dusk />
				<Footer />
			</main>
			<Lens />
			<BodyEdge />
		</nightcap-night-shift>
	);
}
