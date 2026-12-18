use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use esp_idf_svc::hal::delay::FreeRtos;
use esp_idf_svc::hal::gpio::PinDriver;
use esp_idf_svc::hal::peripherals::Peripherals;

// feature: wifi
#[cfg(feature = "wifi")]
mod store;
#[cfg(feature = "wifi")]
mod wifi;
// end feature: wifi

// feature: mdns
#[cfg(feature = "mdns")]
mod mdns;
// end feature: mdns

// feature: web
#[cfg(feature = "web")]
mod web;
// end feature: web

// feature: ota
#[cfg(feature = "ota")]
mod ota;
// end feature: ota

fn main() -> anyhow::Result<()> {
    // Required for the ESP-IDF runtime patches to be linked in.
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    log::info!(
        "Booting {} v{}",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION")
    );

    let peripherals = Peripherals::take()?;
    // Shared with the web API when the `web` feature is on.
    let led_on = Arc::new(AtomicBool::new(false));

    // feature: wifi
    #[cfg(feature = "wifi")]
    let _wifi = {
        use esp_idf_svc::eventloop::EspSystemEventLoop;
        use esp_idf_svc::nvs::EspDefaultNvsPartition;

        let sys_loop = EspSystemEventLoop::take()?;
        let nvs = EspDefaultNvsPartition::take()?;
        wifi::connect(peripherals.modem, sys_loop, nvs)?
    };
    // end feature: wifi

    // feature: mdns
    #[cfg(feature = "mdns")]
    let _mdns = mdns::start()?;
    // end feature: mdns

    // feature: web
    #[cfg(feature = "web")]
    let _server = web::start(Arc::clone(&led_on))?;
    // end feature: web

    // feature: ota
    // Booted far enough to serve requests: confirm this image so the bootloader keeps it.
    #[cfg(feature = "ota")]
    ota::mark_valid();
    // end feature: ota

    // LED pin and polarity come from `.env` (LED_PIN, LED_ACTIVE_LOW). Boards differ: many
    // DevKits have the LED on GPIO2, some have none (wire an external one to any free pin).
    let pin: u8 = env!("LED_PIN").trim().parse().unwrap_or(2);
    let active_low = env!("LED_ACTIVE_LOW").trim() == "true";
    log::info!(
        "LED on GPIO{pin} (active {})",
        if active_low { "low" } else { "high" }
    );
    // SAFETY: nothing else in this firmware claims a GPIO, and `peripherals.pins` is not used again.
    let mut led = PinDriver::output(unsafe { esp_idf_svc::hal::gpio::AnyIOPin::steal(pin) })?;

    loop {
        // With the web UI the LED follows the API; without it the LED just blinks.
        #[cfg(feature = "web")]
        led.set_level((led_on.load(Ordering::Relaxed) != active_low).into())?;
        #[cfg(not(feature = "web"))]
        {
            let next = !led_on.fetch_not(Ordering::Relaxed);
            led.set_level((next != active_low).into())?;
            log::info!("LED is {}", if next { "ON" } else { "OFF" });
        }
        FreeRtos::delay_ms(if cfg!(feature = "web") { 100 } else { 1000 });
    }
}
