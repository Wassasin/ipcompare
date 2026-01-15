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
        .map(|(name, block)| Ok((name.clone(), cr::Block::convert(&ir, &(name, block))?)))
        .collect::<Result<BTreeMap<_, _>>>()?;

    Ok(Mr { blocks })
}
