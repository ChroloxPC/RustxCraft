//! Settings' Account card in the glass look: active offline player profile, editable
//! username input, and saved offline/cracked profile switcher.

use super::*;
use crate::glass_ui::{self as ui, white, Tone};
use crate::servers_page::Field;
use rustxcraft_theme::glass::{ink, radius};

impl Launcher {
    pub(super) fn apply_offline_username(&mut self) {
        let typed = self
            .servers
            .value(Field::OfflineUsername)
            .trim()
            .to_string();
        match rustxcraft_launcher::offline_profiles::set_username(&typed) {
            Ok(profile) => {
                self.accounts = Accounts::load();
                self.sign_in_state = Some(SignInState::Done(Ok(account::Account {
                    uuid: profile.uuid,
                    name: profile.name,
                    skin: None,
                    cape: None,
                })));
                self.servers.invalid = None;
            }
            Err(err) => {
                self.sign_in_state = Some(SignInState::Done(Err(err)));
            }
        }
    }

    pub(super) fn add_offline_username(&mut self) {
        let typed = self
            .servers
            .value(Field::OfflineUsername)
            .trim()
            .to_string();
        match rustxcraft_launcher::offline_profiles::add_offline(&typed) {
            Ok(profile) => {
                self.accounts = Accounts::load();
                self.sign_in_state = Some(SignInState::Done(Ok(account::Account {
                    uuid: profile.uuid,
                    name: profile.name,
                    skin: None,
                    cape: None,
                })));
                self.servers.invalid = None;
            }
            Err(err) => {
                self.sign_in_state = Some(SignInState::Done(Err(err)));
            }
        }
    }

    pub(super) fn glass_account(&mut self, cx: &mut Context<Self>) -> Div {
        let wide = self.window_width >= crate::glass_home::WIDE;
        let current = rustxcraft_launcher::offline_profiles::active_name();
        if !self.servers.has_focus(Field::OfflineUsername)
            && self.servers.value(Field::OfflineUsername).trim().is_empty()
        {
            self.servers.text(Field::OfflineUsername).set(current);
        }
        let left = self.glass_who_plays();
        let right = self.glass_offline_card(cx);
        if wide {
            div()
                .flex()
                .flex_row()
                .gap(px(8.))
                .child(left.flex_1().min_w(px(280.)).p(px(20.)))
                .child(right.flex_none().w(px(380.)))
        } else {
            div()
                .flex()
                .flex_col()
                .gap(px(16.))
                .child(left.w_full().min_w_0().p(px(20.)))
                .child(right.w_full())
        }
    }

    /// The active player summary.
    fn glass_who_plays(&self) -> Div {
        let t = self.theme;
        let name = rustxcraft_launcher::offline_profiles::active_name();
        let uuid = rustxcraft_accounts::offline_uuid_hex(&name);
        let head = div()
            .flex_none()
            .size(px(56.))
            .rounded(px(14.))
            .overflow_hidden()
            .child(self.profile_heads.draw(Some(&uuid), 56., self.scale, &t));
        let header = div().flex().items_center().gap(px(16.)).child(head).child(
            div()
                .flex()
                .flex_col()
                .min_w_0()
                .gap(px(10.))
                .child(
                    div()
                        .font_family(rustxcraft_theme::glass::DISPLAY_FONT)
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_size(px(22.))
                        .line_height(px(28.))
                        .text_color(white(ink::FULL))
                        .truncate()
                        .child(name),
                )
                .child(
                    div()
                        .flex()
                        .items_start()
                        .gap(px(8.))
                        .child(ui::dot(Tone::Live).mt(px(7.)))
                        .child(
                            ui::text(14., FontWeight::NORMAL, 0.65)
                                .flex_1()
                                .min_w_0()
                                .line_height(px(21.))
                                .child(tr("Offline & Cracked profile · Single-player, LAN & offline-mode servers")),
                        ),
                ),
        );

        let status_note = match &self.sign_in_state {
            Some(SignInState::Done(Ok(a))) => {
                Some((false, trf("Active username: {name}", &[("name", &a.name)])))
            }
            Some(SignInState::Done(Err(e))) => Some((true, e.clone())),
            _ => None,
        };
        div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(header)
            .when_some(status_note, |d, (is_err, msg)| {
                d.child(
                    div()
                        .text_size(px(13.))
                        .text_color(if is_err { t.danger } else { t.success })
                        .child(msg),
                )
            })
    }

