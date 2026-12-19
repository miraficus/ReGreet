%global debug_package %{nil}

Name:           regreet-miraficus
Version:        0.5.0
Release:        %{?build_release}%{!?build_release:1}%{?dist}
Summary:        ReGreet fork with separate desktop session selector
License:        GPL-3.0-or-later AND MIT AND 0BSD
URL:            https://github.com/miraficus/ReGreet
Source0:        ReGreet-%{version}.tar.gz
BuildRequires:  cargo
BuildRequires:  rust
BuildRequires:  gcc
BuildRequires:  gtk4-devel
BuildRequires:  gettext
BuildRequires:  gettext-devel
BuildRequires:  pkgconf-pkg-config
Requires:       greetd
Requires:       accountsservice
Requires:       glycin-loaders
Requires:       gtk4
Requires:       dbus

%description
A GTK4 greetd greeter with an optional desktop-style session chooser and Czech translation.
Installs alongside the original regreet without modifying greetd configuration.

%prep
%autosetup -n ReGreet-%{version}

%build
export LOCALE_DIR="%{_datadir}/%{name}/locale"
export TARGET_LOCALE_DIR="$PWD/target/locales"
cargo build --release --locked --jobs 2

%check
msgfmt --check -o /dev/null po/cs.po

%install
install -Dm755 target/release/regreet "%{buildroot}%{_bindir}/regreet-miraficus"
mkdir -p "%{buildroot}%{_datadir}/%{name}/locale"
cp -a target/locales/. "%{buildroot}%{_datadir}/%{name}/locale/"
install -Dm644 examples/monochrome.toml "%{buildroot}%{_datadir}/%{name}/examples/monochrome.toml"
install -Dm644 examples/monochrome.css "%{buildroot}%{_datadir}/%{name}/examples/monochrome.css"

%files
%license LICENSES/
%doc README.md
%{_bindir}/regreet-miraficus
%{_datadir}/%{name}
