use cef::*;
use std::iter;
use windows_sys::Win32::{Foundation::HWND, UI::WindowsAndMessaging::*};

fn window_from_browser(browser: Option<&mut Browser>) -> Option<HWND> {
    let window = browser?.host()?.window_handle().0;
    Some(window.cast())
}

pub fn platform_title_change(browser: Option<&mut Browser>, title: Option<&CefString>) {
    let Some(window) = window_from_browser(browser) else {
        return;
    };

    let title = title.map(CefString::to_string).unwrap_or_default();
    let title: Vec<_> = title.encode_utf16().chain(iter::once(0)).collect();
    unsafe { SetWindowTextW(window, title.as_ptr()) };
}

wrap_keyboard_handler! {
    struct DevToolsKeyboardHandler;

    impl KeyboardHandler {
        fn on_pre_key_event(
            &self,
            browser: Option<&mut Browser>,
            event: Option<&KeyEvent>,
            _os_event: Option<&mut MSG>,
            is_keyboard_shortcut: Option<&mut i32>,
        ) -> i32 {
            let (Some(browser), Some(event)) = (browser, event) else {
                return 0;
            };

            if event.type_ != KeyEventType::RAWKEYDOWN {
                return 0;
            }

            // F12 or Ctrl+Shift+I toggles the DevTools window.
            let is_f12 = event.windows_key_code == 0x7B;
            let is_ctrl_shift_i = event.windows_key_code == 0x49
                && (event.modifiers & 0x06) == 0x06;
            if !is_f12 && !is_ctrl_shift_i {
                return 0;
            }

            let Some(host) = browser.host() else {
                return 0;
            };

            if host.has_dev_tools() != 0 {
                host.close_dev_tools();
            } else {
                host.show_dev_tools(None, None, None, None);
            }

            if let Some(is_keyboard_shortcut) = is_keyboard_shortcut {
                *is_keyboard_shortcut = 1;
            }
            1
        }
    }
}

pub(super) fn keyboard_handler() -> KeyboardHandler {
    DevToolsKeyboardHandler::new()
}
