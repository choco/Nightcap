import { REPO } from "../data/repo";
import styles from "./Footer.module.css";
import { ThemeSwitch } from "./ThemeSwitch";

const LINKS = [
	["GitHub", REPO],
	["Sponsor", "https://github.com/sponsors/choco"],
	["Changelog", "/changelog/"],
	["Privacy", "/privacy/"],
	["Terms", "/terms/"],
	["MIT licence", `${REPO}/blob/main/LICENSE`],
];

export function Footer() {
	return (
		<footer class={styles.footer} data-doodle-clear="12">
			<span class={styles.credit}>
				Made with
				<svg
					viewBox="0 0 24 24"
					width="16"
					height="16"
					fill="none"
					stroke="var(--moon-text)"
					stroke-width="1.8"
					stroke-linejoin="round"
					role="img"
					aria-label="love"
				>
					<path d="M12 20.2s-7.6-4.6-7.6-10.1a4.2 4.2 0 0 1 7.6-2.5 4.2 4.2 0 0 1 7.6 2.5c0 5.5-7.6 10.1-7.6 10.1z" />
				</svg>
				<span>
					by{" "}
					<a class={styles.link} href="https://choco.me">
						choco
					</a>
				</span>
				<svg
					class={styles.bar}
					viewBox="0 0 30 44"
					width="24"
					height="35"
					aria-hidden="true"
				>
					<defs>
						<mask id="choco-bite">
							<rect width="30" height="44" fill="#fff" />
							<circle cx="21.4" cy="1.4" r="3.3" />
							<circle cx="25" cy="4.4" r="3.3" />
							<circle cx="27.6" cy="8.6" r="3.3" />
							<path
								d="M15 2v20M4 9.2h22M4 16h22"
								stroke="#000"
								stroke-width="1.4"
							/>
						</mask>
					</defs>
					<rect
						x="4"
						y="2"
						width="22"
						height="22"
						rx="2"
						fill="var(--choco)"
						mask="url(#choco-bite)"
					/>
					<path
						d="M3 23.4 4.8 20.6 6.6 23.4 8.4 20.6 10.2 23.4 12 20.6 13.8 23.4 15.6 20.6 17.4 23.4 19.2 20.6 21 23.4 22.8 20.6 24.6 23.4 26.4 20.6 27 21.6V26H3z"
						fill="var(--choco-foil)"
					/>
					<rect
						x="3"
						y="24"
						width="24"
						height="18"
						rx="1.6"
						fill="var(--moon)"
					/>
					<rect x="3" y="29.5" width="24" height="6" fill="var(--choco-band)" />
				</svg>
			</span>
			<span class={styles.links}>
				{LINKS.map(([label, href]) => (
					<a class={styles.link} href={href}>
						{label}
					</a>
				))}
			</span>
			<span class={styles.year}>
				© <nightcap-year>{new Date().getFullYear()}</nightcap-year>
			</span>
			<ThemeSwitch class={styles.switch} />
		</footer>
	);
}
