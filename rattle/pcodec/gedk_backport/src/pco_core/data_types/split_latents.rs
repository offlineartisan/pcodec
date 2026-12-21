use crate::pco_core::metadata::DynLatents;

#[derive(Clone, Debug)]
pub struct SplitLatents {
    pub primary: DynLatents,
    pub secondary: Option<DynLatents>,
}
