"""Wi-Fi setup of a new or factory-reset device Example

Join the device's setup network (e.g. `Tapo_Plug_999F`) first. The device
takes TAPO_USERNAME and TAPO_PASSWORD as its login from then on; they need
not be those of a TP-Link account.

WIFI_SECURITY is only needed for a hidden network, which the device's scan
does not list. It is one of NONE, Wep, WpaPsk, Wpa2Psk or Wpa3Sae.
"""

import asyncio
from zoneinfo import ZoneInfo

from tapo import ApiClient
from tapo.responses import WifiSecurity

from common import optional_env_vars, require_env_vars

WIFI_SECURITIES = {
    "NONE": WifiSecurity.NONE,
    "Wep": WifiSecurity.Wep,
    "WpaPsk": WifiSecurity.WpaPsk,
    "Wpa2Psk": WifiSecurity.Wpa2Psk,
    "Wpa3Sae": WifiSecurity.Wpa3Sae,
}


async def main():
    tapo_username, tapo_password, wifi_ssid, wifi_password, timezone = require_env_vars(
        "TAPO_USERNAME", "TAPO_PASSWORD", "WIFI_SSID", "WIFI_PASSWORD", "TIMEZONE"
    )
    ip_address, wifi_security = optional_env_vars("IP_ADDRESS", "WIFI_SECURITY")
    if ip_address is None:
        ip_address = "192.168.0.1"
    if wifi_security is not None and wifi_security not in WIFI_SECURITIES:
        raise RuntimeError(
            f"WIFI_SECURITY must be one of {', '.join(WIFI_SECURITIES)}, not {wifi_security}"
        )

    client = ApiClient(tapo_username, tapo_password)
    setup = await client.setup_over_wifi(ip_address)

    device_info = await setup.get_device_info()
    print(f"Device info: {device_info.to_dict()}")

    print("Scanning for Wi-Fi networks...")
    networks = await setup.scan_wifi()
    for network in networks:
        print(f"Network: {network.to_dict()}")

    network = next((network for network in networks if network.ssid == wifi_ssid), None)
    if network is not None:
        security = network.security
    elif wifi_security is not None:
        security = WIFI_SECURITIES[wifi_security]
    else:
        raise RuntimeError(
            f"The device does not see the Wi-Fi network {wifi_ssid}. If it is a hidden "
            "network, set WIFI_SECURITY to its security type."
        )

    print(f"Joining {wifi_ssid}...")
    result = await setup.join_wifi(wifi_ssid, wifi_password, security, ZoneInfo(timezone))
    print(f"Join result: {result}. Reconnect to {wifi_ssid} and discover the device there.")


if __name__ == "__main__":
    asyncio.run(main())
