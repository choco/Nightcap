import {
	type Dispatch,
	type ReactNode,
	type SetStateAction,
	useEffect,
	useRef,
	useState,
} from "react";
import { KEYS } from "../data/menus";
import { cx } from "../lib/cx";
import { useInView } from "../lib/inView";
import { Outline } from "./icons";
import { Mini } from "./Mini";
import { Section, SplitHeading } from "./Section";
import styles from "./Shortcut.module.css";

export type Peek = "peeking" | "returning" | null;

type Move = "tap" | "hold";

/** What the keys and cards show: the keys down, the card lit, the hold card peeking, and the tap
 *  card's Night Shift. */
interface Frame {
	down: boolean;
	lit: Move | null;
	holding: boolean;
	tapOn: boolean;
}

// The keys acting out a tap, a tap back and a hold, each frame for its milliseconds, round and
// round.
const DEMO: [Frame, number][] = [
	[{ down: true, lit: null, holding: false, tapOn: true }, 140],
	[{ down: false, lit: "tap", holding: false, tapOn: false }, 1560],
	[{ down: true, lit: "tap", holding: false, tapOn: false }, 140],
	[{ down: false, lit: "tap", holding: false, tapOn: true }, 1460],
	[{ down: true, lit: "hold", holding: true, tapOn: true }, 2200],
	[{ down: false, lit: "hold", holding: false, tapOn: true }, 1300],
];

interface Props {
	shiftOn: boolean;
	onShift: () => void;
	onPeek: Dispatch<SetStateAction<Peek>>;
}

/** The shortcut: one set of keys under two cards, telling a tap from a hold as the app does.
 *  Until pressed, the keys act it out on the cards while they can be seen: a tap, a tap back,
 *  then a hold. Pressed, the press lifts the page's warmth at once, and a release within 0.3 s
 *  was a tap, which switches the page's Night Shift as the nav's switch does. The card for the
 *  move that happened lights, and the tap card shows the page's Night Shift. */
