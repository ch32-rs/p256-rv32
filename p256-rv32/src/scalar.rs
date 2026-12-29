//! Scalar arithmetic modulo the P-256 group order n.

use core::marker::PhantomData;

use crate::mont::{
    add_mod, from_be_bytes, ge, is_zero, mont_mul, sub_mod, to_be_bytes, Backend, Limbs, MontCtx,
    N_CTX,
};

/// n - 2 (Fermat inversion exponent, little-endian limbs).
const N_MINUS_2: Limbs = [
    0xfc63_254f,
    0xf3b9_cac2,
    0xa717_9e84,
    0xbce6_faad,
    0xffff_ffff,
    0xffff_ffff,
    0x0000_0000,
    0xffff_ffff,
];

/// A scalar modulo n, kept in Montgomery form (a*R mod n).
pub struct Sc<B: Backend> {
    pub v: Limbs,
    _b: PhantomData<B>,
}

impl<B: Backend> Clone for Sc<B> {
    fn clone(&self) -> Self { *self }
}
impl<B: Backend> Copy for Sc<B> {}

impl<B: Backend> Sc<B> {
    #[inline]
    pub const fn from_limbs(v: Limbs) -> Self {
        Self {
            v,
            _b: PhantomData,
        }
    }

    #[inline]
    pub fn zero() -> Self {
        Self::from_limbs([0u32; 8])
    }

    #[inline]
    pub fn one() -> Self {
        Self::from_limbs(N_CTX.one)
    }

    #[inline]
    pub fn is_zero(&self) -> bool {
        is_zero(&self.v)
    }

    /// Plain integer (must be < n) -> scalar in Montgomery form.
    #[inline]
    pub fn from_plain(x: &Limbs) -> Self {
        Self::from_limbs(mont_mul::<B>(x, &N_CTX.r2, &N_CTX))
    }

    #[inline]
    pub fn to_plain(&self) -> Limbs {
        let one_plain: Limbs = [1, 0, 0, 0, 0, 0, 0, 0];
        mont_mul::<B>(&self.v, &one_plain, &N_CTX)
    }

    /// Parse big-endian bytes, reducing mod n (input < 2n).
    #[inline]
    pub fn from_be_bytes(bytes: &[u8; 32]) -> Self {
        let x = from_be_bytes(bytes);
        let x = if ge(&x, &N_CTX.m) {
            sub_mod(&x, &N_CTX.m, &N_CTX.m)
        } else {
            x
        };
        Self::from_plain(&x)
    }

    #[inline]
    pub fn to_be_bytes(&self) -> [u8; 32] {
        to_be_bytes(&self.to_plain())
    }

    #[inline]
    pub fn add(&self, rhs: &Self) -> Self {
        Self::from_limbs(add_mod(&self.v, &rhs.v, &N_CTX.m))
    }

    #[inline]
    pub fn mul(&self, rhs: &Self) -> Self {
        Self::from_limbs(mont_mul::<B>(&self.v, &rhs.v, &N_CTX))
    }

    pub fn pow(&self, exp: &Limbs) -> Self {
        let mut acc = Self::one();
        let mut i = 256;
        while i > 0 {
            i -= 1;
            acc = acc.mul(&acc);
            if (exp[i / 32] >> (i % 32)) & 1 != 0 {
                acc = acc.mul(self);
            }
        }
        acc
    }

    pub fn inv(&self) -> Self {
        self.pow(&N_MINUS_2)
    }
}

/// Reduce a plain 256-bit value < p into [0, n) given p < 2n (one subtract is enough).
#[inline]
pub fn reduce_p_to_n(x: &Limbs) -> Limbs {
    if ge(x, &N_CTX.m) {
        sub_mod(x, &N_CTX.m, &N_CTX.m)
    } else {
        *x
    }
}

#[allow(dead_code)]
pub fn _ctx(_c: &MontCtx) {}
