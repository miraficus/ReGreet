// SPDX-FileCopyrightText: 2022 The ReGreet Authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Setup for using the greeter as a Relm4 component

use std::path::PathBuf;
use std::time::Duration;

use gettextrs::gettext;

use relm4::{
    AsyncComponentSender,
    component::{AsyncComponent, AsyncComponentParts},
    gtk::{gdk::Texture, gio::File, glib::GString, prelude::*},
    prelude::*,
};
use tracing::{debug, info, warn};

use crate::config::{BgFit, PowerMenuConfig};

use super::messages::{CommandMsg, InputMsg, PowerAction, UserSessInfo};
use super::model::{Greeter, InputMode, Updates};
use super::templates::Ui;

/// Load GTK settings from the greeter config.
fn setup_settings(model: &Greeter, root: &gtk::ApplicationWindow) {
    let settings = root.settings();
    let config = if let Some(config) = model.config.get_gtk_settings() {
        config
    } else {
        return;
    };

    debug!(
        "Setting dark theme: {}",
        config.application_prefer_dark_theme
    );
    settings.set_gtk_application_prefer_dark_theme(config.application_prefer_dark_theme);

    if let Some(cursor_theme) = &config.cursor_theme_name {
        debug!("Setting cursor theme: {cursor_theme}");
        settings.set_gtk_cursor_theme_name(config.cursor_theme_name.as_deref());
    };

    debug!("Setting cursor blink: {}", config.cursor_blink);
    settings.set_gtk_cursor_blink(config.cursor_blink);

    if let Some(font) = &config.font_name {
        debug!("Setting font: {font}");
        settings.set_gtk_font_name(config.font_name.as_deref());
    };

    if let Some(icon_theme) = &config.icon_theme_name {
        debug!("Setting icon theme: {icon_theme}");
        settings.set_gtk_icon_theme_name(config.icon_theme_name.as_deref());
    };

    if let Some(theme) = &config.theme_name {
        debug!("Setting theme: {theme}");
        settings.set_gtk_theme_name(config.theme_name.as_deref());
    };
}

/// Populate the user and session combo boxes with entries.
fn setup_users_sessions(model: &Greeter, widgets: &GreeterWidgets) {
    // The user that is shown during initial login
    let mut initial_username = None;
    // The session that is shown during initial login, used when there is no last-used session for
    // the chosen user.
    let mut initial_session = None;

    // Populate the usernames combo box.
    for (user, username) in model.sys_util.get_users().iter() {
        debug!("Found user: {user}");
        if initial_username.is_none() {
            initial_username = Some(username.clone());
        }
        widgets.ui.usernames_box.append(Some(username), user);
    }

    // Populate the sessions combo box.
    for session in model.sys_util.get_sessions().keys() {
        debug!("Found session: {session}");
        if initial_session.is_none() {
            initial_session = Some(session.clone());
        }
        widgets.ui.sessions_box.append(Some(session), session);
    }

    // If the last user is known, show their login initially.
    if let Some(last_user) = model.cache.get_last_user().filter(|user| model.sys_util.get_users().values().any(|name| name == &user.to_string())) {
        initial_username = Some(last_user.to_string());
    } else if let Some(user) = &initial_username {
        info!("Using first found user '{user}' as initial user");
    }

    // Set the user shown initially at login.
    if !widgets
        .ui
        .usernames_box
        .set_active_id(initial_username.as_deref())
    {
        if let Some(user) = &initial_username {
            warn!("Couldn't find user '{user}' to set as the initial user");
        }
    }

    // If there's no last-used session for the initial user, then the sessions box won't have
    // anything chosen, and thus remain empty. So detect this case (which should be
    // mutually-exclusive) with setting the initial user as above.
    if let Some(user) = &initial_username {
        if !model.cache.has_last_session(user)
            && initial_session.is_some()
            && !widgets
                .ui
                .sessions_box
                .set_active_id(initial_session.as_deref())
        {
            if let Some(sess) = &initial_session {
                warn!("Couldn't find session '{sess}' to set as the initial session");
            }
        }
    } else if let Some(session) = initial_session {
        widgets.ui.sessions_box.set_active_id(Some(&session));
    }
}

async fn load_image(
    path: &str,
    motion: bool,
) -> Result<Option<Texture>, Box<glycin::ErrorCtx>> {
    let image = glycin::Loader::new(File::for_path(path))
        .load()
        .await
        .map_err(Box::new)?;

    let texture = image.next_frame().await.map_err(Box::new)?.texture();

    if motion && image.next_frame().await.is_ok() {
        // Explicitly enabled animation: fall back to GStreamer.
        Ok(None)
    } else {
        Ok(Some(texture))
    }
}

