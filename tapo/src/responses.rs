//! Tapo response objects.

#[cfg(feature = "debug")]
mod child_device_component_list_result;
mod child_device_list_hub_result;
mod child_device_list_power_strip_result;
mod cloud_connection_state_result;
#[cfg(feature = "debug")]
mod component_list_result;
mod control_child_result;
mod current_power_result;
mod decodable_result_ext;
mod device_info_result;
mod device_usage_energy_monitoring_result;
mod device_usage_result;
mod energy_data_result;
mod energy_meter_data_result;
mod energy_usage_result;
mod firmware_update_state_result;
mod latest_firmware_result;
mod light_transition_result;
mod power_data_result;
mod power_state;
mod preset;
mod schedule_rule_result;
mod smart_cam;
mod supported_alarm_type_list_result;
mod tapo_response;
mod tapo_result;
mod timer_result;
mod timezone_result;
mod trigger_logs_result;
mod wifi_join_result;
mod wifi_scan_result;

pub use crate::requests::{LightingEffect, LightingEffectType};

#[cfg(feature = "debug")]
pub use child_device_component_list_result::*;
pub use child_device_list_hub_result::*;
pub use child_device_list_power_strip_result::*;
pub use cloud_connection_state_result::*;
#[cfg(feature = "debug")]
pub use component_list_result::*;
pub use current_power_result::*;
pub use device_info_result::*;
pub use device_usage_energy_monitoring_result::*;
pub use device_usage_result::*;
pub use energy_data_result::*;
pub use energy_meter_data_result::*;
pub use energy_usage_result::*;
pub use firmware_update_state_result::*;
pub use latest_firmware_result::*;
pub use light_transition_result::{LightTransitionResult, LightTransitionState};
pub use power_data_result::*;
pub use power_state::*;
pub use preset::*;
pub use schedule_rule_result::*;
pub use smart_cam::*;
pub use timer_result::*;
pub use timezone_result::*;
pub use trigger_logs_result::*;
pub use wifi_join_result::*;
pub use wifi_scan_result::*;

pub(crate) use control_child_result::*;
pub(crate) use decodable_result_ext::*;
pub(crate) use light_transition_result::OnOffGraduallyInfoResultRaw;
#[cfg(feature = "debug")]
pub(crate) use supported_alarm_type_list_result::*;
pub(crate) use tapo_response::*;
pub(crate) use tapo_result::*;
