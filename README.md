<!--
SPDX-FileCopyrightText: 2021 Maximilian Moser <maximilian.moser@tuwien.ac.at>
SPDX-FileCopyrightText: 2022 The ReGreet Authors

SPDX-License-Identifier: GPL-3.0-or-later AND MIT
-->

# ReGreet — Qt6 experimental branch

> **Demo-only preview:** the Qt frontend is in [qt6/](qt6/README.md). Never configure greetd to use this prototype. The main branch contains the working GTK version; screenshots and most instructions below describe GTK, not the experimental preview. See the [Qt6 Fedora 45 workflow](https://github.com/miraficus/ReGreet/actions/workflows/qt6-rpm.yml) for the separate demo RPM.

A clean and customizable GTK-based
[greetd](https://git.sr.ht/~kennylevinsen/greetd) greeter written in Rust using
[Relm4](https://relm4.org/). This is meant to be run under a Wayland compositor
(like [Sway](https://github.com/swaywm/sway)).

It is based on
[Max Moser's LightDM Elephant greeter](https://github.com/max-moser/lightdm-elephant-greeter),
which is based on
[Matt ~~Shultz's~~ Fischer's example LightDM greeter](https://web.archive.org/web/20210923235052/https://www.mattfischer.com/blog/archives/5).


This is the **Miraficus fork**, focused on a Plasma-friendly desktop layout, Czech localization, an integrated on-screen keyboard, configurable power actions and a separately installable Fedora RPM. The original GTK layout remains available. For experimental Qt 6 / QML development, see the [qt6 branch](https://github.com/miraficus/ReGreet/tree/qt6).

## Screenshots

The Monochrome example uses a dark neutral palette inspired by Breeze Monochrome, JetBrains Mono and a custom wallpaper. Screenshots supplied by Miraficus from the GTK fork's demo mode; the wallpaper is not bundled with the package.

| English | Czech |
| --- | --- |
| ![English login](screenshots/monochrome-en.webp) | ![Czech login](screenshots/monochrome-cs.webp) |
| ![English QWERTY keyboard](screenshots/monochrome-en-keyboard.webp) | ![Czech QWERTZ keyboard](screenshots/monochrome-cs-keyboard.webp) |

The date language is independently configurable; these screenshots use the Czech clock locale.

## Features

### Miraficus fork

- Optional desktop layout: automatically requests the selected user's PAM prompt, with the session selector separate from the login form.
- Full-width bottom bar with session selection, optional on-screen keyboard, and power actions.
- Czech localization alongside existing translations, with locale-aware clock and keyboard (Czech QWERTZ with accented letters, English QWERTY).
- Built-in virtual keyboard with Shift, punctuation, cursor insertion, selection and backspace; no external keyboard process required.
- Configurable suspend, hibernate, hybrid sleep (off by default), firmware setup, reboot and shutdown, with confirmation and logind capability checks for extra actions.
- Monochrome TOML and CSS example, JetBrains Mono, customizable greeting and unframed clock.
- Static wallpaper by default, with Glycin support for JPEG XL and SVG when their loaders are installed; optional motion, decode timeout and graceful fallback when a wallpaper fails.
- Graceful handling of invalid session files and manual username entry if AccountsService is unavailable.
- Fedora 45 side-by-side RPM and safe demo mode that never executes power actions.

### Upstream features

- Shows a dropdown list of existing users and X11/Wayland sessions
- Allows manual entry of username and session command
- Remembers the last authenticated user
- Automatically selects the last used session per user
- Can also skip selecting the user/session and choose the last user and their
  last used session.
- Allows setting environment variables for created sessions
- Supports customizing:
  - Background image
  - Clock
  - GTK theme
  - Dark mode
  - Icon theme
  - Cursor theme
  - Cursor blink on/off
  - Font
- Allows changing reboot & poweroff commands for different init systems
- Supports custom CSS files for further customizations
- Respects `XDG_DATA_DIRS` environment variable
- Respects fields `Hidden` and `NoDisplay` in session files
- Picks up the first found session with the same name and in the same type
  (X11/Wayland). This allows for overriding system-provided session files.
- Demo mode to run ReGreet without greetd for easier development.

## Requirements

- Rust 1.85.0+ (for compilation only)
- greetd
- GTK 4.16+
- D-Bus
- AccountsService
- Glycin (for background images; supported formats depend on installed plugins)
- GStreamer (optional, for background animated images & video; supported formats depend on
  installed plugins)
- A Wayland compositor (such as [Cage](https://www.hjdskes.nl/projects/cage/) or
  [Sway](https://swaywm.org/) or [Hyprland](https://hyprland.org/))
- gettext (for translations)

**Note**: Please make sure you have all requirements installed, as having a
greetd greeter constantly failing isn't as much fun as it sounds.

## Installation

### Fedora 45 (Miraficus fork)

Download the `regreet-miraficus` RPM artifact from the [Fedora RPM workflow](https://github.com/miraficus/ReGreet/actions). Extract the artifact and install:

```sh
sudo dnf install ./regreet-miraficus-*.rpm
LANG=cs_CZ.UTF-8 regreet-miraficus --demo \\
  --config /usr/share/regreet-miraficus/examples/monochrome.toml \\
  --style /usr/share/regreet-miraficus/examples/monochrome.css
````

Demo credentials: OTP `0248`, password `pass`. The package does not replace the original greeter or restart greetd. See the fork configuration section below before enabling it in greetd.

The Arch Linux and NixOS packages described below refer to upstream ReGreet, not this fork.

### Arch Linux

ReGreet is available as
[greetd-regreet](https://archlinux.org/packages/extra/x86_64/greetd-regreet) in
the official Arch Linux repositories, and as
[greetd-regreet-git](https://aur.archlinux.org/packages/greetd-regreet-git) in
the AUR. Note that I only maintain the AUR package, and the package in the Arch
repos is maintained by someone else.

Install the AUR package either by cloning the AUR repository and running
`makepkg`, or by using your favourite AUR helper:

```sh
paru -S greetd-regreet-git
```

Install the package in the Arch repos as follows:

```sh
pacman -S greetd-regreet
```

### Unofficial Packages

#### NixOS

For a minimal config, add `programs.regreet.enable = true;` in your NixOS
configuration file. For users who want to configure more, they can see all the
options of the module by searching for `regreet` on
[NixOS Search](https://search.nixos.org/options?query=regreet).

### Manual

First, the greeter must be compiled using Cargo:

```sh
cargo build --release
```

The compilation process also configures the greeter to look for or use certain
directories. These can be changed by setting the values of certain environment
variables. These are:

| Environment Variable | Default                                            | Use                                                                                                                                                                                                                                            |
| -------------------- | -------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| GREETD_CONFIG_DIR    | `/etc/greetd`                                      | The configuration directory used by greetd                                                                                                                                                                                                     |
| STATE_DIR            | `/var/lib/regreet`                                 | The directory used to store the ReGreet state/cache                                                                                                                                                                                            |
| LOG_DIR              | `/var/log/regreet`                                 | The directory used to store logs                                                                                                                                                                                                               |
| LOCALE_DIR           | `/usr/share/locale`                                | The directory from where translations will be loaded                                                                                                                                                                                           |
| TARGET_LOCALE_DIR    | `$OUT_DIR/locale`                                  | The directory where generated translations will be saved during build time (the default uses [Cargo's `OUT_DIR`](https://doc.rust-lang.org/cargo/reference/environment-variables.html#environment-variables-cargo-sets-for-build-scripts))     |
| SESSION_DIRS         | `/usr/share/xsessions:/usr/share/wayland-sessions` | A colon (:) separated list of directories where the greeter looks for session files                                                                                                                                                            |
| X11_CMD_PREFIX       | `startx /usr/bin/env`                              | The default command prefix for X11 sessions to launch the X server (see [this explanation on Reddit](https://web.archive.org/web/20240803120131/https://old.reddit.com/r/linux/comments/1c8zdcw/using_x11_window_managers_with_greetd_login/)) |
| REBOOT_CMD           | `reboot`                                           | The default command used to reboot the system                                                                                                                                                                                                  |
| POWEROFF_CMD         | `poweroff`                                         | The default command used to shut down the system                                                                                                                                                                                               |

The greeter can be installed by copying the file `target/release/regreet` to
`/usr/bin` (or similar directories like `/bin`).

Optionally, to set up the log and state directories using systemd-tmpfiles, do
either of the following:

- Copy the configuration given in
  [systemd-tmpfiles.conf](./systemd-tmpfiles.conf) to
  `/etc/tmpfiles.d/regreet.conf` or `/usr/lib/tmpfiles.d/regreet.conf`.
- Run the `systemd-tmpfiles` CLI:
  ```sh
  systemd-tmpfiles --create "$PWD/systemd-tmpfiles.conf"
  ```

## Usage

### Set as Default Session

Edit the greetd config file (`/etc/greetd/config.toml`) to set ReGreet with a
Wayland compositor as the default session, and then restart greetd to use the
new config. Below you will find some examples of different Wayland compositors.

#### Cage

Set the greetd config file to:

```toml
[default_session]
command = "dbus-run-session cage -s -mlast -d -- regreet"
user = "greeter"
```

The `-s` argument enables VT switching in cage (0.1.2 and newer only), which is
highly recommended to prevent locking yourself out. The `-mlast` argument tells
Cage to use the last-connected monitor only, which is useful since ReGreet is a
single-monitor application. The `-d` argument tells Cage to avoid using
client-side decorations for ReGreet's application window. The `dbus-run-session`
command as a prefix is optional, but multiple users report that it helps solve
[startup delays](#startup-delays).

#### Sway

Create a Sway config file (in a path such as `/etc/greetd/sway-config`) as
follows:

```
exec "regreet; swaymsg exit"
include /etc/sway/config.d/*
```

Then, set Sway to use this config (whose path is shown here as
`/path/to/custom/sway/config`) as the default greetd session:

```toml
[default_session]
command = "dbus-run-session sway --config /path/to/custom/sway/config"
user = "greeter"
```

#### Hyprland

Create a Hyprland config file (in a path such as `/etc/greetd/hyprland.lua`) as
follows:

```lua
hl.on("hyprland.start", function()
	hl.exec_cmd("regreet; hyprctl dispatch 'hl.dsp.exit()'")
end)
hl.config({
	misc = {
		disable_hyprland_logo = true,
		disable_splash_rendering = true,
        disable_hyprland_guiutils_check = true,
	},
})
```

If your Hyprland version doesn't support Lua configs, create instead a legacy
Hyprlang config file (in a path such as `/etc/greetd/hyprland.conf`) as follows:

```
exec-once = regreet; hyprctl dispatch exit
misc {
    disable_hyprland_logo = true
    disable_splash_rendering = true
    disable_hyprland_guiutils_check = true
}
```

Then, set Hyprland to use this config (whose path is shown here as
`/path/to/custom/hyprland/config`) as the default greetd session:

```toml
[default_session]
command = "dbus-run-session start-hyprland -- -c /path/to/custom/hyprland/config"
user = "greeter"
```

#### Niri

Create a KDL config file (in a path such as `/etc/greetd/niri.kdl`) as follows:

```kdl
spawn-sh-at-startup "regreet; niri msg action quit --skip-confirmation"
hotkey-overlay {
    skip-at-startup
}
cursor {
    // Change the theme and size of the cursor as well as set the
    // `XCURSOR_THEME` and `XCURSOR_SIZE` env variables.
    xcursor-theme "catppuccin-mocha-red-cursors"
}
```

Then, set Niri to use this config (whose path is shown here as
`/path/to/custom/niri/config`) as the default greetd session:

```toml
[default_session]
command = "dbus-run-session niri --config /path/to/custom/niri/config"
user = "greeter"
```

#### Gamescope

Set the greetd config file to:

```toml
[default_session]
command = "dbus-run-session gamescope --backend drm --force-windows-fullscreen -- regreet"
user = "greeter"
```

### Configuration

The configuration file must be in the [TOML](https://toml.io/) format. By
default, it is named `regreet.toml`, and located in the greetd configuration
directory specified during compilation (`/etc/greetd/` by default). You can use
a config file in a different location with the `--config` argument as follows:

```sh
regreet --config /path/to/custom/regreet/config.toml
```

A sample configuration is provided along with sample values for all available
options in [`regreet.sample.toml`](regreet.sample.toml). Currently, the
following can be configured:

- Background image (supported formats depend on your installed GStreamer
  plugins)
- How the background image fits the screen
- Environment variables for created sessions
- Greeting message
- Clock
- GTK theme
- Dark mode
- Icon theme
- Cursor theme
- Cursor blink on/off
- Font
- Reboot command
- Shut down command
- X11 command prefix (see
  [this explanation on Reddit](https://web.archive.org/web/20240803120131/https://old.reddit.com/r/linux/comments/1c8zdcw/using_x11_window_managers_with_greetd_login/))

**NOTE:** For configuring other essential features, such as the keyboard
layout/mapping, the choice of monitor to use, etc., please check out the
configuration options for the wayland compositor that you are using to run
ReGreet. For example, if you use Cage, check out the
[Cage wiki](https://github.com/cage-kiosk/cage/wiki/Configuration). If you use
Sway, check out the
[Sway wiki](https://github.com/swaywm/sway/wiki#configuration). If you use
Hyprland, check out the [Hyprland wiki](https://wiki.hyprland.org/).

### Custom CSS

ReGreet supports loading CSS files to act as a custom global stylesheet. This
enables one to do further customizations above what ReGreet supports through the
config file.

By default, the custom CSS file is named `regreet.css`, and located in the
greetd configuration directory specified during compilation (`/etc/greetd/` by
default). To load a custom CSS stylesheet from a different location, pass the
`-s` or `--style` CLI argument as follows:

```sh
regreet --style /path/to/custom.css
```

Please refer to the GTK4 docs on
[CSS in GTK](https://docs.gtk.org/gtk4/css-overview.html) and
[GTK CSS Properties](https://docs.gtk.org/gtk4/css-properties.html) to learn how
to style a GTK4 app using CSS. For a general reference on CSS, please refer to
the [MDN web docs](https://developer.mozilla.org/en-US/docs/Web/CSS/Syntax).

**Tip:** You might want to use [demo mode](#demo-mode) with the
[GTK Inspector](https://docs.gtk.org/gtk4/running.html#interactive-debugging) to
explore the CSS hierarchy and test out your CSS before making it permanent.

**Tip:** If you're using an LLM to help you create a basic CSS file, give it all
the links above in this subsection along with this file from the ReGreet source
code: [src/gui/templates.rs](./src/gui/templates.rs).

### Changing Reboot/Shut Down Commands

The default reboot and shut down commands use the `reboot` and `poweroff`
binaries, which are present on most Linux systems. However, since the
recommended way of using ReGreet is to avoid running it as root, the
`reboot`/`poweroff` commands might not work on systems where superuser access is
needed to run these commands. In this case, if there is another command to
reboot or shut down the system without superuser access, these commands can be
set in the config file under the `[commands]` section.

For example, to use `loginctl reboot` as the reboot command, use the following
config:

```toml
[commands]
reboot = [ "loginctl", "reboot" ]
```

Here, each command needs to be separated into a list containing the main
command, followed by individual arguments.

These commands can also be specified during compilation using the `REBOOT_CMD`
and `POWEROFF_CMD` environment variables.

### Logging and Caching

The state is are stored in `/var/lib/regreet/state.toml` (configurable during
installation). It contains the last authenticated user and the last used session
per user, which are automatically selected on next login. If the greeter is
unable to write to this file, then it reverts to the default behaviour.

By default, the logs are stored in `/var/log/regreet/log` (configurable during
installation). You can use a log file in a different location with the `--logs`
argument as follows:

```sh
regreet --logs /path/to/custom/regreet/logs
```

Once the log file reaches a limit, it is compressed and rotated to `log.X.gz` in
the same directory, where `X` is the index of the log file. The higher the
index, the older the log file. After reaching a limit, the oldest log file is
removed.

If the greeter is unable to write to this file or create files in the log
directory, then it logs to stdout. You can also print the logs to stdout in
addition to the log file, with the `--verbose` argument as follows:

```sh
regreet --verbose
```

The recommended configuration is to run greetd greeters as a separate user
(`greeter` in the above examples). This can lead to insufficient permissions for
either creating the state/log directories, or writing to them. To make use of
the caching and logging features, please create the directories manually with
the correct permissions, if not done during installation with systemd-tmpfiles.

## Troubleshooting

### Startup delays

It seems that `dbus-run-session` has solved startup delays, but if you find that
ReGreet takes too much time to start up, you may be affected by this:
[swaywm/sway/wiki#gtk-applications-take-20-seconds-to-start](https://github.com/swaywm/sway/wiki#gtk-applications-take-20-seconds-to-start).
See this link for the fix.

As another option, you can disable portals by exporting environment variables
for the Wayland compositor launched for ReGreet. Simply prepend
`env GTK_USE_PORTAL=0 GDK_DEBUG=no-portals` to the start of the default session
command in `greetd.toml`. For example, with Cage, the session command would be:

```toml
[default_session]
command = "env GTK_USE_PORTAL=0 GDK_DEBUG=no-portals dbus-run-session cage -s -mlast -- regreet"
```

If using Hyprland, you can instead append the following lines to the Hyprland
config for ReGreet:

```
env = GTK_USE_PORTAL,0
env = GDK_DEBUG,no-portals
```

## Contributing

[pre-commit](https://pre-commit.com/) is used for managing hooks that run before
each commit (such as clippy), to ensure code quality. Thus, this needs to be set
up only when one intends to commit changes to git.

Firstly, [install pre-commit](https://pre-commit.com/#installation) itself.
Next, install pre-commit hooks:

```sh
pre-commit install
```

Now, pre-commit should ensure that the code passes all linters locally before
committing. This will save time when creating PRs, since these linters also run
in CI, and thus fail code that hasn't been linted well.

### Demo mode

To aid development, a "demo" mode is included within ReGreet that runs ReGreet
independent of greetd. Simply run ReGreet as follows:

```sh
regreet --demo
```

Since the demo mode doesn't use greetd, authentication is done using hardcoded
credentials within the codebase. These credentials are logged with the warning
log-level, so that you don't have to read the source code.

## Translations

ReGreet now uses [GNU gettext](https://www.gnu.org/software/gettext/) for
translating the user interface. It provides [a template file](./po/regreet.pot),
which contains the translatable strings collected from all the project sources,
and translation files with the suffix `.po`; all live in the
[`po` directory](./po). Also there is a skeleton file,
[`regreet_skeleton.pot`](.po/regreet_skeleton.pot), which contains a header and
is a basis for creating the template file. If you need to create a new template,
copy the skeleton file to it.

### Adding translations

If you want to translate ReGreet to your native language, you need to add the
new translatable strings to the template. This can be done using the following
command:

```
xgettext --omit-header -j -o po/regreet.pot --keyword=gettext src/**/*.rs
```

This step can be skipped if you have no new strings to add. Then, you need to
create a translation file `po/$LANG.po` using this template:

```
msgmerge --update --backup=none po/$LANG.po po/regreet.pot
```

Substitute `$LANG` with your language. This step can be skipped if your language
already has a translation file. Now, make edits in your language's translation
file using a one of programs for translators, like [poedit](https://poedit.com/)
or simply using any text editor.

At build time, `msgfmt` will be called on each language `$LANG` as follows:

```
msgfmt po/$LANG.po -o $TARGET_LOCALE_DIR/$LANG/LC_MESSAGES/regreet.mo
```

The ready-to-use translations will be installed to `$TARGET_LOCALE_DIR`.

## Licenses

This repository uses [REUSE](https://reuse.software/) to document licenses. Each
file either has a header containing copyright and license information, or has an
entry in the [TOML file](https://reuse.software/spec-3.3/#reusetoml) at
[REUSE.toml](./REUSE.toml). The license files that are used in this project can
be found in the [LICENSES](./LICENSES) directory.

Individual contributors are grouped under "The ReGreet Authors" for copyright
attribution purposes. A full list of contributors is available on the
[GitHub contributors page](https://github.com/rharish101/ReGreet/graphs/contributors).

A copy of the GPL-3.0-or-later license is placed in [LICENSE](./LICENSE), to
signify that it constitutes the majority of the codebase, and for compatibility
with GitHub.


## Miraficus fork: desktop layout and Czech

Set `desktop_layout = true` at the top level of `regreet.toml` to move the session picker to the bottom-left. On startup ReGreet requests the PAM prompt for the selected user, without submitting credentials. The selector remains available for changing installed desktop sessions while a password or other input is requested. Cancel lets you choose another user; click Login to begin authentication for that user. A passwordless or non-interactive automatic attempt is cancelled and requires a deliberate Login click. This option takes precedence over `skip_selection`; the classic layout remains the default.

The Czech catalog is included. Set `LANG=cs_CZ.UTF-8` in the greeter process environment. Example GTK/clock settings and optional CSS are in `examples/`.

The Fedora 45 RPM workflow produces a side-by-side binary `/usr/bin/regreet-miraficus` rather than replacing your existing greeter. Download the RPM artifact from Actions, install with `sudo dnf install ./regreet-miraficus-*.rpm`, and test `LANG=cs_CZ.UTF-8 regreet-miraficus --demo` before changing the greetd command. The demo asks for OTP `0248`, then password `pass`. To enable it in greetd, back up your config and replace the executable `regreet` with `regreet-miraficus` in your existing compositor command; existing log/cache directories and user permissions are reused. The package does not change configuration files or restart greetd.

### Desktop power actions

The desktop footer can show Suspend, Hibernate, Hybrid Sleep and (optionally) Firmware Setup alongside Restart and Power Off. Extra actions are only offered if systemd-logind reports that they are supported and permitted without further authentication. A confirmation popover is enabled by default. Existing custom reboot/poweroff commands are respected. In demo mode all enabled options are shown and no power command is executed.

```toml
[widget.power]
extended = true
confirm = true
suspend = true
hibernate = true
hybrid_sleep = false
firmware_setup = false
```

Set `firmware_setup = true` to opt in to reboot into UEFI setup; the monochrome example enables it. Classic layout does not show the extra actions and retains its original immediate-action behavior, except that demo mode never runs power commands.

### On-screen keyboard and static backgrounds

Desktop layout includes an optional, initially hidden on-screen keyboard. The footer's Keyboard button opens it inside the login panel; it types directly into the focused or current editable field. The layout follows the greeter's language: Czech uses QWERTZ and a dedicated accented-letter row, while English and other locales use QWERTY without that row. Both layouts keep ASCII digits, punctuation, and a Shift toggle available for passwords. No external keyboard process or clipboard is used. To hide the button, set `keyboard = false` under `[widget]`.

Glycin supports JPEG XL and SVG when their system loaders are installed (on Fedora: `glycin-loaders`). Static backgrounds are the default, with a five-second decode timeout. If an image cannot be loaded, the greeter continues without it rather than attempting to play the corrupt file. Set `motion = true` under `[background]` to opt in to video/animated backgrounds; this uses GTK's GStreamer backend and may be less reliable on some systems.

If AccountsService is unavailable, the greeter offers manual username entry. Unreadable or invalid desktop session files are skipped instead of aborting the greeter.
