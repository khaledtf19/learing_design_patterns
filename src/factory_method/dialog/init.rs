use crate::factory_method::dialog::{
    gui::Dialog, html_gui::HtmlDialog, windows_gui::WindowsDilaog,
};

pub fn initialize() -> &'static dyn Dialog {
    if cfg!(windows) {
        println!("-- Windows detected, creating Windows GUI --");
        &WindowsDilaog
    } else {
        println!("-- No OS detected, creating the HTML GUI --");
        &HtmlDialog
    }
}
