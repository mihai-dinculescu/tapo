"""L430C, L430P, L530, L531, L535 and L630 Light Transition Example"""

import asyncio

from tapo import ApiClient
from tapo.requests import Color, LightTransitionParams

from common import require_env_vars


async def main():
    tapo_username, tapo_password, ip_address = require_env_vars(
        "TAPO_USERNAME", "TAPO_PASSWORD", "IP_ADDRESS"
    )

    client = ApiClient(tapo_username, tapo_password)
    device = await client.l530(ip_address)

    original = await device.get_light_transition()
    print(f"Current light transition settings: {original.to_dict()}")

    if original.on_state is None or original.off_state is None:
        print("Enabling gradual on/off...")
        await device.set_light_transition(LightTransitionParams.simple(True))
        updated = await device.get_light_transition()
        print(f"Updated light transition settings: {updated.to_dict()}")

        print("Restoring original settings...")
        await device.set_light_transition(LightTransitionParams.simple(original.enabled))
        return

    params = LightTransitionParams().with_on_state(True, 3).with_off_state(True, 3)
    if original.change_state_enabled is not None:
        params = params.with_change_state(True)

    print("Enabling gradual on/off and smooth transitions...")
    await device.set_light_transition(params)
    updated = await device.get_light_transition()
    print(f"Updated light transition settings: {updated.to_dict()}")

    print("Setting color to `Deep Sky Blue`...")
    await device.set_color(Color.DeepSkyBlue)
    await asyncio.sleep(2)

    print("Setting color to `Hot Pink`...")
    await device.set_color(Color.HotPink)
    await asyncio.sleep(2)

    print("Restoring original settings...")
    restore = (
        LightTransitionParams()
        .with_on_state(original.on_state.enabled, max(original.on_state.duration_s, 1))
        .with_off_state(original.off_state.enabled, max(original.off_state.duration_s, 1))
    )
    if original.change_state_enabled is not None:
        restore = restore.with_change_state(original.change_state_enabled)
    await device.set_light_transition(restore)


if __name__ == "__main__":
    asyncio.run(main())
