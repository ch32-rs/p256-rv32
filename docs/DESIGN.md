# Design notes

## Arithmetic

- All integers are 8 little-endian `u32` limbs.
- Field elements mod p and scalars mod n are kept in Montgomery form (`a·R mod m`, R = 2^256).
- Multiplication is CIOS Montgomery (`mont_mul`): 8 outer iterations, each one 8-limb
  multiply-accumulate (`t += a[i]·b`) followed by one Montgomery reduction step
  (`t = (t + u·m) >> 32`), then a single conditional subtraction.
- Constants (`P_CTX`, `N_CTX`) live in `src/mont.rs` and hold `m`, `n0 = -m⁻¹ mod 2³²`,
  `R² mod m` and `R mod m`. For p, `n0 = 1` falls out of `p ≡ -1 (mod 2³²)`.
- Inversion uses Fermat: `a^(p-2)` for p and `a^(n-2)` for n.
- Scalar reduction of curve x-coordinates and hashes is a single conditional subtract mod n
  (valid because p < 2n and every 256-bit value is < 2n).

### Curve arithmetic (`src/ec.rs`)

- Jacobian coordinates with `a = -3`:
  - doubling: `dbl-2001-b` (`delta`, `gamma`, `beta`, `alpha = 3(X−Z²)(X+Z²)`, …)
  - mixed addition (Jacobian + affine): `madd-2007-bl`
- Scalar multiplication: MSB-first double-and-add with mixed additions. The branch on
  each scalar bit is data-dependent (not constant-time). `verify` uses Shamir's trick
  over `u1·G + u2·Q`.
- Input validation: `sign`/`public_key` require scalars in `[1, n-1]`; `verify` checks
  `r, s ∈ [1, n-1]`; `verify` and `ecdh` require canonical coordinates (`< p`) and an
  on-curve public key (`y² = x³ − 3x + b`). `ecdh` validates the peer key before the
  scalar multiplication (invalid-curve attack protection).

## Backends

`Backend` is a marker trait by const `BackendKind`; `mont_mul::<B>` dispatches to the
reference Rust implementation or the assembly routine at compile time.

### Assembly backend (`src/mont_mul.S`)

- C ABI: `a0=a, a1=b, a2=m, a3=out, a4=n0`; saves/restores `s2–s11` itself.
- Fully unrolled: `t[0..7]` live in `s2–s9`, `t8` in `a6`, `t9` in `a7`, carry in `a5`,
  working pointers in `s10` (a), `s11` (b), `a0` (m), `a1` (out), `a2` (n0), `a3` (ai),
  `a4` (u); `t0–t6` are temporaries.
- Each 32×32→64 product is `mul` + `mulhu`; carries are propagated with `sltu` + `add`
  (RV32IMAC has no `addc` and no `UMAAL` like Cortex-M4).
- Section placement is a cargo feature: with `highcode` the routine goes to `.highcode`
  (which `qingke-rt` copies from flash to RAM at boot); without it, it is a normal
  `.text` function. On QingKe V4A (no I-cache) this is the single biggest performance
  factor: ~1.6k unrolled instructions executed from flash are dominated by flash wait
  states (13,204 cycles/mul vs 2,457 from RAM at 80 MHz). The benchmark firmware enables
  the feature.

### Host builds

On non-`riscv32` targets `AsmBackend` forwards to the Rust implementation so unit tests
and cross-checks compile everywhere. Real RV32 asm correctness is verified by the on-chip
self-test.

## Benchmark firmware (`firmware/`)

- Clock: `rcc::Config::PLL_80MHZ`; interrupts masked; SysTick used as a free-running
  HCLK cycle counter with `mcycle`-style polling (`SYSTICK.cntl`). Note: QingKe V4A's
  `mcycle` CSR reads 0 in this setup, hence SysTick.
- No `defmt`/RTT is linked. The benchmark writes `RESULTS: [u32; 32]` in RAM and then
  spins. The host reads RAM with `probe-rs read` after completion.
- `ch582.yaml` is a minimal probe-rs target description (RAM 32 KiB at `0x20000000`,
  flash 448 KiB at 0) used by `probe-rs read`; the built-in probe-rs database has no CH582
  target at the time of writing.

## Gotchas found while bringing this up

1. **Live RTT attach corrupts the core.** `probe-rs attach` on WCH-Link halts the core for
   memory reads. During long compute this was observed to clobber a core register
   (hard faults with garbage pointers such as RCC register addresses). Results are written
   to RAM instead and read once after the run.
2. **`wlink dump` reads flash, not RAM, for `0x2000xxxx` addresses** on CH582 in this
   toolchain (it returned the flash image bytes at the same offset). Use `probe-rs read`
   (halt-based/abstract access) for RAM.
3. **Executing from flash is slow.** See above — the `.highcode` placement is required to
   get the assembly speed-up; a flash-resident copy is slower than the Rust loops.
4. **`ch5xx-hal` build script** resolves `../ch5xx-data` relative to its own checkout, so
   both repositories need to sit side by side.
