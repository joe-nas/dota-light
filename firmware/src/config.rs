use std::time::Duration;

#[derive(Debug)]
pub struct AppConfig {
    pub device: DeviceConfig,
    pub wifi: WifiConfig,
    pub mqtt: MqttConfig,
    pub light: LightConfig,
    pub polling_interval: Duration,
}

#[derive(Debug)]
pub struct DeviceConfig {
    pub player_id: String,
}

pub struct WifiConfig {
    pub ssid: String,
    pub password: String,
}

#[derive(Debug)]
pub struct MqttConfig {
    pub broker_url: String,
    pub topic_prefix: String,
}

#[derive(Debug)]
pub struct LightConfig {
    pub blink_duration: Duration,
    pub blink_interval: Duration,
}

impl std::fmt::Debug for WifiConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WifiConfig")
            .field("ssid", &self.ssid)
            .field("password", &"[REDACTED]")
            .finish()
    }
}

impl AppConfig {
    pub fn load() -> Self {
        Self {
            device: DeviceConfig {
                player_id: option_env!("PLAYER_ID").unwrap_or("jonas").to_owned(),
            },

            wifi: WifiConfig {
                ssid: option_env!("WIFI_SSID").unwrap_or("Wokwi-GUEST").to_owned(),

                password: option_env!("WIFI_PASSWORD").unwrap_or("").to_owned(),
            },

            mqtt: MqttConfig {
                broker_url: option_env!("MQTT_BROKER_URL")
                    .unwrap_or("mqtt://host.wokwi.internal:1883")
                    .to_owned(),

                topic_prefix: option_env!("MQTT_TOPIC_PREFIX")
                    .unwrap_or("dota")
                    .to_owned(),
            },

            light: LightConfig {
                blink_duration: Duration::from_secs(5),
                blink_interval: Duration::from_millis(250),
            },

            polling_interval: Duration::from_millis(20),
        }
    }
}

impl MqttConfig {
    pub fn publish_topic(&self, player_id: &str) -> String {
        format!("{}/alert/{}", self.topic_prefix, player_id)
    }

    pub fn subscribe_topic(&self) -> String {
        format!("{}/alert/+", self.topic_prefix)
    }
}
