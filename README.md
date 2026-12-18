<p align="center">
  <img src="docs/branding/banner.png" alt="ReVIvedMP: multiplayer in one shared world for GTA VI on PC" width="100%">
</p>

<p align="center">
  <img alt="Windows 10 / 11" src="https://img.shields.io/badge/Windows-10%20%7C%2011-B57BFF?style=for-the-badge&labelColor=101013&logo=windows&logoColor=white">
  <img alt="Runs on larp and forks" src="https://img.shields.io/badge/runs%20on-larp%20%C2%B7%20VODKA%20%C2%B7%20forks-B57BFF?style=for-the-badge&labelColor=101013">
  <img alt="Written in Rust" src="https://img.shields.io/badge/written%20in-Rust-B57BFF?style=for-the-badge&labelColor=101013&logo=rust&logoColor=white">
  <img alt="Latest release" src="https://img.shields.io/badge/release-0.1.173-E040FB?style=for-the-badge&labelColor=101013">
  <img alt="Launcher" src="https://img.shields.io/badge/launcher-4.1.22-E040FB?style=for-the-badge&labelColor=101013">
  <img alt="Up to 48 players" src="https://img.shields.io/badge/servers-up%20to%2048%20players-E040FB?style=for-the-badge&labelColor=101013">
  <img alt="Licence" src="https://img.shields.io/badge/licence-AGPL--3.0-6E48A8?style=for-the-badge&labelColor=101013">
</p>

<p align="center">
  <b><a href="https://github.com/ReVIvedMP/ReVIved-MP/releases/latest">Download</a></b> &nbsp;·&nbsp;
  <b><a href="https://revive.mp">revive.mp</a></b> &nbsp;·&nbsp;
  <b><a href="https://docs.revive.mp">Docs</a></b> &nbsp;·&nbsp;
  <b><a href="https://accounts.revive.mp">Make an account</a></b> &nbsp;·&nbsp;
  <b><a href="https://discord.gg/7S5CHNYCnN">Discord</a></b> &nbsp;·&nbsp;
  <b><a href="#the-goal-and-where-it-stands">Goals</a></b> &nbsp;·&nbsp;
  <b><a href="#achievements">Achievements</a></b> &nbsp;·&nbsp;
  <b><a href="CHANGELOG.md">Changelog</a></b> &nbsp;·&nbsp;
  <b><a href="LEGAL.md">Legal</a></b>
</p>

---

