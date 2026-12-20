//! Ownership gate removed: RustxCraft runs in offline & cracked mode for everyone.
use super::*;

impl Launcher {
    /// Never blocks the window with a Microsoft ownership gate.
    pub(crate) fn asking_owner(&self) -> bool {
        false
    }

    /// Navigates to Settings -> Account so the player can view or change their offline username.
    pub(crate) fn sign_in_to_play(&mut self) {
        self.go(Page::Settings);
    }

    pub(crate) fn owner_screen(&mut self, _cx: &mut Context<Self>) -> Stateful<Div> {
        div().id("owner-removed")
    }
}

pub(super) fn sign_in_preview() -> bool {
    false
}
