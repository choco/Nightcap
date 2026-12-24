# Release

How a signed Nightcap.app gets from a tagged commit to a published release that keeps its grants across updates.

## Language

**Certificate**:
The Developer ID Application certificate Apple issues to the project's team, which every release and dev build is signed with. A renewed one keeps every grant.

**Signing requirement**:
The rule macOS uses to recognise the app across updates: the bundle ID plus the team its certificate was issued to. Every grant is tied to it.

**Release gate**:
The checks a signed app must pass before it's published: it satisfies the signing requirement exactly, Gatekeeper accepts it as notarized, it links only allowed libraries, and installs would be offered it and accept it as an update.
_Avoid_: verification gate

**Release**:
A tagged build of Nightcap.app, signed, notarized, passed through the release gate, and published as a zip and a DMG with their checksums, its release notes and the appcast.

**Release notes**:
What a release changes, written for the people who use Nightcap: a headline, then what's new and what's fixed. The changelog keeps every release's, the update window and the release page show them, and the notification after an update opens them.
_Avoid_: release log

**Installer**:
What puts a release on a Mac, such as the Nix package or the brew cask. A managed install's installer also starts and updates it.

**Managed install**:
An install whose bundle an installer keeps up to date: it lies in a package manager's folder, such as the Nix store, or beside the managed marker. Its installer owns updates and starting at login.

**Managed marker**:
The empty file `.nightcap-managed`, which an installer puts beside the bundle to make a managed install anywhere else.

**Self-managed install**:
Any other release's install: it updates itself, and opens at login if the user chooses, such as one from brew or a manual drag-install, whether or not the user can write its folder.

**Appcast**:
The feed published with every release that tells self-managed installs which release is newest.

**Dev build**:
A locally signed build under its own bundle ID, which runs beside the installed app without sharing its grants or state.
