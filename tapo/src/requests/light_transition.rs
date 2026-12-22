use serde::Serialize;

use crate::error::Error;

/// Parameters for configuring gradual light transitions via
/// [`crate::ColorLightHandler::set_light_transition`] (the "Light On/Off Gradually"
/// and "Smooth Transition" settings in the Tapo app).
///
/// Build a request with [`LightTransitionParams::new`] and one or more `with_*`
/// methods for firmware supporting separate turn-on, turn-off, and state-change
/// transitions (`on_off_gradually` v2–v4), or [`LightTransitionParams::simple`]
/// for legacy v1 firmware.
///
/// # Example
///
/// ```rust,no_run
/// # use tapo::ApiClient;
/// # use tapo::requests::LightTransitionParams;
/// # #[tokio::main]
/// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
/// # let device = ApiClient::new("tapo-username@example.com", "tapo-password")
/// #     .l530("192.168.1.100")
/// #     .await?;
/// // Enable smooth transitions between color and brightness changes while on.
/// device
///     .set_light_transition(LightTransitionParams::new().with_change_state(true))
///     .await?;
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "python",
    pyo3::prelude::pyclass(from_py_object, eq, hash, frozen)
)]
pub struct LightTransitionParams {
    simple_enabled: Option<bool>,
    on_state: Option<(bool, u32)>,
    off_state: Option<(bool, u32)>,
    change_state: Option<bool>,
}

impl LightTransitionParams {
    /// Creates an empty [`LightTransitionParams`] builder for `on_off_gradually`
    /// v2–v4 firmware. Call at least one `with_*` method before sending.
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates parameters for legacy `on_off_gradually` v1 firmware, which exposes
    /// a single gradual on/off toggle (`{"enable": ...}`).
    pub fn simple(enabled: bool) -> Self {
        Self {
            simple_enabled: Some(enabled),
            ..Self::default()
        }
    }

    pub(crate) fn validate(&self) -> Result<(), Error> {
        if self.simple_enabled.is_none()
            && self.on_state.is_none()
            && self.off_state.is_none()
            && self.change_state.is_none()
        {
            return Err(Error::Validation {
                field: "LightTransitionParams".to_string(),
                message: "Requires at least one property".to_string(),
            });
        }

        if let Some((_, 0)) = self.on_state {
            return Err(Error::Validation {
                field: "on_state.duration_s".to_string(),
                message: "Must be at least 1 second".to_string(),
            });
        }

        if let Some((_, 0)) = self.off_state {
            return Err(Error::Validation {
                field: "off_state.duration_s".to_string(),
                message: "Must be at least 1 second".to_string(),
            });
        }

        Ok(())
    }
}

#[cfg(feature = "python")]
#[pyo3::pymethods]
impl LightTransitionParams {
    #[new]
    fn py_new() -> Self {
        Self::new()
    }

    #[staticmethod]
    #[pyo3(name = "simple")]
    fn py_simple(enabled: bool) -> Self {
        Self::simple(enabled)
    }

    fn __repr__(&self) -> String {
        format!("{self:?}")
    }
}

#[cfg_attr(feature = "python", pyo3::pymethods)]
impl LightTransitionParams {
    /// Sets the gradual turn-on transition (`on_state`, v2+).
    ///
    /// Clears any legacy [`LightTransitionParams::simple`] flag.
    ///
    /// # Arguments
    ///
    /// * `enabled` - whether the light fades in when turned on.
    /// * `duration_s` - fade-in duration in seconds; must be at least 1 and at most
    ///   the device's `max_duration_s` (60 on L530/L535).
    pub fn with_on_state(&self, enabled: bool, duration_s: u32) -> Self {
        Self {
            simple_enabled: None,
            on_state: Some((enabled, duration_s)),
            ..self.clone()
        }
    }

    /// Sets the gradual turn-off transition (`off_state`, v2+).
    ///
    /// Clears any legacy [`LightTransitionParams::simple`] flag.
    ///
    /// # Arguments
    ///
    /// * `enabled` - whether the light fades out when turned off.
    /// * `duration_s` - fade-out duration in seconds; must be at least 1 and at most
    ///   the device's `max_duration_s` (60 on L530/L535).
    pub fn with_off_state(&self, enabled: bool, duration_s: u32) -> Self {
        Self {
            simple_enabled: None,
            off_state: Some((enabled, duration_s)),
            ..self.clone()
        }
    }

