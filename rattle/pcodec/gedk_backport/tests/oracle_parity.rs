use std::fs;
use std::path::PathBuf;

use pcodec_gedk::dsp::{
    inspect_chunk_metas, simple_compress, simple_decompress, simple_decompress_into, ChunkConfig,
    DeltaSpec, ModeSpec, Number, PagingSpec,
};

#[derive(Clone, Copy)]
enum Dtype {
    I32,
    I64,
    F32,
    F64,
}

#[derive(Clone, Copy)]
enum ModeCfg {
    Auto,
    Classic,
    TryIntMult(u64),
    TryFloatQuant(u32),
    TryFloatMult(f64),
}

#[derive(Clone, Copy)]
enum DeltaCfg {
    Auto,
    NoOp,
    TryConsecutive(usize),
    TryLookback,
    TryConv1(usize),
}

#[derive(Clone, Copy)]
enum PageCfg {
    EqualPagesUpTo(usize),
    Exact(&'static [usize]),
}

struct CaseSpec {
    case_id: &'static str,
    input_id: &'static str,
    dtype: Dtype,
    count: usize,
    level: usize,
    mode: ModeCfg,
    delta: DeltaCfg,
    paging: PageCfg,
    golden_compressed_bytes: usize,
}

const EXACT_4CHUNKS: &[usize] = &[10_000, 20_000, 15_536, 20_000];

const CASES: &[CaseSpec] = &[
    CaseSpec {
        case_id: "i32_timestamps_jitter_16384__auto_lvl8",
        input_id: "i32_timestamps_jitter_16384",
        dtype: Dtype::I32,
        count: 16384,
        level: 8,
        mode: ModeCfg::Auto,
        delta: DeltaCfg::Auto,
        paging: PageCfg::EqualPagesUpTo(262144),
        golden_compressed_bytes: 11917,
    },
    CaseSpec {
        case_id: "i64_telemetry_counters_16384__auto_lvl8",
        input_id: "i64_telemetry_counters_16384",
        dtype: Dtype::I64,
        count: 16384,
        level: 8,
        mode: ModeCfg::Auto,
        delta: DeltaCfg::Auto,
        paging: PageCfg::EqualPagesUpTo(262144),
        golden_compressed_bytes: 15341,
    },
    CaseSpec {
        case_id: "f32_sensor_sine_noise_16384__auto_lvl8",
        input_id: "f32_sensor_sine_noise_16384",
        dtype: Dtype::F32,
        count: 16384,
        level: 8,
        mode: ModeCfg::Auto,
        delta: DeltaCfg::Auto,
        paging: PageCfg::EqualPagesUpTo(262144),
        golden_compressed_bytes: 39262,
    },
    CaseSpec {
        case_id: "f64_scientific_timeseries_16384__auto_lvl8",
        input_id: "f64_scientific_timeseries_16384",
        dtype: Dtype::F64,
        count: 16384,
        level: 8,
        mode: ModeCfg::Auto,
        delta: DeltaCfg::Auto,
        paging: PageCfg::EqualPagesUpTo(262144),
        golden_compressed_bytes: 71920,
    },
    CaseSpec {
        case_id: "i32_all_zeros_4096__auto_lvl8",
        input_id: "i32_all_zeros_4096",
        dtype: Dtype::I32,
        count: 4096,
        level: 8,
        mode: ModeCfg::Auto,
        delta: DeltaCfg::Auto,
        paging: PageCfg::EqualPagesUpTo(262144),
        golden_compressed_bytes: 25,
    },
    CaseSpec {
        case_id: "f64_constant_nonzero_4096__auto_lvl8",
        input_id: "f64_constant_nonzero_4096",
        dtype: Dtype::F64,
        count: 4096,
        level: 8,
        mode: ModeCfg::Auto,
        delta: DeltaCfg::Auto,
        paging: PageCfg::EqualPagesUpTo(262144),
        golden_compressed_bytes: 29,
    },
    CaseSpec {
        case_id: "i32_extremes_4096__auto_lvl8",
        input_id: "i32_extremes_4096",
        dtype: Dtype::I32,
        count: 4096,
        level: 8,
        mode: ModeCfg::Auto,
        delta: DeltaCfg::Auto,
        paging: PageCfg::EqualPagesUpTo(262144),
        golden_compressed_bytes: 9260,
    },
    CaseSpec {
        case_id: "f64_specials_4096__auto_lvl8",
        input_id: "f64_specials_4096",
        dtype: Dtype::F64,
        count: 4096,
        level: 8,
        mode: ModeCfg::Auto,
        delta: DeltaCfg::Auto,
        paging: PageCfg::EqualPagesUpTo(262144),
        golden_compressed_bytes: 13703,
    },
    CaseSpec {
        case_id: "f32_long_stream_65536__auto_lvl8",
        input_id: "f32_long_stream_65536",
        dtype: Dtype::F32,
        count: 65536,
        level: 8,
        mode: ModeCfg::Auto,
        delta: DeltaCfg::Auto,
        paging: PageCfg::EqualPagesUpTo(262144),
        golden_compressed_bytes: 151486,
    },
    CaseSpec {
        case_id: "i32_long_stream_65536__auto_lvl8",
        input_id: "i32_long_stream_65536",
        dtype: Dtype::I32,
        count: 65536,
        level: 8,
        mode: ModeCfg::Auto,
        delta: DeltaCfg::Auto,
        paging: PageCfg::EqualPagesUpTo(262144),
        golden_compressed_bytes: 31963,
    },
    CaseSpec {
        case_id: "i32_timestamps_jitter_16384__classic_noop_lvl8",
        input_id: "i32_timestamps_jitter_16384",
        dtype: Dtype::I32,
        count: 16384,
        level: 8,
        mode: ModeCfg::Classic,
        delta: DeltaCfg::NoOp,
        paging: PageCfg::EqualPagesUpTo(262144),
        golden_compressed_bytes: 42358,
    },
    CaseSpec {
        case_id: "i32_timestamps_jitter_16384__classic_delta1_lvl8",
        input_id: "i32_timestamps_jitter_16384",
        dtype: Dtype::I32,
        count: 16384,
        level: 8,
        mode: ModeCfg::Classic,
        delta: DeltaCfg::TryConsecutive(1),
        paging: PageCfg::EqualPagesUpTo(262144),
        golden_compressed_bytes: 11917,
    },
    CaseSpec {
        case_id: "i32_timestamps_jitter_16384__classic_delta2_lvl0",
        input_id: "i32_timestamps_jitter_16384",
        dtype: Dtype::I32,
        count: 16384,
        level: 0,
        mode: ModeCfg::Classic,
        delta: DeltaCfg::TryConsecutive(2),
        paging: PageCfg::EqualPagesUpTo(262144),
        golden_compressed_bytes: 20511,
    },
    CaseSpec {
        case_id: "i32_timestamps_jitter_16384__classic_delta1_lvl12",
        input_id: "i32_timestamps_jitter_16384",
        dtype: Dtype::I32,
        count: 16384,
        level: 12,
        mode: ModeCfg::Classic,
        delta: DeltaCfg::TryConsecutive(1),
        paging: PageCfg::EqualPagesUpTo(262144),
        golden_compressed_bytes: 11920,
    },
    CaseSpec {
        case_id: "i32_timestamps_jitter_16384__lookback_lvl8",
        input_id: "i32_timestamps_jitter_16384",
        dtype: Dtype::I32,
        count: 16384,
        level: 8,
        mode: ModeCfg::Classic,
        delta: DeltaCfg::TryLookback,
        paging: PageCfg::EqualPagesUpTo(262144),
        golden_compressed_bytes: 11925,
    },
    CaseSpec {
        case_id: "i32_timestamps_jitter_16384__conv1_o6_lvl8",
        input_id: "i32_timestamps_jitter_16384",
        dtype: Dtype::I32,
        count: 16384,
        level: 8,
        mode: ModeCfg::Classic,
        delta: DeltaCfg::TryConv1(6),
        paging: PageCfg::EqualPagesUpTo(262144),
        golden_compressed_bytes: 11229,
    },
    CaseSpec {
        case_id: "i64_telemetry_counters_16384__classic_delta1_lvl8",
        input_id: "i64_telemetry_counters_16384",
        dtype: Dtype::I64,
        count: 16384,
        level: 8,
        mode: ModeCfg::Classic,
        delta: DeltaCfg::TryConsecutive(1),
        paging: PageCfg::EqualPagesUpTo(262144),
        golden_compressed_bytes: 15341,
    },
    CaseSpec {
        case_id: "i64_telemetry_counters_16384__intmult_1000_lvl8",
        input_id: "i64_telemetry_counters_16384",
        dtype: Dtype::I64,
        count: 16384,
        level: 8,
        mode: ModeCfg::TryIntMult(1000),
        delta: DeltaCfg::TryConsecutive(1),
        paging: PageCfg::EqualPagesUpTo(262144),
        golden_compressed_bytes: 21879,
    },
    CaseSpec {
        case_id: "f32_sensor_sine_noise_16384__classic_noop_lvl8",
        input_id: "f32_sensor_sine_noise_16384",
        dtype: Dtype::F32,
        count: 16384,
        level: 8,
        mode: ModeCfg::Classic,
        delta: DeltaCfg::NoOp,
        paging: PageCfg::EqualPagesUpTo(262144),
        golden_compressed_bytes: 48607,
    },
    CaseSpec {
        case_id: "f32_sensor_sine_noise_16384__classic_delta1_lvl8",
        input_id: "f32_sensor_sine_noise_16384",
        dtype: Dtype::F32,
        count: 16384,
        level: 8,
        mode: ModeCfg::Classic,
        delta: DeltaCfg::TryConsecutive(1),
        paging: PageCfg::EqualPagesUpTo(262144),
        golden_compressed_bytes: 42750,
    },
    CaseSpec {
        case_id: "f32_sensor_sine_noise_16384__floatquant_8_lvl8",
        input_id: "f32_sensor_sine_noise_16384",
        dtype: Dtype::F32,
        count: 16384,
        level: 8,
        mode: ModeCfg::TryFloatQuant(8),
        delta: DeltaCfg::Auto,
        paging: PageCfg::EqualPagesUpTo(262144),
        golden_compressed_bytes: 39271,
    },
    CaseSpec {
        case_id: "f32_sensor_sine_noise_16384__conv1_o6_lvl8",
        input_id: "f32_sensor_sine_noise_16384",
        dtype: Dtype::F32,
        count: 16384,
        level: 8,
        mode: ModeCfg::Classic,
        delta: DeltaCfg::TryConv1(6),
        paging: PageCfg::EqualPagesUpTo(262144),
        golden_compressed_bytes: 38428,
    },
    CaseSpec {
        case_id: "f64_scientific_timeseries_16384__classic_delta2_lvl8",
        input_id: "f64_scientific_timeseries_16384",
        dtype: Dtype::F64,
        count: 16384,
        level: 8,
        mode: ModeCfg::Classic,
        delta: DeltaCfg::TryConsecutive(2),
        paging: PageCfg::EqualPagesUpTo(262144),
        golden_compressed_bytes: 82287,
    },
    CaseSpec {
        case_id: "f64_scientific_timeseries_16384__floatmult_0p01_lvl8",
        input_id: "f64_scientific_timeseries_16384",
        dtype: Dtype::F64,
        count: 16384,
        level: 8,
        mode: ModeCfg::TryFloatMult(0.01),
        delta: DeltaCfg::Auto,
        paging: PageCfg::EqualPagesUpTo(262144),
        golden_compressed_bytes: 84616,
    },
    CaseSpec {
        case_id: "f64_specials_4096__classic_noop_lvl8",
        input_id: "f64_specials_4096",
        dtype: Dtype::F64,
        count: 4096,
        level: 8,
        mode: ModeCfg::Classic,
        delta: DeltaCfg::NoOp,
        paging: PageCfg::EqualPagesUpTo(262144),
        golden_compressed_bytes: 16215,
    },
    CaseSpec {
        case_id: "f32_long_stream_65536__paged_16384_lvl8",
        input_id: "f32_long_stream_65536",
        dtype: Dtype::F32,
        count: 65536,
        level: 8,
        mode: ModeCfg::Auto,
        delta: DeltaCfg::Auto,
        paging: PageCfg::EqualPagesUpTo(16384),
        golden_compressed_bytes: 92538,
    },
    CaseSpec {
        case_id: "i32_long_stream_65536__paged_exact_4chunks_lvl8",
        input_id: "i32_long_stream_65536",
        dtype: Dtype::I32,
        count: 65536,
        level: 8,
        mode: ModeCfg::Classic,
        delta: DeltaCfg::TryConsecutive(1),
        paging: PageCfg::Exact(EXACT_4CHUNKS),
        golden_compressed_bytes: 24306,
    },
];

fn oracle_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("oracle")
}

