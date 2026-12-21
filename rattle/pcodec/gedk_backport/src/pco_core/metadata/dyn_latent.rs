use crate::pco_core::bit_reader::BitReader;
use crate::pco_core::bit_writer::BitWriter;
use crate::pco_core::constants::Bitlen;
use crate::pco_core::data_types::Latent;
use crate::pco_core::macros::{define_latent_enum, match_latent_enum};
use std::io::Write;

type Single<L> = L;

define_latent_enum!(
  #[derive(Clone, Copy, Debug, PartialEq, Eq)]
  pub DynLatent(Single)
);

impl DynLatent {
    pub(crate) unsafe fn read_uncompressed_from<L: Latent>(reader: &mut BitReader) -> Self {
        DynLatent::new(reader.read_uint::<L>(L::BITS))
    }

    pub(crate) unsafe fn write_uncompressed_to<W: Write>(&self, writer: &mut BitWriter<W>) {
        match_latent_enum!(
          &self,
          DynLatent<L>(latent) => {
            writer.write_uint(*latent, L::BITS);
          }
        );
    }

    pub(crate) fn exact_bit_size(&self) -> Bitlen {
        match_latent_enum!(
          &self,
          DynLatent<L>(_latent) => {
            L::BITS
          }
        )
    }
}
