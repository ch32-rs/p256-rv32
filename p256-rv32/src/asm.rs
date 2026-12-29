//! Hand-written RV32IMAC CIOS Montgomery multiply.
//!
//! The function lives in `mont_mul.S` as a standalone C-ABI routine
//! (a0=a, a1=b, a2=m, a3=out, a4=n0), fully unrolled with the 8 accumulator
//! limbs in s2-s9 and t8/t9 in a6/a7. It saves/restores s2-s11 itself.

#[cfg(not(target_arch = "riscv32"))]
use crate::mont::mont_mul_rust;
use crate::mont::Limbs;

#[cfg(all(target_arch = "riscv32", not(target_feature = "m")))]
compile_error!("p256-rv32 assembly backend requires the M extension (RV32IM)");

#[cfg(target_arch = "riscv32")]
core::arch::global_asm!(include_str!("mont_mul.S"));

#[cfg(target_arch = "riscv32")]
extern "C" {
    fn p256_mont_mul_asm(a: *const u32, b: *const u32, m: *const u32, out: *mut u32, n0: u32);
}

#[cfg(target_arch = "riscv32")]
#[inline(never)]
pub fn mont_mul_asm(a: &Limbs, b: &Limbs, m: &Limbs, n0: u32) -> Limbs {
    let mut out = [0u32; 8];
    unsafe {
        p256_mont_mul_asm(
            a.as_ptr(),
            b.as_ptr(),
            m.as_ptr(),
            out.as_mut_ptr(),
            n0,
        );
    }
    out
}

#[cfg(not(target_arch = "riscv32"))]
pub fn mont_mul_asm(a: &Limbs, b: &Limbs, m: &Limbs, n0: u32) -> Limbs {
    mont_mul_rust(a, b, m, n0)
}
