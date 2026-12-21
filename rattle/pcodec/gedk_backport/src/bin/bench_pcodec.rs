//! Pinned baseline benchmark for `pcodec_gedk` (`pco` v1.1.0 pure-Rust port).
//!
//! Run with:
//! `taskset -c 0 cargo run --offline --release --bin bench_pcodec`

use std::fs;
use std::hint::black_box;
use std::path::PathBuf;
use std::time::Instant;

use pcodec_gedk::dsp::{
    compress_into_vec, simple_decompress_into, ChunkConfig, DeltaSpec, ModeSpec, Number, PagingSpec,
};

const WARMUP_ROUNDS: usize = 5;
const BENCH_ROUNDS: usize = 35;

fn oracle_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("oracle")
}

fn read_i32s(bytes: &[u8]) -> Vec<i32> {
    bytes
        .chunks_exact(4)
        .map(|c| i32::from_le_bytes(c.try_into().unwrap()))
        .collect()
}

fn read_i64s(bytes: &[u8]) -> Vec<i64> {
    bytes
        .chunks_exact(8)
        .map(|c| i64::from_le_bytes(c.try_into().unwrap()))
        .collect()
}

fn read_f32s(bytes: &[u8]) -> Vec<f32> {
    bytes
        .chunks_exact(4)
        .map(|c| f32::from_le_bytes(c.try_into().unwrap()))
        .collect()
}

fn read_f64s(bytes: &[u8]) -> Vec<f64> {
    bytes
        .chunks_exact(8)
        .map(|c| f64::from_le_bytes(c.try_into().unwrap()))
        .collect()
}

fn median(samples: &mut [u64]) -> u64 {
    samples.sort_unstable();
    let mid = samples.len() / 2;
    if samples.len() % 2 == 1 {
        samples[mid]
    } else {
        (samples[mid - 1] + samples[mid]) / 2
    }
}

fn p99(samples: &mut [u64]) -> u64 {
    samples.sort_unstable();
    let idx = ((samples.len() as f64) * 0.99).ceil() as usize;
    samples[idx.saturating_sub(1).min(samples.len() - 1)]
}

fn bench_workload<T: Number>(
    label: &str,
    input: &[T],
    golden_pco: &[u8],
    config: &ChunkConfig,
    raw_bytes: usize,
) {
    let mut comp_buf = Vec::with_capacity(raw_bytes + 4096);
    let mut dec_buf = vec![T::default(); input.len()];

    // Warmup
    for _ in 0..WARMUP_ROUNDS {
        compress_into_vec(black_box(input), config, &mut comp_buf).unwrap();
        let p = simple_decompress_into(black_box(golden_pco), &mut dec_buf).unwrap();
        black_box(p.n_processed);
    }

    let mut comp_ns = Vec::with_capacity(BENCH_ROUNDS);
    let mut dec_ns = Vec::with_capacity(BENCH_ROUNDS);

    for _ in 0..BENCH_ROUNDS {
        let t0 = Instant::now();
        compress_into_vec(black_box(input), config, &mut comp_buf).unwrap();
        let dt = t0.elapsed().as_nanos() as u64;
        black_box(comp_buf.as_slice());
        comp_ns.push(dt);
    }

    for _ in 0..BENCH_ROUNDS {
        let t0 = Instant::now();
        let p = simple_decompress_into(black_box(golden_pco), &mut dec_buf).unwrap();
        let dt = t0.elapsed().as_nanos() as u64;
        black_box(p.n_processed);
        black_box(dec_buf.as_slice());
        dec_ns.push(dt);
    }

    let comp_med = median(&mut comp_ns.clone());
    let comp_p99 = p99(&mut comp_ns);
    let dec_med = median(&mut dec_ns.clone());
    let dec_p99 = p99(&mut dec_ns);

    let comp_mbps = (raw_bytes as f64 / (1024.0 * 1024.0)) / (comp_med as f64 / 1e9);
    let dec_mbps = (raw_bytes as f64 / (1024.0 * 1024.0)) / (dec_med as f64 / 1e9);
    let ratio = raw_bytes as f64 / comp_buf.len() as f64;

    println!(
        "{:<46} {:>7.2}x | comp {:>7.1} us (p99 {:>7.1}, {:>6.1} MiB/s) | dec {:>6.1} us (p99 {:>6.1}, {:>7.1} MiB/s)",
        label,
        ratio,
        comp_med as f64 / 1e3,
        comp_p99 as f64 / 1e3,
        comp_mbps,
        dec_med as f64 / 1e3,
        dec_p99 as f64 / 1e3,
        dec_mbps
    );
}