async fn setup_background(model: &Greeter, widgets: &GreeterWidgets) {
    let Some(bg_path) = model.config.get_background() else {
        return;
    };
    let motion = model.config.background_motion();
    let result = tokio::time::timeout(
        Duration::from_secs(5),
        load_image(bg_path, motion),
    )
    .await;
    match result {
        Ok(Ok(Some(texture))) => {
            widgets.ui.background.set_paintable(Some(&texture));
            return;
        }
        Ok(Ok(None)) => {}
        Ok(Err(err)) => {
            warn!("Could not decode background image: {err:?}");
            // Only explicitly enabled video files may use the media backend.
            let video = PathBuf::from(bg_path)
                .extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| {
                    matches!(
                        ext.to_ascii_lowercase().as_str(),
                        "mp4" | "webm" | "mkv" | "mov" | "ogv" | "avi" | "m4v"
                    )
                });
            if !motion || !video {
                return;
            }
        }
        Err(_) => {
            warn!("Timed out decoding background image; continuing without it");
            return;
        }
    }
    if motion {
        let media = gtk::MediaFile::for_filename(bg_path);
        media.set_loop(true);
        media.play();
        widgets.ui.background.set_paintable(Some(&media));
    }
}

/// Insert text in the active editable, without exposing it through the clipboard,
/// synthesizing system-wide input or sending credentials to any other application.
fn keyboard_input(fields: &[(gtk::Widget, gtk::Editable)], key: Option<&str>) {
    let eligible = |(widget, editable): &&(gtk::Widget, gtk::Editable)| {
        widget.is_visible() && widget.is_sensitive() && editable.is_editable()
    };
    let Some((widget, field)) = fields
        .iter()
        .filter(eligible)
        .find(|(widget, _)| widget.has_focus() || widget.focus_child().is_some())
        .or_else(|| fields.iter().find(eligible))
    else {
        return;
    };

    // GTK may select the entire entry when grabbing focus. Take a snapshot of
    // the real cursor/selection first, and only change focus before editing.
    let mut pos = field.position();
    let selection = field.selection_bounds();
    if !widget.has_focus() && widget.focus_child().is_none() {
        widget.grab_focus();
    }
    if let Some((start, end)) = selection {
        field.delete_text(start.min(end), start.max(end));
        pos = start.min(end);
    } else if key.is_none() && pos > 0 {
        field.delete_text(pos - 1, pos);
        pos -= 1;
    }
    if let Some(key) = key {
        field.insert_text(key, &mut pos);
    }
    // Collapse the selection after editing, otherwise a subsequent key can
    // replace the text just entered. Never grab focus again after this.
    field.select_region(pos, pos);
    field.set_position(pos);
}

/// Keep ASCII punctuation accessible in either layout for arbitrary passwords.
/// Czech uses QWERTZ and adds a dedicated row for accented letters.
fn keyboard_rows(locale: &str) -> &'static [(&'static str, &'static str)] {
    let language = locale.split(['_', '-', '.', '@']).next().unwrap_or("");
    if language.eq_ignore_ascii_case("cs") {
        &[
            ("1234567890-=`", "!@#$%^&*()_+~"),
            ("qwertzuiop[]\\", "QWERTZUIOP{}|"),
            ("asdfghjkl;'", "ASDFGHJKL:\""),
            ("yxcvbnm,./", "YXCVBNM<>?"),
            ("ěščřžýáíéůúďťň", "ĚŠČŘŽÝÁÍÉŮÚĎŤŇ"),
        ]
    } else {
        &[
            ("1234567890-=`", "!@#$%^&*()_+~"),
            ("qwertyuiop[]\\", "QWERTYUIOP{}|"),
            ("asdfghjkl;'", "ASDFGHJKL:\""),
            ("zxcvbnm,./", "ZXCVBNM<>?"),
        ]
    }
}

