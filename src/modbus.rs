use anyhow::{Context, Result};
use std::collections::{BTreeSet, HashMap};
use std::net::SocketAddr;

use tokio_modbus::client::{self, tcp};
use tokio_modbus::prelude::*;

use crate::metrics::{i32_from_words_be, u32_from_words_be, DataType, RegisterDef};

pub struct ModbusClient {
    ctx: client::Context,
}

impl ModbusClient {
    pub async fn connect(host: &str, port: u16, slave_id: u8) -> Result<Self> {
        let addr: SocketAddr = format!("{host}:{port}")
            .parse()
            .with_context(|| format!("SocketAddr invalid: {host}:{port}"))?;

        let mut ctx = tcp::connect(addr).await.context("Eroare handshake Modbus TCP")?;
        ctx.set_slave(Slave(slave_id));

        Ok(Self { ctx })
    }

    async fn read_block_1based(&mut self, start_reg_1based: u16, count: u16) -> Result<Vec<u16>> {
        // tokio-modbus folosește 0-based în read_holding_registers
        let start0 = start_reg_1based.saturating_sub(1);
        let regs = self
            .ctx
            .read_holding_registers(start0, count)
            .await
            .with_context(|| format!("Citire bloc holding start={start_reg_1based} count={count}"))?;
        Ok(regs)
    }

    /// Planifică blocuri continue pentru toate registrele necesare.
    /// Respectă limitarea Modbus: max 125 registre într-un request.
    fn plan_blocks(defs: &[RegisterDef]) -> Vec<(u16, u16)> {
        const MAX_REGS_PER_REQ: u16 = 125;

        // Colectăm toate adresele 1-based necesare (incluzând reg+1 pentru 32-bit)
        let mut needed: BTreeSet<u16> = BTreeSet::new();
        for d in defs {
            needed.insert(d.reg);
            match d.dtype {
                DataType::U32 | DataType::I32 => {
                    needed.insert(d.reg + 1);
                }
                _ => {}
            }
        }

        let regs: Vec<u16> = needed.into_iter().collect();
        if regs.is_empty() {
            return vec![];
        }

        // Mergem secvențial și unificăm adrese consecutive în blocuri <= 125
        let mut blocks: Vec<(u16, u16)> = Vec::new();

        let mut start = regs[0];
        let mut last = regs[0];
        let mut len: u16 = 1;

        for &r in regs.iter().skip(1) {
            let can_extend = r == last + 1 && (len + 1) <= MAX_REGS_PER_REQ;
            if can_extend {
                last = r;
                len += 1;
            } else {
                blocks.push((start, len));
                start = r;
                last = r;
                len = 1;
            }
        }
        blocks.push((start, len));

        blocks
    }

    /// Citește toate blocurile necesare și întoarce o mapare (reg_1based -> u16).
    pub async fn read_register_map(&mut self, defs: &[RegisterDef]) -> Result<HashMap<u16, u16>> {
        let blocks = Self::plan_blocks(defs);

        let mut map: HashMap<u16, u16> = HashMap::new();

        for (start, count) in blocks {
            let data = self.read_block_1based(start, count).await?;
            for (i, word) in data.iter().enumerate() {
                let reg = start + (i as u16);
                map.insert(reg, *word);
            }
        }

        Ok(map)
    }

    /// Decodează valoarea pentru un RegisterDef din map-ul (reg->word).
    pub fn value_from_map(d: &RegisterDef, map: &HashMap<u16, u16>) -> Result<f64> {
        let get = |r: u16| -> Result<u16> {
            map.get(&r)
                .copied()
                .with_context(|| format!("Lipsește registrul {r} pentru key={}", d.key))
        };

        let v = match d.dtype {
            DataType::U16 => (get(d.reg)? as f64) * d.scale,
            DataType::I16 => ((get(d.reg)? as i16) as f64) * d.scale,
            DataType::U32 => {
                let hi = get(d.reg)?;
                let lo = get(d.reg + 1)?;
                (u32_from_words_be(hi, lo) as f64) * d.scale
            }
            DataType::I32 => {
                let hi = get(d.reg)?;
                let lo = get(d.reg + 1)?;
                (i32_from_words_be(hi, lo) as f64) * d.scale
            }
        };

        Ok(v)
    }
}
