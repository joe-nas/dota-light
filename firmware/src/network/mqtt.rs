use std::sync::mpsc::Sender;

use esp_idf_svc::{
    mqtt::client::{EspMqttClient, EventPayload, MqttClientConfiguration, QoS},
    sys::EspError,
};

use crate::config::MqttConfig;

#[derive(Debug)]
pub enum MqttEvent {
    Connected,
    Disconnected,
    AlertReceived,
}

pub struct Mqtt {
    client: EspMqttClient<'static>,
    publish_topic: String,
    subscribe_topic: String,
}

impl Mqtt {
    pub fn new(
        sender: Sender<MqttEvent>,
        config: &MqttConfig,
        player_id: &str,
    ) -> Result<Self, EspError> {
        let publish_topic = config.publish_topic(player_id);
        let subscribe_topic = config.subscribe_topic();

        let own_topic = publish_topic.clone();

        let client_config = MqttClientConfiguration {
            client_id: Some(player_id),
            ..Default::default()
        };

        let client =
            EspMqttClient::new_cb(&config.broker_url, &client_config, move |event| match event
                .payload()
            {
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

                    if topic != own_topic.as_str() && data == b"READY_CHECK" {
                        let _ = sender.send(MqttEvent::AlertReceived);
                    }
                }

                EventPayload::Error(error) => {
                    println!("MQTT error: {:?}", error);
                }

                _ => {}
            })?;

        Ok(Self {
            client,
            publish_topic,
            subscribe_topic,
        })
    }

    pub fn subscribe(&mut self) -> Result<(), EspError> {
        self.client
            .subscribe(&self.subscribe_topic, QoS::AtLeastOnce)?;

        Ok(())
    }

    pub fn publish_alert(&mut self) -> Result<(), EspError> {
        self.client
            .enqueue(&self.publish_topic, QoS::AtLeastOnce, false, b"READY_CHECK")?;

        Ok(())
    }
}
