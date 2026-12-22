mod api;
mod requests;
mod responses;
mod runtime;
mod utc_date_time;

use log::LevelFilter;
use pyo3::prelude::*;
use pyo3_log::{Caching, Logger};

use tapo::requests::{
    AlarmRingtone, AlarmVolume, Color, DaysOfWeek, LightTransitionParams, LightingEffect,
    LightingEffectPreset, LightingEffectType, ScheduleRule, ScheduleTime, SegmentEffect,
    SegmentEffectPreset, SegmentEffectType,
};
use tapo::responses::{
    AiCameraSupport, AutoOffStatus, ChargingStatus, ChildDeviceComponentList, ColorLightState,
    Component, CurrentPowerResult, DefaultBrightnessState, DefaultColorLightState,
    DefaultLightState, DefaultPlugState, DefaultPowerType, DefaultRgbLightStripState,
    DefaultRgbicLightStripState, DefaultStateType, DeviceInfoBasicResult,
    DeviceInfoCameraHubResult, DeviceInfoCameraResult, DeviceInfoColorLightResult,
    DeviceInfoHubResult, DeviceInfoLightResult, DeviceInfoPlugEnergyMonitoringResult,
    DeviceInfoPlugResult, DeviceInfoPowerStripResult, DeviceInfoRgbLightStripResult,
    DeviceInfoRgbicLightStripResult, DeviceUsageEnergyMonitoringResult, DeviceUsageResult,
    EnergyDataIntervalResult, EnergyDataResult, EnergyMeterDataResult, EnergyUsageResult,
    IrRemoteKey, IrRemoteResult, KE100Result, LightTransitionState, LightingEffectSummary,
    OtherResult, OvercurrentStatus, OverheatStatus, PlugState, PowerDataIntervalResult,
    PowerDataResult, PowerProtectionStatus, PowerState, PowerStripPlugEnergyMonitoringResult,
    PowerStripPlugResult, Preset, RecordingDateHubResult, RecordingDownloadResult,
    RgbLightStripState, RgbicLightStripState, RtspStreamUrl, S200Result, S200RotationParams,
    S210Result, ScheduleRuleResult, Snapshot, Status, T31XResult, T100Event, T100Result, T110Event,
    T110Result, T300Event, T300Result, TemperatureHumidityRecord, TemperatureHumidityRecords,
    TemperatureUnit, TemperatureUnitKE100, Timer, TimezoneResult, UsageByPeriodResult,
    WaterLeakStatus, WifiJoinResult, WifiNetwork, WifiSecurity,
};
use tapo::{BluetoothSetupDevice, DeviceType, DiscoveryRawResult};

use api::{
    PyApiClient, PyCameraHandler, PyCameraHubHandler, PyCameraPtzHandler, PyColorLightHandler,
    PyDeviceDiscovery, PyDeviceDiscoveryIter, PyDeviceDiscoveryRaw, PyDeviceDiscoveryRawIter,
    PyDiscoveryResult, PyHubHandler, PyHubIrHandler, PyIrRemoteHandler, PyKE100Handler,
    PyLightHandler, PyMaybeDiscoveryRawResult, PyMaybeDiscoveryResult,
    PyPlugEnergyMonitoringHandler, PyPlugHandler, PyPowerStripEnergyMonitoringHandler,
    PyPowerStripHandler, PyPowerStripPlugEnergyMonitoringHandler, PyPowerStripPlugHandler,
    PyRgbLightStripHandler, PyRgbicLightStripHandler, PyS200Handler, PyS210Handler, PySetupHandler,
    PyT31XHandler, PyT100Handler, PyT110Handler, PyT300Handler,
};
use requests::{
    PyAlarmDuration, PyColorLightSetDeviceInfoParams, PyEnergyDataInterval, PyPowerDataInterval,
};
use responses::{
    PyBackupWifi, PyCloudConnectionStateResult, PyCloudConnectionStatus, PyDetectionResult,
    PyFirmwareUpdateStateResult, PyFirmwareUpdateStatus, PyGeneralDeviceHubResult,
    PyLatestFirmwareResult, PyLightTransitionResult, PyRecordingHubResult, PyRecordingType,
    PyS200Event, PyS200Log, PyT100Log, PyT110Log, PyT300Log, TriggerLogsS200Result,
    TriggerLogsT100Result, TriggerLogsT110Result, TriggerLogsT300Result,
};

#[pymodule]
#[pyo3(name = "tapo")]
fn tapo_py(py: Python, module: &Bound<'_, PyModule>) -> PyResult<()> {
    Logger::new(py, Caching::LoggersAndLevels)?
        .filter(LevelFilter::Trace)
        .install()
        .expect("Failed to install the logger");

    let requests = PyModule::new(py, "tapo.requests")?;
    let responses = PyModule::new(py, "tapo.responses")?;

    register_handlers(module)?;
    register_requests(&requests)?;
    register_responses(&responses)?;
    register_responses_hub(&responses)?;
    register_responses_camera_hub(&responses)?;
    register_responses_power_strip(&responses)?;

    module.add_submodule(&requests)?;
    module.add_submodule(&responses)?;

    let sys = py.import("sys")?;
    let modules = sys.getattr("modules")?;
    modules.set_item("tapo.requests", requests)?;
    modules.set_item("tapo.responses", responses)?;

    Ok(())
}

