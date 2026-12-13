//! The official game executable (docs/layers.md, "How a Kurizon crate plugs in").
#![forbid(unsafe_code)]

/// The game identity marker for launcher imports, retained by `main`.
static GAME_IDENTITY: [u8; kurizon_game::GAME_IDENTITY.len()] = kurizon_game::GAME_IDENTITY;

fn main() {
    kurizon_game::run_main(|| {
        std::hint::black_box(&GAME_IDENTITY);
        kurizon_official::register();
        kurizon_game::main();
    });
}
