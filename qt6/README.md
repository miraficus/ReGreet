# Experimental Qt 6 / QML preview

This is the first **demo-only** Qt 6 frontend on the `qt6` branch. The GTK/Rust code and its real greetd client remain available in the repository unchanged. The Qt launcher deliberately refuses invocation without `--demo`; it does not read the greetd socket, request PAM authentication, start a desktop, or run system power commands. Do not select it in `/etc/greetd/config.toml`.

## Build and preview

On Fedora, install build dependencies:

```sh
sudo dnf install cmake gcc-c++ qt6-qtbase-devel qt6-qtdeclarative-devel qt6-qtwayland
cmake -S qt6 -B build-qt -DCMAKE_BUILD_TYPE=Release
cmake --build build-qt -j
./build-qt/regreet-miraficus-qt --demo --locale cs_CZ --background /usr/share/backgrounds/fuji/default/fuji.jpg
```

Use `--windowed` for a normal desktop window; omit the background option for a neutral dark background. Use `--locale en_US` to preview English. If JetBrains Mono is available it is used. As in the GTK demo, enter **pass** directly or enter **0248** followed by **pass**. A success message appears instead of launching a real session; use Try again to reset. Session/user selections and power confirmations are simulations.

A separate Fedora 45 RPM workflow builds `regreet-miraficus-qt` against the Fedora release repository's Qt 6.11.2 baseline, leaving the GTK package and its config untouched. Download the `regreet-miraficus-qt-fedora45` artifact (the separate `-debug` artifact is optional). To install only the preview, extract the archive and run:

```sh
sudo dnf install --no-best --setopt=install_weak_deps=False ./regreet-miraficus-qt-0.1.0-4.fc45.x86_64.rpm
```

Review the proposed transaction before confirming, and cancel if it proposes unexpected system upgrades. Do not bypass RPM dependencies.

## Checks

```sh
QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software ./build-qt/regreet-miraficus-qt --demo --locale cs_CZ --smoke-test
QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software ./build-qt/regreet-miraficus-qt --demo --locale en_US --smoke-test
```

These check QML load, consecutive keyboard input, replacement, backspace, direct demo password, OTP/password and authentication failure. Actual Wayland rendering and input still need manual testing.

## Porting roadmap

1. Extract the toolkit-independent Rust logic from `src/client.rs`, `src/sysutil.rs`, cache/config and the authentication controller; preserve protocol and security semantics.
2. Connect those Rust components through a CXX-Qt QObject bridge or another reviewed Rust/Qt interface. The temporary Qt C++ launcher currently only loads the QML preview.
3. Add existing TOML options, user/session discovery, logind capability checks, translations from the existing catalogs and real monitor handling.
4. Evaluate sandboxed Glycin decoding (without its GDK texture adapter), Qt's SVG/image plugins, timeout and background failure behavior.
5. Test real greetd authentication including multi-step prompts, cancellation, errors, locked users, session changes, monitors and compositor restarts. Enable real mode only after these tests.

The interface uses Qt Quick Controls Basic with a neutral Monochrome palette rather than depending on a running Plasma session. Existing GTK CSS does not apply to QML. The supplied screenshots in the root README depict the GTK version, not this preview.
