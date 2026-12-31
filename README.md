# XDGamer's Websim Client

A native desktop client for [Websim](https://websim.com), built with Rust and the **Chromium Embedded Framework (CEF)**.

This project embeds Chromium directly through CEF. It does **not** use Microsoft Edge WebView2 or launch an external browser.

## Current status

The first implementation is a minimal CEF-powered browser window that opens Websim. The browser engine and native window are provided by CEF; the client UI will be developed on top of this foundation.

- Rust application
- Chromium Embedded Framework via the `cef` Rust crate
- CEF Views window
- Websim as the default page
- Windows x64 is the initial development target

## Requirements

- Windows 10/11, 64-bit
- Rust toolchain (stable)
- Visual Studio 2022 Build Tools with the C++ workload
- CMake and Ninja available on PATH if required by the CEF build dependencies

The first Cargo build downloads the matching CEF binary distribution. CEF is large, so the first build can take a while and needs a working internet connection.

## Build and run

```powershell
cargo build
cargo run
```

To open a different page for a one-off run:

```powershell
cargo run -- --url=https://websim.com
```

## Bundle the application

The CEF Rust project provides a bundler that copies the CEF runtime files beside the application:

```powershell
cargo run --bin bundle-cef-app -- xdgamers-websim-client -o target/bundle
```

Run the resulting executable from the generated bundle directory. Do not copy only the app executable: CEF needs its runtime DLLs, resource packs, and locale files alongside it.

## CEF runtime

CEF is supplied by the upstream Rust bindings and their build tooling. The CEF binaries are build artifacts and are not committed to this repository.

- [CEF project and documentation](https://github.com/chromiumembedded/cef)
- [Rust CEF bindings (tauri-apps/cef-rs)](https://github.com/tauri-apps/cef-rs)
- [CEF Rust crate documentation](https://docs.rs/cef/latest/cef/)

## License

The application code in this repository has not yet been assigned a project license. CEF and its Rust bindings have their own licenses; see their upstream repositories for details.
