//! 8-limb (32-bit) Montgomery arithmetic.
//!
//! All limbs are little-endian. The pure-Rust backend is the reference; the
//! inline-asm backend (see `asm.rs`) implements the same CIOS step for RV32IMAC.

pub type Limbs = [u32; 8];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackendKind {
    Rust,
    Asm,
}

/// Trait selecting the Montgomery multiply implementation.
pub trait Backend {
    const KIND: BackendKind;
}

pub struct RustBackend;
pub struct AsmBackend;

impl Backend for RustBackend {
    const KIND: BackendKind = BackendKind::Rust;
}

impl Backend for AsmBackend {
    const KIND: BackendKind = BackendKind::Asm;
}

/// Montgomery context for an odd 256-bit modulus.
pub struct MontCtx {
    pub m: Limbs,
    /// -m[0]^{-1} mod 2^32
    pub n0: u32,
    /// R^2 mod m, R = 2^256
    pub r2: Limbs,
    /// R mod m
    pub one: Limbs,
}

/// NIST P-256 field prime p = 2^256 - 2^224 + 2^192 + 2^96 - 1.
pub const P_CTX: MontCtx = MontCtx {
    m: [
        0xffff_ffff,
        0xffff_ffff,
        0xffff_ffff,
        0x0000_0000,
        0x0000_0000,
        0x0000_0000,
        0x0000_0001,
        0xffff_ffff,
    ],
    n0: 0x0000_0001,
    r2: [
        0x0000_0003,
        0x0000_0000,
        0xffff_ffff,
        0xffff_fffb,
        0xffff_fffe,
        0xffff_ffff,
        0xffff_fffd,
        0x0000_0004,
    ],
    one: [
        0x0000_0001,
        0x0000_0000,
        0x0000_0000,
        0xffff_ffff,
        0xffff_ffff,
        0xffff_ffff,
        0xffff_fffe,
        0x0000_0000,
    ],
};

/// NIST P-256 group order n.
pub const N_CTX: MontCtx = MontCtx {
    m: [
        0xfc63_2551,
        0xf3b9_cac2,
        0xa717_9e84,
        0xbce6_faad,
        0xffff_ffff,
        0xffff_ffff,
        0x0000_0000,
        0xffff_ffff,
    ],
    n0: 0xee00_bc4f,
    r2: [
        0xbe79_eea2,
        0x8324_4c95,
        0x49bd_6fa6,
        0x4699_799c,
        0x2b6b_ec59,
        0x2845_b239,
        0xf3d9_5620,
        0x66e1_2d94,
    ],
    one: [
        0x039c_daaf,
        0x0c46_353d,
        0x58e8_617b,
        0x4319_0552,
        0x0000_0000,
        0x0000_0000,
        0xffff_ffff,
        0x0000_0000,
    ],
};

/// Reference CIOS Montgomery multiply: returns a*b*R^{-1} mod m.
#[inline]
pub fn mont_mul_rust(a: &Limbs, b: &Limbs, m: &Limbs, n0: u32) -> Limbs {
    let mut t = [0u32; 10];

    let mut i = 0;
    while i < 8 {
        let ai = a[i] as u64;

        // t += a[i] * b
        let mut carry = 0u64;
        let mut j = 0;
        while j < 8 {
            let v = t[j] as u64 + ai * b[j] as u64 + carry;
            t[j] = v as u32;
            carry = v >> 32;
            j += 1;
        }
        let v = t[8] as u64 + carry;
        t[8] = v as u32;
        t[9] = (v >> 32) as u32;

        // t = (t + u * m) >> 32, where u = t[0] * n0 mod 2^32
        let u = t[0].wrapping_mul(n0);
        let v = t[0] as u64 + (u as u64) * (m[0] as u64);
        let mut carry = v >> 32;
        let mut j = 0;
        while j < 7 {
            let v = t[j + 1] as u64 + (u as u64) * (m[j + 1] as u64) + carry;
            t[j] = v as u32;
            carry = v >> 32;
            j += 1;
        }
        let v = t[8] as u64 + carry;
        t[7] = v as u32;
        t[8] = t[9] + (v >> 32) as u32;
        t[9] = 0;

        i += 1;
    }

    // Conditional subtract m: result < 2m.
    let mut r = [t[0], t[1], t[2], t[3], t[4], t[5], t[6], t[7]];
    let mut borrow = 0u64;
    let mut j = 0;
    while j < 8 {
        let d = (r[j] as u64).wrapping_sub(m[j] as u64).wrapping_sub(borrow);
        let new_borrow = ((r[j] as u64) < (m[j] as u64) + borrow) as u64;
        r[j] = d as u32;
        borrow = new_borrow;
        j += 1;
    }
    if t[8] > 0 || borrow == 0 {
        r
    } else {
        [t[0], t[1], t[2], t[3], t[4], t[5], t[6], t[7]]
    }
}

