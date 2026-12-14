import { REPO } from "../data/repo";
import { Button } from "./Button";
import styles from "./Download.module.css";

const RELEASES = `${REPO}/releases/latest`;

/** The newest release's DMG, which the Pages deploy builds the site with (pages.yml), so the
 *  prerendered page links it. A build without one, as before the first release and everywhere
 *  but the deploy, leads to the releases page. */
const { VITE_RELEASE_VERSION: version, VITE_RELEASE_URL: url } = import.meta
	.env;
if (Boolean(version) !== Boolean(url))
	throw new Error("VITE_RELEASE_VERSION and VITE_RELEASE_URL go together");

export function DownloadButton({ showVersion }: { showVersion?: boolean }) {
	return (
		<Button href={url || RELEASES} primary large>
			Download for Mac
			{showVersion && version && (
				<span className={styles.version}>{version}</span>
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
			className={styles.whatsNew}
			href={version ? `/changelog/#v${version}` : "/changelog/"}
		>
			What’s new
		</a>
	);
}
