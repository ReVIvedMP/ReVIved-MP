# ReVIvedMP achievements

Records first, then what the project reached each day, newest first. The log from before 0.1 (6–9 December)
is in the 0.0.91 README, in this repository's history. Every number here comes from a log, a release or a test result.
Nothing is estimated.

## Records

The session records come from ChoccyMilk's own session logs: the `joined` and `left` lines in each `client.log`,
read on 2026-12-18 (78 sessions from 8 to 17 December). They show **his** game only. A session counts as
"no crash recorded" when it left no crash note and the launcher made no crash report. Other players' games aren't
in these logs, so a crash on their side wouldn't show here.

| Record | Value | When, build | Source |
|---|---|---|---|
| **Longest session with more than 4 players** | **37.4 min**, 7 to 15 players the whole time (12.5 on average), 24 different players, no crash recorded | 15 Dec 18:14 CST, 0.1.181 tester build, community 24/7 server | session log |
| Second longest with more than 4 players | **30.6 min**, 6 to 16 players (11.5 on average), 21 different players, no crash recorded | 14 Dec 18:06 CST, 0.1.149 (public), same server | session log |
| Longest on a server ChoccyMilk hosted himself | 20.6 min, 7 to 13 players (10.4 on average), 15 different players, no crash recorded | 13 Dec 13:52 CST, 0.1.90 | session log |
| Most players seen on one server at once | **18** | 14 Dec 14:44 CST, 0.1.148, after switching servers from the Esc menu | session log |
| First full 16-player server | 16 of 16 | 14 Dec 13:55 CST, 0.1.147 | session log |
| Longest two-player session | 40.4 min | 17 Dec 21:17 CST, 0.1.270 tester build | session log |
| Biggest supported server | **48 players**; 49–128 experimental | since 0.1.169 (15 Dec) | release notes |
| Server load at 16 players | ~1.3 µs of our own code per tick, under 0.1 % of a core for the server | bot runs (B94, B99) | [perf/b94-cloud-cost.md](perf/b94-cloud-cost.md) |
| Relay regions | 3 (Germany, US East, US West) | since 0.1.23 (12 Dec) | release notes |
| Community Discord | about 630 members, about 170 online | 18 Dec 2026 | Discord invite lookup |

**Phase 1's exit test** asks for "three or four humans on their own PCs play for 30 minutes and no game closes".
On ChoccyMilk's side the two sessions above go further: more than 10 players on average, for over 30 minutes.
To pass the test, every player's Send-Logs also has to show no crash. That hasn't been collected yet, so
[ROADMAP.md](ROADMAP.md) marks P1.1.8 as passed on one PC, not done.

Crash rate across all 78 sessions: 15 ended with a crash note (most of them from 12–13 December, before the
0.1.73 and 0.1.90 fixes). Known crashes still open: the area hand-over crash (A126) and the
skeleton-code family at image+0x4DA10B9 (A193). See [ROADMAP.md](ROADMAP.md) "Focus now".

## What was reached, day by day

**17 December: SDK test kits and tester build 0.1.270**
- **FiveM-style client scripts:** unmodified qb-core and qb-menu start on the client and the server (SDK Test 13,
  0.1.234). Exports and events between client resources, FiveM Lua translated on load, NUI messages up to 1 MiB.
- **Pages in the game on CEF** (SDK Test 10–11): server pages and a CEF loading screen. External MySQL connects
  before resources start (Test 12).
- **Tester 0.1.270 / Launcher 4.1.25:** the Esc menu is now drawn by the mod itself and is on by default (no WebView2
  needed), with server switching, voice settings and in-game keybinds. The loading screen is a normal setting, on
  by default. There's a typing icon on name tags and permanent player IDs (`/id`). The launcher has a new look,
  themes you can edit, server icons and banners, and opt-in crash reports with user names, IPs and chat taken out.
- Sync behind switches for testers: guns on the back, sirens heard by everyone, aircraft owned by their pilot,
  engine and headlights, tipped vehicles stood back up.

**16 December: 0.1.173 hotfix**
- Fewer crashes when walking into another player's area, split-screen controllers, a relay hosting crash fixed, and
  the launcher only ever starts the game's own exe.

**15 December: 0.1.169**
- **48-player servers** (49–128 experimental), player list pages, Direct connect with join links.
- Synced: **cover, crouching, sitting** on chairs and benches, **gun attachments and camos, drive-bys**, gun stores
  in another player's area.
- **The licence moved to AGPL-3.0-or-later.** Sign-in moved to accounts.revive.mp. The FiveM-style scripting proof
  of concept was built overnight.
- **Longest big session:** 37.4 minutes with 7 to 15 players (record above).

**14 December: 0.1.122 to 0.1.149**
- **Player list (Z)** with ping, signal and microphone state, grouped by role. `/help` and `/cmd`.
- **Server scripts got big (0.1.134):** timers, plugins working together, functions that act in players' games
  (teleport, heal, give weapon, spawn vehicle, set wanted, notify and more), checked natives, Host presets
  (Freeroam, RP Starter, Blank), and server looks (colour, icon, banner, tagline, rules).
- Loading screens in the game, the Esc menu with server switching, and Spotify in the car (0.1.147). Rolled back in
  0.1.149, and back as experiments in the next build.
- **The first full 16-player server** and the first **30-minute session with 6 to 16 players**.

**13 December: 0.1.73 to 0.1.97**
- **Proximity voice chat**, built in (a Mumble-protocol voice server inside `revived-server`): 20 m range, push to
  talk, toggle or voice activation, and a speaker on the name tag of whoever is talking.
- **Police for everyone:** light bars, officers taking cover and shooting from it, and smooth helicopters.
- **24/7 server packages** for Windows and Linux with opt-in auto-updates, plus an optional locked-down Docker mode.
- Ownership of SixM's Discord passed to ReVIvedMP, and it became the main community server (SixM is merged in).
- **First session with more than 10 players:** 13 at once, on a server ChoccyMilk hosted.

**12 December: 0.1.17 to 0.1.23, the first public 0.1**
- **Hosting with no setup:** Host › Public (relay) › START. No port forwarding and no VPN, and the host's IP is
  never shown.
- **Accounts with no e-mail** (a @username and a password or passkey), friends and presence, the public server list,
  and characters.
- **Relays in three regions**, Discord Rich Presence and join links.
- The F8 mod menu was rebuilt.

**11 December: 0.1.0 and Launcher 4**
- Builds moved to `0.1.<n>`. Launcher 4 (accounts, friends, servers from the web API). The first session through
  the project's own relay.
- CodingRule joined as co-owner and second lead.

**10 December: a public home**
- The cleaned public repository moved to the ReVIvedMP organisation (github.com/ReVIvedMP/ReVIved-MP), and the
  domain and website started.
- Launcher 3.0's updater began installing releases from it.
