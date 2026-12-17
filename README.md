# ICC

**ICC (iBra Control Center)** is an open-source Windows companion for hardware monitoring, wireless-device battery status, safe cleanup, gaming mode, taskbar widgets, and internet speed testing.

## Project status

This repository is an early development scaffold (`0.1.0`), not a ready-to-install Windows application. The current speed-test module is an engine foundation for LibreSpeed-compatible servers; server discovery and the desktop UI are not implemented yet.

## Planned modules

- System monitoring: CPU, memory, GPU, temperatures, disks and network throughput.
- Wireless batteries: BatteryHub integration.
- Cleaner: preview-first cleanup with explicit confirmation.
- Gaming mode: lower background polling and suppress noncritical alerts.
- Taskbar: compact widget and notification-area fallback.
- Internet speed test: download, upload, ping, jitter and probe-loss measurements.
- Localization: Arabic (RTL) and English (LTR); Dark and Light themes.

## Build

Install the Rust toolchain that satisfies the `rust-version` in `Cargo.toml`, then run:

```powershell
cargo test
cargo run
```

The first Slint desktop shell is now included. Hardware telemetry, full localization/RTL, native tray integration, speed-test execution UI, and installer packaging remain in development.

## Speed-test server

The speed-test engine requires a LibreSpeed-compatible server URL. ICC does not currently ship a default server list. The test sends real network traffic only when explicitly started by the user.

## Licensing

ICC is licensed under GPL-3.0-or-later. BatteryHub source is vendored under `vendor/batteryhub`; see `THIRD_PARTY_NOTICES.md` and the upstream license notices.


## Build a Windows preview without installing developer tools

See [GITHUB-BUILD-GUIDE.md](GITHUB-BUILD-GUIDE.md). GitHub Actions can compile the Windows x64 app and publish a downloadable portable ZIP artifact.
