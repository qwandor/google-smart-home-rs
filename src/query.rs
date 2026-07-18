use crate::sync::response::LightEffect;
use serde::Deserialize;
use serde::Serialize;
use std::collections::HashMap;

pub mod request {
    use super::*;

    /// QUERY request payload.
    #[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Hash)]
    #[serde(rename_all = "camelCase")]
    pub struct Payload {
        /// List of target devices.
        pub devices: Vec<PayloadDevice>,
    }

    /// QUERY request payload.
    #[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Hash)]
    #[serde(rename_all = "camelCase")]
    pub struct PayloadDevice {
        /// Device ID, as per the ID provided in SYNC.
        pub id: String,

        /// If the opaque customData object is provided in SYNC, it's sent here.
        pub custom_data: Option<serde_json::Map<String, serde_json::Value>>,
    }
}

pub mod response {
    use super::*;

    /// QUERY response.
    #[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct Response {
        pub request_id: String,
        pub payload: Payload,
    }

    /// QUERY response payload.
    #[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct Payload {
        /// An error code for the entire transaction for auth failures and developer system unavailability.
        /// For individual device errors use the errorCode within the device object.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub error_code: Option<String>,

        /// Detailed error which will never be presented to users but may be logged or used during development.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub debug_string: Option<String>,

        /// Map of devices. Maps developer device ID to object of state properties.
        pub devices: HashMap<String, PayloadDevice>,
    }

    /// Device execution result.
    #[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct PayloadDevice {
        /// Result of the query operation.
        pub status: PayloadDeviceStatus,

        /// Expanding ERROR state if needed from the preset error codes, which will map to the errors presented to users.
        pub error_code: Option<String>,

        /// Device state
        #[serde(default, flatten)]
        pub state: State,
    }

    /// Device state.
    #[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct State {
        // States common to all devices.
        pub online: bool,

        // States for Brightness trait.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub brightness: Option<u8>,

        // States for ColorSetting trait.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub color: Option<Color>,

        // States for EnergyStorage trait.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub descriptive_capacity_remaining: Option<DescriptiveCapacityRemaining>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub capacity_remaining: Option<Vec<Capacity>>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub capacity_until_full: Option<Vec<Capacity>>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub is_charging: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub is_plugged_in: Option<bool>,

        // States for HumiditySetting trait.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub humidity_setpoint_percent: Option<u8>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub humidity_ambient_percent: Option<u8>,

        // States for LightEffects trait.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub active_light_effect: Option<LightEffect>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub light_effect_end_unix_timestamp_sec: Option<u64>,

        // States for Modes trait.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub current_mode_settings: Option<HashMap<String, String>>,

        // States for OccupancySensing trait.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub occupancy: Option<Occupancy>,

        // States for OnOff trait.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub on: Option<bool>,

        // States for SensorState trait.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub current_sensor_state_data: Option<Vec<CurrentSensorStateData>>,

        // States for StartStop trait.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub is_running: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub is_paused: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub active_zones: Option<Vec<String>>,

        // States for StatusReport trait.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub current_status_report: Option<Vec<CurrentStatusReport>>,

        // States for TemperatureControl trait.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub temperature_setpoint_celsius: Option<f64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub temperature_ambient_celsius: Option<f64>,

        // States for TemperatureSetting trait.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub active_thermostat_mode: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub target_temp_reached_estimate_unix_timestamp_sec: Option<u64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub thermostat_humidity_ambient: Option<f64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub thermostat_mode: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub thermostat_temperature_ambient: Option<f64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub thermostat_temperature_setpoint: Option<f64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub thermostat_temperature_setpoint_high: Option<f64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub thermostat_temperature_setpoint_low: Option<f64>,

        // States for Timer trait.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub timer_remaining_sec: Option<i32>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub timer_paused: Option<bool>,

        // States for Toggles trait.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub current_toggle_settings: Option<HashMap<String, bool>>,

        // States for Volume trait.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub current_volume: Option<u8>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub is_muted: Option<bool>,
    }

    #[derive(Clone, Debug, Deserialize, PartialEq, Serialize, PartialOrd)]
    #[serde(rename_all = "camelCase")]
    pub enum Color {
        TemperatureK(u64),
        SpectrumRgb(u32),
        SpectrumHsv {
            hue: f64,
            saturation: f64,
            value: f64,
        },
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, Hash, Ord, PartialOrd)]
    #[serde(rename_all = "SCREAMING_SNAKE_CASE")]
    pub enum DescriptiveCapacityRemaining {
        CriticallyLow,
        Low,
        Medium,
        High,
        Full,
    }

    #[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Hash, Ord, PartialOrd)]
    #[serde(rename_all = "camelCase")]
    pub struct Capacity {
        pub raw_value: u64,
        pub unit: CapacityUnit,
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, Hash, Ord, PartialOrd)]
    #[serde(rename_all = "SCREAMING_SNAKE_CASE")]
    pub enum CapacityUnit {
        Seconds,
        Miles,
        Kilometers,
        Percentage,
        KilowattHours,
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, Hash, Ord, PartialOrd)]
    #[serde(rename_all = "SCREAMING_SNAKE_CASE")]
    pub enum Occupancy {
        Occupied,
        Unoccupied,
        UnknownOccupancyState,
    }

    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize, PartialOrd)]
    #[serde(rename_all = "camelCase")]
    pub struct CurrentSensorStateData {
        pub name: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub current_sensor_state: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub raw_value: Option<f64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub alarm_state: Option<AlarmState>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub alarm_silence_state: Option<AlarmSilenceState>,
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, Hash, Ord, PartialOrd)]
    #[serde(rename_all = "SCREAMING_SNAKE_CASE")]
    pub enum AlarmState {
        Idle,
        #[serde(rename = "PRE_ALARM_1")]
        PreAlarm1,
        #[serde(rename = "PRE_ALARM_2")]
        PreAlarm2,
        Alarm,
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, Hash, Ord, PartialOrd)]
    #[serde(rename_all = "SCREAMING_SNAKE_CASE")]
    pub enum AlarmSilenceState {
        Allowed,
        Disallowed,
        Silenced,
    }

    #[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Hash, Ord, PartialOrd)]
    #[serde(rename_all = "camelCase")]
    pub struct CurrentStatusReport {
        #[serde(skip_serializing_if = "Option::is_none")]
        pub blocking: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub device_target: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub priority: Option<u32>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub status_code: Option<String>,
    }

    /// Result of the query operation.
    #[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
    #[repr(u8)]
    #[serde(rename_all = "UPPERCASE")]
    pub enum PayloadDeviceStatus {
        /// Confirm that the query succeeded.
        Success,

        /// Target device is in offline state or unreachable.
        Offline,

        /// There is an issue or alert associated with a query.
        /// The query could succeed or fail.
        /// This status type is typically set when you want to send additional information about another connected device.
        Exceptions,

        /// Unable to query the target device.
        Error,
    }
}