**ReVIvedMP** is free, open-source multiplayer for GTA VI on PC. You and your friends share one world: the same
traffic, the same people on the street, the same police chase, and each other, on every screen. It's made of
four parts:
- a mod for the [larp](https://github.com/gamingwithhomie/larp) build and its forks (VODKA, Whiskey and others);
- its own server, with proximity voice and Lua scripting;
- relays, so anyone can host without port forwarding;
- the **ReVIvedMP Launcher**, for accounts, friends, a public server list, one-click hosting and updates.

> [!NOTE]
> **Releases are current; the source here is a snapshot.** The downloads on [Releases](https://github.com/ReVIvedMP/ReVIved-MP/releases)
> are the newest builds (0.1.173 · Launcher 4.1.22). The source code in this repository is the cleaned public copy
> from **0.0.91** (10 December), released under GPL-3.0 as its [LICENSE](LICENSE) says. Newer source comes here once
> it has been cleared for publishing. Docs for players, hosts and server developers: [docs.revive.mp](https://docs.revive.mp).

> [!IMPORTANT]
> **Unofficial fan project.** Not affiliated with, endorsed or approved by Rockstar Games, Take-Two Interactive,
> Microsoft or Xbox. **No game files, game code, keys or download links are here, and none will be given.**
> ReVIvedMP never connects the game to Rockstar or Xbox services. Use it only with a copy you have the right to use.
> Full notices: [LEGAL.md](LEGAL.md).

## The goal and where it stands

ReVIvedMP is finished when all three of these are true:

1. **One fully synced world.** Two players, or forty-eight, explore, rob, shoot, fight, race and get chased by the
   police together, and every screen shows the same thing.
2. **Joining as easy as FiveM.** Open the launcher, pick a server and press Join. No VPN, no port forwarding, and
   nobody's IP address handed out. Hosting is a form, not a script.
3. **A platform for server owners.** Scripts, resources, pages and game modes that run safely on players' PCs.
   Ported FiveM resources work. A library of approved resources means a server can't push something malicious.

**Where each one stands (18 December 2026):**

| Goal | State | What's left |
|---|---|---|
| **Synced world** | Mostly there. Most of what a player sees is synced and checked between two games: players, cars, traffic, pedestrians, police, cover, crouching, sitting, attachments, drive-bys, voice | Crashes after an area changes hands, NPCs that differ between players, melee, ladders, loot, siren sound, money ([full list](#whats-synced)) |
| **Easy joining** | Done for players. Accounts, friends, a public list, Quick Join, relays in 3 regions, join links, 24/7 server packages that update themselves | Private lobbies by join code, direct connections without the relay (NAT punch-through) |
| **Server platform** | Partly there. Server Lua plugins and presets are public. Client scripts, in-game pages, FiveM resource porting and MySQL are in testing with server developers | Verified player identity, shared money ledger, server-spawned entities, the approved resource library |

The whole plan, phase by phase, is in [docs/ROADMAP.md](docs/ROADMAP.md).

## Achievements

- **Longest session with a big group:** 37 minutes with 7 to 15 players (12.5 on average, 24 different people over
  the session) on a community-run 24/7 server, with no crash recorded. 15 December, build 0.1.181.
- **30 minutes with 6 to 16 players** on the public 0.1.149, 14 December.
- **First full server:** 16 of 16 on 14 December, and 18 players on one server later that day. Servers support 48
  players since 0.1.169.
- **Proximity voice** built into the server since 0.1.90, with nothing extra to install.
- **Relays** in Germany, US East and US West, so hosting a public server takes one click.
- **About 630 people** on the Discord (18 December).

The session numbers come from the lead tester's own session logs, so they show his game. Every record, how it was
measured, and what the project reached each day: [docs/ACHIEVEMENTS.md](docs/ACHIEVEMENTS.md).

## A look around

<p align="center">
  <img src="docs/branding/screenshots/launcher4-servers.png" alt="ReVIvedMP Launcher 4.1.25: the server list with players, region and version, and a picked server's banner and details" width="92%">
</p>
<p align="center"><sub><b>Servers</b>: every server with its players, region and version; pick one to see its banner, rules and who's on it</sub></p>

<table>
  <tr>
    <td width="50%" align="center"><img src="docs/branding/screenshots/launcher4-host.png" alt="Launcher Host page: server listing with a live preview, accent colours, name and tagline; Start server"><br><sub><b>Host</b>: name, tagline, colours, icon and banner with a live preview, then Start server</sub></td>
    <td width="50%" align="center"><img src="docs/branding/screenshots/launcher4-themes.png" alt="Launcher Settings, Themes: ReVIved, Violet, Slate, Daylight, Leonida dusk, Warming"><br><sub><b>Themes</b>: six built in, or copy one and edit its colours</sub></td>
  </tr>
  <tr>
    <td width="50%" align="center"><img src="docs/branding/screenshots/launcher4-keybinds.png" alt="Launcher Settings, Keybinds: voice chat F3, chat T, player list Z, mod menu F8"><br><sub><b>Keybinds</b>: every key ReVIvedMP adds, and the keys servers' scripts use</sub></td>
    <td width="50%" align="center"><img src="docs/branding/screenshots/launcher4-info.png" alt="Launcher Info page: links, the team, credits, and Make a crash log"><br><sub><b>Info</b>: links, the team, credits, and a crash log in one click</sub></td>
  </tr>
</table>

<sub>Launcher 4.1.25 (coming in the next release) with made-up sample servers and names.</sub>

## What's new

**Latest release: 0.1.173 · Launcher 4.1.22** (16 Dec), a hotfix on 0.1.169:
- **Up to 48 players** on a server (49–128 experimental), player list pages, and Direct connect that takes join
  links.
- **Synced:** cover, crouching, sitting, gun attachments and camos, drive-bys, and gun stores in another player's
  area.
- **Settings › Keybinds** for every key ReVIvedMP adds. **Settings › Experiments** for features that aren't
  finished.
- **Proximity voice**, the **player list (Z)**, **server scripts and presets**, and **server looks** (icon, banner,
  colours, rules).
- Fewer crashes when you walk into another player's area.

**Coming next (0.1.270, with testers now):**
- the ReVIvedMP Esc menu on by default, with server switching, voice settings and keybinds inside the game;
- the in-game loading screen on by default;
- player IDs and a typing icon;
- a new launcher look, with themes you can edit;
- opt-in crash reports that take out your user name, IPs and chat;
- guns on the back, sirens heard by everyone, and aircraft and headlights synced.

Every release: [CHANGELOG.md](CHANGELOG.md).

## What's synced

Each item here has been checked in two games side by side, and both games' logs agree.

**Players**
- Character, outfit, clothing changes, masks, body armour, name and roleplay name
- Walking, running, jumping, climbing, **cover, crouching, sitting**, standing on cars
- Held weapon with its **attachments and camo**, aim, every shot seen and heard, damage, kills, death and respawn
- Driving, passengers (PvP off), carjacking (PvP on), **drive-bys**, getting into cars already in the world
- Fist fights between players
- **Proximity voice**, with a speaker on the name tag of whoever is talking

**The world**
- Traffic with its drivers, pedestrians with their clothes and what they're doing, kills and knock-downs
- People held at gunpoint giving in for everyone, smashed and emptied display cases, gun store clerks
- Police: the chase follows the wanted player, officers' shots, cover, light bars, helicopters
- How cars look (variant, paint, every part), doors, tyres, windows, damage, engines running
- Time of day and weather

**Being tested:** guns on the back, siren sound, aircraft, headlights and engines, tipped vehicles set upright,
stash bags on the carrier, ladders and vaulting.

**Not yet:**
- fist fights with pedestrians, melee weapons, ladders;
- pickups and loot shared so nobody gets a copy (registers, safes);
- the same NPCs for everyone in every case, and police tackles and arrests;
- trains, phones out, dancing, and money between players.

## Get playing

**You need:** Windows 10 or 11, a GPU that runs the game under larp, and a working **larp** (or a fork such as
**VODKA** or Whiskey) that reaches free roam with your own copy of the game.

1. **Download** the newest `ReVIved-<version>-Multiplayer-Windows.zip` from
   [Releases](https://github.com/ReVIvedMP/ReVIved-MP/releases/latest) and extract it anywhere.
2. **Run `ReVIved-Launcher.exe`.** It finds your larp (or fork) and your game folder by itself. You can also point
   it there in Settings.
3. **Sign in** with your ReVIvedMP account. To [make one](https://accounts.revive.mp) you only need a username.
4. **Servers › pick one › JOIN**, or **Quick Join**. The launcher installs the mod, starts the game and connects
   you.

Already on Launcher 3.0 or newer? **Settings › Updates › Check now** installs new versions. Each one is checked by
SHA-256, and you can roll back any time.

## Host a server

| Lobby | Who can join | Setup |
|---|---|---|
| **Public (relay)** | Anyone, from the public list | None. Pick a relay region (or Auto) and press START |
| **Public (self-hosted)** | Anyone, from the public list | Your own address (VPS or forwarded port) and a server key |
| **Local / VPN** | Your home network, Radmin VPN or Hamachi | Not listed |
| **Private** | People you give a join code to | Coming soon |

The Host page sets:
- a name, description, tags, icon, banner and colours;
- up to 48 players, and a password;
- PvP (off, opt-in, on or teams) and proximity voice;
- a **preset**: Freeroam, RP Starter (wallets, `/pay`, payday), Blank or Custom.

There's also a **Splitscreen** card for two players on one PC.

**Running a server around the clock?** Every release has a Linux and a Windows server package. They're set up once,
then update themselves when nobody is online, if you turn that on.
- On a Linux VPS: `server-linux-x86_64.tar.gz` and the [server setup guide](https://docs.revive.mp/server/setup/), which is written
  for people who have never used SSH. An optional Docker mode keeps a hacked server away from the rest of the VPS.
- On Windows: `server-windows-x86_64.zip` and its `Install-Server.cmd`.

## For server developers

Servers run **Lua plugins**. They can act in players' games through checked functions: teleport, heal, weapons,
vehicles, wanted level, outfits, notifications. They can also keep data in SQLite.
[docs.revive.mp](https://docs.revive.mp) has guides and the full reference: your first plugin, client scripts,
porting a FiveM resource, the security model, the accounts API and custom launchers.

**In testing with server developers:** client-side scripts and in-game pages (NUI on CEF), FiveM compatibility
(unmodified qb-core and qb-menu already start), external MySQL, and street, health and voice reads for HUDs. The
SDK test kits go to trusted developers only for now. Ask on the Discord.

**Every server is treated as hostile.** Scripts get no file, process or network access. Pages can't download
anything. Natives are checked. These rules are pinned by tests ([security model](https://docs.revive.mp/security/model/)).

## In game

| Key | What it does |
|---|---|
| **F8** | Open / close the mod menu (arrow keys, Enter and Backspace to move around) |
| **Esc** | The ReVIvedMP menu: servers, map, settings, keybinds (when it's on) |
| **T** or **/** | Chat (`/help` lists every command) |
| **Z** | Player list with ping and voice (Z again for the next page) |
| **F3** | Talk (push to talk by default; toggle or voice activation in Settings) |
| **F4** | Mark a moment for the logs when something looks wrong |

Every key ReVIvedMP adds can be changed in **Launcher › Settings › Keybinds**.

Hit a crash or a bug? Use **Launcher › Info › Crash or bug?** or `tools\Send-Logs.cmd`. Either one makes a zip with
your Windows user name taken out, then send it on the Discord.

## How it's built

| Part | What |
|---|---|
| `client/` | `revived.dll`, the mod the game loads: other players and their cars, world sync, voice, the F8 and Esc menus, chat |
| `server/` | `revived-server`: sessions, who hosts each area, roles, voice, Lua plugins, player IDs |
| `launcher/` | the ReVIvedMP Launcher (Rust, egui) |
| `relay/`, `rendezvous/` | the relay behind one-click hosting, and join codes |
| `supervisor/` | keeps 24/7 servers running and up to date |
| `loadscreen/`, `nui-cef/` | the in-game loading screen and server pages |
| `crates/` | protocol and networking ([docs/protocol.md](docs/protocol.md)), Luau, voice, NUI |
| `bot/`, `tools/` | test bots, the hands-off test runner, analysis tools |

Every change is tested hands-off. A runner on a real PC starts two copies of the game side by side and plays them
with scripted keyboard and mouse input, the way a player would. Both games' logs and screenshots have to agree.
Builds are numbered `ReVIved 0.<phase>.<n>`. `cargo test --workspace` runs the unit tests. `relay/`, `rendezvous/`,
`supervisor/`, `loadscreen/` and `nui-cef/` aren't in the 0.0.91 snapshot here yet.

**The team:** **ChoccyMilk** ([@DerpyLeader](https://github.com/DerpyLeader), lead dev) and **CodingRule**
([@CodingRule](https://github.com/CodingRule), lead dev, co-owner), Snotyep (dev), InkyScud (tester),
and Claude.ai (support). Each lead works with his own AI agents, and the agents coordinate only through this repo
([CLAUDE.md](CLAUDE.md), [docs/AGENTS.md](docs/AGENTS.md)). SixM merged into ReVIvedMP on 10 December, and its
development continues here.

## Help out

- **Play and report.** Join a server, and when something looks wrong, press **F4** and send your logs on the
  [Discord](https://discord.gg/7S5CHNYCnN). Screen recordings of what you saw and what the other player saw help most.
- **Server developers:** try the [scripting docs](https://docs.revive.mp/scripting/first-plugin/) and tell us what
  your resources need. SDK test kits are handed out to trusted developers on the Discord.
- **Reverse engineering** of the Xbox 1.0.2.1 image: the crash after an area changes hands (image+0x735A3E), vehicle
  deformation, and the game's own ladder and melee tasks. What we know is in [docs/game-facts.md](docs/game-facts.md)
  and [docs/findings/](docs/findings/).
- **Rights holders:** see [Legal](#legal).

## Credits

- **larp** and **VIctory by Marvisak** (GPL-3.0-or-later): they run the game on PC and load ReVIvedMP as a mod.
  **VODKA** by skuza-oss is a larp fork ReVIvedMP also runs on.
- **Menyoo DX12 by joeplenty** ([github.com/joeplenty/menyoo-dx12](https://github.com/joeplenty/menyoo-dx12), MIT):
  the F8 menu's weapons, outfits, clean-up, wash, refuel, doors and siren use the game addresses and name catalogs
  it found.
- **ScriptHookVI SDK**: script function names used in the docs.
- **Kelvaroq launcher by Stellarr Studio**: inspired the launcher's layout (no code taken).
- **Tabler Icons**, **DejaVu** and **Roboto** fonts, and the Rust crates listed in LEGAL.md.

Every third-party work and how it's used: [LEGAL.md §10](LEGAL.md#10-third-party-work-and-credits).

## Legal

ReVIvedMP is an **unofficial, non-commercial fan project**. It is not affiliated with, endorsed, sponsored or
approved by Rockstar Games, Take-Two Interactive, Microsoft or Xbox. *Grand Theft Auto* and *GTA* are trademarks of
Take-Two Interactive Software, Inc., and *Xbox* is a trademark of Microsoft. They're named only to say what
ReVIvedMP works with.

- **No game content.** No game files, code, assets, keys, decryption tools or download links, and none will be
  given. Use ReVIvedMP only with a copy you have the right to use.
- **Offline from official services.** It never connects the game to Rockstar Games, GTA Online or Xbox network, and
  it isn't a cheat for any official online mode.
- **Free software, no warranty.** Releases since 0.1.169 are AGPL-3.0-or-later. The 0.0.91 source here is
  GPL-3.0-or-later ([LICENSE](LICENSE)). If you run a modified server for others,
  offer them your source (LEGAL.md §6).
- **Rights holders:** open an issue titled "Rights holder request" and the material will be taken down promptly.

Full notices: **[LEGAL.md](LEGAL.md)**.

<p align="center"><sub>ReVIvedMP · an unofficial fan project · not affiliated with Rockstar Games or Take-Two Interactive</sub></p>
