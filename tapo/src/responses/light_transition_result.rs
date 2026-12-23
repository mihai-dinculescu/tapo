use serde::{Deserialize, Serialize};

use crate::responses::TapoResponseExt;

/// Turn-on or turn-off gradual transition settings reported by a Tapo light.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(
    feature = "python",
    pyo3::prelude::pyclass(from_py_object, get_all, eq, hash, frozen)
)]
pub struct LightTransitionState {
    /// Whether this gradual transition is enabled.
    pub enabled: bool,
    /// Transition duration in seconds.
    pub duration_s: u32,
    /// Maximum transition duration in seconds supported by the device, if reported.
    pub max_duration_s: Option<u32>,
}

#[cfg(feature = "python")]
crate::impl_to_dict!(LightTransitionState);

/// Gradual transition settings of a Tapo light (the "Light On/Off Gradually"
/// and "Smooth Transition" settings in the Tapo app).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum LightTransitionResult {
    /// Legacy firmware (`on_off_gradually` v1) with a single gradual on/off toggle.
    Simple {
        /// Whether gradual on/off is enabled.
        enabled: bool,
    },
    /// Newer firmware (`on_off_gradually` v2–v4) with separate turn-on,
    /// turn-off, and (on v4+) color/brightness change transition settings.
    Detailed {
        /// Gradual turn-on settings.
        on_state: LightTransitionState,
        /// Gradual turn-off settings.
        off_state: LightTransitionState,
        /// Whether smooth transitions between color and brightness changes
        /// while the light is already on are enabled (`change_state`, v4+).
        /// `None` on firmware that does not report `change_state`.
        change_state_enabled: Option<bool>,
    },
}

/// Wire format of `get_on_off_gradually_info`.
///
/// `Detailed` is matched first so a response carrying `on_state`/`off_state`
/// always retains its structured fields.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub(crate) enum OnOffGraduallyInfoResultRaw {
    Detailed {
        on_state: OnOffGraduallyStateRaw,
        off_state: OnOffGraduallyStateRaw,
        change_state: Option<OnOffGraduallyChangeStateRaw>,
    },
    Simple {
        enable: bool,
    },
}

#[derive(Debug, Deserialize)]
pub(crate) struct OnOffGraduallyStateRaw {
    enable: bool,
    duration: u32,
    max_duration: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct OnOffGraduallyChangeStateRaw {
    enable: bool,
}

impl TapoResponseExt for OnOffGraduallyInfoResultRaw {}

impl From<OnOffGraduallyStateRaw> for LightTransitionState {
    fn from(raw: OnOffGraduallyStateRaw) -> Self {
        Self {
            enabled: raw.enable,
            duration_s: raw.duration,
            max_duration_s: raw.max_duration,
        }
    }
}

impl From<OnOffGraduallyInfoResultRaw> for LightTransitionResult {
    fn from(raw: OnOffGraduallyInfoResultRaw) -> Self {
        match raw {
            OnOffGraduallyInfoResultRaw::Simple { enable } => Self::Simple { enabled: enable },
            OnOffGraduallyInfoResultRaw::Detailed {
                on_state,
                off_state,
                change_state,
            } => Self::Detailed {
                on_state: on_state.into(),
                off_state: off_state.into(),
                change_state_enabled: change_state.map(|s| s.enable),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deserializes_v4_response_with_change_state() {
        // Real payload captured from an L530E (HW 3.0, FW 1.4.4).
        let json = serde_json::json!({
            "change_state": { "enable": true },
            "off_state": { "duration": 2, "enable": false, "max_duration": 60 },
            "on_state": { "duration": 5, "enable": true, "max_duration": 60 }
        });

        let raw: OnOffGraduallyInfoResultRaw = serde_json::from_value(json).unwrap();
        let result = LightTransitionResult::from(raw);

        assert_eq!(
            result,
            LightTransitionResult::Detailed {
                on_state: LightTransitionState {
                    enabled: true,
                    duration_s: 5,
                    max_duration_s: Some(60),
                },
                off_state: LightTransitionState {
                    enabled: false,
                    duration_s: 2,
                    max_duration_s: Some(60),
                },
                change_state_enabled: Some(true),
            }
        );
    }

    #[test]
    fn deserializes_v3_response_without_change_state() {
        let json = serde_json::json!({
            "on_state": { "enable": true, "duration": 3, "max_duration": 60 },
            "off_state": { "enable": false, "duration": 2, "max_duration": 60 }
        });

        let raw: OnOffGraduallyInfoResultRaw = serde_json::from_value(json).unwrap();
        let result = LightTransitionResult::from(raw);

        assert_eq!(
            result,
            LightTransitionResult::Detailed {
                on_state: LightTransitionState {
                    enabled: true,
                    duration_s: 3,
                    max_duration_s: Some(60),
                },
                off_state: LightTransitionState {
                    enabled: false,
                    duration_s: 2,
                    max_duration_s: Some(60),
                },
                change_state_enabled: None,
            }
        );
    }

    #[test]
    fn deserializes_v2_response_without_max_duration() {
        let json = serde_json::json!({
            "on_state": { "enable": true, "duration": 4 },
            "off_state": { "enable": true, "duration": 6 }
        });

        let raw: OnOffGraduallyInfoResultRaw = serde_json::from_value(json).unwrap();
        let result = LightTransitionResult::from(raw);

        assert_eq!(
            result,
            LightTransitionResult::Detailed {
                on_state: LightTransitionState {
                    enabled: true,
                    duration_s: 4,
                    max_duration_s: None,
                },
                off_state: LightTransitionState {
                    enabled: true,
                    duration_s: 6,
                    max_duration_s: None,
                },
                change_state_enabled: None,
            }
        );
    }

    #[test]
    fn deserializes_v1_simple_response() {
        let raw: OnOffGraduallyInfoResultRaw =
            serde_json::from_value(serde_json::json!({ "enable": true })).unwrap();
        assert_eq!(
            LightTransitionResult::from(raw),
            LightTransitionResult::Simple { enabled: true }
        );

        let raw: OnOffGraduallyInfoResultRaw =
            serde_json::from_value(serde_json::json!({ "enable": false })).unwrap();
        assert_eq!(
            LightTransitionResult::from(raw),
            LightTransitionResult::Simple { enabled: false }
        );
    }

    #[test]
    fn rejects_empty_and_incomplete_payloads() {
        for bad in [
            serde_json::json!({}),
            serde_json::json!({ "on_state": { "enable": true, "duration": 2 } }),
            serde_json::json!({
                "on_state": { "enable": true },
                "off_state": { "enable": false, "duration": 2 }
            }),
        ] {
            let parsed: Result<OnOffGraduallyInfoResultRaw, _> = serde_json::from_value(bad);
            assert!(parsed.is_err(), "expected error, got {parsed:?}");
        }
    }

    #[test]
    fn round_trips_public_types_through_serde() {
        let detailed = LightTransitionResult::Detailed {
            on_state: LightTransitionState {
                enabled: true,
                duration_s: 5,
                max_duration_s: Some(60),
            },
            off_state: LightTransitionState {
                enabled: false,
                duration_s: 2,
                max_duration_s: Some(60),
            },
            change_state_enabled: Some(true),
        };
        let json = serde_json::to_value(&detailed).unwrap();
        let back: LightTransitionResult = serde_json::from_value(json).unwrap();
        assert_eq!(back, detailed);

        let simple = LightTransitionResult::Simple { enabled: true };
        let json = serde_json::to_value(&simple).unwrap();
        let back: LightTransitionResult = serde_json::from_value(json).unwrap();
        assert_eq!(back, simple);
    }
}
