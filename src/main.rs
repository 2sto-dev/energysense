use anyhow::{Context, Result};
use dotenvy::dotenv;
use serde_json::json;
use std::env;
use tokio::time::{sleep, Duration, Instant};

mod backoff;
mod metrics;
mod modbus;
mod mqtt;

mod tensiune_ca;
mod curent_ca;
mod tensiune_cc;
mod curent_cc;
mod baterie;
mod consum_casa;

use backoff::Backoff;
use metrics::{Metric, RegisterDef};
use modbus::ModbusClient;
use mqtt::{MqttConfig, MqttPublisher};

fn env_s(key: &str) -> Result<String> {
    env::var(key).with_context(|| format!("Lipsește variabila: {key}"))
}

fn env_u16(key: &str) -> Result<u16> {
    env_s(key)?
        .parse::<u16>()
        .with_context(|| format!("Nu pot parsa {key} ca u16"))
}

fn env_u8(key: &str) -> Result<u8> {
    env_s(key)?
        .parse::<u8>()
        .with_context(|| format!("Nu pot parsa {key} ca u8"))
}

fn env_u64(key: &str) -> Result<u64> {
    env_s(key)?
        .parse::<u64>()
        .with_context(|| format!("Nu pot parsa {key} ca u64"))
}
eprintln!("[cfg] MODBUS {}:{} slave={}", modbus_host, modbus_port, modbus_slave);
eprintln!("[cfg] MQTT {}:{} user={}", mqtt_cfg.host, mqtt_cfg.port, mqtt_cfg.username);
eprintln!("[cfg] TOPIC_PREFIX={}", topic_prefix);



fn mk_topic(prefix: &str, sub: &str) -> String {
    format!("{}/{}", prefix.trim_end_matches('/'), sub.trim_start_matches('/'))
}

fn all_registers() -> Vec<RegisterDef> {
    let mut v = Vec::new();
    v.extend(tensiune_cc::defs());
    v.extend(curent_cc::defs());
    v.extend(tensiune_ca::defs());
    v.extend(curent_ca::defs());
    v.extend(baterie::defs());
    v.extend(consum_casa::defs());
    v
}

fn get_val(metrics: &[Metric], key: &str) -> Option<f64> {
    metrics.iter().find(|m| m.key == key).map(|m| m.value)
}

async fn connect_modbus_loop(host: &str, port: u16, slave: u8) -> ModbusClient {
    let mut bo = Backoff::new(1, 30);
    loop {
        match ModbusClient::connect(host, port, slave).await {
            Ok(c) => return c,
            Err(e) => {
                eprintln!(
                    "[modbus] connect failed (retry in {}s): {:#}",
                    bo.current_secs(),
                    e
                );
                bo.wait().await;
            }
        }
    }
}

async fn connect_mqtt_loop(cfg: MqttConfig) -> MqttPublisher {
    let mut bo = Backoff::new(1, 30);
    loop {
        match MqttPublisher::connect(cfg.clone()) {
            Ok(p) => return p,
            Err(e) => {
                eprintln!(
                    "[mqtt] connect failed (retry in {}s): {:#}",
                    bo.current_secs(),
                    e
                );
                bo.wait().await;
            }
        }
    }
}

/// Încearcă publish; dacă eșuează => invalidează MQTT (mqtt=None).
/// Returnează true dacă a publicat cu succes.
async fn publish_or_invalidate(mqtt: &mut Option<MqttPublisher>, topic: &str, payload: &str) -> bool {
    match mqtt.as_ref() {
        Some(p) => {
            if p.publish_json(topic, payload).await.is_ok() {
                true
            } else {
                *mqtt = None;
                false
            }
        }
        None => false,
    }
}

/// Best-effort pentru erori: dacă MQTT e down, nu blocăm execuția.
async fn publish_error_best_effort(mqtt: &mut Option<MqttPublisher>, topic: &str, payload: &str) {
    let _ = publish_or_invalidate(mqtt, topic, payload).await;
}

