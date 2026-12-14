import {
	APP_NAMES,
	APPS,
	type AppName,
	CYCLE,
	MENUS,
	NIGHT_SHIFT,
} from "../data/menus";
import motion from "../styles/motion.module.css";
import { Clock } from "./Clock";
import styles from "./Desk.module.css";
import { MoonIcon } from "./icons";
import { Menu } from "./Menu";
import { Poster } from "./Poster";
import { Tint } from "./Tint";

// The app in front as the page arrives: the cycle's first.
const front = CYCLE[0];

/** The live Mac: the Nightcap menu as the app builds it, for whatever is in front. Figma has a
 *  config rule and youtube.com an ad-hoc one; Mail has none, so only Mail is warm. Each app's
 *  name, moon, window and menus are drawn, as `data-app`, and `<nightcap-desk>` shows the front
 *  one's. */
export function Desk() {
	const shown = (app: AppName) => ({ "data-app": app, hidden: app !== front });
	const window = (app: AppName) => ({
		class: [styles.window, styles[app], motion.swap],
		...shown(app),
	});
	return (
		<nightcap-desk class={styles.host}>
			<figure
				class={styles.desk}
				data-doodle-clear="12"
				aria-label="A Mac running Nightcap: Night Shift is off in Figma, by your config’s rule, and at youtube.com in Safari, by your rule, and on in Mail, following the schedule"
			>
				{/* The screen is drawn, and hidden from assistive technology, all but the dock's buttons. */}
				<div class={styles.screen}>
					<div class={styles.menubar} aria-hidden="true">
						{APP_NAMES.map((app) => (
							<span class={styles.appName} {...shown(app)}>
								{APPS[app].name}
							</span>
						))}
						<span class={styles.label}>File</span>
						<span class={styles.label}>Edit</span>
						<span class={styles.spacer} />
						{APP_NAMES.map((app) => (
							<span class={styles.moon} {...shown(app)}>
								<MoonIcon moon={NIGHT_SHIFT[app].moon} />
							</span>
						))}
						<Clock class={styles.time} />
					</div>

					<div class={styles.windowSlot} aria-hidden="true">
						<div {...window("mail")}>
							<div class={styles.windowBar}>Inbox</div>
							<div class={styles.mailRow}>
								<strong>Ada</strong>
								<span>Dinner on Friday?</span>
							</div>
							<div class={styles.mailRow}>
								<strong>Leo</strong>
								<span>Photos from Sunday, finally</span>
							</div>
							<div class={styles.mailRow}>
								<strong>Mia</strong>
								<span>Re: the poster colours</span>
							</div>
						</div>
						<div {...window("figma")}>
							<div class={styles.windowBar}>Poster v3</div>
							<div class={styles.canvas}>
								<Poster />
							</div>
						</div>
						<div {...window("safari")}>
							<div class={styles.windowBar}>
								<span class={styles.address}>youtube.com</span>
							</div>
							<div class={styles.video}>
								<span class={styles.play}>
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

					{APP_NAMES.map((app) => (
						<Menu
							class={styles.menuInline}
							entries={MENUS[app]}
							look="night"
							aria-hidden="true"
							{...shown(app)}
						/>
					))}

					<div class={styles.dock}>
						{APP_NAMES.map((app) => (
							<button
								class={styles.dockApp}
								type="button"
								aria-label={`Bring ${APPS[app].name} to the front`}
								aria-pressed={app === front ? "true" : "false"}
								data-pick={app}
								style={{ "--tile": APPS[app].tile }}
							>
								{APPS[app].letter}
							</button>
						))}
					</div>

					<Tint on={NIGHT_SHIFT[front].moon === "on"} />
				</div>
				<div class={styles.menusBelow} aria-hidden="true">
					{APP_NAMES.map((app) => (
						<Menu
							class={styles.menuBelow}
							entries={MENUS[app]}
							look="night"
							data-below={app}
							data-unseen={app !== front}
						/>
					))}
				</div>
				{/* Says what a pick does to Night Shift, in the menu's words. The cycle says nothing, or
				    it would speak every 3.2 s. */}
				<p class={styles.spoken} aria-live="polite" />
			</figure>
		</nightcap-desk>
	);
}
