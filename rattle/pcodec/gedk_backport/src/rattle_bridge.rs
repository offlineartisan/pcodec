//! C ABI bridge to proved `pcodec` (`pco` v1.1.0) Rattle kernels (`libpcodec_rattle.so`).

#[cfg(feature = "rattle")]
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RattleMode {
    Rust,
    Base,
    Opt,
    All,
}

#[cfg(feature = "rattle")]
#[inline]
pub fn mode() -> RattleMode {
    static MODE: OnceLock<RattleMode> = OnceLock::new();
    *MODE.get_or_init(|| match std::env::var("PCODEC_RATTLE").as_deref() {
        Ok("rust") => RattleMode::Rust,
        Ok("base") => RattleMode::Base,
        Ok("opt") => RattleMode::Opt,
        Ok("all") | Err(_) => RattleMode::All,
        _ => RattleMode::All,
    })
}

#[cfg(not(feature = "rattle"))]
#[inline(always)]
pub fn mode() -> RattleMode {
    RattleMode::Rust
}

#[cfg(feature = "rattle")]
unsafe extern "C" {
    fn pcodec_rattle_toggle_center_u32_base(ptr: *mut u32, len: usize);
    fn pcodec_rattle_toggle_center_u64_base(ptr: *mut u64, len: usize);
    fn pcodec_rattle_delta_encode_u32_base(ptr: *mut u32, len: usize);
    fn pcodec_rattle_delta_encode_u64_base(ptr: *mut u64, len: usize);
    fn pcodec_rattle_delta_decode_u32_base(moment: u32, ptr: *mut u32, len: usize) -> u32;
    fn pcodec_rattle_delta_decode_u64_base(moment: u64, ptr: *mut u64, len: usize) -> u64;
    fn pcodec_rattle_float_to_ordered_u32_base(
        src_ptr: *const u32,
        src_len: usize,
        dst_ptr: *mut u32,
        dst_len: usize,
        n: usize,
    );
    fn pcodec_rattle_ordered_to_float_u32_base(
        src_ptr: *const u32,
        src_len: usize,
        dst_ptr: *mut u32,
        dst_len: usize,
        n: usize,
    );
    fn pcodec_rattle_float_to_ordered_u64_base(
        src_ptr: *const u64,
        src_len: usize,
        dst_ptr: *mut u64,
        dst_len: usize,
        n: usize,
    );
    fn pcodec_rattle_ordered_to_float_u64_base(
        src_ptr: *const u64,
        src_len: usize,
        dst_ptr: *mut u64,
        dst_len: usize,
        n: usize,
    );
    fn pcodec_rattle_autocov_dots_f64_base(
        v_ptr: *const f64,
        v_len: usize,
        order: usize,
        dots_ptr: *mut f64,
        dots_len: usize,
    );
    fn pcodec_rattle_conv1_decode_order6_u32_base(
        w_ptr: *const i64,
        w_len: usize,
        bias: i64,
        quant: u32,
        s_ptr: *mut u32,
        s_len: usize,
        l_ptr: *mut u32,
        l_len: usize,
    );

    fn pcodec_rattle_toggle_center_u32_opt(ptr: *mut u32, len: usize);
    fn pcodec_rattle_toggle_center_u64_opt(ptr: *mut u64, len: usize);
    fn pcodec_rattle_delta_encode_u32_opt(ptr: *mut u32, len: usize);
    fn pcodec_rattle_delta_encode_u64_opt(ptr: *mut u64, len: usize);
    fn pcodec_rattle_delta_decode_u32_opt(moment: u32, ptr: *mut u32, len: usize) -> u32;
    fn pcodec_rattle_delta_decode_u64_opt(moment: u64, ptr: *mut u64, len: usize) -> u64;
    fn pcodec_rattle_float_to_ordered_u32_opt(
        src_ptr: *const u32,
        src_len: usize,
        dst_ptr: *mut u32,
        dst_len: usize,
        n: usize,
    );
    fn pcodec_rattle_ordered_to_float_u32_opt(
        src_ptr: *const u32,
        src_len: usize,
        dst_ptr: *mut u32,
        dst_len: usize,
        n: usize,
    );
    fn pcodec_rattle_float_to_ordered_u64_opt(
        src_ptr: *const u64,
        src_len: usize,
        dst_ptr: *mut u64,
        dst_len: usize,
        n: usize,
    );
    fn pcodec_rattle_ordered_to_float_u64_opt(
        src_ptr: *const u64,
        src_len: usize,
        dst_ptr: *mut u64,
        dst_len: usize,
        n: usize,
    );
    fn pcodec_rattle_autocov_dots_f64_opt(
        v_ptr: *const f64,
        v_len: usize,
        order: usize,
        dots_ptr: *mut f64,
        dots_len: usize,
    );
    fn pcodec_rattle_conv1_decode_order6_u32_opt(
        w_ptr: *const i64,
        w_len: usize,
        bias: i64,
        quant: u32,
        s_ptr: *mut u32,
        s_len: usize,
        l_ptr: *mut u32,
        l_len: usize,
    );
}

