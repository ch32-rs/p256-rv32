# p256-rv32

NIST P-256 (secp256r1) ECDSA and ECDH for 32-bit RISC-V microcontrollers, with a
pure-Rust backend and a hand-written RV32IMAC assembly backend, plus an on-board
benchmark on the WCH CH582.

`no_std`, allocation-free, no external assembler or `build.rs`. The Rust backend is
portable to any 32-bit target; the RV32IMAC assembly backend is selected automatically on
`riscv32` + M-extension targets and falls back to Rust elsewhere. This is a correctness
and performance baseline, not a side-channel-hardened implementation (see Limitations).

## Status

| | |
|---|---|
| Curve | NIST P-256 (secp256r1) |
| Operations | keygen (public key), ECDSA sign, ECDSA verify, ECDH (with peer-key validation) |
| Targets | RV32IMAC (`riscv32imac-unknown-none-elf`), verified on CH582 (QingKe V4A) |
| Backends | `RustBackend` (portable 8×32-bit limb Montgomery) / `AsmBackend` (RV32IMAC assembly) |
| API | `public_key`, `sign`, `verify`, `ecdh` — fixed-size `[u8; 32]` inputs/outputs |
| License | MIT |

## Quick start (host)

```bash
cargo test -p p256-rv32 --release
```

