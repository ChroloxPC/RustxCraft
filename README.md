# RustxCraft

**Created by [chrolo](https://github.com/ChroloxPC)** — Native Windows Minecraft: Java Edition 26.3 Rust Client & Launcher.

RustxCraft combines the **Kurizon** native Rust game engine and GPUI launcher with clean-room Windows implementations of official Mojang resource bootstrapping, temporary Java 25 runtime management, atomic resource activation, `.starling` archive import, Microsoft device-code authentication (via Windows Credential Manager), and offline profiles for single-player, LAN, and legitimately `online-mode=false` vanilla multiplayer servers.

## Windows Quick Start

```powershell
# Build RustxCraft CLI, preparation tool, and Kurizon Rust game client
cargo build --release -p rustxcraft-cli -p kurizon-prepare -p kurizon-game

# Build the native Windows GPUI launcher
cargo build --release --manifest-path launcher/Cargo.toml

# Bootstrap official Mojang game files + prepare resources into %LOCALAPPDATA%\RustxCraft
.\target\release\rustxcraft.exe bootstrap --cleanup-java

# Create an offline profile and launch against single-player / LAN / online-mode=false servers
.\target\release\rustxcraft.exe account add-offline Player
.\target\release\rustxcraft.exe launch --server 127.0.0.1:25565
```

See [RUSTXCRAFT_ARCHITECTURE.md](RUSTXCRAFT_ARCHITECTURE.md), [STARLING_BOOTSTRAP_RESEARCH.md](STARLING_BOOTSTRAP_RESEARCH.md), [FEATURE_PARITY_MATRIX.md](FEATURE_PARITY_MATRIX.md), [IMPLEMENTATION_STATUS.md](IMPLEMENTATION_STATUS.md), and [LICENSE_PROVENANCE.md](LICENSE_PROVENANCE.md).

---

## Upstream Engine Foundation (Kurizon)

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/media/readme/title-dark.png">
    <img src="docs/media/readme/title-light.png" alt="Kurizon" width="320">
  </picture>
</p>

<p align="center">
  <b>Minecraft 26.3, rewritten from scratch in Rust.</b><br>
  Play on existing worlds and servers.
</p>

<p align="center">
  <a href="https://playkurizon.dev/download"><img src="docs/media/readme/download-button.png" alt="Download the Kurizon launcher for Windows, macOS and Linux" width="400"></a><br>
  <sub>You need your own copy of Minecraft: Java Edition.</sub>
</p>

<p align="center">
  <a href="https://playkurizon.dev/docs/install"><b>Install guide</b></a> ·
  <a href="https://playkurizon.dev/docs/"><b>Docs</b></a> ·
  <a href="https://playkurizon.dev/mods"><b>Mods</b></a> ·
  <a href="https://discord.gg/playkurizon"><b>Discord</b></a>
</p>

<p align="center">
  <img src="docs/media/readme/hero-lookout.webp" alt="A player's view from a wooden lookout over a village: a friend in diamond armour sneaks at the edge while a creeper flashes white behind her, another friend rides a horse between the houses below, and forest, snowy peaks and the sea run to the kurizon" width="100%">
</p>

<p align="center">
  <img src="docs/media/readme/signs.webp" alt="Three wooden signs: 3.5x faster start than modded Java, 38 percent more FPS than Java with Sodium, and a mod API to port your mods to Rust" width="100%">
</p>

<p align="center">
  <sub>*Against Java Edition with Sodium, Lithium, FerriteCore and ImmediatelyFast on a Ryzen 7 9800X3D with an RTX 5080. More computers on the <a href="https://playkurizon.dev/benchmarks">benchmarks page</a>.</sub>
</p>

<h2 align="center">What you get</h2>

- **Vanilla Minecraft:** survival, creative and hardcore in every dimension, with the same terrain, mobs, villagers and redstone. Your saves open as they are.
- **Multiplayer:** play on vanilla and Kurizon servers or over LAN, or share your world with friends by invite code. You can [host a server](https://playkurizon.dev/docs/hosting) too.
- **Mods:** Kurizon's own mod system, with mods like zoom and a minimap, and shader packs. Browse the [catalogue](https://playkurizon.dev/mods) or [make a mod](https://playkurizon.dev/docs/make-a-mod).
- **Beyond vanilla:** terrain up to 1,024 chunks away, HDR, controller support, graphics presets and dynamic lights.
- **Dedicated server:** Server software for high performance, low memory usage, and near instant startup. See [the server benchmark](docs/performance/server-vs-vanilla.md).

<h2 align="center">What you need</h2>

- **Your own copy of Minecraft: Java Edition.** Kurizon ships no Minecraft files. It builds them from the game you bought, so install version 26.3 and start it once.
- **Windows, macOS or Linux:** Windows on x64 or ARM64, macOS 12 or later, Linux on x86-64.

<h2 align="center">Run it from source</h2>

You need **Rust 1.90+**, **JDK 25**, and **your own Minecraft Java 26.3** (installed and launched once) plus the **26.3 server jar**. TLauncher, Prism, MultiMC, Modrinth, ATLauncher, GDLauncher and Dawn installs are auto-detected.

**1. Clone and build** (client, server, prepare, and the launcher):

```sh
git clone https://github.com/sparker2k9/Kurizon.git
cd Kurizon
cargo build --release -p kurizon-game -p kurizon-server -p kurizon-prepare
cargo build --release --manifest-path launcher/Cargo.toml
```

**2. Build the game files from your own copy** (never shipped):

```sh
./target/release/kurizon-prepare --prepare --minecraft-dir ~/.minecraft --server-jar ~/Downloads/server.jar
./target/release/kurizon-prepare sounds
```

**3. Start the dedicated server:**

```sh
./target/release/kurizon-server --dir my-server init --eula --world survival --seed 12345 --port 25565 --offline --yes
./target/release/kurizon-server --dir my-server import-resources .local/kurizon-client/26.3
./target/release/kurizon-server --dir my-server start
```

**4. Play the client** (singleplayer, or join the server):

```sh
./target/release/kurizon-client --render-distance 12
./target/release/kurizon-client --server 127.0.0.1:25565 --render-distance 12
```

**5. Or use the launcher** (detects your Minecraft, prepares, and launches; with no Microsoft sign-in configured it runs offline single-player):

```sh
./launcher/target/release/kurizon-launcher
```

Old or weak GPU (no Vulkan, broken OpenGL) — force the software (WARP) adapter:

```sh
KURIZON_GRAPHICS_API=dx12 ./target/release/kurizon-client --render-distance 4
```

On **Windows PowerShell** use `.\target\release\kurizon-client.exe`, `.\launcher\target\release\kurizon-launcher.exe`, `$env:KURIZON_GRAPHICS_API='dx12'`, and `--minecraft-dir "$env:APPDATA\.minecraft"`.

<h2 align="center">Made by the Kurizon Team</h2>

<table align="center">
  <tr>
    <td align="center" width="140"><a href="https://github.com/kacpherek"><img src="https://github.com/kacpherek.png?size=160" width="80" alt="Kacper"><br><b>Kacper</b></a></td>
    <td align="center" width="140"><a href="https://github.com/Online5277"><img src="https://github.com/Online5277.png?size=160" width="80" alt="Cosmic"><br><b>Cosmic</b></a></td>
    <td align="center" width="140"><a href="https://github.com/levzzz5154"><img src="https://github.com/levzzz5154.png?size=160" width="80" alt="levzzz"><br><b>levzzz</b></a></td>
    <td align="center" width="140"><a href="https://github.com/rdbtCVS"><img src="https://github.com/rdbtCVS.png?size=160" width="80" alt="rdbt"><br><b>rdbt</b></a></td>
    <td align="center" width="140"><a href="https://github.com/dezer-x"><img src="https://github.com/dezer-x.png?size=160" width="80" alt="Anthony S"><br><b>Anthony S</b></a></td>
    <td align="center" width="140"><a href="https://github.com/NikitaMGrimm"><img src="https://github.com/NikitaMGrimm.png?size=160" width="80" alt="Nikita"><br><b>Nikita</b></a></td>
    <td align="center" width="140"><a href="https://github.com/ludovic111"><img src="https://github.com/ludovic111.png?size=160" width="80" alt="Ludovic Marie"><br><b>Ludovic Marie</b></a><br><sub>Founder</sub></td>
  </tr>
</table>

<p align="center">
  <sub>and everyone who has contributed</sub><br><br>
  <a href="https://github.com/kurizon-rust/kurizon/graphs/contributors"><img src="https://contrib.rocks/image?repo=kurizon-rust/kurizon&max=72&columns=12" alt="Everyone who has contributed to Kurizon"></a>
</p>

<p align="center">
  <a href="https://blacksmith.sh"><img src="docs/media/readme/blacksmith.png" alt="CI powered by Blacksmith" width="280"></a>
  &nbsp;&nbsp;&nbsp;&nbsp;
  <a href="https://coderabbit.link/kurizon">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/media/readme/coderabbit-dark.png">
      <source media="(prefers-color-scheme: light)" srcset="docs/media/readme/coderabbit-light.png">
      <img src="docs/media/readme/coderabbit-light.png" alt="Code reviews by CodeRabbit" width="220">
    </picture>
  </a>
</p>

<p align="center">
  <a href="docs/native-client.md#run-from-a-checkout"><b>Build guide</b></a> ·
  <a href="docs/README.md"><b>Developer docs</b></a> ·
  <a href="CONTRIBUTING.md"><b>Contributing</b></a> ·
  <a href="GOVERNANCE.md"><b>Governance</b></a> ·
  <a href="https://opencollective.com/kurizonrust"><b>Sponsor</b></a>
</p>

<sub>Kurizon is released under the [GNU LGPL, version 3 or later](LICENSE), for the project's original work. Code merged before the move from MIT stays available under the [MIT licence](LICENSES/MIT.txt). Dependencies keep their own licences, see the [notices](THIRD_PARTY_NOTICES.md). Founded by [Ludovic Marie](https://lu4ovic.com) and built by the Kurizon Team and [its contributors](https://github.com/kurizon-rust/kurizon/graphs/contributors). You can support it on [Open Collective](https://opencollective.com/kurizonrust) (fiscally hosted by [Open Source Collective](https://opencollective.com/opensource)), where every income and expense is public.</sub>

<sub>NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT. Minecraft is a trademark of Mojang Synergies AB; its code and assets belong to Mojang and Microsoft under the [Minecraft EULA](https://www.minecraft.net/en-us/eula).</sub>
