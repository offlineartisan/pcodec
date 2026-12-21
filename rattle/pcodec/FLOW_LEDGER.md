# Rattle DSP Flow Ledger — `pcodec`

- **Upstream:** `pcodec/pcodec` (`pco` v1.1.0, commit `7387c94a57d17b2e712ffc7c01a51d1d8c91e05e`), Apache-2.0
- **Target hardware:** `x86_64-linux`
- **Locked numerical contract:** **Regime A (bit-exact lossless round-trip)** — `simple_decompress(simple_compress(x)) === x` bit-for-bit across all 27 cases (`i32`, `i64`, `f32`, `f64`, including `-0.0`, subnormals, `±inf`, and NaN payloads; Classic/IntMult/FloatQuant/FloatMult + NoOp/Consecutive/Lookback/Conv1 + ANS).

## Stage 1 — Oracle Freeze
- **Status:** `done` (delegated to [stage1-oracle: pcodec](t3-thread://v2/1b5c15e2-c8bc-4fd4-a262-ad855a7ed409/thread:delegated-task:command%3Amcp%3A96770c81-b5c7-41b6-8bb0-f05d99b43fa3%3Adelegate-task%3Addaf10e6-b8e5-40ba-8465-0744508bbe6b))
- **Upstream tests:** `140 passed, 0 failed` (`135` unit + `5` doc-tests)
- **Fixtures:** 10 inputs + 54 goldens (27 `.pco.bin` + 27 `.decompressed.bin`), 65/65 SHA-256 verified under `dsp_flow/pcodec/oracle/` (`manifest.json`, `sha256sums.txt`), `27/27` bit-exact lossless round-trip.

## Stage 2 — GEDK Pure-Rust Port
- **Status:** `done` (delegated to [stage2-gedk: pcodec](t3-thread://v2/1b5c15e2-c8bc-4fd4-a262-ad855a7ed409/thread:delegated-task:command%3Amcp%3A96770c81-b5c7-41b6-8bb0-f05d99b43fa3%3Adelegate-task%3A41b674fa-2388-4724-8ff8-47b6d496afc8))
- **Crate:** `dsp_flow/pcodec/gedk_app/` (`pcodec_gedk`, pinning only `gedk` with `default-features = false`, `[features] default = []` / `rattle = []`, zero extra crates.io deps, offline `Cargo.lock` seeded from `gedk`)
- **Verification:** `cargo fmt --check` exit `0`, `cargo test --offline --release` `52/52` passed (`0` warnings), **`27/27` byte-for-byte wire EXACT & bit-exact decompression** (incl. `-0.0`, subnormals, `±inf`, quiet/signaling/payloaded NaNs). Untouched snapshot in `gedk_app/orig_snapshot/dsp.rs`.
- **Pinned baseline (`taskset -c 0`, warmup=5, rounds=35):** `i32_16k auto` comp `340.0 us` / dec `37.2 us` (`1678.8 MiB/s`); `i64_16k auto` comp `390.6 us` / dec `37.9 us` (`3297.1 MiB/s`); `f32_16k auto` comp `851.1 us` / dec `41.6 us` (`1500.7 MiB/s`); `f64_16k auto` comp `1068.4 us` / dec `51.0 us` (`2453.1 MiB/s`); `f32_65k auto` comp `1814.3 us` / dec `164.7 us` (`1518.2 MiB/s`); `i32_65k auto` comp `1050.3 us` / dec `151.5 us` (`1650.6 MiB/s`).

## Stage 3 — Proved Rattle Baseline
- **Status:** `done`
- **Crates (`prototypes/pcodec/`):** `//pcodec/base:pcodec_base` (`#![total]`, `proved = True`, **0 axioms / 0 postulates / 0 sorry / 0 admit / 0 unproved**), `//pcodec:libpcodec_rattle.so` (`o3 = True`, `whole_program = True`, `-fuse-ld=bfd`).
- **Kernels & Theorems:** `toggle_center_u{32,64}_base`, `delta_{encode,decode}_u{32,64}_base`, `float_to_ordered_u{32,64}_base`, `ordered_to_float_u{32,64}_base`, `autocov_dots_f64_base`, `conv1_decode_order6_u32_base`; 8 mechanized `ℚ` algebraic proofs in `PcodecTheorems.antt` (`ring (reify atom)` covering consecutive delta round-trip/telescoping, center-shift involution, 4-way autocovariance associativity, Conv1 residual round-trip, and IntMult reconstruction).
- **Planted-bug check:** Semantic assertion mutation in `pcodec_base` rejected by `bazel test //pcodec/base:pcodec_base_test --nocache_test_results` and restored.

## Stage 4 — Proved Rattle Optimization
- **Status:** `done`
- **Crate (`prototypes/pcodec/opt/`):** `//pcodec/opt:pcodec_opt` (`#![total]`, `proved = True`, **0 axioms**), lane-exact IEEE-754 `f64x4` SIMD spec/proof (`autocov_mac_f64x4` in `specs/Lib.antt` + `proofs/Lib.antt`), `u32x8`/`u64x4` AVX2 `toggle_center`, backward zero-dependency `delta_encode`, 4-unrolled `delta_decode`, `u32x8`/`u64x4` branchless float-bit ordering, `f64x4` `autocov_dots_f64_opt`, and register-resident scalar shift-register `conv1_decode_order6_u32_opt`.
- **Planted-bug check:** `let out = acc + prod;` → `let out = acc - prod;` in `autocov_mac_f64x4` rejected at proof-check time by `bazel test //pcodec/opt:pcodec_opt_test --nocache_test_results` and restored.
- **Disassembly audit (`objdump -d libpcodec_rattle.so`):** `642` `ymm` + `192` `xmm` SIMD instructions, **`0` `ud2` in hot kernels** (only the 2 runtime `_overflow`/`_panic` stubs).

## Stage 5 — Backport & 3-Way Benchmark
- **Status:** `done`
- **Parity:** `52/52` tests (`27/27` byte-for-byte wire exact + bit-exact decompression incl. `-0.0`, subnormals, `±inf`, NaN payloads) across default zero-Rattle pure Rust and all 4 `PCODEC_RATTLE` modes (`rust`, `base`, `opt`, `all`).
- **3-way pinned benchmark (`taskset -c 0`, 15 interleaved rounds, `dsp_flow/pcodec/bench/{timings.csv,run.json}`):**
  - `i32_timestamps_jitter_16384__conv1_o6_lvl8` dec: `106.2 → 69.9 → 67.1 us` (**`1.52×`** / **`1.58×`**, `107.7%` cap)
  - `f32_sensor_sine_noise_16384__conv1_o6_lvl8` dec: `104.6 → 68.7 → 66.3 us` (**`1.52×`** / **`1.58×`**, `106.7%` cap)
  - `i32_timestamps_jitter_16384__conv1_o6_lvl8` comp: `249.2 → 221.1 → 223.9 us` (**`1.13×`** / **`1.11×`**, `90.0%` cap)
  - `i32_long_stream_65536__auto_lvl8` comp: `2030.8 → 1790.3 → 1782.0 us` (**`1.13×`** / **`1.14×`**, `103.5%` cap)
  - `f64_scientific_timeseries_16384__auto_lvl8` comp: `2141.4 → 1926.7 → 2060.6 us` (**`1.11×`** / **`1.04×`**)
  - `f32_long_stream_65536__auto_lvl8` comp: `3686.3 → 3807.2 → 3338.9 us` (`0.97×` / **`1.10×`** backport)

## Stage 6 — Final Check
- **Status:** `done`
- **Gate:** `./dsp_flow/pcodec/check` exited `0` (0 axioms, `bazel test //pcodec/... --nocache_test_results`, default zero-Rattle `--offline` tests, Rattle parity across all 4 modes, `orig_snapshot/dsp.rs` intact).
