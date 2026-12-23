from tapo.debug_ext import DebugExt
from tapo.device_handler_ext import DeviceHandlerExt
from tapo.device_management_ext import DeviceManagementExt
from tapo.firmware_ext import FirmwareExt
from tapo.on_off_ext import OnOffExt
from tapo.requests import Color, ColorLightSetDeviceInfoParams, LightTransitionParams
from tapo.responses import (
    DeviceInfoColorLightResult,
    DeviceUsageEnergyMonitoringResult,
    LightTransitionResult,
)

class ColorLightHandler(DeviceHandlerExt, OnOffExt, DeviceManagementExt, FirmwareExt, DebugExt):
    """Handler for the [L430C](https://www.tapo.com/en/search/?q=L430C),
    [L430P](https://www.tapo.com/en/search/?q=L430P),
    [L530](https://www.tapo.com/en/search/?q=L530),
    [L531](https://www.tapo.com/en/search/?q=L531),
    [L535](https://www.tapo.com/en/search/?q=L535) and
    [L630](https://www.tapo.com/en/search/?q=L630) devices.
    """

    def __init__(self, handler: object):
        """Private constructor.
        It should not be called from outside the tapo library.
        """

    async def get_device_info(self) -> DeviceInfoColorLightResult:
        """Returns *device info* as `DeviceInfoColorLightResult`.
        It is not guaranteed to contain all the properties returned from the Tapo API.
        If the deserialization fails, or if a property that you care about it's not present,
        try `ColorLightHandler.get_device_info_json`.

        Returns:
            DeviceInfoColorLightResult: Device info of Tapo L430C, L430P, L530, L531, L535 and L630.
        """

    async def get_device_usage(self) -> DeviceUsageEnergyMonitoringResult:
        """Returns *device usage* as `DeviceUsageEnergyMonitoringResult`.

        Returns:
            DeviceUsageEnergyMonitoringResult:
            Contains the time usage, the power consumption, and the energy savings of the device.
        """

    def set(self) -> ColorLightSetDeviceInfoParams:
        """Returns a `ColorLightSetDeviceInfoParams` builder that allows
        multiple properties to be set in a single request.
        `ColorLightSetDeviceInfoParams.send` must be called at the end to apply the changes.

        Returns:
            ColorLightSetDeviceInfoParams: Builder that is used by the
            `ColorLightHandler.set` API to set multiple properties in a single request.
        """

    async def set_brightness(self, brightness: int) -> None:
        """Sets the *brightness* and turns *on* the device.

        Args:
            brightness (int): between 1 and 100
        """

    async def set_color(self, color: Color) -> None:
        """Sets the *color* and turns *on* the device.

        Args:
            color (Color): one of `tapo.Color` as defined in the Google Home app.
        """

    async def set_hue_saturation(self, hue: int, saturation: int) -> None:
        """Sets the *hue*, *saturation* and turns *on* the device.

        Args:
            hue (int): between 0 and 360
            saturation (int): between 1 and 100
        """

    async def set_color_temperature(self, color_temperature: int) -> None:
        """Sets the *color temperature* and turns *on* the device.

        Args:
            color_temperature (int): between 2500 and 6500
        """

    async def get_light_transition(self) -> LightTransitionResult:
        """Returns the *light transition* settings ("Light On/Off Gradually"
        and "Smooth Transition" in the Tapo app) as `LightTransitionResult`.

        Returns:
            LightTransitionResult: Current gradual transition settings.
        """

    async def set_light_transition(self, params: LightTransitionParams) -> None:
        """Configures the *light transition* settings ("Light On/Off Gradually"
        and "Smooth Transition" in the Tapo app).

        Args:
            params (LightTransitionParams): Transition settings to apply.
        """