/// Optional in-process keyboard. It lives inside the login panel, so Cage
/// does not need to manage a second window or expose layer-shell.
fn setup_keyboard(widgets: &GreeterWidgets) {
    let fields = std::rc::Rc::new(vec![
        (
            widgets.ui.secret_entry.clone().upcast::<gtk::Widget>(),
            widgets.ui.secret_entry.clone().upcast::<gtk::Editable>(),
        ),
        (
            widgets.ui.visible_entry.clone().upcast::<gtk::Widget>(),
            widgets.ui.visible_entry.clone().upcast::<gtk::Editable>(),
        ),
        (
            widgets.ui.username_entry.clone().upcast::<gtk::Widget>(),
            widgets.ui.username_entry.clone().upcast::<gtk::Editable>(),
        ),
        (
            widgets.ui.session_entry.clone().upcast::<gtk::Widget>(),
            widgets.ui.session_entry.clone().upcast::<gtk::Editable>(),
        ),
    ]);
    let panel = gtk::Box::new(gtk::Orientation::Vertical, 4);
    panel.add_css_class("virtual-keyboard");
    panel.set_visible(false);
    let mut keys = Vec::new();

    let languages = gtk::glib::language_names();
    let locale = languages.first().map_or("C", |language| language.as_str());
    for &(normal, shifted) in keyboard_rows(locale) {
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 3);
        row.set_homogeneous(true);
        for (lower, upper) in normal.chars().zip(shifted.chars()) {
            let button = gtk::Button::with_label(&lower.to_string());
            button.set_focusable(false);
            button.set_focus_on_click(false);
            button.add_css_class("keyboard-key");
            let fields = fields.clone();
            button.connect_clicked(move |button| {
                if let Some(label) = button.label() {
                    keyboard_input(&fields, Some(label.as_str()));
                }
            });
            row.append(&button);
            keys.push((button, lower.to_string(), upper.to_string()));
        }
        panel.append(&row);
    }

    let actions = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    let shift = gtk::ToggleButton::with_label("Shift");
    shift.set_focusable(false);
    shift.set_focus_on_click(false);
    shift.connect_toggled(move |shift| {
        for (button, lower, upper) in &keys {
            button.set_label(if shift.is_active() { upper } else { lower });
        }
    });
    let space = gtk::Button::with_label(&gettext("Space"));
    space.set_hexpand(true);
    space.set_focusable(false);
    space.set_focus_on_click(false);
    let target = fields.clone();
    space.connect_clicked(move |_| keyboard_input(&target, Some(" ")));
    let backspace = gtk::Button::with_label("⌫");
    backspace.set_focusable(false);
    backspace.set_focus_on_click(false);
    backspace.set_tooltip_text(Some(&gettext("Backspace")));
    backspace.connect_clicked(move |_| keyboard_input(&fields, None));
    actions.append(&shift);
    actions.append(&space);
    actions.append(&backspace);
    panel.append(&actions);
    widgets.ui.login_grid.attach(&panel, 0, 4, 3, 1);

    let toggle = gtk::ToggleButton::with_label(&gettext("Keyboard"));
    toggle.set_valign(gtk::Align::Center);
    toggle.set_focusable(false);
    toggle.set_focus_on_click(false);
    toggle.connect_toggled(move |toggle| panel.set_visible(toggle.is_active()));
    widgets.ui.session_footer.append(&toggle);
}

/// Ask logind which extra power actions are permitted and supported.
async fn available_power_actions(config: &PowerMenuConfig, demo: bool) -> Vec<PowerAction> {
    if !config.extended {
        return Vec::new();
    }
    let candidates: Vec<PowerAction> = [
        (config.suspend, PowerAction::Suspend),
        (config.hibernate, PowerAction::Hibernate),
        (config.hybrid_sleep, PowerAction::HybridSleep),
        (config.firmware_setup, PowerAction::FirmwareSetup),
    ]
    .into_iter()
    .filter_map(|(enabled, action)| enabled.then_some(action))
    .collect();

    if demo || candidates.is_empty() {
        return candidates;
    }

    // Do not block opening the login window if logind is unavailable.
    let probe = tokio::time::timeout(Duration::from_secs(2), async {
        let connection = zbus::Connection::system().await?;
        let proxy = zbus::Proxy::new(
            &connection,
            "org.freedesktop.login1",
            "/org/freedesktop/login1",
            "org.freedesktop.login1.Manager",
        )
        .await?;
        let mut available = Vec::new();
        for action in candidates {
            let capability = action.capability().expect("Extra power action has a capability");
            let result: Result<String, zbus::Error> = proxy.call(capability, &()).await;
            // "challenge" means additional authentication would be needed. The greeter
            // has no assumption that a Polkit agent is running, so do not offer it.
            if matches!(result.as_deref(), Ok("yes")) {
                available.push(action);
            } else {
                debug!("Power action {action:?} unavailable: {result:?}");
            }
        }
        Ok::<_, zbus::Error>(available)
    })
    .await;
    match probe {
        Ok(Ok(available)) => available,
        Ok(Err(err)) => {
            warn!("Could not query logind power capabilities: {err}");
            Vec::new()
        }
        Err(_) => {
            warn!("Timed out querying logind power capabilities");
            Vec::new()
        }
    }
}

