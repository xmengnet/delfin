use std::time::Duration;

use adw::prelude::*;
use gtk::gdk;
use relm4::{prelude::*, JoinHandle};
use uuid::Uuid;

use crate::{
    config::Server,
    jellyfin_api::api::user::{
        authenticate_by_pin_authenticate, authenticate_by_pin_connect, authenticate_by_pin_init,
        AuthenticateByNameRes,
    },
};

#[derive(Debug)]
pub(crate) struct QuickConnectSignIn {
    handle: JoinHandle<()>,
    quick_connect_code: Option<String>,
}

#[derive(Debug)]
pub(crate) enum QuickConnectSignInInput {
    SetQuickConnectCode(String),
    AccountAdded(AuthenticateByNameRes),
    CopyCodeToClipboard,
}

#[derive(Debug)]
pub(crate) enum QuickConnectSignInOutput {
    AccountAdded(AuthenticateByNameRes),
    Toast(String, u32),
}

#[relm4::component(pub(crate))]
impl Component for QuickConnectSignIn {
    type Init = (Server, Uuid);
    type Input = QuickConnectSignInInput;
    type Output = QuickConnectSignInOutput;
    type CommandOutput = ();

    view! {
        adw::NavigationPage {
            set_title: "Quick Connect",

            adw::ToolbarView {
                add_top_bar = &adw::HeaderBar::default(),

                gtk::Box::new(gtk::Orientation::Vertical, 20) {
                    set_valign: gtk::Align::Center,

                    gtk::Label::new(Some("Enter the following code to quick connect:")),

                    #[transition = "Crossfade"]
                    if let Some(code) = model.quick_connect_code.as_ref() {
                        gtk::Box {
                            set_halign: gtk::Align::Center,
                            set_spacing: 8,

                            gtk::Label {
                                add_css_class: "title-1",
                                #[watch]
                                set_label: &code,
                            },

                            gtk::Button::from_icon_name("copy") {
                                add_css_class: "circular",
                                set_tooltip: "Copy code to clipboard",
                                connect_clicked[sender] => move |_| {
                                    sender.input(QuickConnectSignInInput::CopyCodeToClipboard);
                                },
                            },
                        }
                    } else {
                        gtk::Spinner {
                            set_spinning: true,
                        }
                    },
                },
            }
        }
    }

    fn init(
        init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let (server, device_id) = init;

        let model = QuickConnectSignIn {
            handle: begin_quick_connect(&sender, &server, device_id),
            quick_connect_code: None,
        };

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            QuickConnectSignInInput::SetQuickConnectCode(code) => {
                self.quick_connect_code = Some(code);
            }
            QuickConnectSignInInput::AccountAdded(account) => {
                sender
                    .output(QuickConnectSignInOutput::AccountAdded(account))
                    .unwrap();
            }
            QuickConnectSignInInput::CopyCodeToClipboard => {
                if let (Some(code), Some(display)) =
                    (&self.quick_connect_code, gdk::Display::default())
                {
                    display.clipboard().set_text(code);
                    sender
                        .output(QuickConnectSignInOutput::Toast(
                            "Code copied to clipboard".into(),
                            2,
                        ))
                        .unwrap();
                }
            }
        }
    }

    fn shutdown(&mut self, _widgets: &mut Self::Widgets, _output: relm4::Sender<Self::Output>) {
        self.handle.abort();
    }
}

fn begin_quick_connect(
    sender: &ComponentSender<QuickConnectSignIn>,
    server: &Server,
    device_id: Uuid,
) -> JoinHandle<()> {
    let sender = sender.clone();
    let url = server.url.clone();
    relm4::spawn(async move {
        let auth_info = match authenticate_by_pin_init(&url, &device_id).await {
            Ok(auth_info) => auth_info,
            Err(err) => {
                sender
                    .output(QuickConnectSignInOutput::Toast(err.to_string(), 3))
                    .unwrap();
                return;
            }
        };

        sender.input(QuickConnectSignInInput::SetQuickConnectCode(auth_info.code));

        let secret = loop {
            match authenticate_by_pin_connect(&url, &device_id, &auth_info.secret).await {
                Ok(quick_connect_res) => {
                    if quick_connect_res.authenticated {
                        break quick_connect_res.secret;
                    }
                }
                Err(err) => {
                    sender
                        .output(QuickConnectSignInOutput::Toast(err.to_string(), 3))
                        .unwrap();
                    return;
                }
            }
            tokio::time::sleep(Duration::from_secs(3)).await;
        };

        match authenticate_by_pin_authenticate(&url, &device_id, &secret).await {
            Ok(account) => {
                sender.input(QuickConnectSignInInput::AccountAdded(account));
            }
            Err(err) => {
                sender
                    .output(QuickConnectSignInOutput::Toast(err.to_string(), 3))
                    .unwrap();
                #[allow(clippy::needless_return)]
                return;
            }
        };
    })
}
