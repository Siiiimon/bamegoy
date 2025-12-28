use crate::app::BamegoyApp;

pub mod app;
pub mod emulator;

fn main() {
    let mut app = BamegoyApp::new();
    app.run();
}
