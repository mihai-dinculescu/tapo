from typing import Optional

from tapo.to_dict_ext import ToDictExt

class LightTransitionState(ToDictExt):
    """Turn-on or turn-off gradual transition settings reported by a Tapo light."""

    enabled: bool
    """Whether this gradual transition is enabled."""
    duration_s: int
    """Transition duration in seconds."""
    max_duration_s: Optional[int]
    """Maximum transition duration in seconds supported by the device, if reported."""

class LightTransitionResult(ToDictExt):
    """Gradual transition settings of a Tapo light."""

    enabled: bool
    """Whether gradual on/off is enabled. On v2-v4 firmware, `True` when either
    `on_state.enabled` or `off_state.enabled` is `True`."""
    on_state: Optional[LightTransitionState]
    """Gradual turn-on settings, or `None` on legacy v1 firmware."""
    off_state: Optional[LightTransitionState]
    """Gradual turn-off settings, or `None` on legacy v1 firmware."""
    change_state_enabled: Optional[bool]
    """Whether smooth transitions between color and brightness changes while the
    light is already on are enabled (`change_state`, v4+), or `None` when not
    reported by the device."""
