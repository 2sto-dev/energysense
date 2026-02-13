use crate::metrics::{DataType, RegisterDef};

pub fn defs() -> Vec<RegisterDef> {
    vec![
        // Dacă sunt x10 off: scale 0.01 <-> 0.1
        RegisterDef { key: "ac_l1_current_a", subtopic: "ac/l1/current", reg: 32072, dtype: DataType::I16, scale: 0.01, unit: "A" },
        RegisterDef { key: "ac_l2_current_a", subtopic: "ac/l2/current", reg: 32074, dtype: DataType::I16, scale: 0.01, unit: "A" },
        RegisterDef { key: "ac_l3_current_a", subtopic: "ac/l3/current", reg: 32076, dtype: DataType::I16, scale: 0.01, unit: "A" },
    ]
}
