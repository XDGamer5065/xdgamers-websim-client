# XDGamer's Websim Client

A minimal native desktop window for the internet, powered by Chromium Embedded Framework (CEF). It is not a repackaged Google Chrome browser.

## What it does

- Opens `https://websim.com/` directly.
- Uses CEF's lightweight Alloy runtime style, without Chromium's browser toolbar or built-in browser UI.
- Shows the website itself as the entire window content.
- Keeps DevTools available with **F12** or **Ctrl+Shift+I** on Windows.
- Does not load browser extensions, Chrome sync, default browser apps, or background browser networking.

The `--url=https://example.com/` command-line argument can open another website. There is no separate homepage or new-tab page.

## Build

Requirements: Windows 10/11 x64, Rust stable, Visual Studio 2022 Build Tools with the C++ workload, and the tools required by CEF.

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

GitHub Actions builds the Windows x64 CEF bundle and attaches `browser-windows-x64.zip` to the release. Extract the ZIP and run `xdgamers-websim-client.exe`. To update, download and extract a newer release manually.

## CEF runtime

CEF runtime files are packaged with each release and are not committed to this repository.

- [CEF](https://github.com/chromiumembedded/cef)
- [Rust CEF bindings](https://github.com/tauri-apps/cef-rs)
- [CEF Rust crate](https://docs.rs/cef/latest/cef/)

## License

The application code has not yet been assigned a project license. CEF and its Rust bindings retain their respective upstream licenses.