The host tests cover the NIST P-256 test vector and cross-check keys, signatures and
ECDH against the RustCrypto [`p256`](https://crates.io/crates/p256) crate.

## Usage

```rust
use p256_rv32::{public_key, sign, verify, ecdh, RustBackend, AsmBackend};

// Public key: d * G  (32-byte big-endian scalars/coordinates)
let (qx, qy) = public_key::<RustBackend>(&d).unwrap();

// ECDSA sign: z = hash, d = private key, k = caller-supplied nonce (1..n)
// Returns None for invalid d/k, or if r == 0 / s == 0 (retry with a new k).
let sig = sign::<AsmBackend>(&z, &d, &k).unwrap();
assert!(verify::<AsmBackend>(&z, &sig, &qx, &qy));

// ECDH: x coordinate of d * Q
let shared = ecdh::<RustBackend>(&d, &px, &py).unwrap();
```

Callers provide hashing (`z`), the ECDSA nonce `k`, and randomness for key generation —
like the original [Emill/P256-Cortex-M4](https://github.com/Emill/P256-Cortex-M4).
The nonce must be secret, unique per key, and uniformly random in `1..n-1`
(RFC 6979 deterministic nonces are a valid source).

`RustBackend` is portable and works on any 32-bit target; `AsmBackend` has a real RV32
implementation and falls back to the Rust one on non-RV32IM targets.

Feature `highcode` (off by default): places the assembly routine in `.highcode` instead
of `.text`. WCH QingKe runtime crates (`qingke-rt` / `ch5xx-hal` / `ch32-hal`) copy that
section to RAM at boot. Recommended on CH582/CH592 (no I-cache — see benchmark); leave it
off for generic toolchains that do not know the `.highcode` section.

Validation: `sign` and `public_key` require `1 <= d, k < n` and `sign` returns `None` if
`r == 0` or `s == 0`; `verify` and `ecdh` reject non-canonical coordinates (`>= p`),
off-curve points and invalid scalars (`ecdh` validates the peer public key to prevent
invalid-curve attacks). `Signature` is `Debug + PartialEq + Eq + Default`.

## Correctness

Verified on host (7 tests: 3 unit + 4 integration) and on the CH582 board (self-test runs
before and separately from the timing loops):

| Check | Result |
|---|---|
| Host: NIST P-256 vector (`d`, `k`, SHA-256("sample")) `r`/`s` bytes | pass |
| Host: 8 random keys/messages cross-checked both ways with RustCrypto `p256` (sign, verify, public key, ECDH shared secret compared with `diffie_hellman`) | pass |
| Host: invalid inputs rejected — `sign` with d/k = 0 or n, `verify` with r/s out of range, non-canonical x = p (tested with y of the valid point `(0, y0)` so it truly tests canonical rejection), off-curve key, `ecdh` invalid scalar / invalid peer key | pass |
| Host: Montgomery add/sub/mul boundary vectors (0, 1, 2^255, p-2, p-1; expected values checked), both conditional-subtract branches including a `t8 == 0, borrow == 0` vector, `sign` with `s == 0`, `z >= n` reduction, `s = n` verify rejection, tampered signatures rejected | pass |
| Board: NIST vector — pubkey/sign/verify on **both** Rust and asm backends | all pass (status bit 1..64) |
| Board: `mont_mul` asm vs Rust, mod p and n — 256 random **plus 72 boundary** vectors (0, 1, 2, 2^255, m-2, m-1 pairs, full 256-bit range) **plus 2 vectors** hitting `t8 == 0, borrow == 0` | 330 cases, 0 mismatches |
| Board: differential ECDSA — random `d`/`k`/`z` drawn from the full `[1, n-1]` range, Rust vs asm pubkey and signature byte-identical, both verify | 3 cases, 0 failures |
| Board: tampered signatures (flip r low bit, s low bit, r high bit) | 9 checks, 0 false accepts |
| Board: overall status word | `0x1ff` (all checks pass) |

The host build of `AsmBackend` falls back to the Rust implementation, so the on-chip
self-test is the authoritative asm result.

## Benchmark (CH582, QingKe V4A, 80 MHz)

No debug output in the timing path: the firmware links no `defmt`/RTT, prints nothing,
and no debugger is attached while it runs. Cycle counts come from the core SysTick
counter around the measured loops; results are stored to a RAM array and read once
with `probe-rs read` after the firmware has finished. The firmware enables the crate's
`highcode` feature.

| operation | Rust (cycles) | Rust (time) | Asm in RAM (cycles) | Asm (time) | speed-up |
|---|---:|---:|---:|---:|---:|
| `mont_mul` mod p | 8,782 | 109.8 µs | 2,407 | 30.1 µs | 3.65× |
| `mont_mul` mod n | 8,782 | 109.8 µs | 2,407 | 30.1 µs | 3.65× |
| ECDSA sign | 43,659,184 | 545.7 ms | 17,214,144 | 215.2 ms | 2.54× |
| ECDSA verify | 55,575,166 | 694.7 ms | 21,420,522 | 267.8 ms | 2.59× |

Setup: NIST vector, singleton scalar multiplication (naive double-and-add + Fermat
inversion), 1000 field muls / 3 signs / 2 verifies per number.

Key observations (same board):

- The QingKe V4A has **no I-cache**. Executing the unrolled assembly straight from flash
  takes ~13,200 cycles per `mont_mul` — slower than the Rust version. Placing the routine
  in `.highcode` so that `qingke-rt` copies it into RAM at boot drops it to 2,407 cycles.
- Flash-resident code barely benefits from higher clocks: at 48 / 60 / 80 MHz the same
  flash-resident benchmark takes ~110 µs per `mont_mul` (cycles scale with clock). RAM-resident
  code does scale with clock.
- Scalar multiplication uses unconditional double-and-add with Fermat inversion for
  clarity; a windowed scalar multiply / wNAF would cut sign and verify by a further
  ~25–35%.

See [`docs/DESIGN.md`](docs/DESIGN.md) for the implementation details and results layout.

## Repository layout

```
p256-rv32/              no_std library crate (publishable)
  src/mont.rs           8-limb Montgomery CIOS + contexts for p and n
  src/field.rs          GF(p) elements
  src/scalar.rs         scalars mod n
  src/ec.rs             Jacobian curve arithmetic, ECDSA, ECDH
  src/asm.rs            AsmBackend wrapper (section placement / feature gate)
  src/mont_mul.inc      fully unrolled RV32IMAC Montgomery multiply
  tests/p256_test.rs    NIST vector + RustCrypto cross-check (host)
firmware/               CH582 benchmark firmware (ch5xx-hal; separate workspace)
docs/DESIGN.md          implementation notes
ch582.yaml              minimal probe-rs target description for CH582
```

## Building and running the board benchmark

Prerequisites: `wlink` (flashing) and `probe-rs` (reading RAM). The library crate builds
standalone; the firmware crate is excluded from the library workspace and its `ch5xx-hal`
path dependency expects `ch5xx-hal` and `ch5xx-data` checkouts next to this repository
(upstream `ch5xx-hal`'s `build.rs` resolves `../ch5xx-data` relative to itself).

```bash
# Host tests
cargo test -p p256-rv32 --release

# Firmware (riscv32imac-unknown-none-elf; firmware is a separate workspace)
(cd firmware && cargo build --release)
ELF=firmware/target/riscv32imac-unknown-none-elf/release/p256-bench-fw

# Flash
wlink -d 1a86:8010:<serial> flash --chip CH582 --erase $ELF

# Wait ~45 s for the self-test + benchmark to complete, then read RESULTS from RAM
ADDR=$(llvm-nm $ELF | awk '/ B RESULTS$/{print "0x"$1}')
probe-rs read --chip-description-path ./ch582.yaml --chip CH582 \
    --probe 1a86:8010:<serial> b32 $ADDR 18
# 20001460: 50323536 000001ff 04c4b400 0000224e 00000967 0000224e 00000967 029a2fb0
# 20001480: 0106aac0 0350027e 0146d9ea deadbeef 0000014a 00000000 00000003 00000000
# 200014a0: 00000009 00000000
```

`RESULTS` word map:

| index | meaning |
|---|---|
| 0 | magic `0x50323536` |
| 1 | status bits: 1 mont ok · 2 sign rust · 4 sign asm · 8 verify rust · 16 verify asm · 32 pubkey rust · 64 pubkey asm · 128 differential ok · 256 tamper ok |
| 2 | Fsys (Hz) |
| 3 / 4 | `mont_mul` mod p, Rust / asm (cycles) |
| 5 / 6 | `mont_mul` mod n, Rust / asm |
| 7 / 8 | ECDSA sign, Rust / asm (cycles) |
| 9 / 10 | ECDSA verify, Rust / asm (cycles) |
| 11 | `0xdeadbeef` — benchmark completed |
| 12 / 13 | `mont_mul` equivalence cases (random + boundary) / mismatches |
| 14 / 15 | differential ECDSA cases / failures |
| 16 / 17 | tampered signature checks / false accepts |

> Note: `probe-rs attach` for live RTT reading halts the core on WCH-Link, which was
> observed to perturb the running core and inflate timings; and `wlink dump` on CH582
> returns flash-mirror data rather than RAM. Reading RAM once with `probe-rs read` after
> the run avoids both.

## Limitations

- `sign` takes the nonce `k` from the caller; no built-in TRNG or RFC 6979. Key generation
  also requires caller-provided randomness.
- Assembly backend is validated on CH582 (QingKe V4A); CH592/CH583 use the same core family
  but have not been run on hardware. Remember to enable the `highcode` feature on CH58x/59x;
  without it the assembly runs from flash and is slower than the Rust loops (no I-cache).
- Scalar multiplication and field inversion are straightforward (not wNAF / not
  batch-inverted); see benchmark notes for expected gains.
- Not constant-time: scalar multiplication branches on scalar bits and modular reduction
  branches on carries; there is no blinding or fault-attack hardening. Treat it as a
  correctness/performance baseline, not a side-channel-hardened crypto library.

## License

MIT — see [LICENSE-MIT](LICENSE-MIT).
