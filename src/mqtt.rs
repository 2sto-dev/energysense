use anyhow::{Context, Result};
use rumqttc::{AsyncClient, MqttOptions, QoS};
use tokio::task;

#[derive(Clone)]
pub struct MqttConfig {
    pub client_id: String,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
}

pub struct MqttPublisher {
    client: AsyncClient,
}

impl MqttPublisher {
    pub fn connect(cfg: MqttConfig) -> Result<Self> {
        let mut opts = MqttOptions::new(&cfg.client_id, &cfg.host, cfg.port);
        opts.set_keep_alive(std::time::Duration::from_secs(30));
        opts.set_credentials(&cfg.username, &cfg.password);

        let (client, mut eventloop) = AsyncClient::new(opts, 50);

        task::spawn(async move {
            loop {
                let _ = eventloop.poll().await;
            }
        });

        Ok(Self { client })
    }

    pub async fn publish_json(&self, topic: &str, payload_json: &str) -> Result<()> {
        self.client
            .publish(topic, QoS::AtLeastOnce, false, payload_json)
            .await
            .with_context(|| format!("Publish MQTT topic={topic}"))?;
        Ok(())
    }
}
