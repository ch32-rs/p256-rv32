//! P-256 benchmark on CH582 (QingKe V4A, RV32IMAC): pure-Rust vs asm backend.
//!
//! Results are written to the `RESULTS` array in RAM and the firmware then
//! spins; read them with `probe-rs read` after the run (wlink dump reads the
//! flash mirror, not RAM). No defmt/RTT is linked: live RTT attach halts the
//! core on WCH-Link, perturbs the run and distorts timings.

#![no_std]
#![no_main]

use ch5xx_hal::rcc;
use core::arch::asm;
use core::hint::black_box;
use panic_halt as _;
use p256_rv32::asm::mont_mul_asm;
use p256_rv32::mont::{mont_mul_rust, MontCtx, N_CTX, P_CTX};
use p256_rv32::{public_key, sign, verify, AsmBackend, RustBackend, Signature};
use qingke_rt::entry;

const D: [u8; 32] = [
    0xc9, 0xaf, 0xa9, 0xd8, 0x45, 0xba, 0x75, 0x16, 0x6b, 0x5c, 0x21, 0x57, 0x67, 0xb1, 0xd6, 0x93,
    0x4e, 0x50, 0xc3, 0xdb, 0x36, 0xe8, 0x9b, 0x12, 0x7b, 0x8a, 0x62, 0x2b, 0x12, 0x0f, 0x67, 0x21,
];
const K: [u8; 32] = [
    0xa6, 0xe3, 0xc5, 0x7d, 0xd0, 0x1a, 0xbe, 0x90, 0x08, 0x65, 0x38, 0x39, 0x83, 0x55, 0xdd, 0x4c,
    0x3b, 0x17, 0xaa, 0x87, 0x33, 0x82, 0xb0, 0xf2, 0x4d, 0x61, 0x29, 0x49, 0x3d, 0x8a, 0xad, 0x60,
];
const Z: [u8; 32] = [
    0xaf, 0x2b, 0xdb, 0xe1, 0xaa, 0x9b, 0x6e, 0xc1, 0xe2, 0xad, 0xe1, 0xd6, 0x94, 0xf4, 0x1f, 0xc7,
    0x1a, 0x83, 0x1d, 0x02, 0x68, 0xe9, 0x89, 0x15, 0x62, 0x11, 0x3d, 0x8a, 0x62, 0xad, 0xd1, 0xbf,
];
const R: [u8; 32] = [
    0xef, 0xd4, 0x8b, 0x2a, 0xac, 0xb6, 0xa8, 0xfd, 0x11, 0x40, 0xdd, 0x9c, 0xd4, 0x5e, 0x81, 0xd6,
    0x9d, 0x2c, 0x87, 0x7b, 0x56, 0xaa, 0xf9, 0x91, 0xc3, 0x4d, 0x0e, 0xa8, 0x4e, 0xaf, 0x37, 0x16,
];
const S: [u8; 32] = [
    0xf7, 0xcb, 0x1c, 0x94, 0x2d, 0x65, 0x7c, 0x41, 0xd4, 0x36, 0xc7, 0xa1, 0xb6, 0xe2, 0x9f, 0x65,
    0xf3, 0xe9, 0x00, 0xdb, 0xb9, 0xaf, 0xf4, 0x06, 0x4d, 0xc4, 0xab, 0x2f, 0x84, 0x3a, 0xcd, 0xa8,
];
const QX: [u8; 32] = [
    0x60, 0xfe, 0xd4, 0xba, 0x25, 0x5a, 0x9d, 0x31, 0xc9, 0x61, 0xeb, 0x74, 0xc6, 0x35, 0x6d, 0x68,
    0xc0, 0x49, 0xb8, 0x92, 0x3b, 0x61, 0xfa, 0x6c, 0xe6, 0x69, 0x62, 0x2e, 0x60, 0xf2, 0x9f, 0xb6,
];
const QY: [u8; 32] = [
    0x79, 0x03, 0xfe, 0x10, 0x08, 0xb8, 0xbc, 0x99, 0xa4, 0x1a, 0xe9, 0xe9, 0x56, 0x28, 0xbc, 0x64,
    0xf2, 0xf1, 0xb2, 0x0c, 0x2d, 0x7e, 0x9f, 0x51, 0x77, 0xa3, 0xc2, 0x94, 0xd4, 0x46, 0x22, 0x99,
];

