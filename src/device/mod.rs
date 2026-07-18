pub mod commands;
mod traits;
mod types;

use serde::Deserialize;
use serde::Serialize;
pub use traits::Trait;
pub use types::Type;

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(tag = "command", content = "params", rename_all = "camelCase")]
#[non_exhaustive]
pub enum Command {
    #[serde(rename = "action.devices.commands.BrightnessAbsolute")]
    BrightnessAbsolute(commands::BrightnessAbsolute),
    #[serde(rename = "action.devices.commands.BrightnessRelative")]
    BrightnessRelative(commands::BrightnessRelative),
    #[serde(rename = "action.devices.commands.ColorAbsolute")]
    ColorAbsolute(commands::ColorAbsolute),
    #[serde(rename = "action.devices.commands.Charge")]
    Charge(commands::Charge),
    #[serde(rename = "action.devices.commands.SetHumidity")]
    SetHumidity(commands::SetHumidity),
    #[serde(rename = "action.devices.commands.HumidityRelative")]
    HumidityRelative(commands::HumidityRelative),
    #[serde(rename = "action.devices.commands.SetModes")]
    SetModes(commands::SetModes),
    #[serde(rename = "action.devices.commands.ActivateScene")]
    ActivateScene(commands::ActivateScene),
    #[serde(rename = "action.devices.commands.StartStop")]
    StartStop(commands::StartStop),
    #[serde(rename = "action.devices.commands.PauseUnpause")]
    PauseUnpause(commands::PauseUnpause),
    #[serde(rename = "action.devices.commands.SetToggles")]
    SetToggles(commands::SetToggles),
    #[serde(rename = "action.devices.commands.OnOff")]
    OnOff(commands::OnOff),
    #[serde(rename = "action.devices.commands.OpenClose")]
    OpenClose(commands::OpenClose),
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn humidity_relative() {
        let humidity_relative =
            Command::HumidityRelative(commands::HumidityRelative::HumidityRelativePercent(-10));
        assert_eq!(
            serde_json::to_string(&humidity_relative).unwrap(),
            json!({
                "command": "action.devices.commands.HumidityRelative",
                "params": {
                    "humidityRelativePercent": -10
                }
            })
            .to_string()
        );
    }
}
