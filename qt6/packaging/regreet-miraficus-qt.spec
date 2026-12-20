Name:           regreet-miraficus-qt
Version:        0.1.0
Release:        8%{?dist}
Summary:        Experimental Qt6/QML ReGreet preview (demo only)
License:        GPL-3.0-or-later
URL:            https://github.com/miraficus/ReGreet/tree/qt6
Source0:        %{name}-%{version}.tar.gz

BuildRequires:  cmake
BuildRequires:  cmake-rpm-macros
BuildRequires:  gcc-c++
BuildRequires:  rust
BuildRequires:  cargo
BuildRequires:  qt6-qtbase-devel
BuildRequires:  qt6-qtdeclarative-devel
BuildRequires:  qt6-qtdeclarative
Requires:       qt6-qtdeclarative
Requires:       qt6-qtwayland
Recommends:     qt6-qtsvg
Recommends:     kf6-kimageformats

%description
Independent Qt6 and QML preview of the Miraficus greeter. Demo only.
Does not connect to greetd, launch sessions or perform power actions.
No system configuration is modified by this package. Demo selections are stored only in the invoking user's config directory.

%prep
%autosetup

%build
%cmake
%cmake_build

%install
%cmake_install

%check
cargo test --release --manifest-path backend/Cargo.toml --target-dir "%{_vpath_builddir}/rust-target"
export QT_QPA_PLATFORM=offscreen
export QT_QUICK_BACKEND=software
%{_vpath_builddir}/regreet-miraficus-qt --demo --locale cs_CZ --smoke-test
%{_vpath_builddir}/regreet-miraficus-qt --demo --locale en_US --smoke-test
%{_vpath_builddir}/regreet-miraficus-qt --demo --locale cs_CZ --config preview-test.toml --smoke-test
# The preview must refuse a real login invocation.
if %{_vpath_builddir}/regreet-miraficus-qt; then
    echo "Demo-only guard failed"
    exit 1
fi

%files
%license LICENSE
%{_bindir}/regreet-miraficus-qt

%changelog
* Sun Dec 20 2026 Miraficus <miraficus@users.noreply.github.com> - 0.1.0-8
- Correct QML font metrics method and report smoke test failure stages

* Sun Dec 20 2026 Miraficus <miraficus@users.noreply.github.com> - 0.1.0-7
- Read demo presentation settings, remember successful demo choices, and size session names

* Sun Dec 20 2026 Miraficus <miraficus@users.noreply.github.com> - 0.1.0-6
- Share Rust user/session discovery and demo authentication with the GTK frontend

* Sun Dec 20 2026 Miraficus <miraficus@users.noreply.github.com> - 0.1.0-5
- Replace default popup internals with a single rounded frame and rounded delegates

* Sun Dec 20 2026 Miraficus <miraficus@users.noreply.github.com> - 0.1.0-4
- Round and pad user and session selection popups

* Sun Dec 20 2026 Miraficus <miraficus@users.noreply.github.com> - 0.1.0-3
- Match GTK demo credentials and improve icons, selectors and power dialog

* Sun Dec 20 2026 Miraficus <miraficus@users.noreply.github.com> - 0.1.0-2
- Build against Fedora 45 base Qt 6.11.2 for compatibility with non-updated installations

* Sun Dec 20 2026 Miraficus <miraficus@users.noreply.github.com> - 0.1.0-1
- Initial demo-only Qt6 QML prototype
