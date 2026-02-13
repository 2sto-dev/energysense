use crate::metrics::{DataType, RegisterDef};

pub fn defs() -> Vec<RegisterDef> {
    vec![
        RegisterDef { key: "pv1_current_a", subtopic: "pv/pv1/current", reg: 32017, dtype: DataType::I16, scale: 0.1, unit: "A" },
        RegisterDef { key: "pv2_current_a", subtopic: "pv/pv2/current", reg: 32019, dtype: DataType::I16, scale: 0.1, unit: "A" },
    ]
}
