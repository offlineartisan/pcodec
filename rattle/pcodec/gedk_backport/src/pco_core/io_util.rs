//! Minimal inlined replacement for `crate::pco_core::io_util::BetterBufRead` (`std`-only).

use std::io;

/// Minimal buffered read trait compatible with upstream `pco` decoders.
pub trait BetterBufRead: io::BufRead {
    fn capacity(&self) -> Option<usize> {
        None
    }

    fn resize_capacity(&mut self, _new_capacity: usize) {}

    fn fill_or_eof(&mut self, n_bytes: usize) -> io::Result<&[u8]>;
}

impl BetterBufRead for &[u8] {
    #[inline]
    fn fill_or_eof(&mut self, _n_bytes: usize) -> io::Result<&[u8]> {
        Ok(self)
    }
}
