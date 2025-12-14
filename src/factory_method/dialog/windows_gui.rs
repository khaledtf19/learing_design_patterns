use crate::factory_method::dialog::gui::{Button, Dialog};

pub struct WindowsButton;

impl Button for WindowsButton {
    fn render(&self) {
        println!("Drawing a Windows button");
        self.on_click();
    }

    fn on_click(&self) {
        println!("Click! Hello, Windows!");
    }
}

pub struct WindowsDilaog;

impl Dialog for WindowsDilaog {
    fn ceate_button(&self) -> Box<dyn Button> {
        Box::new(WindowsButton)
    }
}
