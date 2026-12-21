use crate::pco_core::data_types::Latent;

fn first_order_encode_consecutive_in_place<L: Latent>(latents: &mut [L]) {
    if latents.len() <= 1 {
        return;
    }
    #[cfg(feature = "rattle")]
    {
        if std::any::TypeId::of::<L>() == std::any::TypeId::of::<u32>() {
            let s = unsafe {
                std::slice::from_raw_parts_mut(latents.as_mut_ptr().cast::<u32>(), latents.len())
            };
            if crate::rattle_bridge::try_delta_encode_u32(s) {
                return;
            }
        } else if std::any::TypeId::of::<L>() == std::any::TypeId::of::<u64>() {
            let s = unsafe {
                std::slice::from_raw_parts_mut(latents.as_mut_ptr().cast::<u64>(), latents.len())
            };
            if crate::rattle_bridge::try_delta_encode_u64(s) {
                return;
            }
        }
    }
    // Backward 8-wide unrolled chunk subtraction (zero loop-carried dependency).
    let mut i = latents.len();
    while i >= 9 {
        let base = i - 8;
        let prev = [
            latents[base - 1],
            latents[base],
            latents[base + 1],
            latents[base + 2],
            latents[base + 3],
            latents[base + 4],
            latents[base + 5],
            latents[base + 6],
        ];
        for k in 0..8 {
            latents[base + k] = latents[base + k].wrapping_sub(prev[k]);
        }
        i = base;
    }
    for j in (1..i).rev() {
        latents[j] = latents[j].wrapping_sub(latents[j - 1]);
    }
}

// Used for a single page, so we return the delta moments.
// All encode in place functions leave junk data (`order`
// latents in this case) at the front of the latents.
// Using the front instead of the back is preferable because it makes the lookback
// encode function simpler and faster.
#[inline(never)]
pub fn encode_in_place<L: Latent>(order: usize, mut latents: &mut [L]) -> Vec<L> {
    // TODO this function could be made faster by doing all steps on mini batches
    // of ~512 at a time
    let mut page_moments = Vec::with_capacity(order);
    for _ in 0..order {
        page_moments.push(latents.first().copied().unwrap_or(L::ZERO));

        first_order_encode_consecutive_in_place(latents);
        let truncated_start = latents.len().min(1);
        latents = &mut latents[truncated_start..];
    }
    super::toggle_center_in_place(latents);

    page_moments
}

fn first_order_decode_consecutive_in_place<L: Latent>(moment: &mut L, latents: &mut [L]) {
    #[cfg(feature = "rattle")]
    {
        if std::any::TypeId::of::<L>() == std::any::TypeId::of::<u32>() {
            let s = unsafe {
                std::slice::from_raw_parts_mut(latents.as_mut_ptr().cast::<u32>(), latents.len())
            };
            let m = unsafe { &mut *(moment as *mut L).cast::<u32>() };
            if crate::rattle_bridge::try_delta_decode_u32(m, s) {
                return;
            }
        } else if std::any::TypeId::of::<L>() == std::any::TypeId::of::<u64>() {
            let s = unsafe {
                std::slice::from_raw_parts_mut(latents.as_mut_ptr().cast::<u64>(), latents.len())
            };
            let m = unsafe { &mut *(moment as *mut L).cast::<u64>() };
            if crate::rattle_bridge::try_delta_decode_u64(m, s) {
                return;
            }
        }
    }
    let mut m = *moment;
    let mut chunks = latents.chunks_exact_mut(4);
    for c in &mut chunks {
        let d0 = c[0];
        let d1 = c[1];
        let d2 = c[2];
        let d3 = c[3];
        let m1 = m.wrapping_add(d0);
        let m2 = m1.wrapping_add(d1);
        let m3 = m2.wrapping_add(d2);
        let m4 = m3.wrapping_add(d3);
        c[0] = m;
        c[1] = m1;
        c[2] = m2;
        c[3] = m3;
        m = m4;
    }
    for delta in chunks.into_remainder() {
        let tmp = *delta;
        *delta = m;
        m = m.wrapping_add(tmp);
    }
    *moment = m;
}

// used for a single batch, so we mutate the delta moments
#[inline(never)]
pub fn decode_in_place<'a, L: Latent>(delta_moments: &mut [L], latents: &'a mut [L]) -> &'a [L] {
    super::toggle_center_in_place(latents);
    for moment in delta_moments.iter_mut().rev() {
        first_order_decode_consecutive_in_place(moment, latents);
    }
    latents
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_consecutive_encode_decode() {
        let orig_latents: Vec<u32> = vec![2, 2, 1, u32::MAX, 0];
        let mut deltas = orig_latents.clone();
        let order = 2;
        let mut moments = encode_in_place(order, &mut deltas);

        // Encoding left junk deltas at the front,
        // but for decoding we need junk deltas at the end.
        let mut deltas_to_decode = Vec::new();
        deltas_to_decode.extend(&deltas[order..]);
        for _ in 0..order {
            deltas_to_decode.push(1337);
        }
        let mut deltas = deltas_to_decode;

        // decode in two parts to show we keep state properly
        decode_in_place(&mut moments, &mut deltas[..3]);
        assert_eq!(&deltas[..3], &orig_latents[..3]);

        decode_in_place(&mut moments, &mut deltas[3..]);
        assert_eq!(&deltas[3..5], &orig_latents[3..5]);
    }
}
