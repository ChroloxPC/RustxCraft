//! The official game: the platform's game (`kurizon-game`) with Kurizon's own in-game parts
//! plugged in through the platform's hooks (docs/layers.md, "How a Kurizon crate plugs in").
//! The release builds ship its executable under the game's name, `kurizon-client`
//! (`game-build.yml`); kurizon-client keeps its own plain executable.
//!
//! Each Kurizon crate that runs in the game gives a `&'static` value implementing
//! `kurizon_platform::hooks::Hooks`, and its settings store and pages if it has any, and
//! [`register`] adds them. Nothing here depends on an engine crate.
#![forbid(unsafe_code)]

use kurizon_platform::hooks::{self, Hooks};
use kurizon_platform::{mod_links, pages, settings};

/// Every Kurizon part in the game, in the order its hooks run.
const PARTS: [&dyn Hooks; 6] = [
    // The anonymous "I'm playing" ping.
    &kurizon_heartbeat::HOOKS,
    // Play with Friends: `friend:` addresses join through its tunnel.
    &kurizon_friends::game::HOOKS,
    // The official server in the player's server list.
    &kurizon_official_servers::HOOKS,
    // "Playing Kurizon" on the player's Discord profile.
    &kurizon_discord::HOOKS,
    // The player's own name over their head in third person (docs/extras.md).
    &kurizon_name_tag::HOOKS,
    // Open and Share for saved performance captures.
    &kurizon_perf_share::HOOKS,
];
/// Their settings, in the player's settings files.
const STORES: [&dyn settings::Store; 2] = [&kurizon_discord::SETTING, &kurizon_name_tag::SETTING];
/// Their rows and pages in the options screens.
const PAGES: [&dyn pages::Page; 2] = [&kurizon_discord::SECTION, &kurizon_name_tag::SECTION];

/// The product chooses the built-in Mods screen entries' outside links.
static MOD_LINKS: [mod_links::Links; 2] = [
    mod_links::Links {
        id: "minecraft",
        license: None,
        homepage: Some(kurizon_addresses::MINECRAFT_WEBSITE),
        issues: Some(kurizon_addresses::MINECRAFT_ISSUES),
    },
    mod_links::Links {
        id: "kurizon",
        license: Some(kurizon_addresses::LICENSE),
        homepage: Some(kurizon_addresses::WEBSITE),
        issues: Some(kurizon_addresses::ISSUES),
    },
];

/// Registers Kurizon's in-game parts with the game. The executable calls it before it runs the
/// game, and so does the launcher's generated executable for native mods.
pub fn register() {
    // Kurizon's mark in the windows and the taskbar (branding: the plain game keeps the default
    // icon), and the menus' look, here too for the native-mod executable, which starts the game
    // without `kurizon_game::main`.
    kurizon_game::set_icon_png(kurizon_theme::ICON_PNG);
    kurizon_game::give_menu_look();
    let late = PARTS.into_iter().map(hooks::register);
    let late = late.chain(STORES.into_iter().map(settings::register));
    let late = late.chain(MOD_LINKS.iter().map(mod_links::register));
    for result in late.chain(PAGES.into_iter().map(pages::register)) {
        if let Err(e) = result {
            // The executable registered after starting the game: a bug, not a player's problem.
            log::warn!("Kurizon: an in-game part did not register: {e}");
        }
    }
}