#[cfg(feature = "rattle")]
#[inline]
pub fn try_toggle_center_u32(buf: &mut [u32]) -> bool {
    match mode() {
        RattleMode::Rust => false,
        RattleMode::Base => {
            unsafe { pcodec_rattle_toggle_center_u32_base(buf.as_mut_ptr(), buf.len()) };
            true
        }
        RattleMode::Opt | RattleMode::All => {
            unsafe { pcodec_rattle_toggle_center_u32_opt(buf.as_mut_ptr(), buf.len()) };
            true
        }
    }
}

#[cfg(feature = "rattle")]
#[inline]
pub fn try_toggle_center_u64(buf: &mut [u64]) -> bool {
    match mode() {
        RattleMode::Rust => false,
        RattleMode::Base => {
            unsafe { pcodec_rattle_toggle_center_u64_base(buf.as_mut_ptr(), buf.len()) };
            true
        }
        RattleMode::Opt | RattleMode::All => {
            unsafe { pcodec_rattle_toggle_center_u64_opt(buf.as_mut_ptr(), buf.len()) };
            true
        }
    }
}

#[cfg(feature = "rattle")]
#[inline]
pub fn try_delta_encode_u32(buf: &mut [u32]) -> bool {
    match mode() {
        RattleMode::Rust => false,
        RattleMode::Base => {
            unsafe { pcodec_rattle_delta_encode_u32_base(buf.as_mut_ptr(), buf.len()) };
            true
        }
        RattleMode::Opt | RattleMode::All => {
            unsafe { pcodec_rattle_delta_encode_u32_opt(buf.as_mut_ptr(), buf.len()) };
            true
        }
    }
}

#[cfg(feature = "rattle")]
#[inline]
pub fn try_delta_encode_u64(buf: &mut [u64]) -> bool {
    match mode() {
        RattleMode::Rust => false,
        RattleMode::Base => {
            unsafe { pcodec_rattle_delta_encode_u64_base(buf.as_mut_ptr(), buf.len()) };
            true
        }
        RattleMode::Opt | RattleMode::All => {
            unsafe { pcodec_rattle_delta_encode_u64_opt(buf.as_mut_ptr(), buf.len()) };
            true
        }
    }
}

#[cfg(feature = "rattle")]
#[inline]
pub fn try_delta_decode_u32(moment: &mut u32, buf: &mut [u32]) -> bool {
    match mode() {
        RattleMode::Rust => false,
        RattleMode::Base => {
            *moment = unsafe {
                pcodec_rattle_delta_decode_u32_base(*moment, buf.as_mut_ptr(), buf.len())
            };
            true
        }
        RattleMode::Opt | RattleMode::All => {
            *moment = unsafe {
                pcodec_rattle_delta_decode_u32_opt(*moment, buf.as_mut_ptr(), buf.len())
            };
            true
        }
    }
}

#[cfg(feature = "rattle")]
#[inline]
pub fn try_delta_decode_u64(moment: &mut u64, buf: &mut [u64]) -> bool {
    match mode() {
        RattleMode::Rust => false,
        RattleMode::Base => {
            *moment = unsafe {
                pcodec_rattle_delta_decode_u64_base(*moment, buf.as_mut_ptr(), buf.len())
            };
            true
        }
        RattleMode::Opt | RattleMode::All => {
            *moment = unsafe {
                pcodec_rattle_delta_decode_u64_opt(*moment, buf.as_mut_ptr(), buf.len())
            };
            true
        }
    }
}

#[cfg(feature = "rattle")]
#[inline]
pub fn try_float_to_ordered_u32(src: &[u32], dst: &mut [u32]) -> bool {
    let n = src.len().min(dst.len());
    match mode() {
        RattleMode::Rust => false,
        RattleMode::Base => {
            unsafe {
                pcodec_rattle_float_to_ordered_u32_base(
                    src.as_ptr(),
                    src.len(),
                    dst.as_mut_ptr(),
                    dst.len(),
                    n,
                );
            }
            true
        }
        RattleMode::Opt | RattleMode::All => {
            unsafe {
                pcodec_rattle_float_to_ordered_u32_opt(
                    src.as_ptr(),
                    src.len(),
                    dst.as_mut_ptr(),
                    dst.len(),
                    n,
                );
            }
            true
        }
    }
}

