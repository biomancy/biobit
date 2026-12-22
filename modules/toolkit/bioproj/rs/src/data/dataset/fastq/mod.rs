//! Dataset layouts composed from single-file FASTQ assets.

mod barcodes;
mod paired;
mod single;

use crate::{Error, Result, data::asset::fastq::FastqId};
pub use barcodes::Barcodes;
pub use paired::{Pair, Paired, PairedId, PairedInput};
pub use single::{Read, Single, SingleId, SingleInput};
use std::collections::BTreeSet;

pub(super) fn validate_groups<'a>(
    field: &'static str,
    groups: impl Iterator<Item = (&'a Barcodes, impl Iterator<Item = &'a FastqId>)>,
) -> Result<()> {
    let mut assets = BTreeSet::new();
    let mut has_umi = None;
    for (barcodes, group) in groups {
        let present = barcodes.umi().is_some();
        if *has_umi.get_or_insert(present) != present {
            return Err(Error::invalid(
                field,
                "all groups must agree on UMI presence",
            ));
        }
        for id in group {
            if !assets.insert(id) {
                return Err(Error::invalid(
                    field,
                    format!("FASTQ Asset '{id}' appears more than once"),
                ));
            }
        }
    }
    Ok(())
}