export function Shortcut({ shiftOn, onShift, onPeek }: Props) {
	const [holding, setHolding] = useState(false);
	const [lit, setLit] = useState<Move | null>(null);
	const [down, setDown] = useState(false);
	const [demo, setDemo] = useState<Frame | null>(null);
	const [hint, setHint] = useState(
		"Try the shortcut: tap the keys, then hold them.",
	);
	const demoTimer = useRef<ReturnType<typeof setTimeout>>(undefined);
	const pressedAt = useRef<number | null>(null);
	const peeking = useRef(false);
	const lastMove = useRef<Move | null>(null);
	const pressedOnce = useRef(false);
	const cards = useRef<HTMLDivElement>(null);
	const inView = useInView(cards);

	useEffect(() => {
		if (
			!inView ||
			pressedOnce.current ||
			window.matchMedia("(prefers-reduced-motion: reduce)").matches
		)
			return;
		const play = (i: number) => {
			const [frame, ms] = DEMO[i];
			setDemo(frame);
			demoTimer.current = setTimeout(() => play((i + 1) % DEMO.length), ms);
		};
		play(0);
		return () => {
			clearTimeout(demoTimer.current);
			setDemo(null);
		};
	}, [inView]);

	function press() {
		if (pressedAt.current !== null) return;
		pressedOnce.current = true;
		clearTimeout(demoTimer.current);
		setDemo(null);
		pressedAt.current = performance.now();
		setDown(true);
		if (!shiftOn) return;
		setHolding(true);
		peeking.current = true;
		onPeek("peeking");
		setHint("True colour while you hold. Let go and the warmth comes back.");
	}

	function release() {
		if (pressedAt.current === null) return;
		const held = performance.now() - pressedAt.current;
		pressedAt.current = null;
		setDown(false);
		setHolding(false);
		const peeked = peeking.current;
		peeking.current = false;
		onPeek(null);
		if (held < 300) {
			const on = !shiftOn;
			onShift();
			setLit("tap");
			setHint(
				on
					? "A tap: Night Shift is back on. Now hold the keys."
					: "A tap: Night Shift is off, page and all. Tap again to turn it back on.",
			);
			lastMove.current = "tap";
		} else if (peeked) {
			onPeek("returning");
			setTimeout(
				() => onPeek((current) => (current === "returning" ? null : current)),
				300,
			);
			setLit("hold");
			setHint(
				lastMove.current === "tap"
					? "A hold: a peek, and Night Shift stayed on."
					: "A hold: a peek. Now tap the keys instead.",
			);
			lastMove.current = "hold";
		} else {
			setHint(
				"Night Shift is off, so there was nothing to peek past. Tap to turn it back on.",
			);
		}
	}

	const shown = demo ?? { down, lit, holding, tapOn: shiftOn };
	return (
		<Section id="shortcut" className={styles.shortcut}>
			<SplitHeading title="One shortcut, two moves">
				Set a shortcut in Settings, <kbd>{KEYS}</kbd> to start with, and it
				works from any app. A tap switches Night Shift. A hold is a peek: true
				colour until you let go, then the warmth comes straight back.
			</SplitHeading>
			<div ref={cards} className={styles.cards} data-doodle-clear="12">
				<MoveCard
					lit={shown.lit === "tap"}
					mini={<Mini warm={shown.tapOn} moon={shown.tapOn ? "on" : "off"} />}
					title="Tap"
					glyph={
						<>
							<rect x="5" y="10" width="14" height="10.5" rx="3" />
							<path d="M12 3v3.4M6.6 4.6l1.6 2.6M17.4 4.6l-1.6 2.6" />
						</>
					}
				>
					Night Shift turns off, and stays off until you tap again.
				</MoveCard>
				<MoveCard
					lit={shown.lit === "hold"}
					mini={<Mini warm={!shown.holding} moon="on" />}
					title="Hold"
					glyph={
						<>
							<path d="M12 2.5a9.5 9.5 0 1 1-9.5 9.5" />
							<rect x="8" y="8" width="8" height="8" rx="2" />
						</>
					}
				>
					True colour while you hold. Night Shift stays on, and the moon says
					so.
				</MoveCard>
			</div>
			<div className={styles.press} data-doodle-clear="12">
				<button
					className={styles.keys}
					type="button"
					aria-label="Control Option Command N: tap to turn this page's Night Shift off or on, hold to see it in true colour"
					onPointerDown={(event) => {
						event.preventDefault();
						event.currentTarget.setPointerCapture(event.pointerId);
						press();
					}}
					onPointerUp={release}
					onPointerCancel={release}
					onKeyDown={(event) => {
						if ((event.key === " " || event.key === "Enter") && !event.repeat) {
							event.preventDefault();
							press();
						}
					}}
					onKeyUp={(event) => {
						if (event.key === " " || event.key === "Enter") release();
					}}
					// A key let go after the focus moved on never reaches the keys.
					onBlur={release}
					onClick={(event) => event.preventDefault()}
				>
					<span className={styles.row} aria-hidden="true">
						{[...KEYS].map((key) => (
							<span key={key} className={styles.key}>
								<span className={cx(styles.cap, shown.down && styles.down)}>
									{key}
								</span>
							</span>
						))}
					</span>
				</button>
				<p className={styles.hint} aria-live="polite">
					{hint}
				</p>
			</div>
		</Section>
	);
}

function MoveCard({
	lit,
	mini,
	title,
	glyph,
	children,
}: {
	lit: boolean;
	mini: ReactNode;
	title: string;
	glyph: ReactNode;
	children: ReactNode;
}) {
	const icon = <Outline>{glyph}</Outline>;
	return (
		<figure className={cx(styles.card, lit && styles.lit)}>
			{mini}
			<figcaption className={styles.caption}>
				<span className={styles.icon} aria-hidden="true">
					{icon}
					<span className={styles.litIcon}>{icon}</span>
				</span>
				<span className={styles.text}>
					<strong>{title}</strong>
					{children}
				</span>
			</figcaption>
		</figure>
	);
}