/// Result words, read back with `probe-rs read`.
/// 0: magic 0x50323536, 1: status bits (1=mont ok, 2=sign rust, 4=sign asm,
/// 8=verify rust, 16=verify asm, 32=pubkey rust, 64=pubkey asm,
/// 128=differential ok, 256=tamper ok), 2: fsys Hz,
/// 3..10: cycle counts; 11: 0xdeadbeef done; 12: mont cases, 13: mont mismatches,
/// 14: differential ECDSA cases, 15: differential failures,
/// 16: tampered-signature checks, 17: tamper false-accepts.
#[unsafe(no_mangle)]
#[used]
pub static mut RESULTS: [u32; 32] = [0; 32];

const ST_MONT: u32 = 1 << 0;
const ST_SIGN_R: u32 = 1 << 1;
const ST_SIGN_A: u32 = 1 << 2;
const ST_VER_R: u32 = 1 << 3;
const ST_VER_A: u32 = 1 << 4;
const ST_PK_R: u32 = 1 << 5;
const ST_PK_A: u32 = 1 << 6;
const ST_DIFF: u32 = 1 << 7;
const ST_TAMPER: u32 = 1 << 8;

#[inline]
fn systick_init() {
    unsafe {
        use ch5xx_hal::pac::SYSTICK;
        SYSTICK.cntl().write(|w| w.set_cntl(0));
        SYSTICK.ctlr().modify(|w| {
            w.set_mode(false);
            w.set_stclk(true);
            w.set_stie(false);
            w.set_ste(true);
        });
    }
}

/// Read the SysTick counter (HCLK cycles; QingKe V4A's mcycle reads 0).
#[inline]
fn systick_read() -> u32 {
    ch5xx_hal::pac::SYSTICK.cntl().read().cntl()
}

fn lcg(state: &mut u32) -> u32 {
    *state = state.wrapping_mul(1664525).wrapping_add(1013904223);
    *state
}

fn rand_limbs(state: &mut u32, ctx: &MontCtx) -> [u32; 8] {
    let mut x = [0u32; 8];
    for v in &mut x {
        *v = lcg(state);
    }
    if p256_rv32::mont::ge(&x, &ctx.m) {
        x = p256_rv32::mont::sub_mod(&x, &ctx.m, &ctx.m);
    }
    x
}

fn lcg_bytes(state: &mut u32, out: &mut [u8; 32]) {
    for chunk in out.chunks_mut(4) {
        let v = lcg(state).to_le_bytes();
        chunk.copy_from_slice(&v);
    }
}

/// Deterministic scalars uniformly-ish in [1, n-1] for differential tests.
fn rand_scalar(state: &mut u32) -> [u8; 32] {
    let mut b = [0u8; 32];
    loop {
        lcg_bytes(state, &mut b);
        let limbs = p256_rv32::mont::from_be_bytes(&b);
        if limbs.iter().any(|&x| x != 0) && !p256_rv32::mont::ge(&limbs, &N_CTX.m) {
            return b;
        }
    }
}

