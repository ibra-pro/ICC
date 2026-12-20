# Startup update

This source update changes Startup Manager to read the Windows `StartupApproved\\Run` state instead of treating renamed `Run` values as the disabled state. It also adds a Settings control that registers/removes ICC in the current user's `Run` key for automatic launch at sign-in.

Important: this update does not yet implement the notification-area (system tray) icon, close-to-tray behavior, or start-minimized behavior. The UI option is limited to launching ICC at Windows sign-in.

The Windows build has not been compiled in this environment because the Rust toolchain is unavailable. Run the repository's Windows GitHub Actions workflow to validate compilation.
