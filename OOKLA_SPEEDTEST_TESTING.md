# Ookla Speedtest integration (test build)

- The Windows workflow downloads the official Ookla Speedtest CLI archive during CI and packages `speedtest.exe` beside `ICC.exe`.
- Run `ICC.exe` from the extracted ZIP; no separate CLI installation is required.
- In ICC, open **Internet Speed Test** and start a test. Ookla automatically selects a server using its own server-selection logic.
- The first test passes Ookla's documented license/GDPR acceptance switches. Review Ookla's current terms before using or redistributing the packaged test build.
- The current UI receives the final Ookla results when the CLI exits; live per-second throughput is not exposed by this CLI invocation yet.
