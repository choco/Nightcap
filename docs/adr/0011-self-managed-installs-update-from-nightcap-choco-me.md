# Self-managed installs update through Sparkle from a feed on nightcap.choco.me, and open at login only by choice; managed installs leave both to their installer

Nightcap is installed two ways. A package manager such as Nix keeps the bundle in a folder of its own, starts it from a LaunchAgent, and owns its updates. Brew or a manual drag-install puts it in `/Applications`, where nothing else updates it or starts it at login. Whether the user can write the bundle's folder doesn't tell the two apart: a standard account can't write `/Applications`, and home-manager's copies of apps are the user's to write. Every update must keep the Accessibility and notification grants, which are tied to the signing requirement (ADR-0003). An installed copy keeps its feed URL until it updates, so that address has to outlast the GitHub account's and the repo's names and GitHub Pages itself. The author owns `choco.me`, whose DNS is on Cloudflare and whose own site is a separate Pages repo. Starting at every login is a choice the user should make: macOS announces a newly added login item with its own notification, which arrives with no context when nobody asked for it.

## Decision

At launch, Nightcap tells which kind of install it is:

- **Managed install**: the bundle, with symlinks followed, lies in a package manager's folder, or beside a file named `.nightcap-managed`. The installer owns updates and launching, so Nightcap starts no updater and registers no login item.
- **Self-managed install**: every other release, whether or not the user can write its folder. Nightcap updates itself through Sparkle 2, and opens at login if the user chooses to.

The package managers' folders are:

- `/nix/store`, which a Nix profile, and home-manager's older way of installing apps, link into.
- `/Applications/Nix Apps`, where nix-darwin copies apps out of the store.
- `Applications/Home Manager Apps` in a home folder, where home-manager copies them, writable by the user.
- `/Applications/MacPorts`, MacPorts' default `applications_dir`.

An installer that keeps Nightcap anywhere else puts the empty `.nightcap-managed` beside the bundle. It leaves the signed bundle as it is, takes only the rights the installation itself takes, and is seen however Nightcap is opened. Only its being there counts, so Nightcap never reads it.

A Homebrew cask is self-managed. It moves the app into `/Applications`, as a drag-install does, and `brew upgrade` skips a cask that declares `auto_updates true`.

Dev builds never start the updater or register a login item. A second instance that finds a live server on the socket exits, so a login item and a LaunchAgent can never run Nightcap twice.

The project's site is the repo's GitHub Pages site, at the custom domain `nightcap.choco.me`: a CNAME record to `choco.github.io` on Cloudflare, DNS only, with HTTPS enforced by Pages. `choco.me` is verified on the GitHub account, so no other account's Pages site can claim the subdomain. Moving the site off GitHub means pointing the record elsewhere; the feed address stays.

Sparkle is set up like this:

- Updates are verified with an EdDSA key. The public key is `SUPublicEDKey` in Info.plist; the private key is a secret in the `release` environment, used by CI's `sign_update`.
- Every release publishes `appcast.xml` as an asset, and the site's deploy workflow copies the one of the highest version, drafts and prereleases aside, to `https://nightcap.choco.me/appcast.xml`, the `SUFeedURL`. The release asset stays the single source, so nothing commits the feed.
- The release gate checks, before anything is published, that installs would be offered the update and accept it: the built app carries the feed address above, its `CFBundleVersion` is above that of the published release with the highest version, read from that release's appcast, and the update's signature verifies against the app's own `SUPublicEDKey`. OpenSSL checks the signature, because `sign_update --verify` takes the public key from the private one, so it would pass a wrong key. If GitHub can't be reached, the release fails.
- Nightcap checks daily, downloads automatically, and installs when it quits, at logout or restart. `nightcap update` starts Sparkle's own check, whose window installs at once; in a managed install it fails, pointing at the installer.
- Where the user can't write the bundle or its folder, Sparkle can't install as Nightcap quits. It shows the update in its window instead, and macOS asks for an administrator's password.
- On a read-only volume, which is how a copy runs from the disk image or translocated by Gatekeeper, Sparkle refuses before it asks for the feed: silently on the daily check, and telling the user to move Nightcap to Applications when they check themselves.
- An update keeps the signing requirement, so the grants survive.
- Hardened runtime stays on, with library validation (ADR-0003). Sparkle's helpers are signed inside-out with Nightcap's certificate, and the release gate allows `@rpath/Sparkle.framework` as the only non-system library.

