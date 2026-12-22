use super::{Barcodes, validate_groups};
use crate::data::asset::fastq::FastqId;
use crate::primitives::define_entity_id;
use crate::provenance::acquisition::illumina::SingleEndSequencingId;
use crate::provenance::{AcquisitionIdRef, Provenance};
use crate::{Error, Meta, NonEmpty, OrderedSet, Result, Text, UntypedId};

define_entity_id!(
    SingleId,
    "The identifier of a [`crate::data::dataset::fastq::Single`] dataset."
);

/// An acquisition compatible with a single-end FASTQ dataset.
///
/// This dataset-owned contract can grow to include other single-end FASTQ
/// producers without coupling [`crate::data::Asset`] to acquisition semantics.
#[derive(Clone, Debug, Eq, PartialEq, derive_more::From)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum SingleInput {
    /// Single-end Illumina sequencing.
    IlluminaSingleEndSequencing(SingleEndSequencingId),
}

impl SingleInput {
    /// Returns the concrete borrowed acquisition identifier.
    pub fn id(&self) -> AcquisitionIdRef<'_> {
        match self {
            Self::IlluminaSingleEndSequencing(id) => id.into(),
        }
    }

    pub(crate) fn validate_against(
        &self,
        dataset_id: &UntypedId,
        provenance: &Provenance,
    ) -> Result<()> {
        match self {
            Self::IlluminaSingleEndSequencing(id) => {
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

/// A single-end FASTQ with synchronized barcode files.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct Read {
    read: FastqId,
    barcodes: Barcodes,
}

impl Read {
    /// Creates a group of distinct FASTQ assets.
    pub fn new(read: FastqId, barcodes: Barcodes) -> Result<Self> {
        if barcodes.umi() == Some(&read) {
            return Err(Error::invalid("Read", "must use distinct Assets"));
        }
        Ok(Self { read, barcodes })
    }

    /// Returns the read FASTQ asset ID.
    pub fn read(&self) -> &FastqId {
        &self.read
    }

    /// Returns the associated barcode files.
    pub fn barcodes(&self) -> &Barcodes {
        &self.barcodes
    }

    /// Iterates over the read files followed by their barcode files.
    pub fn assets(&self) -> impl Iterator<Item = &FastqId> {
        [&self.read].into_iter().chain(self.barcodes.umi())
    }
}

/// A complete representation made from single-end FASTQs.
#[derive(Clone, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct Single {
    id: SingleId,
    acquisition: SingleInput,
    reads: NonEmpty<OrderedSet<Read>>,
    meta: Meta,
    description: Option<Text>,
}

impl Single {
    /// Creates a FASTQ dataset.
    pub fn new(
        id: SingleId,
        acquisition: impl Into<SingleInput>,
        reads: NonEmpty<OrderedSet<Read>>,
        meta: Meta,
        description: Option<Text>,
    ) -> Result<Self> {
        validate_groups(
            "Fastq::reads",
            reads.iter().map(|g| (g.barcodes(), g.assets())),
        )?;
        Ok(Self {
            id,
            acquisition: acquisition.into(),
            reads,
            meta,
            description,
        })
    }

    /// Returns this dataset's identifier.
    pub fn id(&self) -> &SingleId {
        &self.id
    }

    /// Returns the acquisition represented by this dataset.
    pub fn acquisition(&self) -> &SingleInput {
        &self.acquisition
    }

    /// Iterates over all FASTQs, including barcode files.
    pub fn assets(&self) -> impl Iterator<Item = &FastqId> {
        self.reads.iter().flat_map(Read::assets)
    }

    pub(crate) fn has_umi(&self) -> bool {
        self.reads
            .first()
            .is_some_and(|group| group.barcodes().umi().is_some())
    }

    /// Returns the single-end FASTQ groups.
    pub fn reads(&self) -> &NonEmpty<OrderedSet<Read>> {
        &self.reads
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
