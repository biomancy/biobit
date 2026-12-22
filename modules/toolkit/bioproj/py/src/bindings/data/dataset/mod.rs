//! Dataset variants and their Python conversions.

mod barcodes;
mod paired;
mod single;

use biobit_bioproj_rs as rs;
use biobit_core_py::utils::ImportablePyModuleBuilder;
use pyo3::prelude::*;

use crate::primitives::define_family_conversions;

use rs::data::DatasetIdRef;

use barcodes::PyBarcodes;
use paired::PyPair;
pub use paired::{PyPairedFastq, PyPairedFastqId};
use single::PyRead;
pub use single::{PyDatasetFastq, PyDatasetFastqId};

define_family_conversions! {
    DatasetInput, DatasetIdInput {
        rust: rs::data::Dataset,
        id: rs::data::DatasetId,
        id_ref: DatasetIdRef,
        variants: {
            Fastq => (PyDatasetFastq, PyDatasetFastqId),
            PairedFastq => (PyPairedFastq, PyPairedFastqId),
        }
    }
}

pub fn construct<'py>(py: Python<'py>, name: &str) -> PyResult<Bound<'py, PyModule>> {
    let module = ImportablePyModuleBuilder::new(py, name)?
        .defaults()?
        .add_class::<PyBarcodes>()?
        .add_class::<PyRead>()?
        .add_class::<PyPair>()?
        .add_class::<PyDatasetFastqId>()?
        .add_class::<PyDatasetFastq>()?
        .add_class::<PyPairedFastqId>()?
        .add_class::<PyPairedFastq>()?
        .finish();
    module.add(
        "Dataset",
        module
            .getattr("Fastq")?
            .bitor(module.getattr("PairedFastq")?)?,
    )?;
    module.add(
        "DatasetId",
        module
            .getattr("FastqId")?
            .bitor(module.getattr("PairedFastqId")?)?,
    )?;
    module.add(
        "__all__",
        [
            "Barcodes",
            "Dataset",
            "DatasetId",
            "Fastq",
            "FastqId",
            "Pair",
            "PairedFastq",
            "PairedFastqId",
            "Read",
        ],
    )?;
    Ok(module)
}
