# Handyspiegel in Rust (im Aufbau)

Die fertige App ist weiterhin die C++-Version auf `main`.

## Stand
- [x] FairPlay (Crate `fairplay`), Version 3 bytegleich mit dem C-Original (2000 Zufallsfälle);
      Version 2 übersetzt, aber noch nicht verglichen
- [ ] AirPlay: Kopplung, RTSP, Videostrom, Ton, Zeitabgleich, mDNS
- [ ] Bild (Direct3D/FFmpeg), Ton (WASAPI), Fenster und Menüs
- [ ] Android, Dateien/Zwischenablage, Update, Firewall, Installer, CI

## Bauen unter Ubuntu 24.04
Pakete `rustc-1.97 cargo-1.97 rust-1.97-src mingw-w64`. Ubuntu entfernt im Quellpaket die
Abhängigkeit `windows_link` der Standardbibliothek; in einer Kopie von
`rustlib/src/rust/library` an `std/Cargo.toml` anhängen:

    [target."cfg(windows)".dependencies]
    windows_link = { path = "../windows_link", package = "windows-link" }

Dann:

    RUSTC=rustc-1.97 RUSTC_BOOTSTRAP=1 __CARGO_TESTS_ONLY_SRC_ROOT=<Kopie>/library \
    CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc-posix \
    cargo-1.97 build --release --target x86_64-pc-windows-gnu -Zbuild-std=std,panic_abort
