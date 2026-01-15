use crate::{cr, sr::Similarity};
use anyhow::Result;
use textdistance::Algorithm;

pub struct SerializedSimilarity;

impl Similarity for SerializedSimilarity {
    type PrecomputedState = String;

    fn precompute(&mut self, b: &cr::Block) -> Result<Self::PrecomputedState> {
        Ok(serde_json::to_string(b)?)
    }

    fn compare(
        (_, x): (&cr::Block, &Self::PrecomputedState),
        (_, y): (&cr::Block, &Self::PrecomputedState),
    ) -> Result<f32> {
        let algo = textdistance::Sift4Common::default();
        Ok(algo.for_str(x, y).nsim() as f32)
    }
}
