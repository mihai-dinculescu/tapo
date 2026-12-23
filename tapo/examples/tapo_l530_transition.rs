/// L430C, L430P, L530, L531, L535 and L630 Light Transition Example
use std::{thread, time::Duration};

use log::info;
use tapo::ApiClient;
use tapo::requests::{Color, LightTransitionParams};
use tapo::responses::LightTransitionResult;

mod common;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    common::setup_logger();

    let [tapo_username, tapo_password, ip_address] =
        common::require_env_vars(["TAPO_USERNAME", "TAPO_PASSWORD", "IP_ADDRESS"])?;

    let device = ApiClient::new(tapo_username, tapo_password)
        .l530(ip_address)
        .await?;

    let original = device.get_light_transition().await?;
    info!("Current light transition settings: {original:?}");

    match &original {
        LightTransitionResult::Simple { enabled } => {
            info!("Enabling gradual on/off...");
            device
                .set_light_transition(LightTransitionParams::simple(true))
                .await?;
            let updated = device.get_light_transition().await?;
            info!("Updated light transition settings: {updated:?}");

            info!("Restoring original settings...");
            device
                .set_light_transition(LightTransitionParams::simple(*enabled))
                .await?;
        }
        LightTransitionResult::Detailed {
            on_state,
            off_state,
            change_state_enabled,
        } => {
            let mut params = LightTransitionParams::new()
                .with_on_state(true, 3)
                .with_off_state(true, 3);
            if change_state_enabled.is_some() {
                params = params.with_change_state(true);
            }

            info!("Enabling gradual on/off and smooth transitions...");
            device.set_light_transition(params).await?;
            let updated = device.get_light_transition().await?;
            info!("Updated light transition settings: {updated:?}");

            info!("Setting color to `Deep Sky Blue`...");
            device.set_color(Color::DeepSkyBlue).await?;
            thread::sleep(Duration::from_secs(2));

            info!("Setting color to `Hot Pink`...");
            device.set_color(Color::HotPink).await?;
            thread::sleep(Duration::from_secs(2));

            info!("Restoring original settings...");
            let mut restore = LightTransitionParams::new()
                .with_on_state(on_state.enabled, on_state.duration_s.max(1))
                .with_off_state(off_state.enabled, off_state.duration_s.max(1));
            if let Some(enabled) = change_state_enabled {
                restore = restore.with_change_state(*enabled);
            }
            device.set_light_transition(restore).await?;
        }
    }

    Ok(())
}
