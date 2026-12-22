use crate::data::asset::PyAssetFastqId;
use crate::utils::frozen::{Frozen, frozen_wrapper};
use biobit_bioproj_rs::data::dataset::fastq::Barcodes;
use pyo3::prelude::*;

#[pyclass(from_py_object, frozen, eq, hash, name = "Barcodes")]
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct PyBarcodes(pub Frozen<Barcodes>);

frozen_wrapper!(PyBarcodes, Barcodes);
crate::utils::pickle::pickle_methods!(PyBarcodes, Barcodes, |value| value.0.as_ref());

#[pymethods]
impl PyBarcodes {
    #[new]
    #[pyo3(signature = (*, umi=None))]
    fn new(umi: Option<PyAssetFastqId>) -> Self {
        Barcodes::new(umi.map(|id| id.0.as_ref().clone())).into()
    }

    #[getter]
    fn umi(&self) -> Option<PyAssetFastqId> {
        self.0.try_map(|b| b.umi().ok_or(())).ok().map(Into::into)
    }
}