fn register_requests(module: &Bound<'_, PyModule>) -> Result<(), PyErr> {
    module.add_class::<Color>()?;
    module.add_class::<LightTransitionParams>()?;
    module.add_class::<LightingEffect>()?;
    module.add_class::<LightingEffectPreset>()?;
    module.add_class::<LightingEffectType>()?;
    module.add_class::<SegmentEffect>()?;
    module.add_class::<SegmentEffectPreset>()?;
    module.add_class::<SegmentEffectType>()?;
    // The variant is exposed as `NONE`; drop the generated `None` alias.
    module
        .py()
        .get_type::<SegmentEffectType>()
        .delattr("None")?;
    module.add_class::<PyColorLightSetDeviceInfoParams>()?;
    module.add_class::<PyEnergyDataInterval>()?;
    module.add_class::<PyPowerDataInterval>()?;

    // plug schedule rules
    module.add_class::<ScheduleRule>()?;
    module.add_class::<ScheduleTime>()?;
    module.add_class::<DaysOfWeek>()?;

    // hub requests
    module.add_class::<AlarmRingtone>()?;
    module.add_class::<AlarmVolume>()?;
    module.add_class::<PyAlarmDuration>()?;
    module.add_class::<TemperatureUnitKE100>()?;

    Ok(())
}

fn register_handlers(module: &Bound<'_, PyModule>) -> Result<(), PyErr> {
    module.add_class::<PyApiClient>()?;
    module.add_class::<PyColorLightHandler>()?;
    module.add_class::<PyLightHandler>()?;
    module.add_class::<PyPlugEnergyMonitoringHandler>()?;
    module.add_class::<PyPlugHandler>()?;
    module.add_class::<PyRgbLightStripHandler>()?;
    module.add_class::<PyRgbicLightStripHandler>()?;

    module.add_class::<PyCameraHandler>()?;
    module.add_class::<PyCameraPtzHandler>()?;

    module.add_class::<PyHubHandler>()?;
    module.add_class::<PyHubIrHandler>()?;
    module.add_class::<PyIrRemoteHandler>()?;
    module.add_class::<PyKE100Handler>()?;
    module.add_class::<PyT100Handler>()?;
    module.add_class::<PyT110Handler>()?;
    module.add_class::<PyT300Handler>()?;
    module.add_class::<PyS200Handler>()?;
    module.add_class::<PyS210Handler>()?;
    module.add_class::<PyT31XHandler>()?;

    module.add_class::<PyCameraHubHandler>()?;

    module.add_class::<PyPowerStripHandler>()?;
    module.add_class::<PyPowerStripEnergyMonitoringHandler>()?;
    module.add_class::<PyPowerStripPlugHandler>()?;
    module.add_class::<PyPowerStripPlugEnergyMonitoringHandler>()?;

    module.add_class::<BluetoothSetupDevice>()?;
    module.add_class::<PySetupHandler>()?;

    module.add_class::<DeviceType>()?;
    module.add_class::<PyDeviceDiscovery>()?;
    module.add_class::<PyDeviceDiscoveryIter>()?;
    module.add_class::<PyDeviceDiscoveryRaw>()?;
    module.add_class::<PyDeviceDiscoveryRawIter>()?;
    module.add_class::<DiscoveryRawResult>()?;
    module.add_class::<PyMaybeDiscoveryRawResult>()?;
    module.add_class::<PyDiscoveryResult>()?;
    module.add_class::<PyMaybeDiscoveryResult>()?;

    Ok(())
}