/// Show a small confirmation popover in the same Wayland window.
fn connect_power_button(
    button: &gtk::Button,
    action: PowerAction,
    confirm: bool,
    sender: AsyncComponentSender<Greeter>,
) {
    button.connect_clicked(move |button| {
        if !confirm {
            sender.input(InputMsg::PowerAction(action));
            return;
        }

        let popover = gtk::Popover::new();
        popover.set_position(gtk::PositionType::Top);
        popover.set_autohide(true);
        popover.add_css_class("power-confirmation");

        let content = gtk::Box::new(gtk::Orientation::Vertical, 10);
        content.set_margin_top(12);
        content.set_margin_bottom(12);
        content.set_margin_start(12);
        content.set_margin_end(12);
        let prompt = gtk::Label::new(Some(&gettext("Confirm power action")));
        content.append(&prompt);

        let actions = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        let cancel = gtk::Button::with_label(&gettext("Cancel"));
        let proceed = gtk::Button::with_label(&action.label());
        actions.append(&cancel);
        actions.append(&proceed);
        content.append(&actions);
        popover.set_child(Some(&content));
        popover.set_parent(button);

        // Weak references avoid retaining the popup after it is dismissed.
        let weak = popover.downgrade();
        cancel.connect_clicked(move |_| {
            if let Some(popover) = weak.upgrade() {
                popover.popdown();
            }
        });
        let weak = popover.downgrade();
        let sender = sender.clone();
        proceed.connect_clicked(move |proceed| {
            if let Some(popover) = weak.upgrade() {
                // Prevent a repeated action while the popover is closing.
                proceed.set_sensitive(false);
                popover.popdown();
                sender.input(InputMsg::PowerAction(action));
            }
        });
        popover.connect_closed(|popover| popover.unparent());
        popover.popup();
        cancel.grab_focus();
    });
}

/// The info required to initialize the greeter
pub struct GreeterInit {
    pub config_path: PathBuf,
    pub css_path: PathBuf,
    pub demo: bool,
}

#[relm4::component(pub, async)]
impl AsyncComponent for Greeter {
    type Input = InputMsg;
    type Output = ();
    type Init = GreeterInit;
    type CommandOutput = CommandMsg;

