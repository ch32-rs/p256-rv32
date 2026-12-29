//! NIST P-256 curve arithmetic and ECDSA/ECDH on top of 8-limb Montgomery math.

use crate::field::Fe;
use crate::mont::{from_be_bytes, ge, to_be_bytes, Backend, Limbs, N_CTX, P_CTX};
use crate::scalar::{reduce_p_to_n, Sc};

/// Generator G (Montgomery form).
pub const GX: Limbs = [
    0x18a9_143c,
    0x79e7_30d4,
    0x5fed_b601,
    0x75ba_95fc,
    0x7762_2510,
    0x79fb_732b,
    0xa537_55c6,
    0x1890_5f76,
];
pub const GY: Limbs = [
    0xce95_560a,
    0xddf2_5357,
    0xba19_e45c,
    0x8b4a_b8e4,
    0xdd21_f325,
    0xd2e8_8688,
    0x2588_5d85,
    0x8571_ff18,
];
/// Curve parameter b = 0x5AC6...604B (Montgomery form).
pub const B_MONT: Limbs = [
    0x29c4_bddf,
    0xd89c_df62,
    0x7884_3090,
    0xacf0_05cd,
    0xf721_2ed6,
    0xe5a2_20ab,
    0x0487_4834,
    0xdc30_061d,
];

pub struct Affine<B: Backend> {
    pub x: Fe<B>,
    pub y: Fe<B>,
}
impl<B: Backend> Clone for Affine<B> { fn clone(&self) -> Self { *self } }
impl<B: Backend> Copy for Affine<B> {}

pub struct Jac<B: Backend> {
    pub x: Fe<B>,
    pub y: Fe<B>,
    pub z: Fe<B>,
}
impl<B: Backend> Clone for Jac<B> { fn clone(&self) -> Self { *self } }
impl<B: Backend> Copy for Jac<B> {}

impl<B: Backend> Jac<B> {
    #[inline]
    pub fn infinity() -> Self {
        Self {
            x: Fe::one(),
            y: Fe::one(),
            z: Fe::zero(),
        }
    }

    #[inline]
    pub fn is_infinity(&self) -> bool {
        self.z.is_zero()
    }

    #[inline]
    pub fn from_affine(p: &Affine<B>) -> Self {
        Self {
            x: p.x,
            y: p.y,
            z: Fe::one(),
        }
    }

    /// Convert to affine coordinates (None for infinity).
    pub fn to_affine(&self) -> Option<Affine<B>> {
        if self.is_infinity() {
            return None;
        }
        let zinv = self.z.inv();
        let zinv2 = zinv.square();
        let zinv3 = zinv2.mul(&zinv);
        Some(Affine {
            x: self.x.mul(&zinv2),
            y: self.y.mul(&zinv3),
        })
    }
}

impl<B: Backend> Affine<B> {
    pub fn generator() -> Self {
        Self {
            x: Fe::from_limbs(GX),
            y: Fe::from_limbs(GY),
        }
    }

    /// Check y^2 == x^3 - 3x + b.
    pub fn is_on_curve(&self) -> bool {
        let y2 = self.y.square();
        let x2 = self.x.square();
        let x3 = x2.mul(&self.x);
        let three_x = self.x.double().add(&self.x);
        let b = Fe::from_limbs(B_MONT);
        y2.eq(&x3.sub(&three_x).add(&b))
    }
}

/// Point doubling on Jacobian coordinates (a = -3, dbl-2001-b).
pub fn double<B: Backend>(p: &Jac<B>) -> Jac<B> {
    if p.is_infinity() || p.y.is_zero() {
        return Jac::infinity();
    }
    let delta = p.z.square();
    let gamma = p.y.square();
    let beta = p.x.mul(&gamma);
    let alpha = p.x.sub(&delta).mul(&p.x.add(&delta));
    let alpha = alpha.double().add(&alpha); // 3*(x-delta)*(x+delta)

    let beta4 = beta.double().double();
    let beta8 = beta4.double();
    let x3 = alpha.square().sub(&beta8);

    let z3 = p.y.add(&p.z).square().sub(&gamma).sub(&delta);

    let gamma2 = gamma.square();
    let gamma2_8 = gamma2.double().double().double();
    let y3 = alpha.mul(&beta4.sub(&x3)).sub(&gamma2_8);

    Jac {
        x: x3,
        y: y3,
        z: z3,
    }
}

