// SPDX-FileCopyrightText: 2022 The ReGreet Authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Message definitions for communication between the view and the model

use educe::Educe;
use gettextrs::gettext;
use greetd_ipc::Response;
use relm4::gtk::{ComboBoxText, Entry, glib::GString, prelude::*};

#[derive(Debug)]
/// Info about the current user and chosen session
pub struct UserSessInfo {
    /// The ID for the currently chosen user
    pub(super) user_id: Option<GString>,
    /// The entry text for the currently chosen user
    pub(super) user_text: GString,
    /// The ID for the currently chosen session
    pub(super) sess_id: Option<GString>,
    /// The entry text for the currently chosen session
    pub(super) sess_text: GString,
}

impl UserSessInfo {
    /// Extract session and user info from the relevant widgets.
    pub(super) fn extract(
        usernames_box: &ComboBoxText,
        username_entry: &Entry,
        sessions_box: &ComboBoxText,
        session_entry: &Entry,
    ) -> Self {
        Self {
            user_id: usernames_box.active_id(),
            user_text: username_entry.text(),
            sess_id: sessions_box.active_id(),
            sess_text: session_entry.text(),
        }
    }
}

/// The messages sent by the view to the model
#[derive(Educe)]
#[educe(Debug)]
pub enum InputMsg {
    /// Login request
    Login {
        #[educe(Debug(ignore))]
        input: String,
        info: UserSessInfo,
    },
    /// Request the initial PAM prompt without a user clicking Login.
    AutoPrompt(UserSessInfo),
    /// Cancel the login request
    Cancel,
    /// The current user was changed in the GUI.
    UserChanged(UserSessInfo),
    /// Toggle manual entry of user.
    ToggleManualUser,
    /// Toggle manual entry of session.
    ToggleManualSess,
    PowerAction(PowerAction),
}

/// Supported power actions; commands are never taken from editable UI text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PowerAction {
    Suspend,
    Hibernate,
    HybridSleep,
    FirmwareSetup,
    Reboot,
    PowerOff,
}

impl PowerAction {
    pub(super) fn label(self) -> String {
        match self {
            Self::Suspend => gettext("Suspend"),
            Self::Hibernate => gettext("Hibernate"),
            Self::HybridSleep => gettext("Hybrid Sleep"),
            Self::FirmwareSetup => gettext("Firmware Setup"),
            Self::Reboot => gettext("Reboot"),
            Self::PowerOff => gettext("Power Off"),
        }
    }

    pub(super) fn capability(self) -> Option<&'static str> {
        match self {
            Self::Suspend => Some("CanSuspend"),
            Self::Hibernate => Some("CanHibernate"),
            Self::HybridSleep => Some("CanHybridSleep"),
            Self::FirmwareSetup => Some("CanRebootToFirmwareSetup"),
            Self::Reboot | Self::PowerOff => None,
        }
    }

    pub(super) fn systemctl_args(self) -> &'static [&'static str] {
        match self {
            Self::Suspend => &["suspend"],
            Self::Hibernate => &["hibernate"],
            Self::HybridSleep => &["hybrid-sleep"],
            Self::FirmwareSetup => &["reboot", "--firmware-setup"],
            Self::Reboot => &["reboot"],
            Self::PowerOff => &["poweroff"],
        }
    }
}

#[derive(Debug)]
/// The messages sent to the sender to run tasks in the background
pub enum CommandMsg {
    /// Clear the notification
    ClearNotif(u32),
    /// Completion of an asynchronous system command.
    PowerCommandFinished(Result<(), String>),
    /// Handle a response received from greetd
    HandleGreetdResponse(Response),
    /// Notify the greeter that a monitor was removed.
    // The Gstring is the name of the display.
    MonitorRemoved(GString),
}
