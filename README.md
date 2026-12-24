# Villager Trade Reroller for Horizon

Rerolls a villager's trades by itself until the trade you want comes up.

This is an unofficial port of the Fabric mod **[Villager Trade Reroller](https://modrinth.com/mod/villager-trade-reroller)** by **Joplayz** to [Horizon](https://playhorizon.dev), the Rust rewrite of Minecraft: Java Edition. The idea, the design and the original code are theirs. They don't make, endorse or support this port, so please report problems with it [here](https://github.com/ItsTheLemon/horizon-villager-trade-reroller/issues) and not to them.

| The original mod | |
| --- | --- |
| Download (Fabric) | <https://modrinth.com/mod/villager-trade-reroller> |
| Source code | <https://github.com/Joplayz/villager-reroll> |

![The main screen next to a librarian](screenshots/screen.jpg)

> **Multiplayer:** It clicks, breaks and places for you. Many servers don't allow that, and it can set off an anticheat. Check the rules first. It does nothing until you start it.

## What it does

- **Tell it what you want**: an enchanted book with level and price, or another item trade.
- **It does the rest.** It breaks and places the workstation again and checks the trades until it finds yours.
- **Any workstation**, not only the lectern.
- **Wishlists and saved trades** to look for several at once.
- **Status panel** with attempts and time, plus a sound and a toast when it's done.

## How to use it

Look at the villager, press **N**, choose the workstation and the trade, then start it with **J**. **K** stops it at once.

## Install

You need **Horizon Nightly 2026-12-24 (`ee172b7`) for Minecraft 26.4.1**. The mod hooks into the game's own code, so each release works on the exact Horizon build it names.

1. Download `villager-4.1.3.hmod` from the [latest release](https://github.com/ItsTheLemon/horizon-villager-trade-reroller/releases/latest).
2. Put it in the `horizon-native-mods` folder of your instance and turn it on in the Horizon launcher.
3. Start the game. The launcher builds the mod and asks you to allow native code. Native mods run with your user rights, so only allow ones you trust. All the source is here to read.

To build it from this folder: `horizon-launcher native-build path/to/horizon-villager-trade-reroller`

## Credits and licence

- **Villager Trade Reroller** by Joplayz, MIT. 
- **YetAnotherConfigLib** by isXander ([LGPL-3.0](https://github.com/isXander/YetAnotherConfigLib)), ported along with it.
- Horizon port by [ItsTheLemon](https://github.com/ItsTheLemon), written with the help of AI (Claude).

This port is released under **MIT**, the original's licence: [LICENSE](LICENSE). Bundled libraries keep their own: [LICENSE-yacl](LICENSE-yacl). The icon is cut from a screenshot of this port and isn't the original's logo.

Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft.
