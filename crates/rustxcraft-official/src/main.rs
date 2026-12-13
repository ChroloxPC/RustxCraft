//! The official game executable (docs/layers.md, "How a RustxCraft crate plugs in").
#![forbid(unsafe_code)]

/// The game identity marker for launcher imports, retained by `main`.
static GAME_IDENTITY: [u8; rustxcraft_game::GAME_IDENTITY.len()] = rustxcraft_game::GAME_IDENTITY;

fn main() {
    rustxcraft_game::run_main(|| {
        std::hint::black_box(&GAME_IDENTITY);
        rustxcraft_official::register();
        rustxcraft_game::main();
    });
}
