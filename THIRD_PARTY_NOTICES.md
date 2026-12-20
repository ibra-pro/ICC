# Third-party notices

## BatteryHub
- Upstream: https://github.com/ferloom/Wireless-Device-Battery-Monitor
- Source supplied: GitHub release v1.8 ZIP
- Upstream Cargo package version in the supplied source: 1.0.1
- License: GPL-3.0-or-later
- Source and license: `vendor/batteryhub/`

The BatteryHub source is included as a dependency and its notices are preserved. Review upstream attribution and license terms before redistributing binaries.

## Ookla Speedtest CLI (Windows build artifact)

The Windows GitHub Actions workflow downloads the official Ookla Speedtest CLI archive from Ookla's distribution host and packages `speedtest.exe` beside `ICC.exe` in the test ZIP. ICC invokes this executable locally; users do not need to install a separate application. The Ookla executable remains a separate third-party component and is not part of ICC's GPL-3.0-or-later source code. Review and comply with Ookla's current CLI license and terms when using or redistributing a packaged build.
