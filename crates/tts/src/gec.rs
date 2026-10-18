//! Edge TTS's `Sec-MS-GEC` token, version 2: `<CS64>-<SHA-256>` in upper-case hex.
//!
//! The SHA-256 is of a secret 57-byte prefix followed by the token's text. The prefix is not
//! known, only the state its first 14 rounds leave and the schedule words they need, so the first
//! block resumes at round 14. CS64 is a 64-bit checksum keyed by the digest. Both are ported from
//! the Python package `edge-tts` (7.3, `drm.py`), and Microsoft may change them again.

/// SHA-256's initial hash value (FIPS 180-4).
const INITIAL: [u32; 8] = [0x6A09_E667, 0xBB67_AE85, 0x3C6E_F372, 0xA54F_F53A, 0x510E_527F, 0x9B05_688C, 0x1F83_D9AB, 0x5BE0_CD19];
/// The working variables after the secret prefix's first 14 rounds.
const STATE_AT_14: [u32; 8] = [0xFD9F_BEA2, 0x9124_3CE7, 0xBE49_9094, 0xCD2E_1E0A, 0x6C00_6F49, 0x04BD_35AB, 0xFEB0_A7E4, 0x03EF_FBD2];
/// The secret part of schedule words 16..30.
const SCHEDULE: [u32; 14] = [
    0xEB24_BF9E,
    0x1558_691F,
    0xA0C0_9EE2,
    0x0CFA_32BA,
    0xA622_EE8C,
    0xD1DD_9491,
    0xC0DD_25A0,
    0xF9E7_0AB6,
    0xF0C3_1573,
    0x7058_CE4E,
    0x7188_E606,
    0x00E5_AB33,
    0xD258_B060,
    0x7276_6564,
];
const K: [u32; 64] = [
    0x428A_2F98,
    0x7137_4491,
    0xB5C0_FBCF,
    0xE9B5_DBA5,
    0x3956_C25B,
    0x59F1_11F1,
    0x923F_82A4,
    0xAB1C_5ED5,
    0xD807_AA98,
    0x1283_5B01,
    0x2431_85BE,
    0x550C_7DC3,
    0x72BE_5D74,
    0x80DE_B1FE,
    0x9BDC_06A7,
    0xC19B_F174,
    0xE49B_69C1,
    0xEFBE_4786,
    0x0FC1_9DC6,
    0x240C_A1CC,
    0x2DE9_2C6F,
    0x4A74_84AA,
    0x5CB0_A9DC,
    0x76F9_88DA,
    0x983E_5152,
    0xA831_C66D,
    0xB003_27C8,
    0xBF59_7FC7,
    0xC6E0_0BF3,
    0xD5A7_9147,
    0x06CA_6351,
    0x1429_2967,
    0x27B7_0A85,
    0x2E1B_2138,
    0x4D2C_6DFC,
    0x5338_0D13,
    0x650A_7354,
    0x766A_0ABB,
    0x81C2_C92E,
    0x9272_2C85,
    0xA2BF_E8A1,
    0xA81A_664B,
    0xC24B_8B70,
    0xC76C_51A3,
    0xD192_E819,
    0xD699_0624,
    0xF40E_3585,
    0x106A_A070,
    0x19A4_C116,
    0x1E37_6C08,
    0x2748_774C,
    0x34B0_BCB5,
    0x391C_0CB3,
    0x4ED8_AA4A,
    0x5B9C_CA4F,
    0x682E_6FF3,
    0x748F_82EE,
    0x78A5_636F,
    0x84C8_7814,
    0x8CC7_0208,
    0x90BE_FFFA,
    0xA450_6CEB,
    0xBEF9_A3F7,
    0xC671_78F2,
];
/// Takes the place of `K[14]` in the first block.
const K14: u32 = 0xC9DC_06A7;
const SIGMA0_ADJUSTMENT: u32 = 0x059C_0B80;
const SIGMA1_ADJUSTMENT: u32 = 0x000B_92C0;
/// Bytes of the secret prefix.
const PREFIX: u64 = 57;
/// Bytes of the token's text in the first block.
const FIRST: usize = 7;

