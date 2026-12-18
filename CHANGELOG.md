# Changelog

Public releases on [github.com/ReVIvedMP/ReVIved-MP/releases](https://github.com/ReVIvedMP/ReVIved-MP/releases),
newest first. Each release's own notes have the SHA-256 sums and the server packages. Records and milestones are in
[docs/ACHIEVEMENTS.md](docs/ACHIEVEMENTS.md).

Versions are `ReVIved 0.<phase>.<n>` for the mod and server, with the launcher numbered on its own
(`Launcher 4.1.x`).

## In testing: 0.1.270 · Launcher 4.1.25 (tester build, not public yet)
- **Esc menu on by default**, drawn by the mod itself (no WebView2). It switches servers without restarting and has
  voice settings and in-game keybinds for the talk, chat, player list and menu keys and for the game's own controls.
- **Loading screen on by default.** It shows the server's banner and each step of the join, and falls back to a
  built-in screen after 12 s.
- Typing icon on name tags, and **player IDs** that stay yours on a server (`/id`).
- **Launcher:** a new look, themes you can edit (a `.toml` file you can share), server icons and banners, opt-in
  crash reports (your Windows user name, IPs and chat are taken out), a warning when the wrong exe is picked, and it
  finds more installs.
- **Sync being tested** (switches on in this build only): guns on the back, sirens heard by everyone, aircraft
  owned by their pilot, engine and headlights, tipped vehicles set back on their wheels, two crash guards.
- Hosts: a Lua error in a plugin no longer stops the server. Server icon and banner.

## 0.1.173 · Launcher 4.1.22 (16 Dec, hotfix)
- Fewer crashes walking or driving into an area another player was handling. Split screen: each controller only
  moves its own game. No relay hosting crash on a freshly started PC. The launcher only ever starts the game's own
  exe.

## 0.1.169 · Launcher 4.1.15 / 4.1.16 (15 Dec)
- **48-player servers** (49–128 experimental), player list pages (Z again), Direct connect takes join links,
  Copy join link, sort by players, a Join card that shows each step.
- **Settings › Keybinds** and **Settings › Experiments** (custom loading screen, Esc menu, Spotify, save-free
  free roam, all off by default).
- **Synced:** cover, crouching, sitting on chairs and benches, gun attachments and camos, drive-bys, gun stores in
  another player's area.
- Fixed: helicopters breaking apart on one screen, cars driving off by themselves, missing bench sitters.
- 4.1.15: sign-in at **accounts.revive.mp**. 4.1.16: new launcher look and crash reports.
- Licence: **AGPL-3.0-or-later** (was GPL-3.0).

## 0.1.149 · Launcher 4.1.11 (14 Dec, rollback)
- Back to the 0.1.134 code after 0.1.147/0.1.148 didn't work well enough for everyone.

## 0.1.147 / 0.1.148 · Launcher 4.1.10 (14 Dec)
- In-game loading screens, the ReVIvedMP Esc menu with server switching, Spotify in the car, 48-player servers,
  F8 player markers, other players' cover. (Pulled in 0.1.149; back in 0.1.169 as experiments.)

## 0.1.134 · Launcher 4.1.4 (14 Dec)
- **Server scripts:** timers, plugins that talk to each other, `config.json`, and functions that act in players'
  games (teleport, heal, armor, weapons, vehicles, wanted, waypoint, model, outfit, freeze, notify), checked natives
  and a helper library. Docs at [docs.revive.mp](https://docs.revive.mp).
- **Host presets:** Freeroam, RP Starter (wallets, `/pay`, payday), Blank, Custom.
- **Server looks:** accent colour, icon, banner, tagline, badges, links and rules.
- Save-free sandbox (experimental). No more pressing Space at the title screen.

## 0.1.122 · Launcher 4.0.10 (14 Dec)
- **Player list (Z):** ping, signal and microphone state, grouped by role. `/help` and `/cmd`.
- Getting into another player's car (passenger with PvP off, a carjack with PvP on). Players' police cars and
  ambulances show their light bars.
- A busy-street crash fixed. DLSS, FSR and frame generation on larp forks.

## 0.1.97 · Launcher 4.0.5 (13 Dec)
- Voice joins by itself on servers that have it. A speaker on the name tag of whoever is talking, and a
  Talking/Muted chip. Microphone picker. Server tags (relay region, PvP, Voice).

## 0.1.90 · Launcher 4.0.4 (13 Dec)
- **Proximity voice chat** built in: 20 m, push to talk / toggle / voice activation, on every lobby type.
- `/name` for a roleplay name. Far-away players on the minimap edge. Police: shooting at officers makes any
  player wanted.

## 0.1.73 · Launcher 4.0.1 (13 Dec)
- **Police:** light bars for everyone, officers taking cover and shooting from it, smooth helicopters.
- Traffic past 150 m is back, parked cars in the same place, damage to other players' cars, no more pile-ups
  behind a player's car.
- **24/7 server packages** for Windows and Linux. Auto-updates are opt-in. Optional Docker mode.

## 0.1.23 · Launcher 3.1.13 (12 Dec)
- Relays in **three regions** (Germany, US East, US West). Discord Rich Presence and join links. Fuller crash notes.

## 0.1.17 / 0.1.18 (12 Dec): the first public 0.1
- **Zero-step hosting** through the ReVIvedMP relay. **Accounts and friends** with no e-mail, the public server
  list, characters, self-hosted servers on the list, Lua plugins. The F8 menu was rebuilt.

## 0.0.103 (11 Dec)
- The new home github.com/ReVIvedMP/ReVIved-MP. Chat commands and roles (`/role`, `/kick`, `/ban`, `/time`,
  `/weather`).

## 0.0.91 (10 Dec) and earlier
- Launcher 3.0 with the updater, the redesigned F8 menu, PvP, store robberies and the shared world. Older history is
  in the 0.0.91 README, in this repository's history.
