# XDGamer's Websim Client

A native desktop client for [Websim](https://websim.com), built with Rust and the **Chromium Embedded Framework (CEF)**. It embeds Chromium directly; it does not use Microsoft Edge WebView2.

## Current status

The initial application opens Websim in a CEF browser window. Windows x64 is the first supported release target.

## Build

Requirements: Windows 10/11 x64, Rust stable, Visual Studio 2022 Build Tools with the C++ workload, and the tools required by CEF's build.

```powershell
cargo build
cargo run
```

## Releases

Push a version tag such as `v0.1.1` to build and publish a GitHub Release:

```powershell
git tag v0.1.1
git push origin v0.1.1
```

GitHub Actions builds the Windows x64 CEF bundle and attaches `browser-windows-x64.zip` to the release. Extract the ZIP and run `xdgamers-websim-client.exe`. The application opens Websim directly; it does not run an automatic updater or launch PowerShell at startup. To update, download and extract a newer release manually.

## CEF runtime

CEF runtime files are packaged with each release and are not committed to this repository.

- [CEF](https://github.com/chromiumembedded/cef)
- [Rust CEF bindings](https://github.com/tauri-apps/cef-rs)
- [CEF Rust crate](https://docs.rs/cef/latest/cef/)

## License

The application code has not yet been assigned a project license. CEF and its Rust bindings retain their respective upstream licenses.
