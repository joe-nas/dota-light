mod hardware;
mod network;

use std::{thread, time::Duration};

use esp_idf_svc::hal::gpio::{PinDriver, Pull};
use esp_idf_svc::hal::peripherals::Peripherals;

use hardware::button::Button;
use hardware::light::Light;

use network::wifi;

const BLINK_DURATION: Duration = Duration::from_secs(5);
const BLINK_INTERVAL: Duration = Duration::from_millis(250);
const POLLING_INTERVAL: Duration = Duration::from_millis(20);

fn main() -> Result<(), Box<dyn std::error::Error>> {
    esp_idf_svc::sys::link_patches();

    esp_idf_svc::log::EspLogger::initialize_default();

    let peripherals = Peripherals::take()?;

    let button_pin = PinDriver::input(peripherals.pins.gpio3, Pull::Up)?;

    let led_pin = PinDriver::output(peripherals.pins.gpio4)?;

    let mut button = Button::new(button_pin);
    let mut light = Light::new(led_pin, BLINK_INTERVAL)?;

    let _wifi = wifi::connect(peripherals.modem)?;

    println!("Dota Messenger started!");

    loop {
        if button.just_pressed() {
            println!("Button pressed!");

            light.blink(BLINK_DURATION)?;
        }

        light.update()?;

        thread::sleep(POLLING_INTERVAL);
    }
}