/// Mixed addition: Jacobian + affine (madd-2007-bl).
pub fn add_mixed<B: Backend>(p: &Jac<B>, q: &Affine<B>) -> Jac<B> {
    if p.is_infinity() {
        return Jac::from_affine(q);
    }
    let z1z1 = p.z.square();
    let u2 = q.x.mul(&z1z1);
    let s2 = q.y.mul(&p.z).mul(&z1z1);
    let h = u2.sub(&p.x);
    let r = s2.sub(&p.y);
    if h.is_zero() {
        if r.is_zero() {
            return double(p);
        }
        return Jac::infinity();
    }
    let hh = h.square();
    let i = hh.double().double();
    let j = h.mul(&i);
    let r2 = r.double();
    let v = p.x.mul(&i);
    let x3 = r2.square().sub(&j).sub(&v.double());
    let y3 = r2.mul(&v.sub(&x3)).sub(&p.y.mul(&j).double());
    let z3 = p.z.add(&h).square().sub(&z1z1).sub(&hh);
    Jac {
        x: x3,
        y: y3,
        z: z3,
    }
}

/// Scalar multiplication k * P (bit-by-bit, MSB first).
pub fn scalar_mul<B: Backend>(k: &Limbs, p: &Affine<B>) -> Jac<B> {
    let mut acc = Jac::infinity();
    let mut i = 256;
    while i > 0 {
        i -= 1;
        acc = double(&acc);
        if (k[i / 32] >> (i % 32)) & 1 != 0 {
            acc = add_mixed(&acc, p);
        }
    }
    acc
}