#[tokio::main]
async fn main() -> Result<()> {
    let _ = dotenv();

    // ---- ENV ----
    let modbus_host = env_s("MODBUS_HOST")?;
    let modbus_port = env_u16("MODBUS_PORT")?;
    let modbus_slave = env_u8("MODBUS_SLAVE")?;

    let mqtt_host = env_s("MQTT_HOST")?;
    let mqtt_port = env_u16("MQTT_PORT")?;
    let mqtt_user = env_s("MQTT_USER")?;
    let mqtt_pass = env_s("MQTT_PASS")?;

    let topic_prefix = env_s("TOPIC_PREFIX")?;
    let publish_interval = env_u64("PUBLISH_INTERVAL_SECS").unwrap_or(5);

    // ---- defs ----
    let regs = all_registers();

    // ---- configs ----
    let mqtt_cfg = MqttConfig {
        client_id: "sun2000_10ktl_m1_rust_batch".to_string(),
        host: mqtt_host,
        port: mqtt_port,
        username: mqtt_user,
        password: mqtt_pass,
    };

    // ---- initial connect (with retry) ----
    let mut mb: Option<ModbusClient> =
        Some(connect_modbus_loop(&modbus_host, modbus_port, modbus_slave).await);
    let mut mqtt: Option<MqttPublisher> = Some(connect_mqtt_loop(mqtt_cfg.clone()).await);

    // ---- energy integration ----
    let mut last = Instant::now();
    let mut house_energy_kwh_est: f64 = 0.0;

    loop {
        // Reconnect MQTT dacă e None
        if mqtt.is_none() {
            mqtt = Some(connect_mqtt_loop(mqtt_cfg.clone()).await);
        }

        // Reconnect Modbus dacă e None
        if mb.is_none() {
            mb = Some(connect_modbus_loop(&modbus_host, modbus_port, modbus_slave).await);
        }

        let err_topic = mk_topic(&topic_prefix, "status/error");

        // 1) Batch read map
        let reg_map = match mb.as_mut().unwrap().read_register_map(&regs).await {
            Ok(m) => m,
            Err(e) => {
                let payload = json!({
                    "source": "modbus",
                    "error": format!("{e:#}")
                })
                .to_string();

                publish_error_best_effort(&mut mqtt, &err_topic, &payload).await;

                // forțează reconnect Modbus la următoarea iterație
                mb = None;
                sleep(Duration::from_secs(1)).await;
                continue;
            }
        };

        // 2) Decode values from map
        let mut out: Vec<Metric> = Vec::with_capacity(regs.len());
        for d in &regs {
            let topic = mk_topic(&topic_prefix, d.subtopic);
            match ModbusClient::value_from_map(d, &reg_map) {
                Ok(val) => out.push(Metric {
                    key: d.key,
                    topic,
                    value: val,
                    unit: d.unit,
                }),
                Err(e) => {
                    let payload = json!({
                        "source": "decode",
                        "key": d.key,
                        "reg": d.reg,
                        "error": format!("{e:#}")
                    })
                    .to_string();
                    publish_error_best_effort(&mut mqtt, &err_topic, &payload).await;
                }
            }
        }

        // 3) Derived metrics
        let pv_w = get_val(&out, "pv_active_power_w").unwrap_or(0.0);
        let grid_signed_w = get_val(&out, "grid_power_w_signed").unwrap_or(0.0);
        let batt_w = get_val(&out, "battery_power_w").unwrap_or(0.0);

        let grid_export_w = grid_signed_w.max(0.0);
        let grid_import_w = (-grid_signed_w).max(0.0);
        let batt_charge_w = batt_w.max(0.0);
        let batt_discharge_w = (-batt_w).max(0.0);

        // house = pv + import - export - charge + discharge
        let house_w = pv_w + grid_import_w - grid_export_w - batt_charge_w + batt_discharge_w;

        // integrate to kWh
        let now = Instant::now();
        let dt_s = (now - last).as_secs_f64();
        last = now;
        house_energy_kwh_est += (house_w.max(0.0) * dt_s) / 3_600_000.0;

        // 4) Publish derived
        let derived = [
            ("grid/export_power_w", grid_export_w, "W"),
            ("grid/import_power_w", grid_import_w, "W"),
            ("house/power_w", house_w, "W"),
            ("house/energy_estimated_kwh", house_energy_kwh_est, "kWh"),
        ];

        for (sub, val, unit) in derived {
            let topic = mk_topic(&topic_prefix, sub);
            let payload = json!({ "value": val, "unit": unit }).to_string();
            if !publish_or_invalidate(&mut mqtt, &topic, &payload).await {
                break;
            }
        }

        // 5) Publish individual metrics
        if mqtt.is_some() {
            for m in &out {
                let payload = json!({ "value": m.value, "unit": m.unit }).to_string();
                if !publish_or_invalidate(&mut mqtt, &m.topic, &payload).await {
                    break;
                }
            }
        }

        // 6) Snapshot
        if mqtt.is_some() {
            let snapshot_topic = mk_topic(&topic_prefix, "snapshot");
            let snapshot = json!({
                "ts_unix": unix_ts(),
                "slave": modbus_slave,
                "modbus_host": modbus_host,
                "metrics": out,
                "derived": {
                    "grid_export_power_w": grid_export_w,
                    "grid_import_power_w": grid_import_w,
                    "house_power_w": house_w,
                    "house_energy_estimated_kwh": house_energy_kwh_est
                }
            })
            .to_string();

            let _ = publish_or_invalidate(&mut mqtt, &snapshot_topic, &snapshot).await;
        }

        sleep(Duration::from_secs(publish_interval)).await;
    }
}

fn unix_ts() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
