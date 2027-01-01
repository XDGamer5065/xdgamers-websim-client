use cef::*;
use std::cell::RefCell;

use super::simple_handler::*;

wrap_textfield_delegate! {
    struct ExampleTextfieldDelegate;

    impl ViewDelegate {
        fn preferred_size(&self, _view: Option<&mut View>) -> Size {
            Size {
                width: 1100,
                height: 64,
            }
        }
    }

    impl TextfieldDelegate {}
}

wrap_window_delegate! {
    struct SimpleWindowDelegate {
        browser_view: RefCell<Option<BrowserView>>,
        runtime_style: RuntimeStyle,
        initial_show_state: ShowState,
        show_header: bool,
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

            let mut browser_view_widget = View::from(browser_view);

            if self.show_header {
                let mut layout_settings = BoxLayoutSettings::default();
                layout_settings.horizontal = 0;
                layout_settings.inside_border_horizontal_spacing = 0;
                layout_settings.inside_border_vertical_spacing = 0;
                layout_settings.inside_border_insets = Insets {
                    top: 12,
                    left: 12,
                    bottom: 12,
                    right: 12,
                };
                layout_settings.between_child_spacing = 8;
                layout_settings.main_axis_alignment = AxisAlignment::START;
                layout_settings.cross_axis_alignment = AxisAlignment::STRETCH;
                layout_settings.default_flex = 0;

                let layout = window
                    .set_to_box_layout(Some(&layout_settings))
                    .expect("Failed to create the main window layout");

                let mut header_delegate = ExampleTextfieldDelegate::new();
                let mut header = textfield_create(Some(&mut header_delegate))
                    .expect("Failed to create the example text view");

                let header_text = CefString::from(
                    "Example: Websim is running inside this Chromium window.",
                );
                header.set_text(Some(&header_text));
                header.set_read_only(1);
                header.set_focusable(0);

                let font = CefString::from("Segoe UI, 16px");
                header.set_font_list(Some(&font));
                header.set_background_color(0xFFF0F1F3);

                let header_insets = Insets {
                    top: 10,
                    left: 14,
                    bottom: 10,
                    right: 14,
                };
                header.set_insets(Some(&header_insets));

                let mut header_widget = View::from(&header);
                window.add_child_view(Some(&mut header_widget));
                window.add_child_view(Some(&mut browser_view_widget));

                // Keep the text at its preferred height and give the browser all
                // remaining space in the window.
                layout.set_flex_for_view(Some(&mut browser_view_widget), 1);
            } else {
                // Popup and DevTools windows contain only their browser view.
                window.set_to_fill_layout();
                window.add_child_view(Some(&mut browser_view_widget));
            }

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
        fn on_popup_browser_view_created(
            &self,
            _browser_view: Option<&mut BrowserView>,
            popup_browser_view: Option<&mut BrowserView>,
            _is_devtools: i32,
        ) -> i32 {
            // Popup and DevTools windows should show only their own browser content.
            let mut window_delegate = SimpleWindowDelegate::new(
                RefCell::new(popup_browser_view.cloned()),
                self.runtime_style,
                ShowState::NORMAL,
                false,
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
            let use_alloy_style =
                command_line.has_switch(Some(&CefString::from("use-alloy-style"))) != 0;
            let runtime_style = if use_alloy_style {
                RuntimeStyle::ALLOY
            } else {
                RuntimeStyle::DEFAULT
            };

            {
                let mut client = self.client.borrow_mut();
                *client = Some(SimpleHandlerClient::new(SimpleHandler::new(
                    use_alloy_style,
                )));
            }

            let settings = BrowserSettings::default();

            let url = CefString::from(&command_line.switch_value(Some(&CefString::from("url"))))
                .to_string();
            let url = if url.is_empty() {
                "https://websim.com/"
            } else {
                url.as_str()
            };
            let url = CefString::from(url);

            // Use CEF Views by default so the app can place its simple text
            // interface above the embedded Websim BrowserView. --no-views keeps
            // the plain native browser window available for troubleshooting.
            let use_views = command_line.has_switch(Some(&CefString::from("no-views"))) == 0;

            if use_views {
                let mut client = self.default_client();
                let mut delegate = SimpleBrowserViewDelegate::new(runtime_style);
                let browser_view = browser_view_create(
                    client.as_mut(),
                    Some(&url),
                    Some(&settings),
                    None,
                    None,
                    Some(&mut delegate),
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

                let mut delegate = SimpleWindowDelegate::new(
                    RefCell::new(browser_view),
                    runtime_style,
                    initial_show_state,
                    true,
                );
                window_create_top_level(Some(&mut delegate));
            } else {
                let window_info = WindowInfo {
                    runtime_style,
                    ..Default::default()
                };

                #[cfg(target_os = "windows")]
                let window_info = window_info.set_as_popup(Default::default(), "Websim Client");

                let mut client = self.default_client();
                browser_host_create_browser(
                    Some(&window_info),
                    client.as_mut(),
                    Some(&url),
                    Some(&settings),
                    None,
                    None,
                );
            }
        }

        fn default_client(&self) -> Option<Client> {
            self.client.borrow().clone()
        }
    }
}
