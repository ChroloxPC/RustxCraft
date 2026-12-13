//! Every built-in address of an outside service vanilla doesn't contact, in one place
//! (docs/layers.md#built-in-addresses). `tools/check_addresses.py` keeps new ones from going
//! anywhere else.
//!
//! This is a Kurizon-layer crate: the engine and the platform never depend on it. Platform code
//! that talks to a service gets the address passed in from a Kurizon crate.

/// Kurizon's official survival server (SMP), offered once at the top of the server list by the
/// game and the launcher (`launcher/links.json` may name another). Its SRV record leads to the
/// port.
pub const OFFICIAL_SERVER: &str = "play.playkurizon.dev";

/// The official server's earlier addresses: the game and the launcher move a server list's
/// entries for them to [`OFFICIAL_SERVER`], once. A move appends the old address here (and to
/// `official_server_previous` in `launcher/links.json`).
pub const OFFICIAL_SERVER_PREVIOUS: &[&str] = &["kurizon.bunchy7s.dev"];

/// Afri-Network, a partner server the game added once below the official server (#9299) until
/// the partnership ended: kept so the game can take back out the entry it added.
pub const WITHDRAWN_PARTNER_SERVER: &str = "afri-network.co.za";

/// [`OFFICIAL_SERVER`] with the port its SRV record gives, for askers that don't look SRV up
/// (the telemetry server's status checks).
pub const OFFICIAL_SERVER_STATUS: &str = "play.playkurizon.dev:24454";

/// Kurizon's website, where the launcher is downloaded: the game started without its prepared
/// files sends the player there.
pub const WEBSITE: &str = "https://playkurizon.dev";

/// Minecraft's product links, offered by the official build's Mods screen.
pub const MINECRAFT_WEBSITE: &str = "https://minecraft.net";
pub const MINECRAFT_ISSUES: &str = "https://bugs.mojang.com";

/// The GitHub repository whose main branch is trusted for prebuilt native-mod base commits.
pub const KURIZON_GITHUB_REPO: &str = "kurizon-rust/kurizon";

/// Kurizon's license and issue tracker, offered by the official build's Mods screen.
pub const LICENSE: &str = "https://github.com/kurizon-rust/kurizon/blob/main/LICENSE";
pub const ISSUES: &str = "https://github.com/kurizon-rust/kurizon/issues";

/// Modpack file hosts, including GitHub's release redirects and the loader's Maven repository.
/// The launcher and porting CLI pass this policy to the platform's checked downloader.
pub const MODPACK_DOWNLOAD_HOSTS: &[&str] = &[
    "cdn.modrinth.com",
    "github.com",
    "raw.githubusercontent.com",
    "objects.githubusercontent.com",
    "release-assets.githubusercontent.com",
    "gitlab.com",
    "maven.neoforged.net",
];

/// The cosmetics service: cosmetics, emotes, "Show me as a Kurizon player"
/// (`KURIZON_COSMETICS_API` overrides it).
pub const COSMETICS_API: &str = "https://cosmetics.playkurizon.dev";

/// The telemetry ingest server (`crates/kurizon-telemetry-server`): opt-in telemetry, the
/// "I'm playing" ping, benchmark uploads (`KURIZON_TELEMETRY_URL` overrides it).
pub const TELEMETRY: &str = "https://telemetry.playkurizon.dev";

/// The performance viewer page a saved capture opens in (`KURIZON_PERF_VIEWER` overrides it).
pub const PERF_VIEWER: &str = "https://playkurizon.dev/perf";

/// The capture upload API behind Share (`KURIZON_PERF_CAPTURES` overrides it).
pub const PERF_CAPTURES: &str = "https://playkurizon.dev/api/perf/captures";

/// Public STUN servers for Play with Friends' NAT discovery: two independent operators, so one
/// outage doesn't break discovery (`KURIZON_STUN_SERVERS` overrides them).
pub const STUN_SERVERS: &[&str] = &["stun.cloudflare.com:3478", "stun.l.google.com:19302"];

/// Play with Friends' troubleshooting page, shown to hosts nobody can reach.
pub const FRIENDS_HELP: &str =
    "https://github.com/kurizon-rust/kurizon/blob/main/docs/play-with-friends.md#troubleshooting";

/// Kurizon community invite used by launcher defaults.
pub const COMMUNITY_DISCORD: &str = "https://discord.gg/playkurizon";

/// The sponsoring hosting provider’s referral page.
pub const HOSTING_PARTNER: &str = "https://my.sculkhosting.com/ref/kurizon";

/// The official cosmetics shop.
pub const SHOP: &str = "https://playkurizon.dev/shop";

/// The official launcher installer's product home.
pub const LAUNCHER_ABOUT: &str = "https://playkurizon.dev";

/// Cargo's canonical source identity for the crates.io registry.
pub const CARGO_CRATES_IO_SOURCE: &str = "registry+https://github.com/rust-lang/crates.io-index";

/// The pinned kurizon-mixins archive the launcher downloads for `[[native.mixin]]` builds.
pub const KURIZON_MIXINS_SOURCE: &str =
    "https://codeload.github.com/kurizon-rust/kurizon-mixins/tar.gz";

/// Where the fork releases the prebuilt kurizon-mixins tool; a release's tag and file follow.
pub const MIXINS_TOOL_RELEASES: &str = "https://github.com/kurizon-rust/kurizon/releases/download";

/// Where the fork publishes each game build's mod SDK (`sdk-<build id>`) and the game releases
/// whose `sdk.json` names their build; a release's tag and file follow. `KURIZON_SDK_BASE`
/// overrides it.
pub const SDK_RELEASES: &str = "https://github.com/kurizon-rust/kurizon/releases/download";

/// The fork's newest releases, which `cargo kurizon-mod` reads to find the one SDK a short sha names.
pub const SDK_RELEASE_LIST: &str =
    "https://api.github.com/repos/kurizon-rust/kurizon/releases?per_page=100";
