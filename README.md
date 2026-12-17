ICC hardware monitoring update

Replace these files in the GitHub repository, preserving paths:
- Cargo.toml
- src/main.rs
- src/monitoring/mod.rs
- ui/main.slint

What this update implements:
- CPU utilization using sysinfo.
- System RAM usage and used/total memory.
- NVIDIA GPU utilization, VRAM usage, and temperature via nvidia-smi.
- A background sampling thread that updates Slint on the UI event loop every 2.5 seconds.
- If NVIDIA telemetry is unavailable, the UI displays an explicit unavailable message instead of invented values.

Notes:
- NVIDIA GPU metrics require the NVIDIA driver utility nvidia-smi to be installed and discoverable.
- CPU temperature is not included in this step because sensor availability varies by motherboard and requires a separate Windows sensor provider.
- This update has not been compiled in this environment. GitHub Actions must validate it.


## Branding update

The UI uses the ICC navy / cyan / electric-blue / purple palette, embedded logo artwork, and SVG navigation icons. Windows builds embed `assets/icc.ico` as the executable icon. Gaming Mode and Internet Speed Test remain deferred.
