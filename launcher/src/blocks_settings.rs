//! The blocky look's Settings page, the native build consent and the settings rows.
use super::*;

impl Launcher {
    pub(crate) fn settings_page(&mut self, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let toggle = switch("auto-install", self.settings.auto_install(), &t).on_click(
            cx.listener(|this, _: &ClickEvent, _, cx| {
                this.settings.install_new_versions = Some(!this.settings.auto_install());
                this.save_settings();
                if this.settings.auto_install() {
                    this.install_update();
                }
                cx.notify();
            }),
        );
        let prune = switch("auto-prune", self.settings.auto_prune(), &t).on_click(cx.listener(
            |this, _: &ClickEvent, _, cx| {
                this.settings.prune_old_versions = Some(!this.settings.auto_prune());
                this.save_settings();
                cx.notify();
            },
        ));
        let opening = switch("opening", !self.settings.skip_opening, &t).on_click(cx.listener(
            |this, _: &ClickEvent, _, cx| {
                this.settings.skip_opening = !this.settings.skip_opening;
                this.save_settings();
                cx.notify();
            },
        ));
        // Linux: the launcher's entry in the applications menu (`rustxcraft_launcher::desktop`).
        let menu_entry = switch("desktop-entry", self.settings.desktop_entry(), &t).on_click(
            cx.listener(|this, _: &ClickEvent, _, cx| {
                let on = !this.settings.desktop_entry();
                this.settings.desktop_entry = Some(on);
                this.save_settings();
                let _ = if on {
                    rustxcraft_launcher::desktop::install(backend::exe_path()).map(|_| ())
                } else {
                    rustxcraft_launcher::desktop::remove()
                };
                cx.notify();
            }),
        );
        let rustxcraft = match (&self.updates.rustxcraft, &self.update_error) {
            (Some(r), _) => trf("{version} available", &[("version", update_name(r))]),
            (None, Some(e)) => e.clone(),
            (None, None) if self.checked.is_some() => tr("Up to date").to_string(),
            _ => tr("Checking…").to_string(),
        };
        let rustxcraft_action = self
            .updates
            .rustxcraft
            .as_ref()
            .filter(|_| self.installing.is_none())
            .map(|_| {
                button("settings-install", "Install", Kind::Secondary, &t)
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.install_update();
                        cx.notify();
                    }))
                    .into_any_element()
            });
        let launcher = match &self.self_update {
            SelfUpdate::Downloading(v, p) => {
                let done = format!("{:.0}", p * 100.);
                let said = trf(
                    "downloading {version}, {percent}%",
                    &[("version", v), ("percent", &done)],
                );
                format!("{}  ·  {said}", backend::VERSION)
            }
            SelfUpdate::Ready(v) => format!(
                "{}  ·  {}",
                backend::VERSION,
                if rustxcraft_launcher::update_handoff::installs_on_close() {
                    trf(
                        "{version} installs when you close RustxCraft",
                        &[("version", v)],
                    )
                } else {
                    trf("{version} available", &[("version", v)])
                }
            ),
            SelfUpdate::Stuck(Some(e)) => format!(
                "{}  ·  {}",
                backend::VERSION,
                trf("the update failed: {error}", &[("error", e)])
            ),
            SelfUpdate::Stuck(None) => format!(
                "{}  ·  {}",
                backend::VERSION,
                self.launcher_update_help(None)
            ),
            SelfUpdate::Failed(e) => format!(
                "{}  ·  {}",
                backend::VERSION,
                trf("the update failed: {error}", &[("error", e)])
            ),
            SelfUpdate::Idle => match &self.updates.launcher {
                Some(r) => format!(
                    "{}  ·  {}",
                    backend::VERSION,
                    trf(
                        "{version} available",
                        &[(
                            "version",
                            backend::launcher_version(&r.tag).unwrap_or_default()
                        )]
                    )
                ),
                None if self.checked.is_some() && self.update_error.is_none() => {
                    format!("{}  ·  {}", backend::VERSION, tr("up to date"))
                }
                None => backend::VERSION.to_string(),
            },
        };
        let launcher_action = match &self.self_update {
            SelfUpdate::Ready(_) => Some(
                button("update-settings", "Update now", Kind::Secondary, &t)
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.apply_launcher_update(cx);
                        cx.notify();
                    }))
                    .into_any_element(),
            ),
            SelfUpdate::Stuck(_) if self.launcher_download_available() => {
                let url = backend::download_page(&self.links.website);
                Some(
                    button("download-settings", "Download again", Kind::Secondary, &t)
                        .on_click(move |_, _, cx| cx.open_url(&url))
                        .into_any_element(),
                )
            }
            SelfUpdate::Downloading(..) | SelfUpdate::Stuck(_) => None,
            // A newer launcher is known: the button gets it, rather than checking again.
            SelfUpdate::Idle if self.updates.launcher.is_some() => {
                let release = self.updates.launcher.clone();
                let version = release
                    .as_ref()
                    .and_then(|r| backend::launcher_version(&r.tag))
                    .unwrap_or_default();
                let label = trf("Update to {version}", &[("version", version)]);
                let get = button("update-launcher", label, Kind::Secondary, &t);
                Some(if backend::self_update_allowed() {
                    get.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if let Some(release) = release.clone() {
                            this.update_launcher(release);
                        }
                        cx.notify();
                    }))
                    .into_any_element()
                } else {
                    // This copy doesn't replace itself (a development build, or updates
                    // switched off): the download page has the new one.
                    let url = backend::download_page(&self.links.website);
                    get.on_click(move |_, _, cx| cx.open_url(&url))
                        .into_any_element()
                })
            }
            _ => Some(
                // The glass look's Updates tile has the mockup's filled button.
                button(
                    "check",
                    "Check now",
                    if t.glass {
                        Kind::Secondary
                    } else {
                        Kind::Ghost
                    },
                    &t,
                )
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.check_updates();
                    cx.notify();
                }))
                .into_any_element(),
            ),
        };
        let mono = |s: String| div().font_family(theme::MONO).child(s).into_any_element();
        let plain = |s: &str| div().child(tr(s).to_string()).into_any_element();
        if t.glass {
            return self.glass_settings(
                glass_settings::Built {
                    install: toggle,
                    prune,
                    opening,
                    menu_entry,
                    rustxcraft,
                    rustxcraft_action,
                    launcher,
                    launcher_action,
                },
                cx,
            );
        }
        let (accounts, n) = self.account_rows(cx);
        let group = |label: &'static str, icon: &'static str| {
            section_title(label, icon, &t).mt(px(20.)).mb(px(12.))
        };
        div()
            .flex()
            .flex_col()
            .gap(px(32.))
            .child(page_header(
                "Settings",
                "Accounts, updates, and the launcher itself.",
                &t,
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(group("Account", "user").mt_0())
                    .child(accounts)
                    .child(group("Updates", "reload"))
                    .child(index_row(n + 1, "RustxCraft", Some(plain(&rustxcraft)), rustxcraft_action, &t))
                    .child(index_row(
                        n + 1,
                        tr("Launcher"),
                        Some(plain(&launcher)),
                        launcher_action,
                        &t,
                    ))
                    .child(index_row(
                        n + 1,
                        tr("Install new versions automatically"),
                        Some(plain(
                            "Your selected version only changes if you were playing the newest one.",
                        )),
                        Some(toggle.into_any_element()),
                        &t,
                    ))
                    .child(index_row(
                        n + 2,
                        tr("Delete old versions automatically"),
                        Some(
                            div()
                                .child(trf(
                                    "Keeps the {count} newest, the one in use and the ones your instances use. Deleted versions install again from the Versions page.",
                                    &[("count", &self.settings.keep_newest().to_string())],
                                ))
                                .into_any_element(),
                        ),
                        Some(prune.into_any_element()),
                        &t,
                    ))
                    .child(group("Launcher", "monitor"))
                    .child(self.launcher_theme_row(cx))
                    .child(self.accent_row(cx))
                    .child(self.home_background_row(cx))
                    .child(self.language_row(cx))
                    .child(self.while_playing_row(n + 3, cx))
                    .child(index_row(
                        n + 3,
                        tr("Show the RustxCraft logo at startup"),
                        Some(plain("Shown for a moment while the version list loads.")),
                        Some(opening.into_any_element()),
                        &t,
                    ))
                    .child(group("Network", "globe"))
                    .child(self.proxy_row(n + 4, cx))
                    .child(group("Game", "gamepad"))
                    .child(self.game_architecture_row(n + 5, cx))
                    .child(self.game_args_row(n + 6, cx))
                    .child(group("AI", "terminal"))
                    .child(self.no_ai_row(n + 6, cx))
                    .child(group("About", "info-box"))
                    .child(self.location_row(n + 9, cx))
                    .child(index_row(
                        n + 10,
                        tr("Logs"),
                        Some(mono(format!(
                            "{}  ·  {}",
                            short(&backend::logs_dir()),
                            tr("crash reports beside it")
                        ))),
                        Some(
                            button("open-logs", "Open", Kind::Secondary, &t)
                                .on_click(|_, _, cx| {
                                    let dir = backend::logs_dir();
                                    let _ = std::fs::create_dir_all(&dir);
                                    crate::glass_toast::open(cx, &dir);
                                })
                                .into_any_element(),
                        ),
                        &t,
                    ))
                    .when(cfg!(target_os = "linux"), |d| {
                        d.child(index_row(
                            n + 11,
                            tr("Applications menu"),
                            Some(plain(if self.settings.desktop_entry() {
                                "RustxCraft and its icon are in your desktop's menu."
                            } else {
                                "Not in your desktop's menu."
                            })),
                            Some(menu_entry.into_any_element()),
                            &t,
                        ))
                    }),
            )
            .child(self.collection_section(cx))
            .children(self.agents_section(cx))
    }

    pub(crate) fn request_native_build_consent(&mut self) {
        self.native_consent_build = None;
        self.pending_consent = Some(PendingConsent::Build(
            native_status::enabled(&self.mods.home())
                .into_iter()
                .map(|(id, _, _)| id)
                .collect(),
        ));
    }

    /// Cancel and Escape share the transition; neither can execute a pending action.
    pub(crate) fn cancel_native_consent(&mut self) {
        self.play_after_build = None;
        self.native_consent_build = None;
        if let Err(error) = native_consent::resolve(
            &mut self.pending_consent,
            false,
            true,
            &mut self.settings,
            &self.mods.home(),
        ) {
            self.mods.message = Some(Err(error));
        }
        self.consent_error = None;
        self.instance_mods_changed();
    }

    pub(crate) fn native_consent(&self, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        // The mods asked about, when known (a build with none enabled names none).
        let name = self
            .pending_consent
            .as_ref()
            .map(PendingConsent::name)
            .filter(|name| !name.is_empty());
        let build = matches!(self.pending_consent, Some(PendingConsent::Build(_)));
        let bytes = rustxcraft_launcher::rust_toolchain::host().map(|host| host.download_bytes());
        let size = bytes
            .map(storage::format_bytes)
            .unwrap_or_else(|| tr("Unavailable on this platform").into());
        div().absolute().inset_0().occlude().flex().items_center().justify_center().bg(crate::glass_ui::scrim())
            .child(plate(&t).w(px(520.)).p(px(28.)).bg(t.surface).rounded(px(16.)).border_1().border_color(t.rule).shadow_lg().flex().flex_col().gap(px(18.))
                .child(div().size(px(48.)).rounded(px(12.)).bg(t.warn.opacity(0.12)).flex().items_center().justify_center().child(crate::glass_ui::icon("information-circle", 26., t.warn)))
                .child(div().text_size(px(24.)).font_weight(FontWeight::BOLD).child(tr("Allow native mods?")))
                .children(name.map(|name| div().font_weight(FontWeight::BOLD).child(name)))
                .child(tr("These mods are programs that run inside your game. Like any program you install, they can read and change your files. Allow them only if you trust who made them."))
                .children(rustxcraft_launcher::rust_toolchain::installed().is_none().then(|| trf("RustxCraft will first download a compiler ({size}) to build them.", &[("size", &size)])))
                .children(bytes.is_some().then(|| {
                    div().flex().flex_col().gap(px(4.))
                        .child(crate::location_page::data_path(tr("Build data"), &backend::build_dir()))
                        .children(crate::location_page::move_hint())
                }))
                .child(tr("You can take this permission back in Settings > Storage."))
                .children(self.consent_error.clone().map(|error| div().text_color(t.danger).child(error)))
                .children(bytes.is_none().then(|| div().text_color(t.danger).child(tr("Native mods can't be built on this computer, so they can't be allowed here."))))
                .child(div().flex().justify_end().gap(px(12.))
                    .child(button("native-cancel", "Cancel", Kind::Secondary, &t).w(px(120.)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.cancel_native_consent();
                        cx.notify();
                    })))
                    .child({
                        let allow = button("native-allow", if build { tr("Allow and build") } else { tr("Allow") }, Kind::Primary, &t).w(px(160.));
                        if bytes.is_none() {
                            disabled(allow)
                        } else {
                            allow.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        match native_consent::resolve(&mut this.pending_consent, true, true, &mut this.settings, &this.mods.home()) {
                            Err(error) => this.consent_error = Some(error),
                            Ok(Some(action)) => { this.consent_error = None; this.storage_revoke_error = None; match action {
                                PendingConsent::Build(_) => {
                                    let (base, back_up) = this.native_consent_build.take().unwrap_or_default();
                                    this.build_native_on(base, back_up)
                                }
                                PendingConsent::Toggle(entry) => this.mods_switch(&entry),
                                PendingConsent::Install(request) => this.mods_install(request),
                                PendingConsent::Github(found, only) => this.github_install(found, only),
                                PendingConsent::Local(id) => {
                                    this.mods.message = rustxcraft_launcher::browser::java::set_enabled(&this.mods.home(), &id, true).err().map(Err);
                                    this.instance_mods_changed();
                                }
                            } }
                            Ok(None) => {},
                        }
                        cx.notify();
                    }))
                        }
                    })
                ))
    }

    /// Settings' Game arguments row: the extra arguments the game starts with, kept in
    /// `settings.json` and appended to the launcher's own (quotes group a word with spaces).
    pub(crate) fn game_architecture_row(&self, n: usize, cx: &mut Context<Self>) -> Div {
        if !backend::can_choose_game_architecture() {
            return div();
        }
        let t = self.theme;
        let picker = segments(
            "game-architecture",
            &[
                (backend::GameArchitecture::Auto, "Automatic"),
                (backend::GameArchitecture::X64, "x64"),
                (backend::GameArchitecture::Arm64, "ARM64"),
            ],
            self.settings.game_architecture,
            &t,
            {
                let this = cx.entity().downgrade();
                move |choice, _, cx| {
                    let _ = this.update(cx, |this, cx| {
                        if this.settings.game_architecture == choice {
                            return;
                        }
                        this.settings.game_architecture = choice;
                        this.save_settings();
                        // The release and update lists contain the selected game's assets.
                        this.releases = Load::Loading;
                        this.updates = backend::Updates::default();
                        this.fetch_startup_releases();
                        cx.notify();
                    });
                }
            },
        );
        index_row(
            n,
            tr("Game architecture"),
            Some(
                div()
                    .child(tr(
                        "Automatic follows this launcher's architecture. On Windows ARM, choose x64 or ARM64. Releases without ARM64 use the signed x64 build.",
                    ))
                    .into_any_element(),
            ),
            Some(picker.into_any_element()),
            &t,
        )
    }

    pub(crate) fn game_args_row(&self, n: usize, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let focused = self.args_focused;
        let field = div()
            .id("game-args")
            .track_focus(&self.args_focus)
            .flex()
            .items_center()
            .w(px(300.))
            .h(px(30.))
            .px(px(12.))
            .overflow_hidden()
            .border_2()
            .border_color(if focused { t.accent } else { t.outline })
            .bg(t.well)
            .font_family(theme::MONO)
            .text_size(px(12.))
            .cursor_text()
            .child(line_edit::content(
                &self.args_input,
                &t,
                focused,
                false,
                false,
                tr("For example --server-thread"),
            ))
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                window.focus(&this.args_focus, cx);
                cx.notify();
            }))
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                match line_edit::handle(&mut this.args_input, ev, cx) {
                    line_edit::Key::Pass => return,
                    line_edit::Key::Escape => window.blur(cx),
                    line_edit::Key::Edited => {
                        this.settings.game_args = this.args_input.text().to_string();
                        this.save_settings();
                    }
                    _ => {}
                }
                cx.stop_propagation();
                cx.notify();
            }));
        let field = line_edit::mouse(field, cx, |this| &mut this.args_input);
        if glass_ui::flat() {
            return glass_ui::setting_row_stacked(
                tr("Game arguments"),
                Some(
                    div()
                        .child(tr("Extra arguments for the game, passed through as-is (quotes group a word with spaces). Applies the next time the game starts."))
                        .into_any_element(),
                ),
                glass_ui::wide_field(field, focused).into_any_element(),
            );
        }
        index_row(
            n,
            tr("Game arguments"),
            Some(
                div()
                    .child(tr("Extra arguments for the game, passed through as-is (quotes group a word with spaces). Applies the next time the game starts."))
                    .into_any_element(),
            ),
            Some(field.into_any_element()),
            &t,
        )
    }

    /// Settings' Proxy row: the proxy every download and sign-in goes through, kept in
    /// `settings.json` and read back by `proxy.rs` on each request.
    pub(crate) fn proxy_row(&self, n: usize, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let focused = self.proxy_focused;
        let glass = glass_ui::flat();
        let placeholder = tr("For example http://127.0.0.1:7890");
        let field = div()
            .id("proxy")
            .track_focus(&self.proxy_focus)
            .flex()
            .items_center()
            .w(px(300.))
            .h(px(30.))
            .px(px(12.))
            .overflow_hidden()
            .border_2()
            .border_color(if focused { t.accent } else { t.outline })
            .bg(t.well)
            .font_family(theme::MONO)
            .text_size(px(12.))
            .cursor_text()
            .child(if glass {
                line_edit::content_in_width(&self.proxy_input, &t, focused, placeholder)
            } else {
                line_edit::content_with(
                    &self.proxy_input,
                    &t,
                    focused,
                    false,
                    false,
                    placeholder.into(),
                )
            })
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                window.focus(&this.proxy_focus, cx);
                cx.notify();
            }))
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                match line_edit::handle(&mut this.proxy_input, ev, cx) {
                    line_edit::Key::Pass => return,
                    line_edit::Key::Escape => window.blur(cx),
                    line_edit::Key::Edited => this.save_proxy(),
                    _ => {}
                }
                cx.stop_propagation();
                cx.notify();
            }));
        let field = line_edit::mouse(field, cx, |this| &mut this.proxy_input);
        // A half-typed address is no reason to complain; one left behind is.
        let detail = match (
            focused,
            rustxcraft_launcher::proxy::refuse(self.proxy_input.text()),
        ) {
            (false, Some(why)) => div().text_color(t.danger).child(why).into_any_element(),
            _ => div()
                .child(tr(
                    "Downloads, sign-ins and updates go through this proxy (http://host:port, \
                     socks5://host:port). Empty means none: HTTPS_PROXY is used instead when the \
                     launcher was started with one.",
                ))
                .into_any_element(),
        };
        if glass {
            return glass_ui::setting_row_stacked(
                tr("Proxy"),
                Some(detail),
                glass_ui::wide_field(field, focused).into_any_element(),
            );
        }
        index_row(
            n,
            tr("Proxy"),
            Some(detail),
            Some(field.into_any_element()),
            &t,
        )
    }

    /// Keeps the Proxy field in `settings.json`, and tells the parts that build their own agents
    /// (`rustxcraft-port-pack`) which proxy to use.
    pub(crate) fn save_proxy(&mut self) {
        let value = self.proxy_input.text().trim().to_owned();
        self.settings.proxy = (!value.is_empty()).then_some(value);
        self.save_settings();
        rustxcraft_launcher::proxy::announce(self.settings.proxy.clone());
    }

    /// Settings' offline player profiles: switch active username or add a new one.
    pub(crate) fn account_rows(&mut self, cx: &mut Context<Self>) -> (Div, usize) {
        let t = self.theme;
        let mut rows = div().flex().flex_col();
        let active = rustxcraft_launcher::offline_profiles::active_name();
        if !self
            .servers
            .has_focus(crate::servers_page::Field::OfflineUsername)
            && self
                .servers
                .value(crate::servers_page::Field::OfflineUsername)
                .trim()
                .is_empty()
        {
            self.servers
                .text(crate::servers_page::Field::OfflineUsername)
                .set(active.clone());
        }
        let (offline_profiles, active_offline) =
            rustxcraft_launcher::offline_profiles::list_offline()
                .unwrap_or_else(|_| (Vec::new(), None));
        let mut offline_actions = div().flex().flex_wrap().gap(px(4.));
        for (idx, profile) in offline_profiles.iter().enumerate() {
            let is_active = active_offline.as_deref() == Some(profile.name.as_str());
            let name = profile.name.clone();
            let btn = button(
                format!("blocky-offline-{idx}"),
                if is_active {
                    format!("{} ✓", profile.name)
                } else {
                    profile.name.clone()
                },
                if is_active {
                    Kind::Secondary
                } else {
                    Kind::Ghost
                },
                &t,
            )
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                if let Err(e) = rustxcraft_launcher::offline_profiles::select_offline(&name) {
                    this.sign_in_state = Some(SignInState::Done(Err(e)));
                }
                this.accounts = Accounts::load();
                cx.notify();
            }));
            offline_actions = offline_actions.child(btn);
        }
        offline_actions = offline_actions.child(
            button("blocky-save-username", "Save Username", Kind::Primary, &t).on_click(
                cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.apply_offline_username();
                    cx.notify();
                }),
            ),
        );
        rows = rows.child(index_row(
            1,
            tr("Player username"),
            Some(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(tr("Play single-player, LAN, and offline-mode servers with any username (1–16 ASCII chars)."))
                    .child(self.field(crate::servers_page::Field::OfflineUsername, "Player", 200., cx))
                    .into_any_element(),
            ),
            Some(offline_actions.into_any_element()),
            &t,
        ));
        (rows, 1)
    }

    pub(crate) fn sign_in_parts(
        &self,
        _cx: &mut Context<Self>,
    ) -> (String, Div, Option<AnyElement>) {
        (
            tr("Offline Profile").to_owned(),
            div().child(tr("Active profile: no Microsoft account required.")),
            None,
        )
    }
}
