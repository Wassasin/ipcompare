mod cr;
mod mr;
mod sr;

use anyhow::{Context, Result};
use itertools::Itertools;
use std::{collections::BTreeMap, fs::File, io::Read, path::Path};
use svd_parser::ValidateLevel;

fn load_svd(path: impl AsRef<Path>) -> Result<svd_parser::svd::Device> {
    let xml = &mut String::new();
    File::open(path)
        .context("Cannot open the SVD file")?
        .read_to_string(xml)
        .context("Cannot read the SVD file")?;

    let config = svd_parser::Config::default()
        .expand_properties(true)
        .validate_level(ValidateLevel::Disabled);
    let device = svd_parser::parse_with_config(xml, &config)?;
    Ok(device)
}

fn main() -> Result<()> {
    let devices = std::fs::read_dir("data")?
        .map(|entry| {
            let entry = entry?;
            let mr = mr::ir_to_mr(&chiptool::svd2ir::convert_svd(&load_svd(entry.path())?)?)?;
            Ok((entry.file_name().to_string_lossy().to_string(), mr))
        })
        .collect::<Result<BTreeMap<_, _>>>()?;

    let devices = devices
        .iter()
        .map(|(name, mr)| {
            // let mut engine = sr::structured::StrictHALSimilarity;
            let mut engine = sr::serialized::SerializedSimilarity;
            let sr = sr::Sr::new(&mut engine, mr)?;
            Ok((name, sr))
        })
        .collect::<Result<BTreeMap<_, _>>>()?;

    println!("Data prepared");

    let criteria = sr::Criteria {
        similarity_threshold: 0.8,
    };

    for (x, y) in devices.iter().tuple_combinations() {
        let (x_name, x_sr) = x;
        let (y_name, y_sr) = y;

        let mut similarity = x_sr.compute_similar(y_sr, &criteria)?;
        println!("");
        println!("# {x_name} vs {y_name}");

        similarity.sort_by_key(|(_, _, s)| (s * 1000.0) as u32);

        for (a, b, s) in similarity {
            println!("{}:{} {}:{} {}", x_name, a, y_name, b, s);
        }
    }

    Ok(())
}