/// `(coefficient, offset)` of CS64's first 14 terms.
const CS64_COEFFICIENTS: [(u32, u32); 14] = [
    (0xE82E_91B1, 0xB327_00D0),
    (0x44DE_24C6, 0x88DF_F51D),
    (0x3BEB_65BC, 0x2951_4038),
    (0xC89C_5933, 0xB328_CBDF),
    (0x8D1E_C211, 0xD405_B4D5),
    (0x314E_F5D5, 0x26E5_5F3C),
    (0xE924_91B1, 0x6078_01C6),
    (0xF0A5_B9D5, 0x82B2_C1FB),
    (0x0606_4CF3, 0xFA51_A3DA),
    (0xDA79_FA60, 0x207C_C464),
    (0xBED2_0560, 0x3C3C_74F3),
    (0x89F9_C9F8, 0xD2D1_4B61),
    (0x35FA_38C6, 0xBB04_A2C1),
    (0xCB49_E3C6, 0xC562_6167),
];
const CS64_FACTOR: u32 = 0x8289_3933;
const CS64_ADJUSTMENT0: u32 = 0xF2F9_0B1A;
const CS64_ADJUSTMENT1: u32 = 0x0B1A_0000;

/// The token of `text` (the Windows file time in 100 ns units, then the client token). `None`
/// when `text` is shorter than the 7 bytes the first block needs.
pub(crate) fn token(text: &[u8]) -> Option<String> {
    let digest = sha256(text)?;
    let (low, high) = cs64(text, &digest);
    let cs64: Vec<u8> = low.to_le_bytes().into_iter().chain(high.to_le_bytes()).collect();
    Some(format!("{}-{}", hex(&cs64), hex(&digest)))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02X}")).collect()
}

fn small_sigma0(x: u32) -> u32 {
    x.rotate_right(7) ^ x.rotate_right(18) ^ (x >> 3)
}

fn small_sigma1(x: u32) -> u32 {
    x.rotate_right(17) ^ x.rotate_right(19) ^ (x >> 10)
}

/// Schedule words `from..64` from the ones before.
fn expand(w: &mut [u32; 64], from: usize) {
    for i in from..64 {
        w[i] = small_sigma1(w[i - 2]).wrapping_add(w[i - 7]).wrapping_add(small_sigma0(w[i - 15])).wrapping_add(w[i - 16]);
    }
}

/// SHA-256 rounds `from..64` of `state` with the constants `k`: the working variables after them.
fn rounds(state: [u32; 8], w: &[u32; 64], k: &[u32; 64], from: usize) -> [u32; 8] {
    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = state;
    for i in from..64 {
        let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
        let ch = g ^ (e & (f ^ g));
        let t1 = h.wrapping_add(s1).wrapping_add(ch).wrapping_add(k[i]).wrapping_add(w[i]);
        let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
        let maj = (a & b) | (c & (a | b));
        let t2 = s0.wrapping_add(maj);
        (h, g, f, e, d, c, b, a) = (g, f, e, d.wrapping_add(t1), c, b, a, t1.wrapping_add(t2));
    }
    [a, b, c, d, e, f, g, h]
}

fn add(x: [u32; 8], y: [u32; 8]) -> [u32; 8] {
    let mut sum = x;
    for (s, v) in sum.iter_mut().zip(y) {
        *s = s.wrapping_add(v);
    }
    sum
}

/// The hash after the first block: the secret prefix, then `first`.
fn first_block(first: [u8; FIRST]) -> [u32; 8] {
    let mut w = [0u32; 64];
    w[14] = u32::from_be_bytes([0, first[0], first[1], first[2]]);
    w[15] = u32::from_be_bytes([first[3], first[4], first[5], first[6]]);
    // Words 0..14 are secret; their part of 16..30 is in SCHEDULE.
    for i in 16..30 {
        let mut value = SCHEDULE[i - 16];
        if i - 2 >= 14 {
            let s1 = small_sigma1(w[i - 2]);
            value = value.wrapping_add(if i == 16 { s1 ^ SIGMA1_ADJUSTMENT } else { s1 });
        }
        if i - 7 >= 14 {
            value = value.wrapping_add(w[i - 7]);
        }
        if i - 15 >= 14 {
            let s0 = small_sigma0(w[i - 15]);
            value = value.wrapping_add(if i == 29 { s0 ^ SIGMA0_ADJUSTMENT } else { s0 });
        }
        w[i] = value;
    }
    w[30] = small_sigma1(w[28]).wrapping_add(w[23]).wrapping_add(small_sigma0(w[15])).wrapping_add(w[14]).wrapping_add(K14).wrapping_sub(K[14]);
    expand(&mut w, 31);
    let mut k = K;
    k[14] = K14;
    add(INITIAL, rounds(STATE_AT_14, &w, &k, 14))
}

