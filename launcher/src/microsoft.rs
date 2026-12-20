//! Compatibility stub module (Microsoft sign-in and branding removed cleanly).
use super::*;

#[allow(dead_code)]
pub(super) fn logo(_size: f32) -> Div {
    div()
}

#[allow(dead_code)]
pub(super) fn sign_in_button(id: &'static str, t: &Theme) -> Stateful<Div> {
    button(id, "Manage Offline Profile", Kind::Secondary, t)
}
