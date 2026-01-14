mod cr;

use std::{fs::File, io::Read};

use anyhow::{Context, Result};
use svd_parser::ValidateLevel;

use crate::cr::{Block, TryFromChiptool};

fn load_svd(path: &str) -> Result<svd_parser::svd::Device> {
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
    let mcxa256 = chiptool::svd2ir::convert_svd(&load_svd("data/MCXA256.xml")?)?;
    // let mcxa577 = chiptool::svd2ir::convert_svd(&load_svd("data/MCXA577.xml")?)?;

    for (name, block) in mcxa256.blocks.iter() {
        let res = Block::convert(&mcxa256, &(name, block))?;
        println!("{} {:#?}", name, res);
    }

    Ok(())
}
