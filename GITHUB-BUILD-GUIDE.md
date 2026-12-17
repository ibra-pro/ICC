# Build ICC for Windows using GitHub Actions

No Rust installation is required on your own computer. GitHub's hosted Windows runner builds the app.

1. Create a new GitHub repository (public or private) named `icc`.
2. Upload the **contents** of this folder to the repository root (so `Cargo.toml` and `.github/` are at the top level).
3. Open the repository's **Actions** tab.
4. Select **Build ICC for Windows**.
5. If the workflow has not run automatically, select **Run workflow** and confirm.
6. Open the completed run and download the `ICC-Windows-x64` artifact under **Artifacts**.
7. Extract `ICC-Windows-x64.zip` and run `ICC.exe`.

The artifact is a portable development preview, not a signed installer. GitHub Actions reports compiler errors in the run log if the source does not build. Do not distribute the preview as a production release.
