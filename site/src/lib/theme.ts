/** Where the footer's appearance switch keeps a light or dark choice, which each page applies
 *  before its first paint. */
export const THEME_KEY = "nightcap-theme";

/** The page's appearance: the system's, or kept light or dark. */
export type Choice = "system" | "light" | "dark";

export const isChoice = (value: string): value is Choice =>
	value === "system" || value === "light" || value === "dark";
