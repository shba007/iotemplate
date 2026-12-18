//! Wi-Fi station. Credentials come from `.env` (WIFI_SSID / WIFI_PASSWORD) via build.rs.

use anyhow::Result;
use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::modem::Modem;
use esp_idf_svc::nvs::EspDefaultNvsPartition;
use esp_idf_svc::wifi::{AuthMethod, BlockingWifi, ClientConfiguration, Configuration, EspWifi};

const WIFI_SSID: &str = env!("WIFI_SSID");
const WIFI_PASSWORD: &str = env!("WIFI_PASSWORD");

/// Connect to the configured access point and wait until DHCP hands out an address.
/// Keep the returned handle alive: dropping it disconnects.
pub fn connect(
    modem: Modem<'static>,
    sys_loop: EspSystemEventLoop,
    nvs: EspDefaultNvsPartition,
) -> Result<BlockingWifi<EspWifi<'static>>> {
    if WIFI_SSID.is_empty() {
        anyhow::bail!("WIFI_SSID is empty: copy .env.example to .env and rebuild");
    }

    let mut wifi = BlockingWifi::wrap(EspWifi::new(modem, sys_loop.clone(), Some(nvs))?, sys_loop)?;

    let auth_method = if WIFI_PASSWORD.is_empty() {
        AuthMethod::None
    } else {
        AuthMethod::WPA2Personal
    };

    wifi.set_configuration(&Configuration::Client(ClientConfiguration {
        ssid: WIFI_SSID.try_into().expect("WIFI_SSID exceeds 32 bytes"),
        password: WIFI_PASSWORD
            .try_into()
            .expect("WIFI_PASSWORD exceeds 64 bytes"),
        auth_method,
        ..Default::default()
    }))?;

    wifi.start()?;
    log::info!("Wi-Fi started, connecting to '{WIFI_SSID}'...");
    wifi.connect()?;
    wifi.wait_netif_up()?;

    let ip_info = wifi.wifi().sta_netif().get_ip_info()?;
    log::info!("Wi-Fi connected, IP: {}", ip_info.ip);
    Ok(wifi)
}