    /// Editable username & offline profile switcher card.
    fn glass_offline_card(&mut self, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let (profiles, active) = rustxcraft_launcher::offline_profiles::list_offline()
            .unwrap_or_else(|_| (Vec::new(), None));
        let mut list = div().flex().flex_col().gap(px(6.)).mt(px(12.));
        for (idx, profile) in profiles.into_iter().enumerate() {
            let name = profile.name.clone();
            let select_name = name.clone();
            let remove_name = name.clone();
            let is_active = active.as_deref() == Some(name.as_str());
            list = list.child(
                div()
                    .id(SharedString::from(format!("glass-offline-{idx}")))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.))
                    .h(px(38.))
                    .px(px(12.))
                    .rounded(px(radius::ROW))
                    .bg(white(if is_active { 0.11 } else { 0.04 }))
                    .cursor_pointer()
                    .hover(|s| s.bg(white(0.09)))
                    .child(
                        ui::text(14., FontWeight::MEDIUM, ink::FULL)
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .child(name),
                    )
                    .child(
                        ui::text(12., FontWeight::NORMAL, ink::QUIET).child(if is_active {
                            tr("Active")
                        } else {
                            tr("Use")
                        }),
                    )
                    .child(
                        ui::icon_button(
                            format!("glass-offline-remove-{idx}"),
                            "cancel-01",
                            26.,
                            14.,
                            radius::CONTROL,
                            false,
                            &t,
                        )
                        .tooltip(ui::tip(tr("Remove")))
                        .on_click(cx.listener(
                            move |this, _: &ClickEvent, _, cx| {
                                cx.stop_propagation();
                                let _ = rustxcraft_launcher::offline_profiles::remove_offline(
                                    &remove_name,
                                );
                                this.accounts = Accounts::load();
                                cx.notify();
                            },
                        )),
                    )
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        match rustxcraft_launcher::offline_profiles::select_offline(&select_name) {
                            Ok(prof) => {
                                this.servers
                                    .text(Field::OfflineUsername)
                                    .set(prof.name.clone());
                                this.accounts = Accounts::load();
                                this.sign_in_state =
                                    Some(SignInState::Done(Ok(account::Account {
                                        uuid: prof.uuid,
                                        name: prof.name,
                                        skin: None,
                                        cape: None,
                                    })));
                            }
                            Err(e) => {
                                this.sign_in_state = Some(SignInState::Done(Err(e)));
                            }
                        }
                        cx.notify();
                    })),
            );
        }

        let editor = div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .mt(px(14.))
            .child(
                self.field(Field::OfflineUsername, "Player", 220., cx)
                    .w_full(),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        keyboard(
                            div()
                                .id("glass-apply-username")
                                .flex_1()
                                .flex()
                                .items_center()
                                .justify_center()
                                .h(px(38.))
                                .rounded(px(radius::ROW))
                                .bg(ui::color(self.look.accent))
                                .cursor_pointer()
                                .hover(|s| s.opacity(0.9))
                                .font_family(rustxcraft_theme::glass::FONT)
                                .text_size(px(13.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(ui::color(self.look.on_accent))
                                .child(tr("Save Username")),
                            &t,
                        )
                        .on_click(cx.listener(
                            |this, _: &ClickEvent, _, cx| {
                                this.apply_offline_username();
                                cx.notify();
                            },
                        )),
                    )
                    .child(
                        keyboard(
                            div()
                                .id("glass-add-offline")
                                .flex()
                                .items_center()
                                .justify_center()
                                .h(px(38.))
                                .px(px(14.))
                                .rounded(px(radius::ROW))
                                .bg(white(0.09))
                                .border_1()
                                .border_color(white(ui::edge::REST))
                                .cursor_pointer()
                                .hover(|s| s.bg(white(0.14)))
                                .font_family(rustxcraft_theme::glass::FONT)
                                .text_size(px(13.5))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(white(ink::FULL))
                                .child(tr("Add Profile")),
                            &t,
                        )
                        .on_click(cx.listener(
                            |this, _: &ClickEvent, _, cx| {
                                this.add_offline_username();
                                cx.notify();
                            },
                        )),
                    ),
            );

        div()
            .flex()
            .flex_col()
            .rounded(px(16.))
            .bg(white(0.045))
            .border_1()
            .border_color(white(ui::edge::REST))
            .p(px(24.))
            .child(
                div()
                    .font_family(rustxcraft_theme::glass::DISPLAY_FONT)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(18.))
                    .text_color(white(ink::FULL))
                    .child(tr("Player Username & Offline Profiles")),
            )
            .child(
                ui::text(13., FontWeight::NORMAL, 0.65)
                    .mt(px(6.))
                    .line_height(px(19.))
                    .child(tr(
                        "Pick any username (1–16 letters, numbers, or _) for single-player, LAN, and offline-mode servers.",
                    )),
            )
            .child(editor)
            .child(list)
    }
}
