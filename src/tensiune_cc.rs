use crate::metrics::{DataType, RegisterDef};

pub fn defs() -> Vec<RegisterDef> {
    vec![
        RegisterDef { key: "pv1_voltage_v", subtopic: "pv/pv1/voltage", reg: 32016, dtype: DataType::U16, scale: 0.1, unit: "V" },
        RegisterDef { key: "pv2_voltage_v", subtopic: "pv/pv2/voltage", reg: 32018, dtype: DataType::U16, scale: 0.1, unit: "V" },
    ]
}
