use adw::prelude::*;
use gtk::gdk;
use relm4::prelude::*;
use uuid::Uuid;

use crate::{
    config::Server,
    jellyfin_api::api::user::{authenticate_by_pin, authenticate_pin_init, AuthenticateByNameRes},
};

#[derive(Debug)]
pub(crate) struct QuickConnectSignIn {
    server: Server,
    quick_connect_code: Option<String>,
}

#[derive(Debug)]
pub(crate) enum QuickConnectSignInInput {
    SetQuickConnectCode(String),
    CopyCodeToClipboard,
}

#[derive(Debug)]
pub(crate) enum QuickConnectSignInOutput {
    AccountAdded(AuthenticateByNameRes),
    CancelQuickConnect,
    Toast(String, u32),
}

#[derive(Debug)]
pub(crate) enum QuickConnectSignInCommandOutput {
    SignInSuccess(AuthenticateByNameRes),
    SignInFail(anyhow::Error),
}

#[relm4::component(pub(crate))]
impl Component for QuickConnectSignIn {
    type Init = (Server, Uuid);
    type Input = QuickConnectSignInInput;
    type Output = QuickConnectSignInOutput;
    type CommandOutput = QuickConnectSignInCommandOutput;

    view! {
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

            gtk::Button::with_label("Cancel") {
                add_css_class: "pill",
                add_css_class: "destructive-action",
                set_halign: gtk::Align::Center,

                connect_clicked[sender] => move |_| {
                    sender.output(QuickConnectSignInOutput::CancelQuickConnect).unwrap();
                },
            },
        }
    }

    fn init(
        init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let (server, device_id) = init;

        let model = QuickConnectSignIn {
            server,
            quick_connect_code: None,
        };

        let widgets = view_output!();

        sender.oneshot_command({
            let sender = sender.clone();
            let url = model.server.url.clone();
            async move {
                match authenticate_pin_init(&url, &device_id).await {
                    Ok(auth_info) => {
                        sender.input(QuickConnectSignInInput::SetQuickConnectCode(auth_info.code));
                        match authenticate_by_pin(&url, &device_id, &auth_info.secret).await {
                            Ok(response) => {
                                QuickConnectSignInCommandOutput::SignInSuccess(response)
                            }
                            Err(err) => QuickConnectSignInCommandOutput::SignInFail(err),
                        }
                    }
                    Err(err) => QuickConnectSignInCommandOutput::SignInFail(err),
                }
            }
        });

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            QuickConnectSignInInput::SetQuickConnectCode(code) => {
                self.quick_connect_code = Some(code);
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

    fn update_cmd(
        &mut self,
        message: Self::CommandOutput,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            QuickConnectSignInCommandOutput::SignInSuccess(account) => {
                sender
                    .output(QuickConnectSignInOutput::AccountAdded(account))
                    .unwrap();
            }
            QuickConnectSignInCommandOutput::SignInFail(err) => {
                tracing::error!("Quick connect sign in failed: {err:#?}");
                sender
                    .output(QuickConnectSignInOutput::Toast(err.to_string(), 3))
                    .unwrap();
            }
        }
    }
}
