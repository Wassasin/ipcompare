//! Comparison Representation (CR)

use chiptool::ir::{self};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use thiserror::Error;

#[derive(Debug, Serialize)]
pub struct Block {
    #[serde(rename = "n")]
    pub name: String,
    /// Mapping from byte offset to register.
    #[serde(rename = "rs")]
    pub registers: BTreeSet<Register>,
}

#[derive(Debug, Serialize, Clone, PartialEq, Eq)]
pub struct Register {
    #[serde(rename = "n")]
    pub name: String,
    #[serde(rename = "o")]
    pub byte_offset: u32,
    #[serde(rename = "s")]
    pub bit_size: u32,
    /// Mapping from bit offset to field.
    #[serde(rename = "fs")]
    pub field_set: BTreeMap<u32, Field>,
}

impl PartialOrd for Register {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        match self.byte_offset.partial_cmp(&other.byte_offset) {
            Some(core::cmp::Ordering::Equal) => {}
            ord => return ord,
        }
        self.name.partial_cmp(&other.name)
        // Do not test the rest.
    }
}

impl Ord for Register {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match self.byte_offset.cmp(&other.byte_offset) {
            core::cmp::Ordering::Equal => {}
            ord => return ord,
        }
        self.name.cmp(&other.name)
        // Do not test the rest.
    }
}

#[derive(Debug, Serialize, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Field {
    #[serde(rename = "n")]
    pub name: String,
    #[serde(rename = "s")]
    pub bit_size: u32,
    #[serde(rename = "vs")]
    pub values: BTreeSet<String>,
}

pub trait TryFromChiptool<T>
where
    Self: Sized,
{
    fn convert(ctx: &ir::IR, value: &T) -> Result<Self, Error>;
}

trait Uncurse {
    type Output;
    fn uncurse(&self) -> Result<Self::Output, Error>;
}

impl Uncurse for ir::BitOffset {
    type Output = u32;

    fn uncurse(&self) -> Result<Self::Output, Error> {
        match self {
            ir::BitOffset::Regular(v) => Ok(*v),
            ir::BitOffset::Cursed(ranges) => {
                Ok(*ranges.get(0).ok_or(Error::ChiptoolInconsistent)?.start())
            }
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("Conversion is unimplemented")]
    Unimplemented,
    #[error("Chiptool generated inconsistent Intermediate Representation")]
    ChiptoolInconsistent,
}

fn extend_block(
    ctx: &ir::IR,
    block_name: &str,
    byte_offset: u32,
    output: &mut BTreeSet<Register>,
) -> Result<(), Error> {
    let block = ctx
        .blocks
        .get(block_name)
        .ok_or(Error::ChiptoolInconsistent)?;
    for item in block.items.iter() {
        extract_registers(ctx, &item, byte_offset, output)?;
    }
    Ok(())
}

fn extract_registers(
    ctx: &ir::IR,
    item: &ir::BlockItem,
    byte_offset: u32,
    output: &mut BTreeSet<Register>,
) -> Result<(), Error> {
    let byte_offset = item.byte_offset + byte_offset;

    match &item.inner {
        ir::BlockItemInner::Block(inner) => {
            extend_block(ctx, &inner.block, byte_offset, output)?;
        }
        ir::BlockItemInner::Register(_) => {
            // Note: overlapping registers are explicitly allowed here.
            output.insert(Register::convert(ctx, &(byte_offset, &item))?);
        }
    };
    Ok(())
}

impl TryFromChiptool<(&str, &ir::Block)> for Block {
    fn convert(ctx: &ir::IR, (name, value): &(&str, &ir::Block)) -> Result<Self, Error> {
        let mut registers = BTreeSet::new();

        if let Some(extends) = value.extends.as_ref() {
            extend_block(ctx, &extends, 0, &mut registers)?;
        }

        for item in value.items.iter() {
            extract_registers(ctx, item, 0, &mut registers)?;
        }

        Ok(Self {
            name: name.to_string(),
            registers,
        })
    }
}

// fn extend_fieldset(
//     ctx: &ir::IR,
//     register_name: &str,
//     bit_offset: u32,
//     output: &mut BTreeSet<Field>,
// ) -> Result<(), Error> {
//     let fieldset = ctx
//         .fieldsets
//         .get(register_name)
//         .ok_or(Error::ChiptoolInconsistent)?;

//     if let Some(register_name) = fieldset.extends.as_ref() {
//         extend_fieldset(ctx, &register_name, bit_offset, output)?;
//     }

//     for item in fieldset.fields.iter() {
//         extract_field(ctx, item, bit_offset, output)?;
//     }
//     Ok(())
// }

// fn extract_field(
//     ctx: &ir::IR,
//     item: &ir::Field,
//     bit_offset: u32,
//     output: &mut BTreeSet<Field>,
// ) -> Result<(), Error> {
//     let bit_offset = item.bit_offset.uncurse()? + bit_offset;

//     match &item.enumm {
//         ir::BlockItemInner::Block(inner) => {
//             extend_block(ctx, &inner.block, byte_offset, output)?;
//         }
//         ir::BlockItemInner::Register(_) => {
//             // Note: overlapping registers are explicitly allowed here.
//             output.insert(Register::convert(ctx, &(byte_offset, &item))?);
//         }
//     };
//     Ok(())
// }

impl TryFromChiptool<(u32, &ir::BlockItem)> for Register {
    fn convert(ctx: &ir::IR, (byte_offset, value): &(u32, &ir::BlockItem)) -> Result<Self, Error> {
        match value.inner {
            ir::BlockItemInner::Block(_) => Err(Error::Unimplemented),
            ir::BlockItemInner::Register(ref register) => {
                let field_set = {
                    if let Some(fieldset_name) = &register.fieldset {
                        let field_set = ctx
                            .fieldsets
                            .get(fieldset_name)
                            .ok_or(Error::ChiptoolInconsistent)?;

                        field_set
                            .fields
                            .iter()
                            .map(|field| {
                                Ok((field.bit_offset.uncurse()?, Field::convert(ctx, field)?))
                            })
                            .collect::<Result<_, _>>()?
                    } else {
                        BTreeMap::new()
                    }
                };

                Ok(Self {
                    name: value.name.clone(),
                    byte_offset: *byte_offset,
                    bit_size: register.bit_size,
                    field_set,
                })
            }
        }
    }
}

impl TryFromChiptool<ir::Field> for Field {
    fn convert(ctx: &ir::IR, value: &ir::Field) -> Result<Self, Error> {
        let values = if let Some(enumm) = &value.enumm {
            let enumm = ctx.enums.get(enumm).ok_or(Error::ChiptoolInconsistent)?;
            enumm.variants.iter().map(|v| v.name.clone()).collect()
        } else {
            BTreeSet::new()
        };

        Ok(Self {
            name: value.name.clone(),
            bit_size: value.bit_size,
            values,
        })
    }
}
