import { RELEASE_URL, RELEASE_VERSION } from "astro:env/server";
import { REPO } from "../data/repo";
import { Button } from "./Button";
import styles from "./Download.module.css";

const RELEASES = `${REPO}/releases/latest`;

/** The newest release's DMG, which the Pages deploy builds the site with (release/site), so the
 *  page links it. A build without one, as before the first release and everywhere but the deploy,
 *  leads to the releases page. */
if (Boolean(RELEASE_VERSION) !== Boolean(RELEASE_URL))
	throw new Error("RELEASE_VERSION and RELEASE_URL go together");

export function DownloadButton(props: { showVersion?: boolean }) {
	return (
		<Button href={RELEASE_URL ?? RELEASES} primary large>
			Download for Mac
			{props.showVersion && RELEASE_VERSION && (
				<span class={styles.version}>{RELEASE_VERSION}</span>
			)}
		</Button>
	);
}

/** The newest release's notes, beside the download that names its version, or the whole
 *  changelog in a build without a release. Muted, since the download button is the view's one
 *  gold. */
export function WhatsNew() {
	return (
		<a
			class={styles.whatsNew}
			href={RELEASE_VERSION ? `/changelog/#v${RELEASE_VERSION}` : "/changelog/"}
		>
			What’s new
		</a>
	);
}