fn register_responses(module: &Bound<'_, PyModule>) -> Result<(), PyErr> {
    module.add_class::<ChildDeviceComponentList>()?;
    module.add_class::<Component>()?;
    module.add_class::<CurrentPowerResult>()?;
    module.add_class::<DefaultBrightnessState>()?;
    module.add_class::<DefaultPowerType>()?;
    module.add_class::<DefaultStateType>()?;
    module.add_class::<DeviceUsageEnergyMonitoringResult>()?;
    module.add_class::<DeviceUsageResult>()?;
    module.add_class::<EnergyDataIntervalResult>()?;
    module.add_class::<EnergyDataResult>()?;
    module.add_class::<EnergyMeterDataResult>()?;
    module.add_class::<EnergyUsageResult>()?;
    module.add_class::<PyCloudConnectionStateResult>()?;
    module.add_class::<PyCloudConnectionStatus>()?;
    module.add_class::<PyLatestFirmwareResult>()?;
    module.add_class::<PyFirmwareUpdateStateResult>()?;
    module.add_class::<PyFirmwareUpdateStatus>()?;
    module.add_class::<OvercurrentStatus>()?;
    module.add_class::<OverheatStatus>()?;
    module.add_class::<PowerDataIntervalResult>()?;
    module.add_class::<PowerDataResult>()?;
    module.add_class::<PowerProtectionStatus>()?;
    module.add_class::<ScheduleRuleResult>()?;
    module.add_class::<TimezoneResult>()?;
    module.add_class::<UsageByPeriodResult>()?;

    // device setup
    module.add_class::<WifiJoinResult>()?;
    module.add_class::<WifiNetwork>()?;
    module.add_class::<WifiSecurity>()?;
    // The variant is exposed as `NONE`; drop the generated `None` alias.
    module.py().get_type::<WifiSecurity>().delattr("None")?;

    // device info: other
    module.add_class::<DeviceInfoBasicResult>()?;

    // device info: light
    module.add_class::<DeviceInfoLightResult>()?;
    module.add_class::<DefaultLightState>()?;

    // device info: color light
    module.add_class::<DeviceInfoColorLightResult>()?;
    module.add_class::<DefaultColorLightState>()?;
    module.add_class::<ColorLightState>()?;
    module.add_class::<LightTransitionState>()?;
    module.add_class::<PyLightTransitionResult>()?;

    // device info: rgb light strip
    module.add_class::<DeviceInfoRgbLightStripResult>()?;
    module.add_class::<DefaultRgbLightStripState>()?;
    module.add_class::<RgbLightStripState>()?;

    // device info: rgbic light strip
    module.add_class::<DeviceInfoRgbicLightStripResult>()?;
    module.add_class::<DefaultRgbicLightStripState>()?;
    module.add_class::<RgbicLightStripState>()?;
    module.add_class::<LightingEffectSummary>()?;
    module.add_class::<LightingEffect>()?;
    module.add_class::<LightingEffectType>()?;

    // device info: plugs
    module.add_class::<ChargingStatus>()?;
    module.add_class::<DefaultPlugState>()?;
    module.add_class::<DeviceInfoPlugEnergyMonitoringResult>()?;
    module.add_class::<DeviceInfoPlugResult>()?;
    module.add_class::<PlugState>()?;
    module.add_class::<PowerState>()?;
    module.add_class::<Timer>()?;

    // device info: camera
    module.add_class::<DeviceInfoCameraResult>()?;
    module.add_class::<PyDetectionResult>()?;
    module.add_class::<Preset>()?;
    module.add_class::<RtspStreamUrl>()?;
    module.add_class::<Snapshot>()?;

    Ok(())
}

fn register_responses_hub(module: &Bound<'_, PyModule>) -> Result<(), PyErr> {
    module.add_class::<DeviceInfoHubResult>()?;
    module.add_class::<IrRemoteResult>()?;
    module.add_class::<KE100Result>()?;
    module.add_class::<OtherResult>()?;
    module.add_class::<S200Result>()?;
    module.add_class::<S210Result>()?;
    module.add_class::<T100Result>()?;
    module.add_class::<T110Result>()?;
    module.add_class::<T300Result>()?;
    module.add_class::<T31XResult>()?;

    // child devices
    module.add_class::<IrRemoteKey>()?;
    module.add_class::<PyS200Event>()?;
    module.add_class::<PyS200Log>()?;
    module.add_class::<S200RotationParams>()?;
    module.add_class::<Status>()?;
    module.add_class::<T100Event>()?;
    module.add_class::<PyT100Log>()?;
    module.add_class::<T110Event>()?;
    module.add_class::<PyT110Log>()?;
    module.add_class::<T300Event>()?;
    module.add_class::<PyT300Log>()?;
    module.add_class::<TemperatureHumidityRecord>()?;
    module.add_class::<TemperatureHumidityRecords>()?;
    module.add_class::<TemperatureUnit>()?;
    module.add_class::<TemperatureUnitKE100>()?;
    module.add_class::<TriggerLogsS200Result>()?;
    module.add_class::<TriggerLogsT100Result>()?;
    module.add_class::<TriggerLogsT110Result>()?;
    module.add_class::<TriggerLogsT300Result>()?;
    module.add_class::<WaterLeakStatus>()?;

    Ok(())
}

fn register_responses_camera_hub(module: &Bound<'_, PyModule>) -> Result<(), PyErr> {
    module.add_class::<DeviceInfoCameraHubResult>()?;
    module.add_class::<AiCameraSupport>()?;
    module.add_class::<PyBackupWifi>()?;
    module.add_class::<PyGeneralDeviceHubResult>()?;
    module.add_class::<RecordingDateHubResult>()?;
    module.add_class::<PyRecordingHubResult>()?;
    module.add_class::<PyRecordingType>()?;
    module.add_class::<RecordingDownloadResult>()?;

    Ok(())
}

fn register_responses_power_strip(module: &Bound<'_, PyModule>) -> Result<(), PyErr> {
    module.add_class::<DeviceInfoPowerStripResult>()?;

    // child devices
    module.add_class::<AutoOffStatus>()?;
    module.add_class::<PowerStripPlugResult>()?;
    module.add_class::<PowerStripPlugEnergyMonitoringResult>()?;

    Ok(())
}
