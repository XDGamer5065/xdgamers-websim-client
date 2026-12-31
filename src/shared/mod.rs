//! Rust port of the CEF simple example, with a GitHub Releases updater.

use cef::*;

pub mod resources;
pub mod simple_app;
pub mod simple_handler;

#[cfg(target_os = "macos")]
pub type Library = library_loader::LibraryLoader;
#[cfg(not(target_os = "macos"))]
pub struct Library;

#[allow(dead_code)]
pub fn load_cef() -> Library {
    #[cfg(target_os = "macos")]
    let library = {
        let loader = library_loader::LibraryLoader::new(&std::env::current_exe().unwrap(), false);
        assert!(loader.load());
        loader
    };
    #[cfg(not(target_os = "macos"))]
    let library = Library;

    let _ = api_hash(sys::CEF_API_VERSION_LAST, 0);
    #[cfg(target_os = "macos")]
    crate::mac::setup_simple_application();
    library
}

#[cfg(windows)]
fn check_for_update() -> Result<bool, Box<dyn std::error::Error>> {
    use std::{fs, process::Command, time::Duration};

    const RELEASES_API: &str =
        "https://api.github.com/repos/XDGamer5065/xdgamers-websim-client/releases/latest";

    let client = reqwest::blocking::Client::builder()
        .user_agent("xdgamers-websim-client-updater")
        .timeout(Duration::from_secs(30))
        .build()?;

    let release: serde_json::Value = client.get(RELEASES_API).send()?.error_for_status()?.json()?;
    let tag = release["tag_name"].as_str().ok_or("Latest release has no tag_name")?;
    let latest = semver::Version::parse(tag.trim_start_matches('v'))?;
    let current = semver::Version::parse(env!("CARGO_PKG_VERSION"))?;
    if latest <= current {
        return Ok(false);
    }

    let assets = release["assets"].as_array().ok_or("Release has no assets")?;
    let asset = assets.iter()
        .find(|asset| asset["name"].as_str() == Some("browser-windows-x64.zip"))
        .ok_or("Latest release is missing browser-windows-x64.zip")?;
    let url = asset["browser_download_url"].as_str().ok_or("Release asset has no download URL")?;

    let zip_path = std::env::temp_dir().join(format!("xdgamers-websim-client-{tag}.zip"));
    let mut response = client.get(url).send()?.error_for_status()?;
    let mut output = fs::File::create(&zip_path)?;
    response.copy_to(&mut output)?;
    drop(output);

    let exe = std::env::current_exe()?;
    let install_dir = exe.parent().ok_or("Cannot locate installation directory")?;
    let script = install_dir.join("updater.ps1");
    if !script.is_file() {
        return Err("updater.ps1 is missing from the application directory".into());
    }

    Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File"])
        .arg(script)
        .arg("-ParentPid")
        .arg(std::process::id().to_string())
        .arg("-ZipPath")
        .arg(zip_path)
        .arg("-InstallDirectory")
        .arg(install_dir)
        .arg("-ExecutablePath")
        .arg(exe)
        .spawn()?;

    Ok(true)
}

#[allow(dead_code)]
pub fn run_main(main_args: &MainArgs, cmd_line: &CommandLine, sandbox_info: *mut u8) {
    let switch = CefString::from("type");
    let is_browser_process = cmd_line.has_switch(Some(&switch)) != 1;
    let ret = execute_process(Some(main_args), None, sandbox_info);

    if is_browser_process {
        assert_eq!(ret, -1, "cannot execute browser process");
        #[cfg(windows)]
        match check_for_update() {
            Ok(true) => {
                // The helper waits for this process to exit before replacing files.
                return;
            }
            Ok(false) => {}
            Err(error) => eprintln!("Updater: {error}"),
        }
    } else {
        let process_type = CefString::from(&cmd_line.switch_value(Some(&switch)));
        println!("launch process {process_type}");
        assert!(ret >= 0, "cannot execute non-browser process");
        return;
    }

    let mut app = simple_app::SimpleApp::new();
    let settings = Settings {
        no_sandbox: !cfg!(feature = "sandbox") as _,
        ..Default::default()
    };
    assert_eq!(
        initialize(Some(main_args), Some(&settings), Some(&mut app), sandbox_info),
        1
    );

    #[cfg(target_os = "macos")]
    let _delegate = crate::mac::setup_simple_app_delegate();

    run_message_loop();
    shutdown();
}
