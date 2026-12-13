//! The mod's hooks for a native test binary that drives no guest code of its own.
//!
//! With `wasm-guest` on (a workspace build turns it on for `kurizon-mod-wasm`), `mod_api` declares
//! `__kurizon_mod_hooks` for `#[mod_api::kurizon_mod]` to define in a real mod. MSVC's linker refuses
//! the unresolved symbol even though nothing calls it, where GNU ld drops the unused reference, so
//! each test binary without hooks of its own includes this one, as `kurizon-mod-wasm`'s tests do.

#[unsafe(no_mangle)]
fn __kurizon_mod_hooks() -> Box<dyn mod_api::Hooks> {
    struct Empty;
    impl mod_api::Hooks for Empty {
        fn subscribed(&self) -> &'static [Option<mod_api::HookId>] {
            &[]
        }
    }
    Box::new(Empty)
}
