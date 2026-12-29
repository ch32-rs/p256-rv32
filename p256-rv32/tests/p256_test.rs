use hex_literal::hex;
use p256::ecdsa::signature::hazmat::{PrehashSigner, PrehashVerifier};
use p256::ecdsa::{Signature as RefSig, SigningKey, VerifyingKey};
use p256_rv32::{ecdh, public_key, sign, verify, AsmBackend, RustBackend, Signature};

const D: [u8; 32] = hex!("c9afa9d845ba75166b5c215767b1d6934e50c3db36e89b127b8a622b120f6721");
const K: [u8; 32] = hex!("a6e3c57dd01abe90086538398355dd4c3b17aa873382b0f24d6129493d8aad60");
// SHA-256("sample")
const Z: [u8; 32] = hex!("af2bdbe1aa9b6ec1e2ade1d694f41fc71a831d0268e9891562113d8a62add1bf");
const R: [u8; 32] = hex!("efd48b2aacb6a8fd1140dd9cd45e81d69d2c877b56aaf991c34d0ea84eaf3716");
const S: [u8; 32] = hex!("f7cb1c942d657c41d436c7a1b6e29f65f3e900dbb9aff4064dc4ab2f843acda8");
const QX: [u8; 32] = hex!("60fed4ba255a9d31c961eb74c6356d68c049b8923b61fa6ce669622e60f29fb6");
const QY: [u8; 32] = hex!("7903fe1008b8bc99a41ae9e95628bc64f2f1b20c2d7e9f5177a3c294d4462299");

fn sec1(qx: &[u8; 32], qy: &[u8; 32]) -> [u8; 65] {
    let mut out = [0u8; 65];
    out[0] = 0x04;
    out[1..33].copy_from_slice(qx);
    out[33..65].copy_from_slice(qy);
    out
}

fn check_vector<B: p256_rv32::Backend>() {
    let (qx, qy) = public_key::<B>(&D).unwrap();
    assert_eq!(qx, QX);
    assert_eq!(qy, QY);

    let sig = sign::<B>(&Z, &D, &K).unwrap();
    assert_eq!(sig.r, R, "r mismatch");
    assert_eq!(sig.s, S, "s mismatch");

    assert!(verify::<B>(&Z, &sig, &QX, &QY));
    let mut bad = sig;
    bad.s[31] ^= 1;
    assert!(!verify::<B>(&Z, &bad, &QX, &QY));
}

#[test]
fn nist_vector_rust() {
    check_vector::<RustBackend>();
}

#[test]
fn nist_vector_asm_backend_host_fallback() {
    // On the host the asm backend falls back to the reference implementation;
    // the real RV32 asm is verified on hardware by the firmware self-test.
    check_vector::<AsmBackend>();
}

#[test]
fn cross_check_with_rustcrypto() {
    // Deterministic PRNG (xorshift64*) for random keys / messages.
    let mut state: u64 = 0x9e3779b97f4a7c15;
    let mut next = || {
        state ^= state >> 12;
        state ^= state << 25;
        state ^= state >> 27;
        state.wrapping_mul(0x2545F4914F6CDD1D)
    };
    let mut next32 = |loops: usize| {
        let mut b = [0u8; 32];
        let mut lo = 0usize;
        for _ in 0..loops {
            let v = next().to_le_bytes();
            for i in 0..8 {
                if lo < 32 {
                    b[lo] = v[i];
                    lo += 1;
                }
            }
        }
        b
    };

    for _ in 0..8 {
        let mut d = next32(4);
        d[0] &= 0x7f; // keep d < n
        let z = next32(4);
        let mut k = next32(4);
        k[0] &= 0x7f;

        let sk = SigningKey::from_slice(&d).unwrap();
        let vk: VerifyingKey = *sk.verifying_key();
        let vk_sec1 = vk.to_encoded_point(false);
        let ref_qx: [u8; 32] = vk_sec1.x().unwrap()[..].try_into().unwrap();
        let ref_qy: [u8; 32] = vk_sec1.y().unwrap()[..].try_into().unwrap();

        // public key agrees
        let (qx, qy) = public_key::<RustBackend>(&d).unwrap();
        assert_eq!((qx, qy), (ref_qx, ref_qy));

        // our signature verifies under RustCrypto
        let sig = sign::<RustBackend>(&z, &d, &k).unwrap();
        let ref_pub = VerifyingKey::from_sec1_bytes(&sec1(&ref_qx, &ref_qy)).unwrap();
        let mut sig_bytes = [0u8; 64];
        sig_bytes[..32].copy_from_slice(&sig.r);
        sig_bytes[32..].copy_from_slice(&sig.s);
        let ref_sig = RefSig::from_slice(&sig_bytes).unwrap();
        ref_pub
            .verify_prehash(&z, &ref_sig)
            .expect("rustcrypto rejected our signature");

        // RustCrypto signature (RFC6979) verifies with our implementation
        let ref_sig: RefSig = sk.sign_prehash(&z).unwrap();
        let rb = ref_sig.to_bytes();
        let mut rs = [0u8; 32];
        let mut ss = [0u8; 32];
        rs.copy_from_slice(&rb[..32]);
        ss.copy_from_slice(&rb[32..]);
        let sig = Signature { r: rs, s: ss };
        assert!(verify::<RustBackend>(&z, &sig, &ref_qx, &ref_qy));

        // ECDH: symmetry and parity with RustCrypto's diffie_hellman
        let (kqx, kqy) = public_key::<RustBackend>(&k).unwrap();
        let c1 = ecdh::<RustBackend>(&d, &kqx, &kqy).unwrap();
        let c2 = ecdh::<RustBackend>(&k, &qx, &qy).unwrap();
        assert_eq!(c1, c2);

        let sk = p256::SecretKey::from_slice(&d).unwrap();
        let pk = p256::PublicKey::from_sec1_bytes(&sec1(&kqx, &kqy)).unwrap();
        let shared = p256::ecdh::diffie_hellman(sk.to_nonzero_scalar(), pk.as_affine());
        assert_eq!(c1, shared.raw_secret_bytes()[..]);
    }
}

