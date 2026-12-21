//! Pure-Rust DSP entry points wrapping the inlined zero-dependency `pco` v1.1.0 core.

pub use crate::pco_core::data_types::{Latent, LatentType, Number, NumberType};
pub use crate::pco_core::errors::{ErrorKind, PcoError, PcoResult};
pub use crate::pco_core::metadata::{
    ChunkMeta, DeltaEncoding, DeltaLookbackConfig, Mode, PerLatentVar,
};
pub use crate::pco_core::standalone::{
    simple_compress, simple_compress_into, simple_decompress, simple_decompress_into,
    simple_decompress_into_uninit, DecompressorItem, FileCompressor, FileDecompressor,
};
pub use crate::pco_core::{
    ChunkConfig, DeltaSpec, ModeSpec, PagingSpec, Progress, DEFAULT_COMPRESSION_LEVEL,
    DEFAULT_MAX_PAGE_N, FULL_BATCH_N,
};

#[inline]
pub fn compress_i32(src: &[i32], config: &ChunkConfig) -> PcoResult<Vec<u8>> {
    simple_compress(src, config)
}

#[inline]
pub fn decompress_i32(src: &[u8]) -> PcoResult<Vec<i32>> {
    simple_decompress(src)
}

#[inline]
pub fn decompress_i32_into(src: &[u8], dst: &mut [i32]) -> PcoResult<Progress> {
    simple_decompress_into(src, dst)
}

#[inline]
pub fn compress_i64(src: &[i64], config: &ChunkConfig) -> PcoResult<Vec<u8>> {
    simple_compress(src, config)
}

#[inline]
pub fn decompress_i64(src: &[u8]) -> PcoResult<Vec<i64>> {
    simple_decompress(src)
}

#[inline]
pub fn decompress_i64_into(src: &[u8], dst: &mut [i64]) -> PcoResult<Progress> {
    simple_decompress_into(src, dst)
}

#[inline]
pub fn compress_f32(src: &[f32], config: &ChunkConfig) -> PcoResult<Vec<u8>> {
    simple_compress(src, config)
}

#[inline]
pub fn decompress_f32(src: &[u8]) -> PcoResult<Vec<f32>> {
    simple_decompress(src)
}

#[inline]
pub fn decompress_f32_into(src: &[u8], dst: &mut [f32]) -> PcoResult<Progress> {
    simple_decompress_into(src, dst)
}

#[inline]
pub fn compress_f64(src: &[f64], config: &ChunkConfig) -> PcoResult<Vec<u8>> {
    simple_compress(src, config)
}

#[inline]
pub fn decompress_f64(src: &[u8]) -> PcoResult<Vec<f64>> {
    simple_decompress(src)
}

#[inline]
pub fn decompress_f64_into(src: &[u8], dst: &mut [f64]) -> PcoResult<Progress> {
    simple_decompress_into(src, dst)
}

/// Compress into a caller-owned reusable byte buffer (clearing it first, keeping capacity).
#[inline]
pub fn compress_into_vec<T: Number>(
    src: &[T],
    config: &ChunkConfig,
    dst: &mut Vec<u8>,
) -> PcoResult<()> {
    dst.clear();
    let _ = simple_compress_into(src, config, &mut *dst)?;
    Ok(())
}

/// Inspect standalone file chunk metadata (mode, delta encoding, latent var specs).
pub fn inspect_chunk_metas<T: Number>(src: &[u8]) -> PcoResult<Vec<ChunkMeta>> {
    let (fd, mut rest) = FileDecompressor::new(src)?;
    let mut metas = Vec::new();
    loop {
        match fd.chunk_decompressor::<T, _>(rest)? {
            DecompressorItem::Chunk(mut cd) => {
                metas.push(cd.meta().clone());
                let n = cd.n();
                let mut buf = vec![T::default(); n];
                let _ = cd.read(&mut buf)?;
                rest = cd.into_src();
            }
            DecompressorItem::EndOfData(_) => break,
        }
    }
    Ok(metas)
}
