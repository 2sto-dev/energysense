use crate::metrics::{DataType, RegisterDef};

pub fn defs() -> Vec<RegisterDef> {
    vec![
        // >0 charging, <0 discharging
        RegisterDef { key: "battery_power_w", subtopic: "battery/power_w", reg: 37001, dtype: DataType::I32, scale: 1.0, unit: "W" },

        RegisterDef { key: "battery_soc_pct", subtopic: "battery/soc", reg: 37004, dtype: DataType::U16, scale: 0.1, unit: "%" },
        RegisterDef { key: "battery_temp_c", subtopic: "battery/temperature", reg: 37022, dtype: DataType::I16, scale: 0.1, unit: "C" },
    ]
}