#[cfg(feature = "rattle")]
#[inline]
pub fn try_ordered_to_float_u32(src: &[u32], dst: &mut [u32]) -> bool {
    let n = src.len().min(dst.len());
    match mode() {
        RattleMode::Rust => false,
        RattleMode::Base => {
            unsafe {
                pcodec_rattle_ordered_to_float_u32_base(
                    src.as_ptr(),
                    src.len(),
                    dst.as_mut_ptr(),
                    dst.len(),
                    n,
                );
            }
            true
        }
        RattleMode::Opt | RattleMode::All => {
            unsafe {
                pcodec_rattle_ordered_to_float_u32_opt(
                    src.as_ptr(),
                    src.len(),
                    dst.as_mut_ptr(),
                    dst.len(),
                    n,
                );
            }
            true
        }
    }
}

#[cfg(feature = "rattle")]
#[inline]
pub fn try_float_to_ordered_u64(src: &[u64], dst: &mut [u64]) -> bool {
    let n = src.len().min(dst.len());
    match mode() {
        RattleMode::Rust => false,
        RattleMode::Base => {
            unsafe {
                pcodec_rattle_float_to_ordered_u64_base(
                    src.as_ptr(),
                    src.len(),
                    dst.as_mut_ptr(),
                    dst.len(),
                    n,
                );
            }
            true
        }
        RattleMode::Opt | RattleMode::All => {
            unsafe {
                pcodec_rattle_float_to_ordered_u64_opt(
                    src.as_ptr(),
                    src.len(),
                    dst.as_mut_ptr(),
                    dst.len(),
                    n,
                );
            }
            true
        }
    }
}

#[cfg(feature = "rattle")]
#[inline]
pub fn try_ordered_to_float_u64(src: &[u64], dst: &mut [u64]) -> bool {
    let n = src.len().min(dst.len());
    match mode() {
        RattleMode::Rust => false,
        RattleMode::Base => {
            unsafe {
                pcodec_rattle_ordered_to_float_u64_base(
                    src.as_ptr(),
                    src.len(),
                    dst.as_mut_ptr(),
                    dst.len(),
                    n,
                );
            }
            true
        }
        RattleMode::Opt | RattleMode::All => {
            unsafe {
                pcodec_rattle_ordered_to_float_u64_opt(
                    src.as_ptr(),
                    src.len(),
                    dst.as_mut_ptr(),
                    dst.len(),
                    n,
                );
            }
            true
        }
    }
}

#[cfg(feature = "rattle")]
#[inline]
pub fn try_autocov_dots_f64(v: &[f64], order: usize, dots: &mut [f64]) -> bool {
    if order > 32 || v.len() < order + 1 || dots.len() < order + 1 {
        return false;
    }
    match mode() {
        RattleMode::Rust => false,
        RattleMode::Base => {
            unsafe {
                pcodec_rattle_autocov_dots_f64_base(
                    v.as_ptr(),
                    v.len(),
                    order,
                    dots.as_mut_ptr(),
                    dots.len(),
                );
            }
            true
        }
        RattleMode::Opt | RattleMode::All => {
            unsafe {
                pcodec_rattle_autocov_dots_f64_opt(
                    v.as_ptr(),
                    v.len(),
                    order,
                    dots.as_mut_ptr(),
                    dots.len(),
                );
            }
            true
        }
    }
}

#[cfg(feature = "rattle")]
#[inline]
pub fn try_conv1_decode_order6_u32(
    weights: &[i64],
    bias: i64,
    quantization: u32,
    state: &mut [u32],
    latents: &mut [u32],
) -> bool {
    if weights.len() < 6 || state.len() < 6 || quantization >= 64 {
        return false;
    }
    match mode() {
        RattleMode::Rust => false,
        RattleMode::Base => {
            unsafe {
                pcodec_rattle_conv1_decode_order6_u32_base(
                    weights.as_ptr(),
                    weights.len(),
                    bias,
                    quantization,
                    state.as_mut_ptr(),
                    state.len(),
                    latents.as_mut_ptr(),
                    latents.len(),
                );
            }
            true
        }
        RattleMode::Opt | RattleMode::All => {
            unsafe {
                pcodec_rattle_conv1_decode_order6_u32_opt(
                    weights.as_ptr(),
                    weights.len(),
                    bias,
                    quantization,
                    state.as_mut_ptr(),
                    state.len(),
                    latents.as_mut_ptr(),
                    latents.len(),
                );
            }
            true
        }
    }
}
