use cef::*;
use std::cell::RefCell;

use super::simple_handler::*;

wrap_window_delegate! {
    struct SimpleWindowDelegate {
        browser_view: RefCell<Option<BrowserView>>,
        runtime_style: RuntimeStyle,
        initial_show_state: ShowState,
    }

    impl ViewDelegate {
        fn preferred_size(&self, _view: Option<&mut View>) -> Size {
            Size {
                width: 1100,
                height: 780,
            }
        }
    }

    impl PanelDelegate {}

    impl WindowDelegate {
        fn on_window_created(&self, window: Option<&mut Window>) {
            let browser_view = self.browser_view.borrow();
            let (Some(window), Some(browser_view)) = (window, browser_view.as_ref()) else {
                return;
            };

            // The webpage is the entire application surface. No browser toolbar,
            // homepage, header, or other application controls are added here.
            window.set_to_fill_layout();
            let mut browser_view_widget = View::from(browser_view);
            window.add_child_view(Some(&mut browser_view_widget));

            if self.initial_show_state != ShowState::HIDDEN {
                window.show();
            }
        }

        fn on_window_destroyed(&self, _window: Option<&mut Window>) {
            let mut browser_view = self.browser_view.borrow_mut();
            *browser_view = None;
        }

        fn can_close(&self, _window: Option<&mut Window>) -> i32 {
            let browser_view = self.browser_view.borrow();
            let browser_view = browser_view.as_ref().expect("BrowserView is None");
            if let Some(browser) = browser_view.browser() {
                let browser_host = browser.host().expect("BrowserHost is None");
                browser_host.try_close_browser()
            } else {
                1
            }
        }

        fn initial_show_state(&self, _window: Option<&mut Window>) -> ShowState {
            self.initial_show_state
        }

        fn window_runtime_style(&self) -> RuntimeStyle {
            self.runtime_style
        }
    }
}

wrap_browser_view_delegate! {
    struct SimpleBrowserViewDelegate {
        runtime_style: RuntimeStyle,
    }

    impl ViewDelegate {}

    impl BrowserViewDelegate {
        fn delegate_for_popup_browser_view(
            &self,
            _browser_view: Option<&mut BrowserView>,
            _settings: Option<&BrowserSettings>,
            _client: Option<&mut Client>,
            is_devtools: i32,
        ) -> Option<BrowserViewDelegate> {
            // CEF requires DevTools popups to use Chrome runtime style even when
            // the inspected webpage uses the lightweight Alloy style.
            let runtime_style = if is_devtools != 0 {
                RuntimeStyle::CHROME
            } else {
                self.runtime_style
            };
            Some(SimpleBrowserViewDelegate::new(runtime_style))
        }

        fn on_popup_browser_view_created(
            &self,
            _browser_view: Option<&mut BrowserView>,
            popup_browser_view: Option<&mut BrowserView>,
            _is_devtools: i32,
        ) -> i32 {
            let popup_runtime_style = popup_browser_view
                .as_ref()
                .map(|view| view.runtime_style())
                .unwrap_or(self.runtime_style);

            let mut window_delegate = SimpleWindowDelegate::new(
                RefCell::new(popup_browser_view.cloned()),
                popup_runtime_style,
                ShowState::NORMAL,
            );
            window_create_top_level(Some(&mut window_delegate));

            1
        }

        fn browser_runtime_style(&self) -> RuntimeStyle {
            self.runtime_style
        }
    }
}

wrap_app! {
    pub struct SimpleApp;

    impl App {
        fn on_before_command_line_processing(
            &self,
            _process_type: Option<&CefString>,
            command_line: Option<&mut CommandLine>,
        ) {
            let Some(command_line) = command_line else {
                return;
            };

            // Keep the embedded Chromium runtime focused on loading websites.
            // CEF does not ship Chrome's Google account, sync, or extension UI.
            for name in [
                "disable-extensions",
                "disable-sync",
                "disable-default-apps",
                "disable-background-networking",
                "no-default-browser-check",
            ] {
                let switch = CefString::from(name);
                command_line.append_switch(Some(&switch));
            }
        }

        fn browser_process_handler(&self) -> Option<BrowserProcessHandler> {
            Some(SimpleBrowserProcessHandler::new(RefCell::new(None)))
        }
    }
}

wrap_browser_process_handler! {
    struct SimpleBrowserProcessHandler {
        client: RefCell<Option<Client>>,
    }

    impl BrowserProcessHandler {
        fn on_context_initialized(&self) {
            debug_assert_ne!(currently_on(ThreadId::UI), 0);

            let command_line = command_line_get_global().expect("Failed to get command line");

            // Alloy style provides the webpage without Chromium's built-in browser UI.
            let runtime_style = RuntimeStyle::ALLOY;

            {
                let mut client = self.client.borrow_mut();
                *client = Some(SimpleHandlerClient::new(SimpleHandler::new(true)));
            }

            let settings = BrowserSettings::default();

            // Websim is the default site, but --url can open another website.
            let url = CefString::from(&command_line.switch_value(Some(&CefString::from("url"))))
                .to_string();
            let url = if url.is_empty() {
                "https://websim.com/"
            } else {
                url.as_str()
            };
            let url = CefString::from(url);

            let mut client = self.default_client();
            let mut browser_delegate = SimpleBrowserViewDelegate::new(runtime_style);
            let browser_view = browser_view_create(
                client.as_mut(),
                Some(&url),
                Some(&settings),
                None,
                None,
                Some(&mut browser_delegate),
            );

            let initial_show_state = CefString::from(
                &command_line.switch_value(Some(&CefString::from("initial-show-state"))),
            )
            .to_string();
            let initial_show_state = match initial_show_state.as_str() {
                "minimized" => ShowState::MINIMIZED,
                "maximized" => ShowState::MAXIMIZED,
                #[cfg(target_os = "macos")]
                "hidden" => ShowState::HIDDEN,
                _ => ShowState::NORMAL,
            };

            let mut window_delegate = SimpleWindowDelegate::new(
                RefCell::new(browser_view),
                runtime_style,
                initial_show_state,
            );
            window_create_top_level(Some(&mut window_delegate));
        }

        fn default_client(&self) -> Option<Client> {
            self.client.borrow().clone()
        }
    }
}
