//! Who plays: the top bar's quick switch (a menu under the player chip) between saved offline profiles.
use super::*;
use gpui::deferred;

impl Launcher {
    /// The chip's two lines: the active player username and mode.
    pub(super) fn who_plays(&self) -> (String, &'static str) {
        (
            rustxcraft_launcher::offline_profiles::active_name(),
            tr("Offline / Cracked"),
        )
    }

    pub(super) fn play_as(&mut self, key: &str) {
        let name = key.strip_prefix("offline:").unwrap_or(key);
        if let Err(e) = rustxcraft_launcher::offline_profiles::select_offline(name) {
            self.sign_in_state = Some(SignInState::Done(Err(e)));
        }
        self.accounts = Accounts::load();
        self.account_menu = false;
    }

    /// Everyone the player can play as (each offline profile key and name).
    pub(super) fn players(&self) -> Vec<(String, String, &'static str)> {
        let mut out = Vec::new();
        if let Ok((offline, _)) = rustxcraft_launcher::offline_profiles::list_offline() {
            for profile in offline {
                out.push((
                    format!("offline:{}", profile.name),
                    profile.name,
                    tr("Offline"),
                ));
            }
        }
        if out.is_empty() {
            let name = rustxcraft_launcher::offline_profiles::active_name();
            out.push((format!("offline:{name}"), name, tr("Offline")));
        }
        out
    }

    /// The menu under the account chip, while open.
    pub(super) fn account_menu(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        if !self.account_menu {
            return None;
        }
        let t = self.theme;
        let now = format!(
            "offline:{}",
            rustxcraft_launcher::offline_profiles::active_name()
        );
        let mut menu = div()
            .id("account-menu")
            .absolute()
            .top(px(46.))
            .right_0()
            .w(px(280.))
            .p(px(6.))
            .border_2()
            .border_color(t.outline)
            .bg(t.surface)
            .flex()
            .flex_col()
            .occlude()
            .on_mouse_down_out(cx.listener(|this, event: &MouseDownEvent, _, cx| {
                this.account_menu = false;
                this.menu_closed_at = Some(event.position);
                cx.notify();
            }));
        for (i, (who, name, how)) in self.players().into_iter().enumerate() {
            let chosen = who == now;
            let row = div()
                .id(SharedString::from(format!("pick-{i}")))
                .flex()
                .items_center()
                .gap(px(10.))
                .px(px(10.))
                .py(px(8.))
                .cursor_pointer()
                .when(chosen, |d| d.bg(t.plate))
                .hover(|s| s.bg(t.plate_soft))
                .child(
                    self.profile_heads
                        .draw(Some(who.as_str()), 28., self.scale, &t),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .child(text(theme::UI).text_color(t.ink).truncate().child(name))
                        .child(text(theme::CAPTION).text_color(t.muted).child(how)),
                )
                .when(chosen, |d| d.child(blocks::icon("check", 14., t.accent)))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.play_as(&who);
                    cx.notify();
                }));
            menu = menu.child(keyboard(row, &t));
        }
        menu = menu.child(
            div()
                .mt(px(4.))
                .pt(px(4.))
                .border_t_1()
                .border_color(t.rule)
                .child(keyboard(
                    div()
                        .id("account-manage-blocks")
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .px(px(10.))
                        .py(px(8.))
                        .cursor_pointer()
                        .hover(|s| s.bg(t.plate_soft))
                        .child(blocks::icon("user", 16., t.muted))
                        .child(
                            text(theme::UI)
                                .text_color(t.ink)
                                .child(tr("Change username / Profiles")),
                        )
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.account_menu = false;
                            this.go(Page::Settings);
                            cx.notify();
                        })),
                    &t,
                )),
        );
        Some(deferred(menu))
    }
}