    view! {
        // The `view!` macro needs a proper widget, not a template, as the root.
        #[name = "window"]
        gtk::ApplicationWindow {
            // Name the UI widget, otherwise the inner children cannot be accessed by name.
            #[name = "ui"]
            #[template]
            Ui {
                #[template_child]
                background,

                #[template_child]
                clock_frame {
                    model.clock.widget(),
                },

                #[template_child]
                message_label {
                    set_label: model.config.get_default_message(),
                },
                #[template_child]
                session_label {
                    #[track(model.updates.changed(Updates::input_mode()))]
                    set_visible: model.config.desktop_layout() || !model.updates.is_input(),
                },
                #[template_child]
                usernames_box {
                    #[track(
                        model.updates.changed(Updates::manual_user_mode())
                        || model.updates.changed(Updates::input_mode())
                        || model.updates.changed(Updates::auth_active())
                    )]
                    set_sensitive: !model.updates.manual_user_mode && !model.updates.is_input()
                        && (!model.config.desktop_layout() || !model.updates.auth_active),
                    #[track(model.updates.changed(Updates::manual_user_mode()))]
                    set_visible: !model.updates.manual_user_mode,
                    connect_changed[
                        sender,
                        username_entry = ui.username_entry.clone(),
                        sessions_box = ui.sessions_box.clone(),
                        session_entry = ui.session_entry.clone(),
                    ] => move |this| sender.input(
                        Self::Input::UserChanged(
                            UserSessInfo::extract(this, &username_entry, &sessions_box, &session_entry)
                        )
                    ),
                },
                #[template_child]
                username_entry {
                    #[track(
                        model.updates.changed(Updates::manual_user_mode())
                        || model.updates.changed(Updates::input_mode())
                        || model.updates.changed(Updates::auth_active())
                    )]
                    set_sensitive: model.updates.manual_user_mode && !model.updates.is_input()
                        && (!model.config.desktop_layout() || !model.updates.auth_active),
                    #[track(model.updates.changed(Updates::manual_user_mode()))]
                    set_visible: model.updates.manual_user_mode,
                },
                #[template_child]
                sessions_box {
                    #[track(
                        model.updates.changed(Updates::manual_sess_mode())
                        || model.updates.changed(Updates::input_mode())
                    )]
                    set_visible: !model.updates.manual_sess_mode && (model.config.desktop_layout() || !model.updates.is_input()),
                    #[track(model.updates.changed(Updates::auth_active()) || model.updates.changed(Updates::input_mode()))]
                    set_sensitive: !model.config.desktop_layout() || !model.updates.auth_active || model.updates.is_input(),
                    #[track(model.updates.changed(Updates::active_session_id()))]
                    set_active_id: model.updates.active_session_id.as_deref(),
                },
                #[template_child]
                session_entry {
                    #[track(
                        model.updates.changed(Updates::manual_sess_mode())
                        || model.updates.changed(Updates::input_mode())
                    )]
                    set_visible: model.updates.manual_sess_mode && (model.config.desktop_layout() || !model.updates.is_input()),
                    #[track(model.updates.changed(Updates::auth_active()))]
                    set_sensitive: !model.config.desktop_layout() || !model.updates.auth_active,
                },
                #[template_child]
                input_label {
                    #[track(model.updates.changed(Updates::input_mode()))]
                    set_visible: model.updates.is_input(),
                    #[track(model.updates.changed(Updates::input_prompt()))]
                    set_label: &model.updates.input_prompt,
                },
                #[template_child]
                secret_entry {
                    #[track(model.updates.changed(Updates::input_mode()))]
                    set_visible: model.updates.input_mode == InputMode::Secret,
                    #[track(
                        model.updates.changed(Updates::input_mode())
                        && model.updates.input_mode == InputMode::Secret
                    )]
                    grab_focus: (),
                    #[track(model.updates.changed(Updates::input()))]
                    set_text: &model.updates.input,
                    connect_activate[
                        sender,
                        usernames_box = ui.usernames_box.clone(),
                        username_entry = ui.username_entry.clone(),
                        sessions_box = ui.sessions_box.clone(),
                        session_entry = ui.session_entry.clone(),
                    ] => move |this| {
                        sender.input(Self::Input::Login {
                            input: this.text().to_string(),
                            info: UserSessInfo::extract(
                                &usernames_box, &username_entry, &sessions_box, &session_entry
                            ),
                        })
                    }
                },
                #[template_child]
                visible_entry {
                    #[track(model.updates.changed(Updates::input_mode()))]
                    set_visible: model.updates.input_mode == InputMode::Visible,
                    #[track(
                        model.updates.changed(Updates::input_mode())
                        && model.updates.input_mode == InputMode::Visible
                    )]
                    grab_focus: (),
                    #[track(model.updates.changed(Updates::input()))]
                    set_text: &model.updates.input,
                    connect_activate[
                        sender,
                        usernames_box = ui.usernames_box.clone(),
                        username_entry = ui.username_entry.clone(),
                        sessions_box = ui.sessions_box.clone(),
                        session_entry = ui.session_entry.clone(),
                    ] => move |this| {
                        sender.input(Self::Input::Login {
                            input: this.text().to_string(),
                            info: UserSessInfo::extract(
                                &usernames_box, &username_entry, &sessions_box, &session_entry
                            ),
                        })
                    }
                },
                #[template_child]
                user_toggle {
                    #[track(model.updates.changed(Updates::input_mode()) || model.updates.changed(Updates::auth_active()))]
                    set_sensitive: !model.updates.is_input() && (!model.config.desktop_layout() || !model.updates.auth_active),
                    connect_clicked => Self::Input::ToggleManualUser,
                },
                #[template_child]
                sess_toggle {
                    #[track(model.updates.changed(Updates::input_mode()))]
                    set_visible: model.config.desktop_layout() || !model.updates.is_input(),
                    #[track(model.updates.changed(Updates::auth_active()))]
                    set_sensitive: !model.config.desktop_layout() || !model.updates.auth_active,
                    connect_clicked => Self::Input::ToggleManualSess,
                },
                #[template_child]
                cancel_button {
                    #[track(model.updates.changed(Updates::input_mode()))]
                    set_visible: model.updates.is_input(),
                    connect_clicked => Self::Input::Cancel,
                },
                #[template_child]
                login_button {
                    #[track(model.updates.changed(Updates::auth_active()) || model.updates.changed(Updates::input_mode()))]
                    set_sensitive: !model.config.desktop_layout() || !model.updates.auth_active || model.updates.is_input(),
                    #[track(
                        model.updates.changed(Updates::input_mode())
                        && !model.updates.is_input()
                    )]
                    grab_focus: (),
                    connect_clicked[
                        sender,
                        secret_entry = ui.secret_entry.clone(),
                        visible_entry = ui.visible_entry.clone(),
                        usernames_box = ui.usernames_box.clone(),
                        username_entry = ui.username_entry.clone(),
                        sessions_box = ui.sessions_box.clone(),
                        session_entry = ui.session_entry.clone(),
                    ] => move |_| {
                        sender.input(Self::Input::Login {
                            input: if secret_entry.is_visible() {
                                // This should correspond to `InputMode::Secret`.
                                secret_entry.text().to_string()
                            } else if EntryExt::is_visible(&visible_entry) {
                                // This should correspond to `InputMode::Visible`.
                                visible_entry.text().to_string()
                            } else {
                                // This should correspond to `InputMode::None`.
                                String::new()
                            },
                            info: UserSessInfo::extract(
                                &usernames_box, &username_entry, &sessions_box, &session_entry
                            ),
                        })
                    }
                },
                #[template_child]
                notif_info {
                    #[track(model.updates.changed(Updates::notif_msg()))]
                    set_revealed: model.updates.notif_msg.is_some(),
                    #[track(model.updates.changed(Updates::notif_type()))]
                    set_message_type: model.updates.notif_type,
                },
                #[template_child]
                notif_label {
                    #[track(model.updates.changed(Updates::notif_msg()))]
                    set_label: model.updates.notif_msg.as_ref().unwrap_or(&"".to_string()),
                },
                #[template_child]
                reboot_button,
                #[template_child]
                poweroff_button,
            }
        }
    }

    fn post_view() {
        if model.updates.changed(Updates::monitor()) {
            if let Some(monitor) = &model.updates.monitor {
                widgets.window.fullscreen_on_monitor(monitor);
                // For some reason, the GTK settings are reset when changing monitors, so re-apply them.
                setup_settings(self, &widgets.window);
            }
        }
    }

    /// Initialize the greeter.
    async fn init(
        input: Self::Init,
        root: Self::Root,
        sender: AsyncComponentSender<Self>,
    ) -> AsyncComponentParts<Self> {
        let mut model = Self::new(&input.config_path, input.demo).await;
        let widgets = view_output!();

        let clock_pos = &model.config.widget.clock;

        widgets.ui.clock_frame.set_halign(clock_pos.halign);
        widgets.ui.clock_frame.set_valign(clock_pos.valign);

        // Make the notification bar permanently visible, since it was made invisible during init.
        // The actual visuals are controlled by `InfoBar::set_revealed`.
        widgets.ui.notif_info.set_visible(true);

        // cfg directives don't work inside Relm4 view! macro.
        widgets
            .ui
            .background
            .set_content_fit(match model.config.get_background_fit() {
                BgFit::Fill => gtk::ContentFit::Fill,
                BgFit::Contain => gtk::ContentFit::Contain,
                BgFit::Cover => gtk::ContentFit::Cover,
                BgFit::ScaleDown => gtk::ContentFit::ScaleDown,
            });

        // Cancel any previous session, just in case someone started one.
        if let Err(err) = model.greetd_client.lock().await.cancel_session().await {
            warn!("Couldn't cancel greetd session: {err}");
        };

        model.choose_monitor(widgets.ui.display().name().as_str(), &sender);
        if let Some(monitor) = &model.updates.monitor {
            // The window needs to be manually fullscreened, since the monitor is `None` at widget
            // init.
            root.fullscreen_on_monitor(monitor);
        } else {
            // Couldn't choose a monitor, so let the compositor choose it for us.
            root.fullscreen();
        }

        // For some reason, the GTK settings are reset when changing monitors, so apply them after
        // full-screening.
        setup_settings(&model, &root);
        if model.config.desktop_layout() {
            // Reparent the existing selector widgets so both layouts share exactly
            // the same session discovery and selection logic.
            widgets.ui.login_grid.remove(&widgets.ui.session_label);
            widgets.ui.login_grid.remove(&widgets.ui.sessions_box);
            widgets.ui.login_grid.remove(&widgets.ui.session_entry);
            widgets.ui.login_grid.remove(&widgets.ui.sess_toggle);
            widgets.ui.session_footer.append(&widgets.ui.session_label);
            widgets.ui.session_footer.append(&widgets.ui.sessions_box);
            widgets.ui.session_footer.append(&widgets.ui.session_entry);
            widgets.ui.session_footer.append(&widgets.ui.sess_toggle);
            widgets.ui.session_label.set_width_request(-1);
            widgets.ui.session_label.set_height_request(-1);
            widgets.ui.sessions_box.set_width_request(180);

            // Put the existing power actions in the same full-width bar.
            widgets.ui.bottom_widgets.remove(&widgets.ui.power_actions);
            widgets.ui.desktop_bar.append(&widgets.ui.power_actions);
            widgets.ui.power_actions.set_halign(gtk::Align::End);
            widgets.ui.power_actions.set_valign(gtk::Align::Center);
            widgets.ui.power_actions.set_margin_end(16);
            widgets.ui.power_actions.set_homogeneous(false);
            widgets.ui.power_actions.set_spacing(8);
            widgets.ui.reboot_button.remove_css_class("destructive-action");
            widgets.ui.poweroff_button.remove_css_class("destructive-action");
            widgets.ui.reboot_button.add_css_class("power-action");
            widgets.ui.poweroff_button.add_css_class("power-action");

            // Extra buttons appear before the unchanged restart/shutdown controls.
            // Each one is offered only when logind reports availability.
            for action in available_power_actions(&model.config.widget.power, model.demo)
                .await
                .into_iter()
                .rev()
            {
                let button = gtk::Button::with_label(&action.label());
                button.add_css_class("power-action");
                connect_power_button(
                    &button,
                    action,
                    model.config.widget.power.confirm,
                    sender.clone(),
                );
                widgets.ui.power_actions.prepend(&button);
            }

            // Keep notifications above the desktop bar, rather than behind it.
            widgets.ui.bottom_widgets.set_margin_bottom(76);
            widgets.ui.clock_frame.remove_css_class("background");
            widgets.ui.clock_frame.add_css_class("desktop-clock");
            widgets.ui.clock_frame.set_margin_top(64);
            widgets.ui.login_panel.remove_css_class("background");
            if model.config.widget.keyboard {
                setup_keyboard(&widgets);
            }
            widgets.ui.desktop_bar.set_visible(true);
        }
        let confirm_power = model.config.desktop_layout() && model.config.widget.power.confirm;
        connect_power_button(
            &widgets.ui.reboot_button,
            PowerAction::Reboot,
            confirm_power,
            sender.clone(),
        );
        connect_power_button(
            &widgets.ui.poweroff_button,
            PowerAction::PowerOff,
            confirm_power,
            sender.clone(),
        );
        setup_users_sessions(&model, &widgets);
        setup_background(&model, &widgets).await;

        if input.css_path.exists() {
            debug!("Loading custom CSS from file: {}", input.css_path.display());
            let provider = gtk::CssProvider::new();
            provider.load_from_path(input.css_path);
            gtk::style_context_add_provider_for_display(
                &widgets.ui.display(),
                &provider,
                gtk::STYLE_PROVIDER_PRIORITY_USER,
            );
        };

        // Set the default behaviour of pressing the Return key to act like the login button.
        root.set_default_widget(Some(&widgets.ui.login_button));

        if model.config.desktop_layout() {
            let mut info = UserSessInfo::extract(
                &widgets.ui.usernames_box,
                &widgets.ui.username_entry,
                &widgets.ui.sessions_box,
                &widgets.ui.session_entry,
            );
            if let Some(user) = info.user_id.as_ref() {
                let cached = model.cache.get_last_session(user.as_str()).filter(|session| model.sys_util.get_sessions().contains_key(*session));
                if let Some(session) = cached {
                    info.sess_id = Some(session.into());
                } else if info.sess_id.is_none() {
                    info.sess_id = model.sys_util.get_sessions().keys().min().map(|session| GString::from(session.as_str()));
                }
                widgets.ui.sessions_box.set_active_id(info.sess_id.as_ref().map(|session| session.as_str()));
                // The user-change event queued by setup_users_sessions runs first.
                sender.input(Self::Input::AutoPrompt(info));
            }
        } else if let Some(user) = model.cache.get_last_user().filter(|_| !model.updates.manual_user_mode) {
            if model.config.skip_selection() && model.cache.has_last_session(user) {
                debug!("Skipping user & session selection and using those from the cache");
                // Queue up a login event after the Self::Input::UserChanged that will be fired by
                // setup_users_sessions (as sender.input queues). This way we avoid any race
                // conditions. Use cached values directly instead of extracting from widgets.
                let user = user.to_string();
                let last_session = model.cache.get_last_session(&user).unwrap().to_string();
                sender.input(Self::Input::Login {
                    input: String::new(),
                    info: UserSessInfo {
                        user_id: Some(user.into()),
                        user_text: GString::new(),
                        sess_id: Some(last_session.into()),
                        sess_text: GString::new(),
                    },
                });
            }
        }

        // Set window visible after all the setup is done.
        root.set_visible(true);
        // Restore the intended initial focus.
        widgets.ui.login_button.grab_focus();

        AsyncComponentParts { model, widgets }
    }

    async fn update(
        &mut self,
        msg: Self::Input,
        sender: AsyncComponentSender<Self>,
        _root: &Self::Root,
    ) {
        debug!("Got input message: {msg:?}");

        // Reset the tracker for update changes.
        self.updates.reset();

        match msg {
            Self::Input::Login { input, mut info } => {
                if self.config.desktop_layout() && self.updates.auth_active {
                    if !self.updates.is_input() {
                        return;
                    }
                    // Only the desktop selection can change during an auth exchange.
                    // Keep the user for whom PAM was actually initiated.
                    if let Some(original) = &self.sess_info {
                        info.user_id = original.user_id.clone();
                        info.user_text = original.user_text.clone();
                    }
                }
                self.automatic_prompt = false;
                self.sess_info = Some(info);
                self.login_click_handler(&sender, input).await
            }
            Self::Input::AutoPrompt(info) => {
                if !self.updates.auth_active {
                    self.sess_info = Some(info);
                    self.request_initial_prompt(&sender).await;
                }
            }
            Self::Input::Cancel => self.cancel_click_handler().await,
            Self::Input::UserChanged(info) => {
                if self.config.desktop_layout() && self.updates.auth_active {
                    return;
                }
                self.sess_info = Some(info);
                self.user_change_handler();
            }
            Self::Input::ToggleManualUser => {
                if !self.config.desktop_layout() || !self.updates.auth_active {
                    self.updates.set_manual_user_mode(!self.updates.manual_user_mode);
                }
            }
            Self::Input::ToggleManualSess => {
                if !self.config.desktop_layout() || !self.updates.auth_active {
                    self.updates.set_manual_sess_mode(!self.updates.manual_sess_mode);
                }
            }
            Self::Input::PowerAction(action) => self.power_action_handler(&sender, action),
        }
    }

    /// Perform the requested changes when a background task sends a message.
    async fn update_cmd(
        &mut self,
        msg: Self::CommandOutput,
        sender: AsyncComponentSender<Self>,
        _root: &Self::Root,
    ) {
        debug!("Got command message: {msg:?}");

        // Reset the tracker for update changes.
        self.updates.reset();

        match msg {
            Self::CommandOutput::ClearNotif(version) => {
                if self.updates.notif_ver == version {
                    self.updates.set_notif_msg(None);
                }
            }
            Self::CommandOutput::PowerCommandFinished(result) => {
                if let Err(error) = result {
                    self.power_command_failed(&sender, &error);
                }
            }
            Self::CommandOutput::HandleGreetdResponse(response) => {
                self.handle_greetd_response(&sender, response).await
            }
            Self::CommandOutput::MonitorRemoved(display_name) => {
                self.choose_monitor(display_name.as_str(), &sender)
            }
        };
    }
}


