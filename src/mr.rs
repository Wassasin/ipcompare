use crate::cr::{self, TryFromChiptool};
use anyhow::Result;
use std::collections::BTreeMap;

#[derive(Debug)]
pub struct Mr {
    pub blocks: BTreeMap<String, cr::Block>,
}

pub fn ir_to_mr(ir: &chiptool::ir::IR) -> Result<Mr> {
    let blocks = ir
        .blocks
        .iter()
        .filter(|(name, _)| {
            !["nvic::Nvic", "sau::Sau", "scb::Scb", "scn_scb::ScnScb"].contains(&name.as_str())
        })
        .map(|(name, block)| Ok((name.clone(), cr::Block::convert(&ir, &(name, block))?)))
        .filter(|res| match res {
            Ok((_, block)) => !block.registers.is_empty(), // Filter out empty blocks
            Err(_) => true,
        })
        .collect::<Result<BTreeMap<_, _>>>()?;

    Ok(Mr { blocks })
}
