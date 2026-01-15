use std::collections::{BTreeMap, BTreeSet};

use crate::{cr, sr::Similarity};
use anyhow::Result;

pub struct StrictHALSimilarity;

impl Similarity for StrictHALSimilarity {
    // A list of registers
    type PrecomputedState = BTreeMap<String, BTreeSet<String>>;

    fn precompute(&mut self, b: &cr::Block) -> Result<Self::PrecomputedState> {
        Ok(b.registers
            .iter()
            .map(|r| {
                let fields = r.field_set.iter().map(|f| f.1.name.clone()).collect();
                (r.name.clone(), fields)
            })
            .collect::<BTreeMap<_, _>>())
    }

    fn compare(
        (_, x): (&cr::Block, &Self::PrecomputedState),
        (_, y): (&cr::Block, &Self::PrecomputedState),
    ) -> Result<f32> {
        let mut similar_count = 0;
        for (xr_name, xr_fields) in x.iter() {
            if let Some(yr_fields) = y.get(xr_name) {
                if xr_fields == yr_fields {
                    similar_count += 1;
                }
            }
        }

        let max_len = x.len().max(y.len());
        Ok(similar_count as f32 / max_len as f32)
    }
}
