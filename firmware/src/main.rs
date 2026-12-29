mod hardware;
mod network;

use std::{sync::mpsc, thread, time::Duration};

use embassy_time as _;

use esp_idf_svc::hal::gpio::{PinDriver, Pull};
use esp_idf_svc::hal::peripherals::Peripherals;

use hardware::button::Button;
use hardware::light::Light;

use network::mqtt::{Mqtt, MqttEvent};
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

    let (tx, rx) = mpsc::channel::<MqttEvent>();

    let mut mqtt = Mqtt::new(tx)?;

    let mut mqtt_connected = false;

    println!("Dota Messenger started!");

    loop {
        while let Ok(event) = rx.try_recv() {
            match event {
                MqttEvent::Connected => {
                    println!("MQTT connected!");

                    mqtt.subscribe()?;
                    mqtt_connected = true;
                }

                MqttEvent::Disconnected => {
                    println!("MQTT disconnected!");

                    mqtt_connected = false;
                }

                MqttEvent::AlertReceived => {
                    println!("Alert received!");

                    light.blink(BLINK_DURATION)?;
                }
            }
        }

        if button.just_pressed() {
            if mqtt_connected {
                println!("Publishing alert!");

                mqtt.publish_alert()?;
            } else {
                println!("MQTT unavailable");
            }
        }

        light.update()?;

        thread::sleep(POLLING_INTERVAL);
    }
}
