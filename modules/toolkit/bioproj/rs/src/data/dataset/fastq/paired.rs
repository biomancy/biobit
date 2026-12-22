use super::{Barcodes, validate_groups};
use crate::data::asset::fastq::FastqId;
use crate::primitives::define_entity_id;
use crate::provenance::acquisition::illumina::PairedEndSequencingId;
use crate::provenance::{AcquisitionIdRef, Provenance};
use crate::{Error, Meta, NonEmpty, OrderedSet, Result, Text, UntypedId};

define_entity_id!(
    PairedId,
    "The identifier of a [`crate::data::dataset::fastq::Paired`] dataset."
);

/// An acquisition compatible with an ordered-pair FASTQ dataset.
///
/// This dataset-owned contract can grow to include other paired FASTQ
/// producers without coupling [`crate::data::Asset`] to acquisition semantics.
#[derive(Clone, Debug, Eq, PartialEq, derive_more::From)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum PairedInput {
    /// Paired-end Illumina sequencing.
    IlluminaPairedEndSequencing(PairedEndSequencingId),
}

impl PairedInput {
    /// Returns the concrete borrowed acquisition identifier.
    pub fn id(&self) -> AcquisitionIdRef<'_> {
        match self {
            Self::IlluminaPairedEndSequencing(id) => id.into(),
        }
    }

    pub(crate) fn validate_against(
        &self,
        dataset_id: &UntypedId,
        provenance: &Provenance,
    ) -> Result<()> {
        match self {
            Self::IlluminaPairedEndSequencing(id) => {
                let key: AcquisitionIdRef<'_> = id.into();
                match provenance.get(&key) {
                    Some(Ok(_)) => Ok(()),
                    Some(Err(error)) => Err(error),
                    None => Err(Error::missing(
                        "Dataset",
                        dataset_id,
                        "acquisition",
                        "Acquisition",
                        id.as_untyped(),
                    )),
                }
            }
        }
    }
}

/// A pair of ordered R1 and R2 FASTQs with synchronized barcode files.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct Pair {
    read1: FastqId,
    read2: FastqId,
    barcodes: Barcodes,
}

impl Pair {
    /// Creates a group of distinct FASTQ assets.
    pub fn new(read1: FastqId, read2: FastqId, barcodes: Barcodes) -> Result<Self> {
        if read1 == read2 || barcodes.umi() == Some(&read1) || barcodes.umi() == Some(&read2) {
            return Err(Error::invalid("Pair", "must use distinct Assets"));
        }
        Ok(Self {
            read1,
            read2,
            barcodes,
        })
    }

    /// Returns the R1 FASTQ asset ID.
    pub fn read1(&self) -> &FastqId {
        &self.read1
    }

    /// Returns the R2 FASTQ asset ID.
    pub fn read2(&self) -> &FastqId {
        &self.read2
    }

    /// Returns the associated barcode files.
    pub fn barcodes(&self) -> &Barcodes {
        &self.barcodes
    }

    /// Iterates over the read files followed by their barcode files.
    pub fn assets(&self) -> impl Iterator<Item = &FastqId> {
        [&self.read1, &self.read2]
            .into_iter()
            .chain(self.barcodes.umi())
    }
}

/// A complete representation made from ordered FASTQ pairs.
#[derive(Clone, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct Paired {
    id: PairedId,
    acquisition: PairedInput,
    pairs: NonEmpty<OrderedSet<Pair>>,
    meta: Meta,
    description: Option<Text>,
}

impl Paired {
    /// Creates a paired FASTQ dataset.
    pub fn new(
        id: PairedId,
        acquisition: impl Into<PairedInput>,
        pairs: NonEmpty<OrderedSet<Pair>>,
        meta: Meta,
        description: Option<Text>,
    ) -> Result<Self> {
        validate_groups(
            "PairedFastq::pairs",
            pairs.iter().map(|g| (g.barcodes(), g.assets())),
        )?;
        Ok(Self {
            id,
            acquisition: acquisition.into(),
            pairs,
            meta,
            description,
        })
    }

    /// Returns this dataset's identifier.
    pub fn id(&self) -> &PairedId {
        &self.id
    }

    /// Returns the acquisition represented by this dataset.
    pub fn acquisition(&self) -> &PairedInput {
        &self.acquisition
    }

    /// Iterates over all FASTQs, including barcode files.
    pub fn assets(&self) -> impl Iterator<Item = &FastqId> {
        self.pairs.iter().flat_map(Pair::assets)
    }

    pub(crate) fn has_umi(&self) -> bool {
        self.pairs
            .first()
            .is_some_and(|group| group.barcodes().umi().is_some())
    }

    /// Returns the ordered FASTQ pairs.
    pub fn pairs(&self) -> &NonEmpty<OrderedSet<Pair>> {
        &self.pairs
    }

    /// Returns auxiliary, non-structural metadata.
    pub fn meta(&self) -> &Meta {
        &self.meta
    }

    /// Returns the optional human-readable description.
    pub fn description(&self) -> Option<&Text> {
        self.description.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::{Pair, Paired, PairedId};
    use crate::NonEmpty;
    use crate::data::asset::fastq::FastqId;
    use crate::provenance::acquisition::illumina::PairedEndSequencingId;

    fn pair(read1: &str, read2: &str) -> Pair {
        Pair::new(
            FastqId::new(read1).unwrap(),
            FastqId::new(read2).unwrap(),
            Default::default(),
        )
        .unwrap()
    }

    #[test]
    fn rejects_an_asset_in_more_than_one_pair() {
        let error = Paired::new(
            PairedId::new("DATA1").unwrap(),
            PairedEndSequencingId::new("ACQ1").unwrap(),
            NonEmpty::try_from_iter([pair("A", "B"), pair("A", "C")]).unwrap(),
            Default::default(),
            None,
        )
        .unwrap_err();
        assert!(error.to_string().contains("appears more than once"));
    }
}