Opening at login works like this:

- Onboarding asks whether Nightcap should open at login, and registers the login item with `SMAppService.mainApp` only on a yes. Nothing else registers it.
- Nightcap records the answer. Settings shows an "Open at login" switch that mirrors the login item's state as macOS reports it; flipping it registers or unregisters the item and records the new answer.
- When the user chose to open at login and macOS stops opening Nightcap, because the item was removed in System Settings or is waiting for approval, the "Open at login" check is a problem. The user either restores it (Login Items, or registering again) or keeps it off, which records that as their answer.

## Consequences

- A self-managed install checks the feed once a day. A managed install never does (ADR-0009).
- An installer that keeps Nightcap in a read-only folder of its own, and doesn't add `.nightcap-managed`, has a self-managed install: its users are offered updates, and none installs without an administrator's password.
- An install that turns from managed to self-managed registers nothing: opening at login stays off until the user turns it on. One that turns from self-managed to managed keeps a login item the user chose, which they can remove in System Settings.
- If the site's deploy fails after a release, installs don't see that release until it's re-run.
- A `SUFeedURL` that doesn't match the site's path exactly gets a 404, and the installs that carry it never update again; each needs a manual reinstall.
- `choco.me` must stay registered while installs exist. If it lapses, installs stop updating; whoever registers it can serve a feed but not an update, since Sparkle checks every archive against `SUPublicEDKey`.
- Installs from before the custom domain carry `https://choco.github.io/Nightcap/appcast.xml`, and follow GitHub's 301 to `nightcap.choco.me`, which keeps the path and HTTPS, until their first update gives them the new address. That redirect exists only while the repo keeps this custom domain.
- The brew cask lives in a separate tap repo and declares `auto_updates true`, so `brew upgrade` leaves updates to Sparkle.
- A user who skips onboarding's question doesn't get Nightcap at login until they turn the switch on.

## Rejected alternatives

- **The release asset as the feed, `releases/latest/download/appcast.xml`**: every installed copy would depend on GitHub's release redirect for good, while the site makes a URL of the project's own free.
- **`choco.github.io/Nightcap` as the feed's home**: every install would depend on the account's and the repo's names, the latter case-sensitive, and on GitHub Pages for good.
- **`choco.me/nightcap`, through a Cloudflare Worker proxying to the Pages site**: every update check goes through Cloudflare and a Worker as well as GitHub, and the personal site moves behind Cloudflare's proxy, for an address that only looks different. Cloudflare's rules alone can't route it: overriding the origin's Host header is Enterprise-only.
- **`choco.me/Nightcap`, by making `choco.me` the account's user site**: every other project's Pages site moves under it too, and the path keeps the repo's case-sensitive name.
- **An appcast committed to the repo or to a Pages branch**: bot commits, for what copying the release asset does.
- **A headless `nightcap update` through a custom Sparkle user driver**: about fifteen callbacks and an IPC reply that waits on the network, for what Sparkle's own window already does.
- **No auto-update, relying on `brew upgrade` and Nix**: every self-managed install would need a manual step for each release.
- **Sparkle in every install**: in the Nix store it asks for an admin password and overwrites the store path.
- **An environment variable from the installer's LaunchAgent to mark managed installs**: a Nix-installed app opened from Finder wouldn't see it, and Sparkle would go after the store.
- **An unwritable folder as what marks managed installs**: a standard account's drag-install in `/Applications` would never update, and nothing would say so, while home-manager's copies would update themselves under it.
- **A key in Info.plist to mark managed installs**: changing it breaks the signature, and with it every grant (ADR-0003).
- **A preference to mark managed installs**: it speaks for every copy on the Mac rather than the one installed, and outlives it.
- **Installing each update immediately and relaunching**: every update would release the forces and flash Night Shift's other state mid-session (ADR-0008).
- **Hardened runtime off**: loses the `DYLD_*` protection for a process that holds an Accessibility grant.
- **A hand-written updater**: downloading, verifying and replacing a running bundle is what Sparkle exists for.
- **Registering the login item on the first launch**: the user never chose it, and macOS's notification about the new login item arrives without explanation.
- **macOS's state as the only record of the choice**: a removal in System Settings, or by a cleanup tool, would silently stop Nightcap opening at login, and nobody would be told.