#[test]
fn rejects_invalid_inputs() {
    // sign: invalid d / k
    let zero = [0u8; 32];
    const P: [u8; 32] = hex!("ffffffff00000001000000000000000000000000ffffffffffffffffffffffff");
    const N: [u8; 32] = hex!("ffffffff00000000ffffffffffffffffbce6faada7179e84f3b9cac2fc632551");
    assert!(sign::<RustBackend>(&Z, &zero, &K).is_none());
    assert!(sign::<RustBackend>(&Z, &D, &zero).is_none());
    assert!(sign::<RustBackend>(&Z, &D, &N).is_none()); // k = n
    assert!(sign::<RustBackend>(&Z, &N, &K).is_none()); // d = n
    assert!(public_key::<RustBackend>(&zero).is_none());
    assert!(public_key::<RustBackend>(&N).is_none());

    // ecdh: invalid d / peer key
    assert!(ecdh::<RustBackend>(&zero, &QX, &QY).is_none());
    assert!(ecdh::<RustBackend>(&N, &QX, &QY).is_none());
    assert!(ecdh::<RustBackend>(&D, &zero, &zero).is_none()); // (0, 0) not on curve
    let mut bad_qx = QX;
    bad_qx[31] ^= 1;
    assert!(ecdh::<RustBackend>(&D, &bad_qx, &QY).is_none()); // off curve

    // non-canonical coordinate: x = p maps to x = 0, and (0, Y0) IS a valid P-256
    // point, so this distinguishes canonical-coordinate rejection from the curve
    // check (an implementation that silently reduced x = p would accept it).
    const Y0: [u8; 32] = hex!("66485c780e2f83d72433bd5d84a06bb6541c2af31dae871728bf856a174f93f4");
    assert!(ecdh::<RustBackend>(&D, &zero, &Y0).is_some()); // (0, Y0) is on the curve
    assert!(ecdh::<RustBackend>(&D, &P, &Y0).is_none()); // x = p rejected as non-canonical
    assert!(!verify::<RustBackend>(&Z, &Signature { r: R, s: S }, &P, &Y0));

    // sign: s == 0 path (choose z = -r*d mod n so s = k^-1*(z + r*d) = 0)
    const Z_S_ZERO: [u8; 32] =
        hex!("08ee301548cd9aa52ec3f69fd87f9c57bdf20e9f20419649d0e1b6c700f22e78");
    assert!(sign::<RustBackend>(&Z_S_ZERO, &D, &K).is_none());

    // z >= n reduces mod n: z = N behaves like z = 0
    let s0 = sign::<RustBackend>(&zero, &D, &K).unwrap();
    let sn = sign::<RustBackend>(&N, &D, &K).unwrap();
    assert_eq!(s0, sn);

    // verify: s = n rejected
    assert!(!verify::<RustBackend>(&Z, &Signature { r: R, s: N }, &QX, &QY));

    // verify: r/s out of range and tampered signature
    let sig = Signature { r: R, s: S };
    assert!(verify::<RustBackend>(&Z, &sig, &QX, &QY));
    assert!(!verify::<RustBackend>(&Z, &Signature { r: zero, s: S }, &QX, &QY));
    assert!(!verify::<RustBackend>(&Z, &Signature { r: R, s: zero }, &QX, &QY));
    assert!(!verify::<RustBackend>(
        &Z,
        &Signature { r: N, s: S },
        &QX,
        &QY
    ));
    assert!(!verify::<RustBackend>(
        &Z,
        &sig,
        &zero,
        &zero
    ));
}
