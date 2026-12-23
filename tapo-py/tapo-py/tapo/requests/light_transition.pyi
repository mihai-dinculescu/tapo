class LightTransitionParams:
    """Parameters for configuring gradual light transitions via
    ``ColorLightHandler.set_light_transition`` (the "Light On/Off Gradually"
    and "Smooth Transition" settings in the Tapo app)."""

    def __init__(self) -> None:
        """Creates an empty builder for ``on_off_gradually`` v2-v4 firmware.
        Call at least one ``with_*`` method before sending."""

    @staticmethod
    def simple(enabled: bool) -> "LightTransitionParams":
        """Creates parameters for legacy ``on_off_gradually`` v1 firmware,
        which exposes a single gradual on/off toggle."""

    def with_on_state(self, enabled: bool, duration_s: int) -> "LightTransitionParams":
        """Returns a copy with gradual turn-on transition configured (v2+).

        Clears any legacy ``simple`` flag.

        Args:
            enabled: whether the light fades in when turned on.
            duration_s: fade-in duration in seconds; must be at least 1 and at
                most the device's ``max_duration_s`` (60 on L530/L535).
        """

    def with_off_state(self, enabled: bool, duration_s: int) -> "LightTransitionParams":
        """Returns a copy with gradual turn-off transition configured (v2+).

        Clears any legacy ``simple`` flag.

        Args:
            enabled: whether the light fades out when turned off.
            duration_s: fade-out duration in seconds; must be at least 1 and at
                most the device's ``max_duration_s`` (60 on L530/L535).
        """

    def with_change_state(self, enabled: bool) -> "LightTransitionParams":
        """Returns a copy with smooth color/brightness change transitions
        configured (``change_state``, v4+).

        Clears any legacy ``simple`` flag.

        Args:
            enabled: whether color and brightness changes transition smoothly
                while the light is already on.
        """