fn selftest() -> u32 {
    let mut status = 0u32;
    let mut put = |idx: usize, v: u32| unsafe {
        let r = &raw mut RESULTS;
        (*r)[idx] = v;
    };

    // 1. mont_mul asm == rust on random inputs, both moduli.
    let mut st = 0x1234_5678u32;
    let mut cases = 0u32;
    let mut bad = 0u32;
    for _ in 0..128 {
        for ctx in [&P_CTX, &N_CTX] {
            let a = rand_limbs(&mut st, ctx);
            let b = rand_limbs(&mut st, ctx);
            cases += 1;
            if mont_mul_rust(&a, &b, &ctx.m, ctx.n0) != mont_mul_asm(&a, &b, &ctx.m, ctx.n0) {
                bad += 1;
            }
        }
    }
    // Boundary vectors (full 256-bit values incl. m-1, m-2, 2^255), all pairs.
    for ctx in [&P_CTX, &N_CTX] {
        let zero = [0u32; 8];
        let one = [1u32, 0, 0, 0, 0, 0, 0, 0];
        let two = [2u32, 0, 0, 0, 0, 0, 0, 0];
        let m1 = p256_rv32::mont::sub_mod(&zero, &one, &ctx.m);
        let m2 = p256_rv32::mont::sub_mod(&zero, &two, &ctx.m);
        let half = [0u32, 0, 0, 0, 0, 0, 0, 0x8000_0000];
        let edge = [zero, one, two, half, m2, m1];
        for a in &edge {
            for b in &edge {
                cases += 1;
                if mont_mul_rust(a, b, &ctx.m, ctx.n0) != mont_mul_asm(a, b, &ctx.m, ctx.n0) {
                    bad += 1;
                }
            }
        }
    }
    // Vectors hitting the (t8 == 0, borrow == 0) conditional-subtract branch:
    // a*b = R + k*m  =>  (a*b)*R^-1 = 1 with CIOS result m + 1.
    {
        let six = [6u32, 0, 0, 0, 0, 0, 0, 0];
        let five = [5u32, 0, 0, 0, 0, 0, 0, 0];
        let bp6 = [
            0x5555_5555, 0x5555_5555, 0x5555_5555, 0x0000_0000, 0x0000_0000, 0x0000_0000,
            0xaaaa_aaab, 0x7fff_ffff,
        ];
        let bn5 = [
            0x65ad_6ddd, 0x9725_288d, 0x87d1_861a, 0x58fa_feef, 0x6666_6666, 0x6666_6666,
            0x3333_3333, 0x6666_6666,
        ];
        for (a, b, ctx) in [(&six, &bp6, &P_CTX), (&five, &bn5, &N_CTX)] {
            cases += 1;
            if mont_mul_rust(a, b, &ctx.m, ctx.n0) != mont_mul_asm(a, b, &ctx.m, ctx.n0) {
                bad += 1;
            }
        }
    }
    put(12, cases);
    put(13, bad);
    if bad == 0 {
        status |= ST_MONT;
    }

    // 2. NIST vector: public key, sign, verify on both backends.
    if let Some((qx, qy)) = public_key::<RustBackend>(&D) {
        if qx == QX && qy == QY {
            status |= ST_PK_R;
        }
    }
    if let Some((qx, qy)) = public_key::<AsmBackend>(&D) {
        if qx == QX && qy == QY {
            status |= ST_PK_A;
        }
    }
    if let Some(sr) = sign::<RustBackend>(&Z, &D, &K) {
        if sr.r == R && sr.s == S {
            status |= ST_SIGN_R;
        }
    }
    if let Some(sa) = sign::<AsmBackend>(&Z, &D, &K) {
        if sa.r == R && sa.s == S {
            status |= ST_SIGN_A;
        }
    }
    let sig = Signature { r: R, s: S };
    if verify::<RustBackend>(&Z, &sig, &QX, &QY) {
        status |= ST_VER_R;
    }
    if verify::<AsmBackend>(&Z, &sig, &QX, &QY) {
        status |= ST_VER_A;
    }

    // 3. Differential ECDSA on deterministic random keys/messages:
    //    rust sign == asm sign byte-for-byte, both verify, tampered sigs fail.
    let n_diff = 3u32;
    let mut st2 = 0x0bad_c0deu32;
    let mut diff_bad = 0u32;
    let mut tamper_checks = 0u32;
    let mut tamper_bad = 0u32;
    for _ in 0..n_diff {
        let d = rand_scalar(&mut st2);
        let k = rand_scalar(&mut st2);
        let mut z = [0u8; 32];
        lcg_bytes(&mut st2, &mut z);

        let (qx, qy) = match public_key::<RustBackend>(&d) {
            Some(v) => v,
            None => {
                diff_bad += 1;
                continue;
            }
        };
        let (aqx, aqy) = match public_key::<AsmBackend>(&d) {
            Some(v) => v,
            None => {
                diff_bad += 1;
                continue;
            }
        };
        let s_r = sign::<RustBackend>(&z, &d, &k);
        let s_a = sign::<AsmBackend>(&z, &d, &k);
        let (s_r, s_a) = match (s_r, s_a) {
            (Some(r), Some(a)) => (r, a),
            _ => {
                diff_bad += 1;
                continue;
            }
        };
        if s_r.r != s_a.r || s_r.s != s_a.s || (qx, qy) != (aqx, aqy) {
            diff_bad += 1;
        }
        if !verify::<RustBackend>(&z, &s_r, &qx, &qy)
            || !verify::<AsmBackend>(&z, &s_a, &qx, &qy)
        {
            diff_bad += 1;
        }
        for i in 0..3u32 {
            tamper_checks += 1;
            let mut t = s_a;
            match i {
                0 => t.r[31] ^= 0x01,
                1 => t.s[31] ^= 0x01,
                _ => t.r[0] ^= 0x80,
            }
            if verify::<AsmBackend>(&z, &t, &qx, &qy) {
                tamper_bad += 1;
            }
        }
    }
    put(14, n_diff);
    put(15, diff_bad);
    put(16, tamper_checks);
    put(17, tamper_bad);
    if diff_bad == 0 && n_diff > 0 {
        status |= ST_DIFF;
    }
    if tamper_bad == 0 && tamper_checks > 0 {
        status |= ST_TAMPER;
    }

    status
}

