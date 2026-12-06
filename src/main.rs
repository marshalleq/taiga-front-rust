mod api;
mod app;
mod icons;
mod pages;

use app::App;

fn main() {
    dioxus::launch(App);
}