/// SHA-256 of the secret prefix and `text`.
fn sha256(text: &[u8]) -> Option<[u8; 32]> {
    let first: [u8; FIRST] = text.get(..FIRST)?.try_into().ok()?;
    let rest = text.get(FIRST..)?;
    let length = PREFIX + u64::try_from(text.len()).ok()?;
    let mut padded = rest.to_vec();
    padded.push(0x80);
    while padded.len() % 64 != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&(length * 8).to_be_bytes());
    let mut state = first_block(first);
    for block in padded.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for (word, bytes) in w.iter_mut().zip(block.as_chunks::<4>().0) {
            *word = u32::from_be_bytes(*bytes);
        }
        expand(&mut w, 16);
        state = add(state, rounds(state, &w, &K, 0));
    }
    let mut digest = [0u8; 32];
    for (out, word) in digest.as_chunks_mut::<4>().0.iter_mut().zip(state) {
        *out = word.to_be_bytes();
    }
    Some(digest)
}

fn rol16(x: u32) -> u32 {
    x.rotate_left(16)
}

/// CS64 of `text`, keyed by its `digest`.
fn cs64(text: &[u8], digest: &[u8; 32]) -> (u32, u32) {
    let key_a = u32::from_le_bytes([digest[0], digest[1], digest[2], digest[3]]) | 1;
    let key_b = u32::from_le_bytes([digest[4], digest[5], digest[6], digest[7]]) | 1;
    let factors = [key_a.wrapping_mul(CS64_FACTOR), key_b.wrapping_mul(CS64_FACTOR)];
    let mut terms: Vec<u32> = CS64_COEFFICIENTS.iter().enumerate().map(|(i, (c, _))| c.wrapping_mul(factors[i % 2])).collect();
    let mut offsets: Vec<u32> = CS64_COEFFICIENTS.iter().map(|(_, o)| *o).collect();
    // A zero byte, then `text`, as little-endian words, zero-padded to an even count.
    let mut bytes = vec![0u8];
    bytes.extend_from_slice(text);
    while bytes.len() % 8 != 0 {
        bytes.push(0);
    }
    for (i, chunk) in bytes.as_chunks::<4>().0.iter().enumerate() {
        let word = u32::from_le_bytes(*chunk);
        let even = i % 2 == 0;
        let mut term = word.wrapping_mul(if even { key_a } else { key_b });
        let mut offset = rol16(word).wrapping_mul(if even { 0xEF05_69FB } else { 0xC317_13DB });
        if i == 0 {
            term = term.wrapping_add(CS64_ADJUSTMENT0.wrapping_mul(factors[0]));
            offset = offset.wrapping_add(CS64_ADJUSTMENT1);
        }
        terms.push(term);
        offsets.push(offset);
    }
    let (mut swap_acc, mut swap_last, mut state, mut acc) = (0u32, 0u32, 0u32, 0u32);
    for (&[x, y], offset) in terms.as_chunks::<2>().0.iter().zip(offsets.as_chunks::<2>().0) {
        let q = rol16(offset[0].wrapping_add(x)).wrapping_mul(0x76F5_0F34);
        swap_acc = swap_acc.wrapping_add(rol16(q).wrapping_mul(0xC3EF_EA97).wrapping_add(q));
        let q = rol16(offset[1].wrapping_add(y)).wrapping_mul(0x1881_CE3C);
        swap_last = rol16(q).wrapping_mul(0x35BD_1EC9).wrapping_add(q);
        swap_acc = swap_acc.wrapping_add(swap_last);

        state = state.wrapping_mul(key_a).wrapping_add(x);
        for factor in [0xCF98_B111, 0x8708_5B9F, 0x12CE_B96D, 0x257E_1D83] {
            state = rol16(state).wrapping_mul(factor);
        }
        acc = acc.wrapping_add(state);
        let mut t = state.wrapping_mul(key_b).wrapping_add(y);
        for factor in [0xA274_16F5, 0xD383_96FF, 0x7C93_2B89, 0xBFA4_9F69] {
            t = rol16(t).wrapping_mul(factor);
        }
        state = t;
        acc = acc.wrapping_add(state);
    }
    (swap_last ^ state, swap_acc ^ acc)
}
