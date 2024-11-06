use std::sync::{Arc, RwLock};

use gtk::prelude::*;
use relm4::{
    actions::{RelmAction, RelmActionGroup},
    gtk::{self, gdk},
    ComponentParts, SimpleComponent,
};

use crate::{
    app::{AppInput, APP_BROKER},
    tr,
    utils::{main_window::get_main_window, message_broker::ResettableMessageBroker},
};

pub static VIDEO_PLAYER_MENU_BROKER: ResettableMessageBroker<VideoPlayerMenuInput> =
    ResettableMessageBroker::new();

#[derive(Debug)]
pub struct VideoPlayerMenu {
    stream_url: Arc<RwLock<String>>,
}

#[derive(Debug)]
pub enum VideoPlayerMenuInput {
    SetStreamURL(String),
}

relm4::new_action_group!(VideoPlayerMenuGroup, "video_player_menu");
relm4::new_stateless_action!(CopyStreamURLAction, VideoPlayerMenuGroup, "copy_stream_url");
relm4::new_stateless_action!(
    KeyboardShortcutsAction,
    VideoPlayerMenuGroup,
    "keyboard_shortcuts"
);

#[relm4::component(pub)]
impl SimpleComponent for VideoPlayerMenu {
    type Init = ();
    type Input = VideoPlayerMenuInput;
    type Output = ();

    view! {
        gtk::Box {
            gtk::MenuButton {
                set_icon_name: "view-more-symbolic",
                set_menu_model: Some(&menu),
                set_focus_on_click: false,
                set_direction: gtk::ArrowType::Up,
            },
            gtk::Separator { add_css_class: "spacer" },
        }
    }

    menu! {
        menu: {
            &*tr!("borgar-keyboard-shortcuts") => KeyboardShortcutsAction,
            &*tr!("vp-menu-debug") {
                &*tr!("vp-menu-copy-stream-url") => CopyStreamURLAction,
            },
        }
    }

    fn init(
        _init: Self::Init,
        root: Self::Root,
        _sender: relm4::ComponentSender<Self>,
    ) -> relm4::ComponentParts<Self> {
        let model = VideoPlayerMenu {
            stream_url: Arc::default(),
        };

        let widgets = view_output!();

        let mut group = RelmActionGroup::<VideoPlayerMenuGroup>::new();

        let copy_stream_url_action: RelmAction<CopyStreamURLAction> = RelmAction::new_stateless({
            let stream_url = model.stream_url.clone();
            move |_| {
                if let (Some(display), Ok(stream_url)) =
                    (gdk::Display::default(), stream_url.read())
                {
                    display.clipboard().set_text(&stream_url);
                    APP_BROKER.send(AppInput::Toast(
                        tr!("vp-menu-copy-stream-url-toast.success").into(),
                        None,
                    ));
                } else {
                    APP_BROKER.send(AppInput::Toast(
                        tr!("vp-menu-copy-stream-url-toast.fail").into(),
                        None,
                    ));
                }
            }
        });

        let keyboard_shortcuts_action: RelmAction<KeyboardShortcutsAction> =
            RelmAction::new_stateless(move |_| {
                get_main_window()
                    .and_then(|win| win.lookup_action("show-help-overlay"))
                    .expect("Error getting show-help-overlay action")
                    .activate(None);
            });

        group.add_action(keyboard_shortcuts_action);
        group.add_action(copy_stream_url_action);
        group.register_for_widget(root);

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: relm4::ComponentSender<Self>) {
        match message {
            VideoPlayerMenuInput::SetStreamURL(stream_url) => {
                *self.stream_url.write().expect("Failed to set stream URL") = stream_url;
            }
        }
    }
}