/// Backend-dispatched Montgomery multiply.
#[inline]
pub fn mont_mul<B: Backend>(a: &Limbs, b: &Limbs, ctx: &MontCtx) -> Limbs {
    match B::KIND {
        BackendKind::Rust => mont_mul_rust(a, b, &ctx.m, ctx.n0),
        BackendKind::Asm => crate::asm::mont_mul_asm(a, b, &ctx.m, ctx.n0),
    }
}

#[inline]
pub fn add_mod(a: &Limbs, b: &Limbs, m: &Limbs) -> Limbs {
    let mut r = [0u32; 8];
    let mut carry = 0u64;
    let mut i = 0;
    while i < 8 {
        let s = a[i] as u64 + b[i] as u64 + carry;
        r[i] = s as u32;
        carry = s >> 32;
        i += 1;
    }
    let mut sub = r;
    let mut borrow = 0u64;
    let mut i = 0;
    while i < 8 {
        let d = (sub[i] as u64).wrapping_sub(m[i] as u64).wrapping_sub(borrow);
        let nb = ((sub[i] as u64) < (m[i] as u64) + borrow) as u64;
        sub[i] = d as u32;
        borrow = nb;
        i += 1;
    }
    if carry != 0 || borrow == 0 {
        sub
    } else {
        r
    }
}

#[inline]
pub fn sub_mod(a: &Limbs, b: &Limbs, m: &Limbs) -> Limbs {
    let mut r = [0u32; 8];
    let mut borrow = 0u64;
    let mut i = 0;
    while i < 8 {
        let d = (a[i] as u64).wrapping_sub(b[i] as u64).wrapping_sub(borrow);
        let nb = ((a[i] as u64) < (b[i] as u64) + borrow) as u64;
        r[i] = d as u32;
        borrow = nb;
        i += 1;
    }
    if borrow != 0 {
        // r += m (wrapping the 2^256 carry away)
        let mut carry = 0u64;
        let mut i = 0;
        while i < 8 {
            let s = r[i] as u64 + m[i] as u64 + carry;
            r[i] = s as u32;
            carry = s >> 32;
            i += 1;
        }
    }
    r
}

/// Compare a >= b (little-endian 8-limb integers).
#[inline]
pub fn ge(a: &Limbs, b: &Limbs) -> bool {
    let mut i = 8;
    while i > 0 {
        i -= 1;
        if a[i] != b[i] {
            return a[i] > b[i];
        }
    }
    true
}

#[inline]
pub fn is_zero(a: &Limbs) -> bool {
    let mut i = 0;
    let mut acc = 0u32;
    while i < 8 {
        acc |= a[i];
        i += 1;
    }
    acc == 0
}

/// Parse 32 big-endian bytes into 8 little-endian limbs.
#[inline]
pub fn from_be_bytes(bytes: &[u8; 32]) -> Limbs {
    let mut r = [0u32; 8];
    let mut i = 0;
    while i < 8 {
        let b = &bytes[(7 - i) * 4..(7 - i) * 4 + 4];
        r[i] = u32::from_be_bytes([b[0], b[1], b[2], b[3]]);
        i += 1;
    }
    r
}