fn sink(v: u32) {
    black_box(v);
}

fn bench_mont_rust(ctx: &MontCtx, n: u32) -> u32 {
    let mut st = 0xdead_beefu32;
    let a = rand_limbs(&mut st, ctx);
    let b = rand_limbs(&mut st, ctx);
    let mut acc = a;
    let t0 = systick_read();
    for _ in 0..n {
        acc = mont_mul_rust(&acc, &b, &ctx.m, ctx.n0);
        black_box(acc[0]);
    }
    let dt = systick_read().wrapping_sub(t0);
    sink(acc[0]);
    dt / n
}

fn bench_mont_asm(ctx: &MontCtx, n: u32) -> u32 {
    let mut st = 0xdead_beefu32;
    let a = rand_limbs(&mut st, ctx);
    let b = rand_limbs(&mut st, ctx);
    let mut acc = a;
    let t0 = systick_read();
    for _ in 0..n {
        acc = mont_mul_asm(&acc, &b, &ctx.m, ctx.n0);
        black_box(acc[0]);
    }
    let dt = systick_read().wrapping_sub(t0);
    sink(acc[0]);
    dt / n
}

fn bench_sign_rust(n: u32) -> u32 {
    let mut last = Signature { r: [0; 32], s: [0; 32] };
    let t0 = systick_read();
    for _ in 0..n {
        last = sign::<RustBackend>(&Z, &D, &K).unwrap();
        black_box(last.r[0]);
    }
    sink(last.r[0] as u32);
    systick_read().wrapping_sub(t0) / n
}

fn bench_sign_asm(n: u32) -> u32 {
    let mut last = Signature { r: [0; 32], s: [0; 32] };
    let t0 = systick_read();
    for _ in 0..n {
        last = sign::<AsmBackend>(&Z, &D, &K).unwrap();
        black_box(last.r[0]);
    }
    sink(last.r[0] as u32);
    systick_read().wrapping_sub(t0) / n
}

fn bench_verify_rust(n: u32) -> u32 {
    let sig = Signature { r: R, s: S };
    let mut ok = true;
    let t0 = systick_read();
    for _ in 0..n {
        ok &= verify::<RustBackend>(&Z, &sig, &QX, &QY);
        black_box(ok);
    }
    sink(ok as u32);
    systick_read().wrapping_sub(t0) / n
}

fn bench_verify_asm(n: u32) -> u32 {
    let sig = Signature { r: R, s: S };
    let mut ok = true;
    let t0 = systick_read();
    for _ in 0..n {
        ok &= verify::<AsmBackend>(&Z, &sig, &QX, &QY);
        black_box(ok);
    }
    sink(ok as u32);
    systick_read().wrapping_sub(t0) / n
}

#[entry]
fn main() -> ! {
    // Mask interrupts (clear mstatus.MIE); the benchmark is polling-only.
    unsafe {
        asm!("csrci mstatus, 8");
    }

    let clocks = unsafe { rcc::set_config(rcc::Config::PLL_80MHZ) };
    let fsys = clocks.sysclk.0;

    // safe RAM write helper
    macro_rules! put {
        ($i:expr, $v:expr) => {
            unsafe {
                let r = &raw mut RESULTS;
                (*r)[$i] = $v;
            }
        };
    }
    put!(0, 0x5032_3536); // 'P256'
    put!(2, fsys);
    put!(1, 0); // status placeholder

    systick_init();

    let status = selftest();
    put!(1, status);

    let n_mont = 1000u32;
    let n_sig = 3u32;
    let n_ver = 2u32;
    put!(3, bench_mont_rust(&P_CTX, n_mont));
    put!(4, bench_mont_asm(&P_CTX, n_mont));
    put!(5, bench_mont_rust(&N_CTX, n_mont));
    put!(6, bench_mont_asm(&N_CTX, n_mont));
    put!(7, bench_sign_rust(n_sig));
    put!(8, bench_sign_asm(n_sig));
    put!(9, bench_verify_rust(n_ver));
    put!(10, bench_verify_asm(n_ver));
    put!(11, 0xdead_beef);

    loop {
        core::hint::spin_loop();
    }
}
