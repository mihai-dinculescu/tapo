use pyo3::prelude::*;
use serde::Serialize;
use tapo::responses::{LightTransitionResult, LightTransitionState};

/// Gradual transition settings of a Tapo light.
///
/// Flattens the Rust enum so Python reads `enabled`, `on_state`, `off_state`
/// and `change_state_enabled` directly. On legacy `on_off_gradually` v1
/// firmware, `on_state`, `off_state` and `change_state_enabled` are `None`.
#[derive(Debug, Clone, Serialize)]
#[pyclass(name = "LightTransitionResult", from_py_object, get_all)]
pub struct PyLightTransitionResult {
    enabled: bool,
    on_state: Option<LightTransitionState>,
    off_state: Option<LightTransitionState>,
    change_state_enabled: Option<bool>,
}

impl From<LightTransitionResult> for PyLightTransitionResult {
    fn from(result: LightTransitionResult) -> Self {
        match result {
            LightTransitionResult::Simple { enabled } => Self {
                enabled,
                on_state: None,
                off_state: None,
                change_state_enabled: None,
            },
            LightTransitionResult::Detailed {
                on_state,
                off_state,
                change_state_enabled,
            } => Self {
                enabled: on_state.enabled || off_state.enabled,
                on_state: Some(on_state),
                off_state: Some(off_state),
                change_state_enabled,
            },
        }
    }
}

tapo::impl_to_dict!(PyLightTransitionResult);
