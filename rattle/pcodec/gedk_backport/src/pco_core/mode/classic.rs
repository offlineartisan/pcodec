use std::mem::MaybeUninit;

use crate::pco_core::data_types::{Number, SplitLatents};
use crate::pco_core::dyn_slices::DynLatentSlice;
use crate::pco_core::errors::PcoResult;
use crate::pco_core::metadata::DynLatents;

pub(crate) fn split_latents<T: Number>(nums: &[T]) -> SplitLatents {
    #[cfg(feature = "rattle")]
    {
        if std::any::TypeId::of::<T>() == std::any::TypeId::of::<f32>() {
            let src = unsafe { std::slice::from_raw_parts(nums.as_ptr().cast::<u32>(), nums.len()) };
            let mut dst = vec![0_u32; nums.len()];
            if crate::rattle_bridge::try_float_to_ordered_u32(src, &mut dst) {
                return SplitLatents {
                    primary: DynLatents::new(dst),
                    secondary: None,
                };
            }
        } else if std::any::TypeId::of::<T>() == std::any::TypeId::of::<f64>() {
            let src = unsafe { std::slice::from_raw_parts(nums.as_ptr().cast::<u64>(), nums.len()) };
            let mut dst = vec![0_u64; nums.len()];
            if crate::rattle_bridge::try_float_to_ordered_u64(src, &mut dst) {
                return SplitLatents {
                    primary: DynLatents::new(dst),
                    secondary: None,
                };
            }
        }
    }
    let primary = DynLatents::new(nums.iter().map(|&x| x.to_latent_ordered()).collect());
    SplitLatents {
        primary,
        secondary: None,
    }
}

pub(crate) fn join_latents<T: Number>(
    primary: DynLatentSlice,
    dst: &mut [MaybeUninit<T>],
) -> PcoResult<()> {
    let slice = primary.downcast::<T::L>().unwrap();
    #[cfg(feature = "rattle")]
    {
        if std::any::TypeId::of::<T>() == std::any::TypeId::of::<f32>() {
            let src = unsafe { std::slice::from_raw_parts(slice.as_ptr().cast::<u32>(), slice.len()) };
            let out = unsafe {
                std::slice::from_raw_parts_mut(dst.as_mut_ptr().cast::<u32>(), dst.len())
            };
            if crate::rattle_bridge::try_ordered_to_float_u32(src, out) {
                return Ok(());
            }
        } else if std::any::TypeId::of::<T>() == std::any::TypeId::of::<f64>() {
            let src = unsafe { std::slice::from_raw_parts(slice.as_ptr().cast::<u64>(), slice.len()) };
            let out = unsafe {
                std::slice::from_raw_parts_mut(dst.as_mut_ptr().cast::<u64>(), dst.len())
            };
            if crate::rattle_bridge::try_ordered_to_float_u64(src, out) {
                return Ok(());
            }
        }
    }
    for (&l, num) in slice.iter().zip(dst.iter_mut()) {
        num.write(T::from_latent_ordered(l));
    }
    Ok(())
}