fn main() {
    let base = oracle_dir();
    let cfg_auto = ChunkConfig::default()
        .with_compression_level(8)
        .with_mode_spec(ModeSpec::Auto)
        .with_delta_spec(DeltaSpec::Auto)
        .with_paging_spec(PagingSpec::EqualPagesUpTo(262144))
        .with_enable_8_bit(false);
    let cfg_classic_d1 = ChunkConfig::default()
        .with_compression_level(8)
        .with_mode_spec(ModeSpec::Classic)
        .with_delta_spec(DeltaSpec::TryConsecutive(1))
        .with_paging_spec(PagingSpec::EqualPagesUpTo(262144))
        .with_enable_8_bit(false);
    let cfg_lookback = ChunkConfig::default()
        .with_compression_level(8)
        .with_mode_spec(ModeSpec::Classic)
        .with_delta_spec(DeltaSpec::TryLookback)
        .with_paging_spec(PagingSpec::EqualPagesUpTo(262144))
        .with_enable_8_bit(false);
    let cfg_conv1 = ChunkConfig::default()
        .with_compression_level(8)
        .with_mode_spec(ModeSpec::Classic)
        .with_delta_spec(DeltaSpec::TryConv1(6))
        .with_paging_spec(PagingSpec::EqualPagesUpTo(262144))
        .with_enable_8_bit(false);
    let cfg_intmult = ChunkConfig::default()
        .with_compression_level(8)
        .with_mode_spec(ModeSpec::TryIntMult(1000))
        .with_delta_spec(DeltaSpec::TryConsecutive(1))
        .with_paging_spec(PagingSpec::EqualPagesUpTo(262144))
        .with_enable_8_bit(false);
    let cfg_fquant = ChunkConfig::default()
        .with_compression_level(8)
        .with_mode_spec(ModeSpec::TryFloatQuant(8))
        .with_delta_spec(DeltaSpec::Auto)
        .with_paging_spec(PagingSpec::EqualPagesUpTo(262144))
        .with_enable_8_bit(false);
    let cfg_fmult = ChunkConfig::default()
        .with_compression_level(8)
        .with_mode_spec(ModeSpec::TryFloatMult(0.01))
        .with_delta_spec(DeltaSpec::Auto)
        .with_paging_spec(PagingSpec::EqualPagesUpTo(262144))
        .with_enable_8_bit(false);
    let cfg_paged = ChunkConfig::default()
        .with_compression_level(8)
        .with_mode_spec(ModeSpec::Auto)
        .with_delta_spec(DeltaSpec::Auto)
        .with_paging_spec(PagingSpec::EqualPagesUpTo(16384))
        .with_enable_8_bit(false);

    println!(
        "pcodec_gedk pinned baseline (warmup={WARMUP_ROUNDS}, rounds={BENCH_ROUNDS}, preallocated buffers)"
    );
    println!("{}", "-".repeat(126));

    // i32 workloads
    let i32_ts_raw = fs::read(base.join("inputs/i32_timestamps_jitter_16384.bin")).unwrap();
    let i32_ts = read_i32s(&i32_ts_raw);
    for (case_id, cfg) in [
        ("i32_timestamps_jitter_16384__auto_lvl8", &cfg_auto),
        (
            "i32_timestamps_jitter_16384__classic_delta1_lvl8",
            &cfg_classic_d1,
        ),
        ("i32_timestamps_jitter_16384__lookback_lvl8", &cfg_lookback),
        ("i32_timestamps_jitter_16384__conv1_o6_lvl8", &cfg_conv1),
    ] {
        let golden = fs::read(base.join(format!("golden/{case_id}.pco.bin"))).unwrap();
        bench_workload(case_id, &i32_ts, &golden, cfg, i32_ts_raw.len());
    }

    // i64 workloads
    let i64_tel_raw = fs::read(base.join("inputs/i64_telemetry_counters_16384.bin")).unwrap();
    let i64_tel = read_i64s(&i64_tel_raw);
    for (case_id, cfg) in [
        ("i64_telemetry_counters_16384__auto_lvl8", &cfg_auto),
        (
            "i64_telemetry_counters_16384__intmult_1000_lvl8",
            &cfg_intmult,
        ),
    ] {
        let golden = fs::read(base.join(format!("golden/{case_id}.pco.bin"))).unwrap();
        bench_workload(case_id, &i64_tel, &golden, cfg, i64_tel_raw.len());
    }

    // f32 workloads
    let f32_sin_raw = fs::read(base.join("inputs/f32_sensor_sine_noise_16384.bin")).unwrap();
    let f32_sin = read_f32s(&f32_sin_raw);
    for (case_id, cfg) in [
        ("f32_sensor_sine_noise_16384__auto_lvl8", &cfg_auto),
        (
            "f32_sensor_sine_noise_16384__floatquant_8_lvl8",
            &cfg_fquant,
        ),
        ("f32_sensor_sine_noise_16384__conv1_o6_lvl8", &cfg_conv1),
    ] {
        let golden = fs::read(base.join(format!("golden/{case_id}.pco.bin"))).unwrap();
        bench_workload(case_id, &f32_sin, &golden, cfg, f32_sin_raw.len());
    }

    // f64 workloads
    let f64_sci_raw = fs::read(base.join("inputs/f64_scientific_timeseries_16384.bin")).unwrap();
    let f64_sci = read_f64s(&f64_sci_raw);
    for (case_id, cfg) in [
        ("f64_scientific_timeseries_16384__auto_lvl8", &cfg_auto),
        (
            "f64_scientific_timeseries_16384__floatmult_0p01_lvl8",
            &cfg_fmult,
        ),
    ] {
        let golden = fs::read(base.join(format!("golden/{case_id}.pco.bin"))).unwrap();
        bench_workload(case_id, &f64_sci, &golden, cfg, f64_sci_raw.len());
    }

    // Long-stream workloads (65536 elements)
    let f32_long_raw = fs::read(base.join("inputs/f32_long_stream_65536.bin")).unwrap();
    let f32_long = read_f32s(&f32_long_raw);
    for (case_id, cfg) in [
        ("f32_long_stream_65536__auto_lvl8", &cfg_auto),
        ("f32_long_stream_65536__paged_16384_lvl8", &cfg_paged),
    ] {
        let golden = fs::read(base.join(format!("golden/{case_id}.pco.bin"))).unwrap();
        bench_workload(case_id, &f32_long, &golden, cfg, f32_long_raw.len());
    }

    let i32_long_raw = fs::read(base.join("inputs/i32_long_stream_65536.bin")).unwrap();
    let i32_long = read_i32s(&i32_long_raw);
    let golden = fs::read(base.join("golden/i32_long_stream_65536__auto_lvl8.pco.bin")).unwrap();
    bench_workload(
        "i32_long_stream_65536__auto_lvl8",
        &i32_long,
        &golden,
        &cfg_auto,
        i32_long_raw.len(),
    );

    let f64_sp_raw = fs::read(base.join("inputs/f64_specials_4096.bin")).unwrap();
    let f64_sp = read_f64s(&f64_sp_raw);
    let golden = fs::read(base.join("golden/f64_specials_4096__auto_lvl8.pco.bin")).unwrap();
    bench_workload(
        "f64_specials_4096__auto_lvl8",
        &f64_sp,
        &golden,
        &cfg_auto,
        f64_sp_raw.len(),
    );
}
