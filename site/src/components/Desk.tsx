import { type CSSProperties, useEffect, useRef, useState } from "react";
import {
	APP_NAMES,
	APPS,
	type AppName,
	MENUS,
	NIGHT_SHIFT,
} from "../data/menus";
import { cx } from "../lib/cx";
import { useInView } from "../lib/inView";
import motion from "../styles/motion.module.css";
import { Clock } from "./Clock";
import styles from "./Desk.module.css";
import { MoonIcon } from "./icons";
import { Menu } from "./Menu";
import { Poster } from "./Poster";
import { Tint } from "./Tint";

// Until the reader picks an app, the desk shows each in turn, while it can be seen.
const CYCLE: AppName[] = ["figma", "mail", "safari", "mail"];

/** The live Mac: the Nightcap menu as the app builds it, for whatever is in front. Figma has a
 *  config rule and youtube.com an ad-hoc one; Mail has none, so only Mail is warm. */
export function Desk({ shiftOn }: { shiftOn: boolean }) {
	const [step, setStep] = useState(0);
	const [picked, setPicked] = useState<AppName | null>(null);
	const desk = useRef<HTMLElement>(null);
	const inView = useInView(desk);
	useEffect(() => {
		if (picked || !inView) return;
		const timer = setInterval(
			() => setStep((current) => (current + 1) % CYCLE.length),
			3200,
		);
		return () => clearInterval(timer);
	}, [picked, inView]);
	const front = picked ?? CYCLE[step];
	const { moon } = NIGHT_SHIFT[front];
	const windowClass = (app: AppName) =>
		cx(styles.window, styles[app], motion.swap);

	return (
		<figure
			ref={desk}
			className={styles.desk}
			data-doodle-clear="12"
			aria-label="A Mac running Nightcap: Night Shift is off in Figma, by your config’s rule, and at youtube.com in Safari, by your rule, and on in Mail, following the schedule"
		>
			{/* The screen is drawn, and hidden from assistive technology, all but the dock's buttons. */}
			<div className={styles.screen}>
				<div className={styles.menubar} aria-hidden="true">
					<span className={styles.appName}>{APPS[front].name}</span>
					<span className={styles.label}>File</span>
					<span className={styles.label}>Edit</span>
					<span className={styles.spacer} />
					<span className={styles.moon}>
						<MoonIcon moon={moon} />
					</span>
					<Clock className={styles.time} />
				</div>

				<div className={styles.windowSlot} aria-hidden="true">
					<div className={windowClass("mail")} hidden={front !== "mail"}>
						<div className={styles.windowBar}>Inbox</div>
						<div className={styles.mailRow}>
							<strong>Ada</strong>
							<span>Dinner on Friday?</span>
						</div>
						<div className={styles.mailRow}>
							<strong>Leo</strong>
							<span>Photos from Sunday, finally</span>
						</div>
						<div className={styles.mailRow}>
							<strong>Mia</strong>
							<span>Re: the poster colours</span>
						</div>
					</div>
					<div className={windowClass("figma")} hidden={front !== "figma"}>
						<div className={styles.windowBar}>Poster v3</div>
						<div className={styles.canvas}>
							<Poster />
						</div>
					</div>
					<div className={windowClass("safari")} hidden={front !== "safari"}>
						<div className={styles.windowBar}>
							<span className={styles.address}>youtube.com</span>
						</div>
						<div className={styles.video}>
							<span className={styles.play}>
								<svg
									aria-hidden="true"
									viewBox="0 0 24 24"
									width="18"
									height="18"
								>
									<path d="M8 5v14l11-7z" fill="#eef1fa" />
								</svg>
							</span>
						</div>
					</div>
				</div>

				<Menu
					className={styles.menuInline}
					entries={MENUS[front]}
					look="night"
					aria-hidden="true"
				/>

				<div className={styles.dock}>
					{APP_NAMES.map((app) => (
						<button
							key={app}
							className={styles.dockApp}
							type="button"
							aria-label={`Bring ${APPS[app].name} to the front`}
							aria-pressed={front === app}
							style={{ "--tile": APPS[app].tile } as CSSProperties}
							onClick={() => setPicked(app)}
						>
							{APPS[app].letter}
						</button>
					))}
				</div>

				<Tint on={moon === "on" && shiftOn} />
			</div>
			<div className={styles.menusBelow} aria-hidden="true">
				{APP_NAMES.map((app) => (
					<Menu
						key={app}
						className={cx(styles.menuBelow, app !== front && styles.unseen)}
						entries={MENUS[app]}
						look="night"
					/>
				))}
			</div>
			{/* Says what a pick does to Night Shift, in the menu's words. The cycle says nothing, or
			    it would speak every 3.2 s. */}
			<p className={styles.spoken} aria-live="polite">
				{picked && `Night Shift: ${NIGHT_SHIFT[picked].reason.join(" ")}`}
			</p>
		</figure>
	);
}
