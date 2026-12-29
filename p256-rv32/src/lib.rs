//! NIST P-256 (secp256r1) ECDSA / ECDH for RV32IMAC microcontrollers.
//!
//! Two backends share the same curve code:
//! * [`RustBackend`] — portable 8-limb (32-bit) Montgomery arithmetic in Rust.
//! * [`AsmBackend`] — the Montgomery multiply step (hot path) in RV32 inline asm.
//!
//! Everything is `no_std`, allocation-free, and constant-time shaped (no
//! data-dependent branches in the field/scalar arithmetic).

#![no_std]

pub mod asm;
pub mod ec;
pub mod field;
pub mod mont;
pub mod scalar;

pub use ec::{
    double_scalar_mul, ecdh, public_key, sign, verify, Affine, Jac, Signature,
};
pub use field::Fe;
pub use mont::{AsmBackend, Backend, Limbs, RustBackend};
pub use scalar::Sc;
