mod config;
mod hardware;
mod network;

use std::{sync::mpsc, thread};

use embassy_time as _;

use esp_idf_svc::hal::{
    gpio::{PinDriver, Pull},
    i2c::{I2cConfig, I2cDriver},
    peripherals::Peripherals,
    units::Hertz,
};

use config::AppConfig;

use hardware::button::Button;
use hardware::display::Display;
use hardware::light::Light;

use network::mqtt::{Mqtt, MqttEvent};
use network::wifi;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    // Configuration
    let config = AppConfig::load();

    println!("Configuration: {:#?}", config);

    // Hardware initialization
    let peripherals = Peripherals::take()?;

    // OLED display
    let i2c_config = I2cConfig::new().baudrate(Hertz(100_000));

    let i2c = I2cDriver::new(
        peripherals.i2c0,
        peripherals.pins.gpio5,
        peripherals.pins.gpio6,
        &i2c_config,
    )?;

    let mut display = Display::new(i2c)?;

    display.show("DOTA", "Messenger")?;

    // Button
    let button_pin = PinDriver::input(peripherals.pins.gpio9, Pull::Up)?;

    let mut button = Button::new(button_pin);

    // Light
    let led_pin = PinDriver::output(peripherals.pins.gpio4)?;

    let mut light = Light::new(led_pin, config.light.blink_interval)?;

    // WiFi initialization
    display.show("WiFi", "Connecting")?;

    let _wifi = wifi::connect(peripherals.modem, &config.wifi)?;

    display.show("WiFi", "Connected")?;

    // MQTT initialization
    let (tx, rx) = mpsc::channel::<MqttEvent>();

    let mut mqtt = Mqtt::new(tx, &config.mqtt, &config.device.player_id)?;

    let mut mqtt_connected = false;

    display.show("MQTT", "Connecting")?;

    println!("Dota Messenger started!");

    // Application loop
    loop {
        while let Ok(event) = rx.try_recv() {
            match event {
                MqttEvent::Connected => {
                    println!("MQTT connected!");

                    mqtt.subscribe()?;
                    mqtt_connected = true;

                    display.show("DOTA", "Online")?;
                }

                MqttEvent::Disconnected => {
                    println!("MQTT disconnected!");

                    mqtt_connected = false;

                    display.show("MQTT", "Offline")?;
                }

                MqttEvent::AlertReceived => {
                    println!("Alert received!");

                    display.show("DOTA", "Ready?")?;

                    light.blink(config.light.blink_duration)?;
                }
            }
        }

        if button.just_pressed() {
            if mqtt_connected {
                println!("Publishing alert!");

                mqtt.publish_alert()?;

                display.show("DOTA", "Alert sent")?;
            } else {
                println!("MQTT unavailable");

                display.show("MQTT", "Offline")?;
            }
        }

        light.update()?;

        thread::sleep(config.polling_interval);
    }
}
