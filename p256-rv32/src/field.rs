//! Field arithmetic in GF(p) for the NIST P-256 prime, stored in Montgomery form.

use core::marker::PhantomData;

use crate::mont::{
    add_mod, from_be_bytes, ge, is_zero, mont_mul, sub_mod, to_be_bytes, Backend, Limbs, P_CTX,
};

/// p - 2, the Fermat inversion exponent (little-endian limbs).
const P_MINUS_2: Limbs = [
    0xffff_fffd,
    0xffff_ffff,
    0xffff_ffff,
    0x0000_0000,
    0x0000_0000,
    0x0000_0000,
    0x0000_0001,
    0xffff_ffff,
];

/// A field element, always kept in Montgomery form (a*R mod p, R = 2^256).
pub struct Fe<B: Backend> {
    pub(crate) v: Limbs,
    _b: PhantomData<B>,
}

impl<B: Backend> Clone for Fe<B> {
    fn clone(&self) -> Self { *self }
}
impl<B: Backend> Copy for Fe<B> {}

impl<B: Backend> Fe<B> {
    #[inline]
    pub(crate) const fn from_limbs(v: Limbs) -> Self {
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
        Self::from_limbs(P_CTX.one)
    }

    #[inline]
    pub fn is_zero(&self) -> bool {
        is_zero(&self.v)
    }

    /// Plain (non-Montgomery) 256-bit little-endian limbs -> field element.
    #[inline]
    pub fn from_plain(x: &Limbs) -> Self {
        // x < 2*p assumption is not needed: mont_mul is valid for any x < p.
        // Caller must pass x < p.
        let r = mont_mul::<B>(x, &P_CTX.r2, &P_CTX);
        Self::from_limbs(r)
    }

    /// Field element -> plain integer limbs (mod p).
    #[inline]
    pub fn to_plain(&self) -> Limbs {
        let one_plain: Limbs = [1, 0, 0, 0, 0, 0, 0, 0];
        mont_mul::<B>(&self.v, &one_plain, &P_CTX)
    }

    #[inline]
    pub fn from_be_bytes(bytes: &[u8; 32]) -> Self {
        let x = from_be_bytes(bytes);
        let x = if ge(&x, &P_CTX.m) {
            sub_mod(&x, &P_CTX.m, &P_CTX.m)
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
        Self::from_limbs(add_mod(&self.v, &rhs.v, &P_CTX.m))
    }

    #[inline]
    pub fn sub(&self, rhs: &Self) -> Self {
        Self::from_limbs(sub_mod(&self.v, &rhs.v, &P_CTX.m))
    }

    #[inline]
    pub fn neg(&self) -> Self {
        Self::from_limbs(sub_mod(&[0u32; 8], &self.v, &P_CTX.m))
    }

    #[inline]
    pub fn double(&self) -> Self {
        self.add(self)
    }

    #[inline]
    pub fn mul(&self, rhs: &Self) -> Self {
        Self::from_limbs(mont_mul::<B>(&self.v, &rhs.v, &P_CTX))
    }

    #[inline]
    pub fn square(&self) -> Self {
        self.mul(self)
    }

    /// Modular exponentiation by a 256-bit exponent (plain limbs).
    pub fn pow(&self, exp: &Limbs) -> Self {
        let mut acc = Self::one();
        let mut i = 256;
        while i > 0 {
            i -= 1;
            acc = acc.square();
            if (exp[i / 32] >> (i % 32)) & 1 != 0 {
                acc = acc.mul(self);
            }
        }
        acc
    }

    /// Multiplicative inverse via Fermat's little theorem (0 -> 0).
    pub fn inv(&self) -> Self {
        self.pow(&P_MINUS_2)
    }

    #[inline]
    pub fn eq(&self, rhs: &Self) -> bool {
        self.v == rhs.v
    }
}
