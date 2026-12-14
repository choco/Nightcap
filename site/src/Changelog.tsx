import styles from "./Changelog.module.css";
import { Legal } from "./components/Legal";
import { REPO } from "./data/repo";
import { html, lead, title } from "./lib/changelog";

/** What changed in each version, from the repo's CHANGELOG.md, which each release also carries
 *  to GitHub and to the update window, and which the app links to after an update. */
export function Changelog() {
	return (
		<Legal title={title} lead={lead}>
			<div class={styles.versions} innerHTML={html} />
			<p class={styles.downloads}>
				Every release, with its downloads, is{" "}
				<a href={`${REPO}/releases`}>on GitHub</a>.
			</p>
		</Legal>
	);
}