#[cfg(test)]
mod keyboard_tests {
    use super::*;

    #[test]
    fn layout_follows_locale() {
        for locale in ["cs", "cs_CZ.UTF-8", "cs-CZ"] {
            let rows = keyboard_rows(locale);
            assert_eq!(rows.len(), 5);
            assert!(rows[1].0.starts_with("qwertz"));
            assert!(rows[3].0.starts_with('y'));
            assert!(rows[4].0.contains('ě'));
        }
        for locale in ["en_US.UTF-8", "en_GB", "C"] {
            let rows = keyboard_rows(locale);
            assert_eq!(rows.len(), 4);
            assert!(rows[1].0.starts_with("qwerty"));
            assert!(rows[3].0.starts_with('z'));
            assert!(rows.iter().all(|(normal, _)| normal.is_ascii()));
        }
        for locale in ["cs", "en"] {
            for (normal, shifted) in keyboard_rows(locale) {
                assert_eq!(normal.chars().count(), shifted.chars().count());
            }
        }
    }

    #[test]
    fn keyboard_password_keeps_cursor_and_selection() {
        gtk::init().expect("GTK keyboard tests require a display (use xvfb-run)");
        let window = gtk::Window::new();
        let entry = gtk::PasswordEntry::new();
        window.set_child(Some(&entry));
        window.present();
        entry.grab_focus();

        let fields = [(
            entry.clone().upcast::<gtk::Widget>(),
            entry.clone().upcast::<gtk::Editable>(),
        )];
        for key in ["p", "a", "s", "s"] {
            keyboard_input(&fields, Some(key));
            assert!(entry.selection_bounds().is_none());
        }
        assert_eq!(entry.text().as_str(), "pass");
        assert_eq!(entry.position(), 4);

        keyboard_input(&fields, None);
        assert_eq!(entry.text().as_str(), "pas");
        entry.set_position(1);
        keyboard_input(&fields, Some("ě"));
        assert_eq!(entry.text().as_str(), "pěas");
        entry.select_region(1, 3);
        keyboard_input(&fields, Some("a"));
        assert_eq!(entry.text().as_str(), "pas");
        window.close();
    }
}