/// u1 * G + u2 * Q using Shamir's trick.
pub fn double_scalar_mul<B: Backend>(u1: &Limbs, u2: &Limbs, q: &Affine<B>) -> Jac<B> {
    let g = Affine::<B>::generator();
    let gq_jac = add_mixed(&Jac::from_affine(q), &g);
    let gq = gq_jac.to_affine();
    let mut acc = Jac::infinity();
    let mut i = 256;
    while i > 0 {
        i -= 1;
        acc = double(&acc);
        let b1 = (u1[i / 32] >> (i % 32)) & 1 != 0;
        let b2 = (u2[i / 32] >> (i % 32)) & 1 != 0;
        match (b1, b2) {
            (true, true) => {
                if let Some(p) = &gq {
                    acc = add_mixed(&acc, p);
                } else {
                    acc = add_mixed(&add_mixed(&acc, &g), q);
                }
            }
            (true, false) => acc = add_mixed(&acc, &g),
            (false, true) => acc = add_mixed(&acc, q),
            _ => {}
        }
    }
    acc
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Signature {
    pub r: [u8; 32],
    pub s: [u8; 32],
}

/// Parse a 32-byte big-endian scalar, rejecting 0 and values >= n.
fn parse_scalar(bytes: &[u8; 32]) -> Option<Limbs> {
    let x = from_be_bytes(bytes);
    if x.iter().all(|&l| l == 0) || ge(&x, &N_CTX.m) {
        None
    } else {
        Some(x)
    }
}

/// Parse a 32-byte big-endian coordinate, rejecting non-canonical values >= p.
fn parse_coord<B: Backend>(bytes: &[u8; 32]) -> Option<Fe<B>> {
    let x = from_be_bytes(bytes);
    if ge(&x, &P_CTX.m) {
        return None;
    }
    Some(Fe::<B>::from_plain(&x))
}

/// Parse and validate an affine public key: canonical coordinates, on curve, not infinity.
fn parse_point<B: Backend>(qx: &[u8; 32], qy: &[u8; 32]) -> Option<Affine<B>> {
    let p = Affine {
        x: parse_coord(qx)?,
        y: parse_coord(qy)?,
    };
    if p.is_on_curve() {
        Some(p)
    } else {
        None
    }
}

/// Derive the public key from a private scalar (must be in [1, n-1]).
pub fn public_key<B: Backend>(d: &[u8; 32]) -> Option<([u8; 32], [u8; 32])> {
    let d_limbs = parse_scalar(d)?;
    let g = Affine::<B>::generator();
    let r = scalar_mul::<B>(&d_limbs, &g).to_affine()?;
    Some((to_be_bytes(&r.x.to_plain()), to_be_bytes(&r.y.to_plain())))
}

/// ECDSA sign with a caller-supplied nonce k (must be in [1, n-1] and unique
/// per key). Returns `None` for an invalid private key or nonce, or in the
/// negligible case r == 0 or s == 0 (retry with a fresh nonce).
pub fn sign<B: Backend>(z: &[u8; 32], d: &[u8; 32], k: &[u8; 32]) -> Option<Signature> {
    let k_limbs = parse_scalar(k)?;
    let d_limbs = parse_scalar(d)?;

    let g = Affine::<B>::generator();
    let r_point = scalar_mul::<B>(&k_limbs, &g).to_affine()?;
    let x_plain = r_point.x.to_plain();
    let r_limbs = reduce_p_to_n(&x_plain);
    if r_limbs.iter().all(|&l| l == 0) {
        return None;
    }

    let z_sc = Sc::<B>::from_be_bytes(z);
    let d_sc = Sc::<B>::from_plain(&d_limbs);
    let k_sc = Sc::<B>::from_plain(&k_limbs);
    let r_sc = Sc::<B>::from_plain(&r_limbs);

    let kinv = k_sc.inv();
    let s_sc = kinv.mul(&z_sc.add(&r_sc.mul(&d_sc)));
    let s_plain = s_sc.to_plain();
    if s_plain.iter().all(|&l| l == 0) {
        return None;
    }

    Some(Signature {
        r: to_be_bytes(&r_limbs),
        s: to_be_bytes(&s_plain),
    })
}

/// ECDSA verify. `qx`/`qy` are the raw affine public-key coordinates; they must
/// be canonical (< p) and on the curve.
pub fn verify<B: Backend>(z: &[u8; 32], sig: &Signature, qx: &[u8; 32], qy: &[u8; 32]) -> bool {
    let r_limbs = from_be_bytes(&sig.r);
    let s_limbs = from_be_bytes(&sig.s);
    // r, s must be in [1, n-1].
    if r_limbs.iter().all(|&x| x == 0) || s_limbs.iter().all(|&x| x == 0) {
        return false;
    }
    if ge(&r_limbs, &N_CTX.m) || ge(&s_limbs, &N_CTX.m) {
        return false;
    }

    let Some(q) = parse_point::<B>(qx, qy) else {
        return false;
    };

    let z_sc = Sc::<B>::from_be_bytes(z);
    let r_sc = Sc::<B>::from_be_bytes(&sig.r);
    let s_sc = Sc::<B>::from_be_bytes(&sig.s);
    let w = s_sc.inv();
    let u1 = z_sc.mul(&w).to_plain();
    let u2 = r_sc.mul(&w).to_plain();

    let point = double_scalar_mul::<B>(&u1, &u2, &q);
    let Some(aff) = point.to_affine() else {
        return false;
    };
    let x_plain = aff.x.to_plain();
    let v = reduce_p_to_n(&x_plain);
    v == r_limbs
}

/// ECDH: return the x coordinate of d * P. Rejects a private scalar outside
/// [1, n-1] and a peer public key that is non-canonical/invalid/not on the curve
/// (invalid-curve attack protection).
pub fn ecdh<B: Backend>(
    d: &[u8; 32],
    px: &[u8; 32],
    py: &[u8; 32],
) -> Option<[u8; 32]> {
    let d_limbs = parse_scalar(d)?;
    let p = parse_point::<B>(px, py)?;
    let out = scalar_mul::<B>(&d_limbs, &p).to_affine()?;
    Some(to_be_bytes(&out.x.to_plain()))
}
