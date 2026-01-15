pub mod serialized;
pub mod structured;

use std::collections::BTreeMap;

use crate::{cr, mr};
use anyhow::Result;
use itertools::Itertools;

pub trait Similarity {
    type PrecomputedState;

    fn precompute(&mut self, b: &cr::Block) -> Result<Self::PrecomputedState>;

    fn compare(
        x: (&cr::Block, &Self::PrecomputedState),
        y: (&cr::Block, &Self::PrecomputedState),
    ) -> Result<f32>;
}

pub struct Sr<'a, S: Similarity> {
    pub blocks: BTreeMap<&'a str, (&'a cr::Block, S::PrecomputedState)>,
}

pub struct Criteria {
    pub similarity_threshold: f32,
}

impl<'a, S: Similarity> Sr<'a, S> {
    pub fn new(engine: &mut S, mr: &'a mr::Mr) -> Result<Self> {
        Ok(Self {
            blocks: mr
                .blocks
                .iter()
                .map(|(name, block)| Ok((name.as_str(), (block, engine.precompute(block)?))))
                .collect::<Result<BTreeMap<_, _>>>()?,
        })
    }

    pub fn compute_similar(
        &self,
        other: &Self,
        criteria: &Criteria,
    ) -> Result<Vec<(&str, &str, f32)>> {
        self.blocks
            .iter()
            .cartesian_product(other.blocks.iter())
            .map(|(x, y)| {
                let (x_block, x_state) = x.1;
                let (y_block, y_state) = y.1;
                let s = S::compare((*x_block, x_state), (*y_block, y_state))?;

                if s < criteria.similarity_threshold {
                    return Ok(None);
                }

                Ok(Some((*x.0, *y.0, s)))
            })
            .filter_map(|res| res.transpose())
            .collect::<Result<Vec<_>>>()
    }
}
