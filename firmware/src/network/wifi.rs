use esp_idf_svc::{
    eventloop::EspSystemEventLoop,
    hal::modem::Modem,
    nvs::EspDefaultNvsPartition,
    wifi::{
        AuthMethod,
        BlockingWifi,
        ClientConfiguration,
        Configuration,
        EspWifi,
    },
};

use std::error::Error;

const SSID: &str = "Wokwi-GUEST";

pub fn connect(
    modem: Modem<'static>,
) -> Result<BlockingWifi<EspWifi<'static>>, Box<dyn Error>> {

    let sysloop = EspSystemEventLoop::take()?;
    let nvs = EspDefaultNvsPartition::take()?;

    let wifi = EspWifi::new(
        modem,
        sysloop.clone(),
        Some(nvs),
    )?;

    let mut wifi = BlockingWifi::wrap(wifi, sysloop)?;

    let configuration = Configuration::Client(
        ClientConfiguration {
            ssid: SSID.try_into().expect("Invalid SSID"),
            auth_method: AuthMethod::None,
            ..Default::default()
        },
    );

    wifi.set_configuration(&configuration)?;

    println!("Starting WiFi...");
    wifi.start()?;

    println!("Connecting to {}...", SSID);
    wifi.connect()?;

    println!("Waiting for IP address...");
    wifi.wait_netif_up()?;

    let ip_info = wifi.wifi().sta_netif().get_ip_info()?;

    println!("WiFi connected!");
    println!("IP address: {}", ip_info.ip);

    Ok(wifi)
}