    /// Sets smooth transitions for color and brightness changes while the light
    /// is already on (`change_state`, v4+).
    ///
    /// Clears any legacy [`LightTransitionParams::simple`] flag.
    ///
    /// # Arguments
    ///
    /// * `enabled` - whether color and brightness changes transition smoothly.
    pub fn with_change_state(&self, enabled: bool) -> Self {
        Self {
            simple_enabled: None,
            change_state: Some(enabled),
            ..self.clone()
        }
    }
}

/// Wire format of `set_on_off_gradually_info`.
#[derive(Debug, Serialize)]
pub(crate) struct SetOnOffGraduallyInfoParamsRaw {
    #[serde(skip_serializing_if = "Option::is_none")]
    enable: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    on_state: Option<SetTransitionStateRaw>,
    #[serde(skip_serializing_if = "Option::is_none")]
    off_state: Option<SetTransitionStateRaw>,
    #[serde(skip_serializing_if = "Option::is_none")]
    change_state: Option<SetChangeStateRaw>,
}

#[derive(Debug, Serialize)]
struct SetTransitionStateRaw {
    enable: bool,
    duration: u32,
}

#[derive(Debug, Serialize)]
struct SetChangeStateRaw {
    enable: bool,
}

impl From<&LightTransitionParams> for SetOnOffGraduallyInfoParamsRaw {
    fn from(params: &LightTransitionParams) -> Self {
        Self {
            enable: params.simple_enabled,
            on_state: params
                .on_state
                .map(|(enable, duration)| SetTransitionStateRaw { enable, duration }),
            off_state: params
                .off_state
                .map(|(enable, duration)| SetTransitionStateRaw { enable, duration }),
            change_state: params
                .change_state
                .map(|enable| SetChangeStateRaw { enable }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_params() {
        let err = LightTransitionParams::new()
            .validate()
            .expect_err("empty params should fail");
        assert!(matches!(
            err,
            Error::Validation { ref field, .. } if field == "LightTransitionParams"
        ));
    }

    #[test]
    fn rejects_zero_duration() {
        let err = LightTransitionParams::new()
            .with_on_state(true, 0)
            .validate()
            .expect_err("0s on_state should fail");
        assert!(matches!(
            err,
            Error::Validation { ref field, .. } if field == "on_state.duration_s"
        ));

        let err = LightTransitionParams::new()
            .with_off_state(false, 0)
            .validate()
            .expect_err("0s off_state should fail");
        assert!(matches!(
            err,
            Error::Validation { ref field, .. } if field == "off_state.duration_s"
        ));
    }

    #[test]
    fn serializes_change_state_only() {
        let params = LightTransitionParams::new().with_change_state(true);
        params.validate().unwrap();
        let raw = SetOnOffGraduallyInfoParamsRaw::from(&params);
        assert_eq!(
            serde_json::to_value(&raw).unwrap(),
            serde_json::json!({ "change_state": { "enable": true } })
        );
    }

    #[test]
    fn serializes_full_v4_params() {
        let params = LightTransitionParams::new()
            .with_on_state(true, 3)
            .with_off_state(false, 2)
            .with_change_state(true);
        params.validate().unwrap();
        let raw = SetOnOffGraduallyInfoParamsRaw::from(&params);
        assert_eq!(
            serde_json::to_value(&raw).unwrap(),
            serde_json::json!({
                "on_state": { "enable": true, "duration": 3 },
                "off_state": { "enable": false, "duration": 2 },
                "change_state": { "enable": true }
            })
        );
    }

    #[test]
    fn serializes_simple_v1_params() {
        let params = LightTransitionParams::simple(true);
        params.validate().unwrap();
        let raw = SetOnOffGraduallyInfoParamsRaw::from(&params);
        assert_eq!(
            serde_json::to_value(&raw).unwrap(),
            serde_json::json!({ "enable": true })
        );
    }

    #[test]
    fn detailed_setter_clears_simple_flag() {
        let params = LightTransitionParams::simple(true).with_change_state(false);
        params.validate().unwrap();
        let raw = SetOnOffGraduallyInfoParamsRaw::from(&params);
        assert_eq!(
            serde_json::to_value(&raw).unwrap(),
            serde_json::json!({ "change_state": { "enable": false } })
        );
    }
}
