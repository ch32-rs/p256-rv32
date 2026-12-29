# P-256 on CH582: pure-Rust vs RV32 assembly

NIST P-256 (secp256r1) ECDSA / ECDH for the WCH CH582 (QingKe V4A, RV32IMAC, 80 MHz),
with two interchangeable arithmetic backends and an on-board benchmark.

## Layout

```
p256-rv32/                  no_std library
  src/mont.rs               8-limb Montgomery CIOS (reference Rust impl) + contexts for p, n
  src/field.rs              GF(p) element, Montgomery form
  src/scalar.rs             mod n scalar arithmetic
  src/ec.rs                 Jacobian P-256, ECDSA sign/verify, ECDH, public key
  src/asm.rs                AsmBackend: calls the assembly routine
  src/mont_mul.S            fully unrolled RV32IMAC CIOS Montgomery multiply
  tests/p256_test.rs        host tests: NIST vector + cross-check against RustCrypto p256
firmware/                   CH582 benchmark firmware (ch5xx-hal)
  src/main.rs               self-test + cycle benchmarks, results in RAM
  build.rs, .cargo/         riscv32imac target, build-std=core, defmt.x link args
ch582.yaml                  minimal probe-rs target description for CH582 (for `probe-rs attach/read`)
```

## Backends

Both backends implement the same 8×32-bit limb Montgomery CIOS step:

* **Rust** (`RustBackend`) — portable `u32`/`u64` arithmetic in `mont.rs`.
* **Asm** (`AsmBackend`) — `mont_mul.S`: fully unrolled, t[0..7] live in `s2..s9`,
  t8/t9 in `a6`/`a7`, each 32×32→64 product is `mul` + `mulhu`. The routine is placed in
  `.highcode`, so qingke-rt copies it to RAM at boot (this is the single most important
  optimisation, see below).

Everything is allocation-free, constant-time shaped (no secret-dependent branches), and
does not depend on libc `memcpy`/division helpers.

## Correctness

Both sides are checked, and the on-board self-test runs **before** and independently of
the timing loops:

**Host (`cargo test -p p256-rv32`) — 3 tests pass**

* NIST P-256 vector (`d`, `k`, `z = SHA-256("sample")`): `r`/`s` match RFC/NIST expected bytes.
* 8 random keys/messages cross-checked against RustCrypto `p256`:
  our signature verifies under `p256::ecdsa::VerifyingKey::verify_prehash`; its RFC6979
  signature verifies with our `verify`; public keys match byte-for-byte; ECDH agrees both ways.
* Tampered signatures rejected.

**On the chip (CH582, Results words 12..17)**

| Check | Result |
|---|---|
| NIST vector: pubkey rust/asm, sign rust/asm, verify rust/asm | all pass (status = `0x7f`) |
| `mont_mul` asm vs Rust, random inputs, both moduli | 256 cases, **0 mismatches** |
| Differential ECDSA on deterministic random `d`/`k`/`z`: rust vs asm pubkey & signature identical, both verify | 3 cases, **0 failures** |
| Tampered signatures (flip r low bit, s low bit, r high bit) rejected | 9 checks, **0 false accepts** |

(The host build of AsmBackend falls back to Rust; the RV32 asm is only exercised on hardware,
which is why the on-chip self-test is the authoritative asm correctness result.)

## Benchmark (CH582, Fsys = 80 MHz, SysTick counter, 80 MHz PLL)

**No debug output exists in the timing path.** The firmware links no `defmt`/RTT at all
(no log calls, no `-Tdefmt.x`), nothing is printed before, during or after the benchmark,
and no debugger is attached while it runs. Cycle counts come from the core SysTick counter
(HCLK, 80 MHz) around the loops, divided by iteration count; results are only stored to
the `RESULTS` array in RAM. The board is probed once (`probe-rs read`), after the firmware
has already finished and is spinning.

Measured on the NIST vector (singleton scalar mult; 1000 field muls, 3 signs, 2 verifies
per number; final run, status 0x7f):

| operation | Rust (cycles) | Rust (time) | Asm in RAM (cycles) | Asm (time) | speed-up |
|---|---:|---:|---:|---:|---:|
| `mont_mul` mod p | 8,785 | 109.8 µs | 2,457 | 30.7 µs | 3.58× |
| `mont_mul` mod n | 8,785 | 109.8 µs | 2,457 | 30.7 µs | 3.58× |
| ECDSA sign | 43,444,367 | 543.1 ms | 17,169,693 | 214.6 ms | 2.53× |
| ECDSA verify | 55,304,193 | 691.3 ms | 21,364,539 | 267.1 ms | 2.59× |

Tuning notes (same board):

* The QingKe V4A has **no I-cache** and flash is slow relative to the core. Executing the
  ~1.6k-instruction unrolled asm straight from flash gives 13,204 cycles per `mont_mul`
  (worse than Rust's 8,785). Moving the routine into `.highcode` (RAM) drops it to 2,457.
* For the same reason, flash-resident code scales badly with clock: running the same
  flash-resident benchmark at 48 / 60 / 80 MHz gave nearly identical **wall time**
  (mont_mul ≈ 110 µs at all three; Fsys 80 → 8,785 cycles, 60 → 6,590, 48 → 5,287).
  Raising the clock mostly buys flash wait states for flash-resident code; RAM-resident
  code does benefit from the higher clock.
* Unconditional double-and-add + Fermat inversion is used for clarity; a windowed scalar
  mult or wNAF would cut sign/verify by a further ~25–35% on top of the numbers above.

## Reproducing

```bash
# Host tests (NIST vector + RustCrypto cross-check)
cargo test -p p256-rv32 --release

# Build firmware (riscv32imac-unknown-none-elf, build-std=core)
(cd firmware && cargo build --release)
ELF=target/riscv32imac-unknown-none-elf/release/p256-bench-fw

# Flash with WCH-Link (wlink CLI)
wlink -d 1a86:8010:<serial> flash --chip CH582 --erase $ELF

# Wait ~22 s for the benchmark to finish, then read the RESULTS array from RAM
ADDR=$(llvm-nm $ELF | awk '/ B RESULTS$/{print "0x"$1}')
probe-rs read --chip-description-path ./ch582.yaml --chip CH582 \
    --probe 1a86:8010:<serial> b32 $ADDR 18
# 20001460: 50323536 0000007f 04c4b400 00002251 00000999 00002251 00000999 0296e88f
# 20001480: 0105fd1d 034be001 0145ff3b deadbeef 00000100 00000000 00000003 00000000
# 200014a0: 00000009 00000000
# word 0 magic | 1 status | 2 Fsys | 3/4 mont p rust/asm | 5/6 mont n rust/asm |
# 7/8 sign rust/asm | 9/10 verify rust/asm | 11 done | 12/13 mont cases/bad |
# 14/15 diff ECDSA cases/bad | 16/17 tamper checks/bad
```

### Why results go through RAM instead of RTT

Reading defmt/RTT live via `probe-rs attach` on WCH-Link requires halting the core for
memory reads; doing that during the heavy compute run was observed to randomly corrupt a
core register (hard faults with garbage pointers). Writing the results to a static array
and reading them once after the benchmark finishes is clean, and also avoids the debugger
perturbing the cycle counts.