/// Serialise 8 little-endian limbs into 32 big-endian bytes.
#[inline]
pub fn to_be_bytes(a: &Limbs) -> [u8; 32] {
    let mut out = [0u8; 32];
    let mut i = 0;
    while i < 8 {
        let b = a[7 - i].to_be_bytes();
        out[i * 4..i * 4 + 4].copy_from_slice(&b);
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const P_MINUS_1: Limbs = [
        0xffff_fffe, 0xffff_ffff, 0xffff_ffff, 0x0000_0000,
        0x0000_0000, 0x0000_0000, 0x0000_0001, 0xffff_ffff,
    ];
    const P_MINUS_2: Limbs = [
        0xffff_fffd, 0xffff_ffff, 0xffff_ffff, 0x0000_0000,
        0x0000_0000, 0x0000_0000, 0x0000_0001, 0xffff_ffff,
    ];
    const TWO_255: Limbs = [0, 0, 0, 0, 0, 0, 0, 0x8000_0000];

    #[test]
    fn mod_add_sub_boundaries() {
        let one = [1u32, 0, 0, 0, 0, 0, 0, 0];
        let zero = [0u32; 8];
        assert_eq!(add_mod(&P_MINUS_1, &one, &P_CTX.m), zero);
        assert_eq!(
            add_mod(&P_MINUS_1, &P_MINUS_1, &P_CTX.m),
            P_MINUS_2
        );
        assert_eq!(sub_mod(&zero, &one, &P_CTX.m), P_MINUS_1);
    }

    // Special vectors that make the CIOS result equal m + 1 (t8 == 0, borrow == 0),
    // exercising the "subtract without borrow" branch of the conditional subtract:
    //   (a*b) * R^-1 = 1  <=>  a*b = R + k*m
    const BP_6: Limbs = [
        0x5555_5555, 0x5555_5555, 0x5555_5555, 0x0000_0000,
        0x0000_0000, 0x0000_0000, 0xaaaa_aaab, 0x7fff_ffff,
    ];
    const BN_5: Limbs = [
        0x65ad_6ddd, 0x9725_288d, 0x87d1_861a, 0x58fa_feef,
        0x6666_6666, 0x6666_6666, 0x3333_3333, 0x6666_6666,
    ];

    #[test]
    fn mont_mul_subtract_without_borrow() {
        let one = [1u32, 0, 0, 0, 0, 0, 0, 0];
        let six = [6u32, 0, 0, 0, 0, 0, 0, 0];
        let five = [5u32, 0, 0, 0, 0, 0, 0, 0];
        assert_eq!(mont_mul_rust(&six, &BP_6, &P_CTX.m, P_CTX.n0), one);
        assert_eq!(mont_mul_rust(&five, &BN_5, &N_CTX.m, N_CTX.n0), one);
    }

    #[test]
    fn mont_mul_boundary_vectors() {
        // Expected values computed with Python: (a*b*R^-1) mod p, R = 2^256.
        let exp_pp = [
            0x0000_0000, 0x0000_0003, 0xffff_fffe, 0x0000_0001,
            0x0000_0002, 0xffff_fffd, 0x0000_0003, 0xffff_fffe,
        ];
        let exp_p1p2 = [
            0x0000_0001, 0x0000_0006, 0xffff_fffc, 0x0000_0002,
            0x0000_0004, 0xffff_fffa, 0x0000_0006, 0xffff_fffd,
        ];
        let exp_half = [0, 0, 0, 0, 0, 0, 0, 0x4000_0000];

        assert_eq!(
            mont_mul_rust(&P_MINUS_1, &P_MINUS_1, &P_CTX.m, P_CTX.n0),
            exp_pp
        );
        assert_eq!(
            mont_mul_rust(&P_MINUS_1, &P_MINUS_2, &P_CTX.m, P_CTX.n0),
            exp_p1p2
        );
        // 2^255 * 2^255 * R^-1 = 2^254 mod p
        assert_eq!(
            mont_mul_rust(&TWO_255, &TWO_255, &P_CTX.m, P_CTX.n0),
            exp_half
        );
    }
}
