# Forking: RustxCraft's extras and the vanilla game

RustxCraft is the vanilla game plus a few things of its own: cosmetics, Play with Friends, the
official server in the list, its settings pages. In the code they sit behind one Cargo feature,
`rustxcraft-extras`, on by default, so a fork can build without them or delete them. Players always
get the full RustxCraft: there is no setting, flag or variable that turns the extras off.
Optimizations are not extras; they are part of the game in every build.

## Building without RustxCraft's extras

```sh
cargo build --release -p rustxcraft-game --no-default-features --features audio,controllers
```

Best effort: CI builds and tests the default only. The server build (`--no-default-features`,
docs/server.md) compiles the same gates, so the code keeps compiling, but nobody plays it as a
client before a release. [rustxcraft-rust/rustxcraft-plain](https://github.com/rustxcraft-rust/rustxcraft-plain)
builds it, unsigned, from the newest dated Nightly that is at least a week old.

What changes in that build:

| Extra | Where it lives | The gate |
|---|---|---|
| Cosmetics, emotes and the emote wheel, "Show me as a RustxCraft player" | `game/cosmetics.rs` (+ `cosmetics/fx.rs`, `cosmetics/emotes.rs`, `cosmetics/emote_wheel.rs`), crate `rustxcraft-cosmetics` | `game::cosmetics::enabled()`: the service is never asked, nothing is drawn, B opens no wheel |
| The official server added to the server list, the withdrawn partner server taken out; the "Start RustxCraft from the launcher" screen of a game without its prepared files, with its Download button (`get_the_game` hook) | crate `rustxcraft-official-servers` | registered only by the official executable (`rustxcraft-official`); rustxcraft-client's own executable has none |
| RustxCraft Settings (Extras, PvP & HUD, Splitscreen, Studio, AI Agent) and Mods (with the registry browser) | `options_ui.rs` (`Page::RustxCraft` and below), `extras_ui.rs`, `extras.rs`, `pvp.rs`, `game/extras.rs` and `game/extras/`, `extras_hud.rs` | the Options screen shows vanilla's greyed Telemetry Data instead (`options_ui::RUSTXCRAFT_EXTRAS`, set in `entry.rs`) |
| Discord Rich Presence and its switch | crate `rustxcraft-discord` | registered only by the official executable (`rustxcraft-official`); rustxcraft-client's own executable has none |
| Play with Friends | hosting: `game/friends.rs`, `game/friends/screen.rs`; joining: crate `rustxcraft-friends` (`game`) | hosting: the `friends` feature (`game/friends_off.rs` stands in); joining: only the official executable registers it ([layers.md](layers.md#how-a-rustxcraft-crate-plugs-in)) |
| The anonymous "I'm playing" ping | crate `rustxcraft-heartbeat` | not in rustxcraft-client at all: only the official executable (`rustxcraft-official`) registers it ([layers.md](layers.md#how-a-rustxcraft-crate-plugs-in)) |

Credits & Attribution then says where the official build is (`rustxcraft.plain.official`).

`grep -rn rustxcraft-extras crates/` lists every gate. Apart from the `friends` feature above, the gates
are `cfg!(feature = "rustxcraft-extras")`: both sides compile in every build, so no stub has to follow
the code it replaces. To remove an extra for good, delete its files from the table and the lines its
gate guards.

## Not behind the feature

- The launcher (`launcher/`) holds the Wardrobe, the Shop, the featured servers page, its themes,
  the telemetry consent and updates. A build of the game alone has none of them; without the
  launcher's consent the game keeps no crash or performance report (docs/telemetry.md).
- The graphics screen's fullbright, dynamic lights and hiding block-break particles: renderer
  options, off by default (docs/extras.md). A `rustxcraft-extras.txt` left by an official install is
  still read.
- The mod runtime: nothing installs a mod without the launcher, so it stays idle.
- The `rustxcraft` brand reply to a RustxCraft server, for its protocol extensions (`net.rs`).
- Agent control (`--control`, `rustxcraft-ctl`), controllers, HDR, shader packs.

## Microsoft sign-in in a fork

RustxCraft's Microsoft sign-in runs under one Azure app registration, whose client ID release builds
read from the repository variable `RUSTXCRAFT_MSA_CLIENT_ID` (docs/microsoft-account.md). That
registration, and Mojang's approval of it for the Minecraft services, are for RustxCraft's own builds
only. They do not pass to forks, ports or derived launchers, whatever their licence.

- A fork, port or derived launcher that signs players in registers its own Azure app and applies for
  its own approval from Mojang/Microsoft (the App ID review in docs/microsoft-account.md).
- Its builds must not ship, embed, download or otherwise fetch RustxCraft's client ID, and must not tell
  players to set `RUSTXCRAFT_MSA_CLIENT_ID` to it. Sign-ins made with it would appear to Microsoft and
  Mojang as RustxCraft's, which the project does not accept.
- RustxCraft's licence ([GNU LGPL-3.0-or-later](../LICENSE), and [MIT](../LICENSES/MIT.txt) for earlier code) covers the code, not the app registration: copying the code gives no right to use
  RustxCraft's client ID.
- RustxCraft may restrict, rotate or revoke its client ID at any time, which breaks every build that
  uses it, and reports misuse to Microsoft, Mojang and the hosting platform.

A build made from source without a client ID of its own says that sign-in is not configured; that is
the expected state for a fork until its own app is approved.