fn build_config(spec: &CaseSpec) -> ChunkConfig {
    let mode_spec = match spec.mode {
        ModeCfg::Auto => ModeSpec::Auto,
        ModeCfg::Classic => ModeSpec::Classic,
        ModeCfg::TryIntMult(b) => ModeSpec::TryIntMult(b),
        ModeCfg::TryFloatQuant(k) => ModeSpec::TryFloatQuant(k),
        ModeCfg::TryFloatMult(b) => ModeSpec::TryFloatMult(b),
    };
    let delta_spec = match spec.delta {
        DeltaCfg::Auto => DeltaSpec::Auto,
        DeltaCfg::NoOp => DeltaSpec::NoOp,
        DeltaCfg::TryConsecutive(o) => DeltaSpec::TryConsecutive(o),
        DeltaCfg::TryLookback => DeltaSpec::TryLookback,
        DeltaCfg::TryConv1(o) => DeltaSpec::TryConv1(o),
    };
    let paging_spec = match spec.paging {
        PageCfg::EqualPagesUpTo(n) => PagingSpec::EqualPagesUpTo(n),
        PageCfg::Exact(v) => PagingSpec::Exact(v.to_vec()),
    };
    ChunkConfig::default()
        .with_compression_level(spec.level)
        .with_mode_spec(mode_spec)
        .with_delta_spec(delta_spec)
        .with_paging_spec(paging_spec)
        .with_enable_8_bit(false)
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

fn verify_case_typed<T: Number>(
    spec: &CaseSpec,
    input_vals: &[T],
    golden_pco: &[u8],
    golden_decomp_vals: &[T],
    to_bits: impl Fn(T) -> u64,
) -> (usize, bool, usize) {
    assert_eq!(input_vals.len(), spec.count);
    assert_eq!(golden_decomp_vals.len(), spec.count);
    assert_eq!(golden_pco.len(), spec.golden_compressed_bytes);

    // 1. Decompress frozen golden .pco.bin via simple_decompress
    let dec_golden = simple_decompress::<T>(golden_pco).expect("decompress golden .pco.bin");
    assert_eq!(dec_golden.len(), input_vals.len());
    for (i, (&got, &exp)) in dec_golden.iter().zip(input_vals.iter()).enumerate() {
        assert_eq!(
            to_bits(got),
            to_bits(exp),
            "golden simple_decompress mismatch in {} at idx {}",
            spec.case_id,
            i
        );
    }
    for (i, (&got, &exp)) in dec_golden.iter().zip(golden_decomp_vals.iter()).enumerate() {
        assert_eq!(
            to_bits(got),
            to_bits(exp),
            "golden .decompressed.bin mismatch in {} at idx {}",
            spec.case_id,
            i
        );
    }

    // 2. Decompress frozen golden .pco.bin via simple_decompress_into
    let mut dst = vec![T::default(); spec.count];
    let prog = simple_decompress_into::<T>(golden_pco, &mut dst).expect("decompress_into golden");
    assert!(prog.finished);
    assert_eq!(prog.n_processed, spec.count);
    for (i, (&got, &exp)) in dst.iter().zip(input_vals.iter()).enumerate() {
        assert_eq!(
            to_bits(got),
            to_bits(exp),
            "golden simple_decompress_into mismatch in {} at idx {}",
            spec.case_id,
            i
        );
    }

    // 3. Compress with our port and verify bit-exact round-trip
    let cfg = build_config(spec);
    let comp = simple_compress(input_vals, &cfg).expect("compress");
    let wire_exact = comp == golden_pco;

    let rt = simple_decompress::<T>(&comp).expect("round-trip decompress");
    assert_eq!(rt.len(), input_vals.len());
    for (i, (&got, &exp)) in rt.iter().zip(input_vals.iter()).enumerate() {
        assert_eq!(
            to_bits(got),
            to_bits(exp),
            "round-trip simple_decompress mismatch in {} at idx {}",
            spec.case_id,
            i
        );
    }

    let mut rt_into = vec![T::default(); spec.count];
    let prog2 =
        simple_decompress_into::<T>(&comp, &mut rt_into).expect("round-trip decompress_into");
    assert!(prog2.finished);
    assert_eq!(prog2.n_processed, spec.count);
    for (i, (&got, &exp)) in rt_into.iter().zip(input_vals.iter()).enumerate() {
        assert_eq!(
            to_bits(got),
            to_bits(exp),
            "round-trip simple_decompress_into mismatch in {} at idx {}",
            spec.case_id,
            i
        );
    }

    let metas = inspect_chunk_metas::<T>(&comp).expect("inspect_chunk_metas");
    assert!(!metas.is_empty());

    (comp.len(), wire_exact, metas.len())
}

#[test]
fn oracle_parity_all_27_cases() {
    let base = oracle_dir();
    let golden_dir = base.join("golden");

    // Ensure every frozen .pco.bin file in oracle/golden/ is covered.
    let mut on_disk = fs::read_dir(&golden_dir)
        .expect("read oracle/golden")
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".pco.bin"))
        .collect::<Vec<_>>();
    on_disk.sort();
    assert_eq!(
        on_disk.len(),
        CASES.len(),
        "expected {} golden .pco.bin files on disk",
        CASES.len()
    );

    println!(
        "{:<54} {:>5} {:>7} {:>8} {:>8} {:>6} {:>7}",
        "case_id", "dtype", "count", "goldenB", "portB", "wire", "chunks"
    );
    let mut wire_exact_count = 0usize;
    for spec in CASES {
        let in_bytes =
            fs::read(base.join("inputs").join(format!("{}.bin", spec.input_id))).expect("read in");
        let pco_bytes = fs::read(golden_dir.join(format!("{}.pco.bin", spec.case_id)))
            .expect("read golden pco");
        let dec_bytes = fs::read(golden_dir.join(format!("{}.decompressed.bin", spec.case_id)))
            .expect("read golden decompressed");

        let (port_bytes, wire_exact, chunks, dtype_str) = match spec.dtype {
            Dtype::I32 => {
                let r = verify_case_typed(
                    spec,
                    &read_i32s(&in_bytes),
                    &pco_bytes,
                    &read_i32s(&dec_bytes),
                    |v| v as u32 as u64,
                );
                (r.0, r.1, r.2, "i32")
            }
            Dtype::I64 => {
                let r = verify_case_typed(
                    spec,
                    &read_i64s(&in_bytes),
                    &pco_bytes,
                    &read_i64s(&dec_bytes),
                    |v| v as u64,
                );
                (r.0, r.1, r.2, "i64")
            }
            Dtype::F32 => {
                let r = verify_case_typed(
                    spec,
                    &read_f32s(&in_bytes),
                    &pco_bytes,
                    &read_f32s(&dec_bytes),
                    |v| v.to_bits() as u64,
                );
                (r.0, r.1, r.2, "f32")
            }
            Dtype::F64 => {
                let r = verify_case_typed(
                    spec,
                    &read_f64s(&in_bytes),
                    &pco_bytes,
                    &read_f64s(&dec_bytes),
                    f64::to_bits,
                );
                (r.0, r.1, r.2, "f64")
            }
        };
        if wire_exact {
            wire_exact_count += 1;
        }
        println!(
            "{:<54} {:>5} {:>7} {:>8} {:>8} {:>6} {:>7}",
            spec.case_id,
            dtype_str,
            spec.count,
            spec.golden_compressed_bytes,
            port_bytes,
            if wire_exact { "EXACT" } else { "DIFF" },
            chunks
        );
        assert!(
            wire_exact,
            "compressed bytes differed from upstream oracle on {} ({} vs {} bytes)",
            spec.case_id, port_bytes, spec.golden_compressed_bytes
        );
    }

    println!(
        "SUMMARY: {}/{} bit-exact oracle decompression + round-trip, {}/{} byte-for-byte wire exact",
        CASES.len(),
        CASES.len(),
        wire_exact_count,
        CASES.len()
    );
}

