use crate::metrics::{DataType, RegisterDef};

pub fn defs() -> Vec<RegisterDef> {
    vec![
        // Grid power signed: >0 export, <0 import
        RegisterDef { key: "grid_power_w_signed", subtopic: "grid/power_w_signed", reg: 37113, dtype: DataType::I32, scale: 1.0, unit: "W" },

        // Inverter active power (PV AC power)
        RegisterDef { key: "pv_active_power_w", subtopic: "pv/power_active_w", reg: 32080, dtype: DataType::I32, scale: 1.0, unit: "W" },

        // Energii import/export (poate necesita ajustare scale în funcție de firmware)
        RegisterDef { key: "grid_energy_export_kwh", subtopic: "grid/energy_export_kwh", reg: 37119, dtype: DataType::I32, scale: 0.01, unit: "kWh" },
        RegisterDef { key: "grid_energy_import_kwh", subtopic: "grid/energy_import_kwh", reg: 37121, dtype: DataType::I32, scale: 0.01, unit: "kWh" },
    ]
}
