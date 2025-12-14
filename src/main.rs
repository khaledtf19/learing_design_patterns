use crate::factory_method::dialog::init;

mod factory_method {
    pub mod dialog;
}

fn main() {
    let dialog = init::initialize();
    dialog.render();
    dialog.refresh();
}
