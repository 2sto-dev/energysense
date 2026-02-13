use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Metric {
    pub key: &'static str,
    pub topic: String,
    pub value: f64,
    pub unit: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub enum DataType {
    U16,
    I16,
    U32, // 2 registre: hi, lo (big-endian)
    I32, // 2 registre: hi, lo (big-endian, semnat)
}

#[derive(Debug, Clone)]
pub struct RegisterDef {
    pub key: &'static str,
    pub subtopic: &'static str,
    pub reg: u16, // 1-based (ex: 32016)
    pub dtype: DataType,
    pub scale: f64,
    pub unit: &'static str,
}

pub fn u32_from_words_be(hi: u16, lo: u16) -> u32 {
    ((hi as u32) << 16) | (lo as u32)
}
pub fn i32_from_words_be(hi: u16, lo: u16) -> i32 {
    u32_from_words_be(hi, lo) as i32
}
