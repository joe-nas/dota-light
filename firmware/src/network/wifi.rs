use std::error::Error;

use esp_idf_svc::{
    eventloop::EspSystemEventLoop,
    hal::modem::Modem,
    nvs::EspDefaultNvsPartition,
    wifi::{AuthMethod, BlockingWifi, ClientConfiguration, Configuration, EspWifi},
};

use crate::config::WifiConfig;

pub fn connect(
    modem: Modem<'static>,
    config: &WifiConfig,
) -> Result<BlockingWifi<EspWifi<'static>>, Box<dyn Error>> {
    let sysloop = EspSystemEventLoop::take()?;
    let nvs = EspDefaultNvsPartition::take()?;

    let wifi = EspWifi::new(modem, sysloop.clone(), Some(nvs))?;

    let mut wifi = BlockingWifi::wrap(wifi, sysloop)?;

    let auth_method = if config.password.is_empty() {
        AuthMethod::None
    } else {
        AuthMethod::WPA2Personal
    };

    let configuration = Configuration::Client(ClientConfiguration {
        ssid: config
            .ssid
            .as_str()
            .try_into()
            .map_err(|_| "WiFi SSID too long")?,

        password: config
            .password
            .as_str()
            .try_into()
            .map_err(|_| "WiFi password too long")?,

        auth_method,

        ..Default::default()
    });

    wifi.set_configuration(&configuration)?;

    println!("Starting WiFi...");
    wifi.start()?;

    println!("Connecting to {}...", config.ssid);
    wifi.connect()?;

    println!("Waiting for IP address...");
    wifi.wait_netif_up()?;

    let ip_info = wifi.wifi().sta_netif().get_ip_info()?;

    println!("WiFi connected!");
    println!("IP address: {}", ip_info.ip);

    Ok(wifi)
}
