//! Over-the-air updates. `POST /api/ota` with the raw app image as the body and the build-time
//! token in an `X-OTA-Token` header; the board writes the inactive slot, switches to it and
//! reboots. `scripts/dev.sh ota` does all of that for you.
//!
//! Fail closed: with an empty or placeholder `OTA_TOKEN` (see `.env`) the endpoint refuses everything.

use anyhow::{anyhow, Result};
use esp_idf_svc::http::server::EspHttpServer;
use esp_idf_svc::http::Method;
use esp_idf_svc::io::{Read, Write};
use esp_idf_svc::ota::EspOta;

const TOKEN: &str = env!("OTA_TOKEN");

/// A token is usable when it is set and is not the `.env.example` placeholder.
const fn usable(token: &str) -> bool {
    let t = token.as_bytes();
    let placeholder = b"change-me";
    if t.is_empty() {
        return false;
    }
    if t.len() != placeholder.len() {
        return true;
    }
    let mut i = 0;
    while i < t.len() {
        if t[i] != placeholder[i] {
            return true;
        }
        i += 1;
    }
    false
}
const ENABLED: bool = usable(TOKEN);

/// Constant-time comparison so response timing does not leak the token.
fn same(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// Tell the bootloader this image works. Call once the app is up (Wi-Fi connected, server running).
pub fn mark_valid() {
    if let Ok(mut ota) = EspOta::new() {
        let _ = ota.mark_running_slot_valid();
    }
}

fn receive<R: Read>(body: &mut R, buf: &mut [u8]) -> Result<Vec<u8>>
where
    R::Error: core::fmt::Debug,
{
    // Only used for the first chunk (image header sanity check).
    let n = body.read(buf).map_err(|e| anyhow!("read: {e:?}"))?;
    Ok(buf[..n].to_vec())
}

pub fn register(server: &mut EspHttpServer<'static>) -> Result<()> {
    if !ENABLED {
        log::warn!("OTA disabled: set OTA_TOKEN in .env (not empty, not 'change-me') and rebuild");
    }
    server.fn_handler("/api/ota", Method::Post, |mut req| {
        let authorized = ENABLED
            && req
                .header("X-OTA-Token")
                .is_some_and(|t| same(t.as_bytes(), TOKEN.as_bytes()));
        if !authorized {
            let mut resp = req.into_response(401, Some("Unauthorized"), &[])?;
            resp.write_all(b"unauthorized")?;
            return Ok::<(), anyhow::Error>(());
        }

        let mut buf = [0u8; 2048];
        let first = receive(&mut req, &mut buf)?;
        // 0xE9 is the ESP image magic byte: refuse obvious non-firmware early.
        if first.first() != Some(&0xE9) {
            let mut resp = req.into_response(400, Some("Bad Request"), &[])?;
            resp.write_all(b"not an ESP app image (use `scripts/dev.sh ota`)")?;
            return Ok(());
        }

        let mut ota = EspOta::new()?;
        let mut update = ota.initiate_update()?;
        let mut total = first.len();
        let result: Result<()> = (|| {
            update.write(&first)?;
            loop {
                let n = req.read(&mut buf).map_err(|e| anyhow!("read: {e:?}"))?;
                if n == 0 {
                    return Ok(());
                }
                update.write(&buf[..n])?;
                total += n;
            }
        })();

        match result.and_then(|()| update.complete().map_err(Into::into)) {
            Ok(()) => {
                log::info!("OTA: {total} bytes written, rebooting");
                let mut resp = req.into_response(200, Some("OK"), &[])?;
                resp.write_all(b"ok, rebooting")?;
                std::thread::spawn(|| {
                    std::thread::sleep(std::time::Duration::from_secs(1));
                    esp_idf_svc::hal::reset::restart();
                });
            }
            Err(e) => {
                log::error!("OTA failed: {e:#}");
                let mut resp = req.into_response(500, Some("Internal Server Error"), &[])?;
                resp.write_all(format!("update failed: {e}").as_bytes())?;
            }
        }
        Ok(())
    })?;
    Ok(())
}
