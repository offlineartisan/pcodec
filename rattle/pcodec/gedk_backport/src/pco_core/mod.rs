//! Zero-dependency inlined core of `pco` v1.1.0 (Apache-2.0, commit `7387c94a57d17b2e712ffc7c01a51d1d8c91e05e`).
//! External crates (`better_io`, `dtype_dispatch`, `rand_xoshiro`, `half`) are replaced
//! with minimal `std`-only equivalents in `io_util.rs`, `macros.rs`, and `rng.rs`.

#![allow(clippy::manual_non_exhaustive)]
#![allow(dead_code)]
#![allow(unused_braces)]

pub use chunk_config::{ChunkConfig, DeltaSpec, ModeSpec, PagingSpec};
pub use constants::{DEFAULT_COMPRESSION_LEVEL, DEFAULT_MAX_PAGE_N, FULL_BATCH_N};
pub use progress::Progress;

pub mod data_types;
pub mod describers;
pub mod errors;
pub mod io_util;
pub mod metadata;
pub mod standalone;
pub mod wrapped;

mod ans;
mod bin_optimization;
mod bit_reader;
mod bit_writer;
mod bits;
mod chunk_config;
mod chunk_latent_compressor;
mod chunk_latent_decompressor;
mod compression_intermediates;
mod compression_table;
mod constants;
mod delta;
mod dyn_slices;
mod histograms;
mod macros;
mod mode;
mod page_latent_decompressor;
mod progress;
mod read_write_uint;
mod rng;
mod sampling;
mod scratch;
mod sort_utils;
