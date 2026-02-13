use crate::metrics::{DataType, RegisterDef};

pub fn defs() -> Vec<RegisterDef> {
    vec![
        RegisterDef { key: "ac_l1_voltage_v", subtopic: "ac/l1/voltage", reg: 32066, dtype: DataType::U16, scale: 0.1, unit: "V" },
        RegisterDef { key: "ac_l2_voltage_v", subtopic: "ac/l2/voltage", reg: 32068, dtype: DataType::U16, scale: 0.1, unit: "V" },
        RegisterDef { key: "ac_l3_voltage_v", subtopic: "ac/l3/voltage", reg: 32070, dtype: DataType::U16, scale: 0.1, unit: "V" },

        RegisterDef { key: "grid_frequency_hz", subtopic: "ac/grid/frequency", reg: 32085, dtype: DataType::U16, scale: 0.01, unit: "Hz" },
        RegisterDef { key: "inverter_temp_c", subtopic: "inverter/temperature", reg: 32087, dtype: DataType::I16, scale: 0.1, unit: "C" },

        // Folosește U32 sigur (dispare warning-ul U32)
        RegisterDef { key: "total_energy_yield_kwh", subtopic: "energy/total_yield_kwh", reg: 32106, dtype: DataType::U32, scale: 0.1, unit: "kWh" },
    ]
}
