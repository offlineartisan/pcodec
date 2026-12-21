use crate::pco_core::data_types::Latent;
use crate::pco_core::macros::define_latent_enum;
use crate::pco_core::metadata::bins::Bins;

define_latent_enum!(
  #[derive(Clone, Debug, PartialEq, Eq)]
  pub DynBins(Bins)
);
