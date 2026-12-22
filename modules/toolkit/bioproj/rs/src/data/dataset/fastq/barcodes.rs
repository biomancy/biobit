use crate::data::asset::fastq::FastqId;

/// Separate barcode FASTQs synchronized by record name and order with a read or pair.
#[derive(Clone, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct Barcodes {
    umi: Option<FastqId>,
}

impl Barcodes {
    /// Associates an optional UMI-only FASTQ with the reads.
    pub fn new(umi: Option<FastqId>) -> Self {
        Self { umi }
    }

    /// Returns the FASTQ containing one UMI per read or read pair.
    pub fn umi(&self) -> Option<&FastqId> {
        self.umi.as_ref()
    }
}
