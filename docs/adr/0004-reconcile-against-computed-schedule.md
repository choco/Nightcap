# The core decides by reconciling against a schedule it computes itself

CoreBrightness reports Night Shift status through one callback, and that callback fires for three different things: the echo of Nightcap's own write, a schedule transition, and an outside change. Each needs different handling. An echo needs nothing, a schedule transition ends what waits on it, and an outside change is adopted (ADR-0018). The obvious way to separate them, a one-shot "my write" flag armed by every action, misreads them: the next callback is swallowed even when it was a real schedule transition or a Control Center toggle. Matching callbacks against the times of schedule transitions misreads them too: a toggle near a transition reads as that transition, and a transition macOS performs late, as after waking, reads as an outside change.

## Decision

The core is the only part that decides what Night Shift should be doing: the wanted state. The callbacks are told apart by the mark CoreBrightness keeps of writes, `BlueLightReductionAlgoOverride` and its time in the `CBBlueReductionStatus` dictionary. Every `setEnabled:`, Nightcap's or Control Center's, marks a new time, even one that changes nothing. macOS's schedule leaves the mark alone, and clears it as it next switches Night Shift against it (checked on macOS 27). The mark doesn't say which app wrote, but the shell made Nightcap's writes, so its Night Shift adapter says whose write each status report is the first to show:

- no new write: macOS's schedule, never an outside change;
- a new write saying what Nightcap wrote within the last 30 seconds, before any other new write: Nightcap's own, landing, which needs nothing whatever the core wants by then;
- any other new write: an outside change, adopted where it differs from the wanted state.

The adapter writes only what the core asks for, once while the same write is on its way: the core asks again with each input until the status shows the write. No report may ever show it, when CoreBrightness loses the write, as its daemon restarts, or the schedule clears its mark before the status is read. So a write holds back the same one for five seconds, then the adapter reads the status again and reports it, an input of its own: it shows a write that landed, and otherwise has the core ask again if it still wants the write. The five seconds only limit how often that happens. A report shows a write within some 20 ms, and writing the same thing twice changes nothing but its mark; five seconds also outlast the two-second fade, which another write would start again. A write that lands late is still Nightcap's for the 30 seconds, and so is each one made again meanwhile.

A schedule transition is macOS's to perform. macOS fades its own over the half hour after sunset and before sunrise, or the two minutes after custom hours start and before they end (ADR-0021), and a write in two seconds, as it does Control Center's. So where the schedule alone decides, the core leaves Night Shift to macOS: with no write standing, it's as the schedule left it, and a write from before the schedule's last transition is one macOS performs that transition over. The core writes there only where a write since that transition stands, its own from a rule that no longer decides. It never performs a transition itself, however late macOS performs it. Where a rule decides, the core writes at once, as for any other change.

The core still computes the schedule itself, since macOS exposes neither what it says now, which is what Night Shift goes back to whenever a rule stops deciding, nor when it next turns, which is when a rule until the schedule turns ends. It does the math from two inputs the shell provides: the custom hours from the status struct, and sunrise and sunset from `BrightnessSystemClient`'s `BlueLightSunSchedule`. Custom hours' transitions come when the clock first reaches them: the first time round in the hour that repeats as the clocks go back, and as the clocks go forward for a time they skip. What macOS does in those hours is unchecked. The core keeps one timer for the next schedule transition, and recomputes on wake and on clock or time-zone changes. Until CoreBrightness has the sun times, as for a minute or two after login, the timer comes each minute instead, and as going without them becomes a problem, and the shell reads them again each time; meanwhile the core leaves Night Shift's schedule to macOS.

The shell's Night Shift adapter looks up `CBBlueLightClient` and `BrightnessSystemClient` at runtime (`NSClassFromString`). Those two classes are the whole private API surface. An OS update that removes one makes the adapter report "unavailable" instead of crashing at launch, and so does a status without the mark of writes, without which the core can't tell the schedule's switches from the user's.

## Consequences

- The mark of writes is one more private property each macOS version Nightcap claims needs checking for (ADR-0013); so far it's checked on macOS 27 only.
- macOS performs a transition missed during sleep as the Mac fully wakes, with the fade where the clock puts it, but not in a dark wake, where Nightcap's own timers do fire (checked on macOS 27). Until then, Night Shift stays as it was where the schedule alone decides.
- A switch the user makes within 30 seconds of a write CoreBrightness lost, the same way as that write, is taken for Nightcap's.

## Rejected alternatives

- **The core telling its own writes by the wanted state**, a new write that matches it being Nightcap's: a write that lands after the wanted state changed, as with an app switch or `nightcap on` in the milliseconds before it lands, reads as an outside change and is adopted.
- **The adapter reading its write's mark back as `setEnabled:` returns**: measured on macOS 27, the mark can come about 17 ms after the call returns, with the callback.

- **A one-shot "my write" flag**: it misreads callbacks, as described above.
- **Matching callbacks against computed transition times**: it misreads them too, as described above, and needs guessed windows around every transition.
- **Writing each transition as the core applies it**: the core's timer often fires before macOS's, and the write then turns the schedule's slow fade into a two-second one.
- **Writing a transition macOS hasn't performed after a set wait**: any wait is a guess at how long macOS takes, and a write that comes too soon is the two-second fade again.
- **Inferring schedule transitions from status callbacks**: a transition that changes nothing fires no callback, and only the schedule says what Night Shift goes back to when a rule stops deciding.
- **The last sun times read, standing in until CoreBrightness has new ones**: while it has none, CoreBrightness schedules by placeholder times of its own, so a stand-in would set the core against macOS.
- **Waiting for CoreBrightness to announce the sun times**: it has no notification for them (as its iOS counterpart shows), and the status callback fires only when their arrival switches Night Shift.
- **The status struct's `active` flag or `setEnabled:withOption:`**: undocumented, and no use showed in testing on macOS 27: `active` stayed true throughout, and options 0 to 2 behaved alike.
- **The `nightlight` crate**: it only polls, never registers the status callback, and depends on the deprecated `objc` 0.2.
