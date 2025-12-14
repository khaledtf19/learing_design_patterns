pub trait Button {
    fn render(&self);
    fn on_click(&self);
}

pub trait Dialog {
    fn ceate_button(&self) -> Box<dyn Button>;

    fn render(&self) {
        let button = self.ceate_button();
        button.render();
    }

    fn refresh(&self) {
        println!("Dialog - Refresh");
    }
}
