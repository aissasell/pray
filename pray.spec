%global debug_package %{nil}

Name:           pray
Version:        0.1.3
Release:        1%{?dist}
Summary:        Fast Rust CLI for daily Islamic prayer times via IslamicAPI

License:        MIT
URL:            https://github.com/aissasell/pray
Source0:        %{name}-%{version}.tar.gz
Source1:        %{name}-%{version}-vendor.tar.xz

BuildRequires:  cargo
BuildRequires:  rust >= 1.88
BuildRequires:  gcc

%description
pray is a fast, lightweight Rust CLI that fetches daily Islamic prayer times
from IslamicAPI and displays them with Nerd Font icons, timezone-aware
countdowns, offline stale-cache fallback, and single-line shell prompt output.

%prep
%autosetup -n %{name}-%{version} -a 1

mkdir -p .cargo
cat > .cargo/config.toml << 'EOF'
[source.crates-io]
replace-with = "vendored-sources"

[source.vendored-sources]
directory = "vendor"
EOF

%build
cargo build --release --locked --offline

%install
install -Dpm 0755 target/release/%{name} %{buildroot}%{_bindir}/%{name}

%files
%license LICENSE
%doc README.md
%{_bindir}/%{name}

%changelog
* Sat Dec 26 2026 Salem Ben Aissa <aissasell@gmail.com> - 0.1.3-1
- Release 0.1.3 (display US state instead of United States in location header, plus CI auto-retry for failed release runs)

* Wed Dec 23 2026 Salem Ben Aissa <aissasell@gmail.com> - 0.1.2-1
- Release 0.1.2 (multi-distro packaging for Copr/APT/Pacman, cargo-dist releases, smart installer, and Nerd Font docs styling)

* Wed Dec 23 2026 Salem Ben Aissa <aissasell@gmail.com> - 0.1.1-1
- Initial Fedora Copr package (release 0.1.1 with --oneline prompt mode and Starlight docs)
