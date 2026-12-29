use std::sync::mpsc::Sender;

use esp_idf_svc::{
    mqtt::client::{EspMqttClient, EventPayload, MqttClientConfiguration, QoS},
    sys::EspError,
};

const BROKER_URL: &str = "mqtt://host.wokwi.internal:1883";
const CLIENT_ID: &str = "jonas";
const PUBLISH_TOPIC: &str = "dota/alert/jonas";
const SUBSCRIBE_TOPIC: &str = "dota/alert/+";

#[derive(Debug)]
pub enum MqttEvent {
    Connected,
    Disconnected,
    AlertReceived,
}

pub struct Mqtt {
    client: EspMqttClient<'static>,
}

impl Mqtt {
    pub fn new(sender: Sender<MqttEvent>) -> Result<Self, EspError> {
        let config = MqttClientConfiguration {
            client_id: Some(CLIENT_ID),
            ..Default::default()
        };

        let client =
            EspMqttClient::new_cb(BROKER_URL, &config, move |event| match event.payload() {
                EventPayload::Connected(_) => {
                    let _ = sender.send(MqttEvent::Connected);
                }

                EventPayload::Disconnected => {
                    let _ = sender.send(MqttEvent::Disconnected);
                }

                EventPayload::Received {
                    topic: Some(topic),
                    data,
                    ..
                } => {
                    println!("Received message on {}", topic);

                    if topic != PUBLISH_TOPIC && data == b"READY_CHECK" {
                        let _ = sender.send(MqttEvent::AlertReceived);
                    }
                }

                EventPayload::Error(error) => {
                    println!("MQTT error: {:?}", error);
                }

                _ => {}
            })?;

        Ok(Self { client })
    }

    pub fn subscribe(&mut self) -> Result<(), EspError> {
        self.client.subscribe(SUBSCRIBE_TOPIC, QoS::AtLeastOnce)?;

        Ok(())
    }

    pub fn publish_alert(&mut self) -> Result<(), EspError> {
        self.client
            .enqueue(PUBLISH_TOPIC, QoS::AtLeastOnce, false, b"READY_CHECK")?;

        Ok(())
    }
}
