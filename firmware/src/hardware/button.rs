use esp_idf_svc::hal::gpio::{Input, PinDriver};

pub struct Button<'a> {
    pin: PinDriver<'a, Input>,
    was_pressed: bool,
}

impl<'a> Button<'a> {
    pub fn new(pin: PinDriver<'a, Input>) -> Self {
        Self {
            pin,
            was_pressed: false,
        }
    }

    pub fn is_pressed(&self) -> bool {
        self.pin.is_low()
    }

    pub fn just_pressed(&mut self) -> bool {
        let is_pressed = self.is_pressed();

        let pressed = is_pressed && !self.was_pressed;

        self.was_pressed = is_pressed;

        pressed
    }
}
