mod api;
mod app;
mod icons;
mod pages;
mod timeline;

use app::App;

fn main() {
    dioxus::launch(App);
}
