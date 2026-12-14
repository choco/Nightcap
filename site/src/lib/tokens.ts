/** The shape of design/tokens.json. */
export interface Tokens {
	color: { tokens: Token<Value>[] };
	spacing: { tokens: Token[] };
	radius: { tokens: Token[] };
	shadow: { tokens: Token[] };
	type: {
		families: Record<string, string>;
		fonts: Font[];
		groups: { family: string; styles: TextStyle[] }[];
	};
}

/** A value for both themes, or one for each. */
export type Value = string | { light: string; dark: string };

export interface Token<V = string> {
	name: string;
	value: V;
}

export interface Font {
	family: string;
	weight: string;
	style: string;
	file: string;
}

export interface TextStyle {
	name: string;
	fontSize: string;
	lineHeight: number;
	fontWeight: number;
	letterSpacing?: string;
}

/** The face a stack leads with. */
export const lead = (stack: string) => stack.split(", ")[0].replaceAll('"', "");
