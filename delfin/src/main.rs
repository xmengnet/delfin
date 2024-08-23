use std::fmt::Debug;

use delfin::{
    app::{App, APP_BROKER},
    meson_config::{APP_ID, RESOURCES},
};
use gtk::gio;
use gtk::gio::glib::Bytes;
use relm4::{gtk, RelmApp};
use tracing::log::LevelFilter;

fn main() {
    env_logger::builder()
        .filter_level(LevelFilter::Warn)
        .parse_default_env()
        .init();

    #[cfg(feature = "gst")]
    {
        video_player_gst::init_gst();
    }

    load_resources();

    let app = RelmApp::new(APP_ID);
    relm4_icons::initialize_icons();
    load_css(&app);
    app.with_broker(&APP_BROKER).run::<App>(());
}

fn load_css<T: Debug>(app: &RelmApp<T>) {
    let css = include_str!(concat!(env!("OUT_DIR"), "/app.css"));
    app.set_global_css(css);
}

fn load_resources() {
    let res = gio::Resource::from_data(&Bytes::from_static(RESOURCES))
        .expect("Incorrect resources.gresource");
    gio::resources_register(&res);
}
