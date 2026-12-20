# ICC — iBra Control Center (clean project package)

This package is a consolidated source snapshot for a fresh GitHub repository.

## Included
- Rust + Slint Windows application source
- Existing CPU/RAM monitoring and NVIDIA telemetry provider (where nvidia-smi is available)
- Existing TEMP-folder cleaner implementation
- Existing BatteryHub integration source archive and Windows workflow extraction step
- Branded UI assets: ICC logo, navigation SVG icons, and Windows ICO icon
- Fixed Rust type annotation for `temp_detail` (E0282)

## Deferred
- Gaming Mode remains a placeholder.
- Internet Speed Test remains a placeholder.

## Create a fresh GitHub repository
1. Create an empty repository with a `main` branch (or upload this folder as the initial commit).
2. Upload the **contents of this `ICC-main` folder**, not the outer ZIP, preserving all paths.
3. Confirm `assets/` is beside `src/`, `ui/`, `Cargo.toml`, and `build.rs`.
4. Confirm `.github/workflows/windows-release.yml` is present.
5. Commit to `main`; GitHub Actions will run automatically.

## Important validation note
This source package has not been compiled in this environment because the Rust toolchain is unavailable here. Treat the first GitHub Actions run as the build validation. Do not consider the app feature-complete until each feature is tested on Windows.

## Cleaner scope (current update)

The Cleaner now supports explicit selection of these per-user locations:

- User TEMP files
- DirectX shader cache (`%LOCALAPPDATA%\\D3DSCache`)
- User crash dumps (`%LOCALAPPDATA%\\CrashDumps`)

Run **Scan selected** first, review the reported file count and size, then choose **Clean selected** to delete only the selected locations. Locked files and symbolic links are skipped. Browser profiles, Recycle Bin, Windows Update files, and personal documents are not included.

## Windows notification area (system tray)

On Windows, ICC installs a notification-area icon at startup. Closing the main window hides it instead of exiting. Left-click the tray icon or choose **Open ICC** from its context menu to restore the window. Choose **Exit** from the tray context menu to terminate ICC. The tray icon is removed when ICC exits.
