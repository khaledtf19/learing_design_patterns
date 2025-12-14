use crate::factory_method::dialog::gui::{Button, Dialog};

pub struct HtmlButton;

impl Button for HtmlButton {
    fn render(&self) {
        println!("<button>Test Button</button>")
    }
    fn on_click(&self) {
        println!("Click! Button says - 'Hello World!'");
    }
}

pub struct HtmlDialog;

impl Dialog for HtmlDialog {
    fn ceate_button(&self) -> Box<dyn Button> {
        Box::new(HtmlButton)
    }
}