#[test]
fn special_ieee754_f32_and_f64_bit_exact() {
    let f32_vals: Vec<f32> = vec![
        0.0,
        -0.0,
        f32::from_bits(1),
        f32::from_bits(0x8000_0001),
        f32::from_bits(0x007f_ffff),
        f32::MIN_POSITIVE,
        -f32::MIN_POSITIVE,
        f32::MAX,
        f32::MIN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::from_bits(0x7fc0_0000), // canonical qNaN
        f32::from_bits(0xffc0_0000), // negative qNaN
        f32::from_bits(0x7fc1_2345), // payloaded qNaN
        f32::from_bits(0x7f80_0001), // signaling NaN
        f32::from_bits(0xff80_beef), // negative signaling NaN
    ];
    let f32_stream: Vec<f32> = (0..1024).map(|i| f32_vals[i % f32_vals.len()]).collect();
    for mode in [
        ModeSpec::Auto,
        ModeSpec::Classic,
        ModeSpec::TryFloatQuant(8),
    ] {
        let cfg = ChunkConfig::default().with_mode_spec(mode);
        let enc = simple_compress(&f32_stream, &cfg).expect("compress f32 specials");
        let dec = simple_decompress::<f32>(&enc).expect("decompress f32 specials");
        for (i, (&g, &e)) in dec.iter().zip(f32_stream.iter()).enumerate() {
            assert_eq!(g.to_bits(), e.to_bits(), "f32 special idx {i}");
        }
    }

    let f64_vals: Vec<f64> = vec![
        0.0,
        -0.0,
        f64::from_bits(1),
        f64::from_bits(0x8000_0000_0000_0001),
        f64::from_bits(0x000f_ffff_ffff_ffff),
        f64::MIN_POSITIVE,
        -f64::MIN_POSITIVE,
        f64::MAX,
        f64::MIN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::from_bits(0x7ff8_0000_0000_0000),
        f64::from_bits(0xfff8_0000_0000_0000),
        f64::from_bits(0x7ff8_1234_5678_9abc),
        f64::from_bits(0x7ff0_0000_0000_0001),
        f64::from_bits(0xfff0_dead_beef_cafe),
    ];
    let f64_stream: Vec<f64> = (0..1024).map(|i| f64_vals[i % f64_vals.len()]).collect();
    for mode in [
        ModeSpec::Auto,
        ModeSpec::Classic,
        ModeSpec::TryFloatQuant(16),
    ] {
        let cfg = ChunkConfig::default().with_mode_spec(mode);
        let enc = simple_compress(&f64_stream, &cfg).expect("compress f64 specials");
        let dec = simple_decompress::<f64>(&enc).expect("decompress f64 specials");
        for (i, (&g, &e)) in dec.iter().zip(f64_stream.iter()).enumerate() {
            assert_eq!(g.to_bits(), e.to_bits(), "f64 special idx {i}");
        }
    }
}

#[test]
fn gedk_view_constructs() {
    let view = pcodec_gedk::PcodecView::default();
    assert_eq!(view.title, "Pcodec (pco v1.1.0)");
}
