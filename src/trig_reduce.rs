// The precision-zero kernel uses initial degree 3 (i32 at WAT address 388048).
const JK: usize = 3;
const TWO24: f64 = 16_777_216.0;
const TWON24: f64 = 1.0 / TWO24;

// The f32 exponent selects a starting index of at most 4. Keep enough
// original base-2^24 digits for the kernel's 20-slot scratch arrays.
const TWO_OVER_PI: [i32; 24] = [
    0xa2f983, 0x6e4e44, 0x1529fc, 0x2757d1, 0xf534dd, 0xc0db62, 0x95993c, 0x439041, 0xfe5163,
    0xabdebb, 0xc561b7, 0x246e3a, 0x424dd2, 0xe00649, 0x2eea09, 0xd1921c, 0xfe1deb, 0x1cb129,
    0xa73ee8, 0x8235f5, 0x2ebb44, 0x84e99c, 0x7026b4, 0x5f7e41,
];
const PI_OVER_TWO: [f64; JK + 1] = [
    f64::from_bits(0x3ff9_21fb_4000_0000),
    f64::from_bits(0x3e74_442d_0000_0000),
    f64::from_bits(0x3cf8_4698_8000_0000),
    f64::from_bits(0x3b78_cc51_6000_0000),
];

// WAT 857 is one multiply by a normal power of two for these exponents.
fn scale(x: f64, exp: i32) -> f64 {
    x * f64::from_bits(((exp + 1023) as u64) << 52)
}

/// WAT 2666's large branch (absolute f32 bits above 0x4dc90fda).
/// The signed quotient is reduced modulo eight, preserving the quadrant.
pub(super) fn reduce_large(x: f32) -> (i32, f64) {
    let bits = x.to_bits();
    let abs = bits & 0x7fff_ffff;
    #[allow(clippy::eq_op)] // WAT subtracts in f32 before promoting the NaN.
    if abs >= 0x7f80_0000 {
        return (0, f64::from(x - x));
    }
    debug_assert!(abs > 0x4dc9_0fda);

    let e0 = (abs >> 23) as i32 - 150;
    let limb = f64::from(f32::from_bits(abs.wrapping_sub((e0 as u32) << 23)));
    let (n, y) = reduce_limb(limb, e0);
    if bits >> 31 != 0 { (-n, -y) } else { (n, y) }
}

// WAT 2667 specialized to nx = 1 and prec = 0. Keep the order of the
// floating-point operations, particularly the two reconstruction sums.
fn reduce_limb(limb: f64, e0: i32) -> (i32, f64) {
    let jv = ((e0 - 3) / 24).max(0) as usize;
    let eq = e0 - 24 * jv as i32;
    let mut q0 = eq - 24;
    let mut q = [0.0; 20];
    let mut iq = [0; 20];
    let mut jz = JK;
    for (i, term) in q[..=jz].iter_mut().enumerate() {
        *term = limb * f64::from(TWO_OVER_PI[jv + i]) + 0.0;
    }

    let (n, ih) = loop {
        // Distill the convolution into 24-bit digits, least significant first.
        let mut z = q[jz];
        for i in 0..jz {
            let carry = f64::from((z * TWON24) as i32);
            iq[i] = (carry * -TWO24 + z) as i32;
            z = q[jz - 1 - i] + carry;
        }
        z = scale(z, q0);
        z += (z * 0.125).floor() * -8.0;
        let mut n = z as i32;
        z -= f64::from(n);

        let ih = if q0 > 0 {
            let whole = iq[jz - 1] >> (24 - q0);
            iq[jz - 1] -= whole << (24 - q0);
            n += whole;
            iq[jz - 1] >> (23 - q0)
        } else if q0 == 0 {
            iq[jz - 1] >> 23
        } else if z >= 0.5 {
            2
        } else {
            0
        };

        if ih > 0 {
            n += 1;
            let mut carry = false;
            for digit in &mut iq[..jz] {
                if carry {
                    *digit = 0xff_ffff - *digit;
                } else if *digit != 0 {
                    *digit = 0x100_0000 - *digit;
                    carry = true;
                }
            }
            match q0 {
                1 => iq[jz - 1] &= 0x7f_ffff,
                2 => iq[jz - 1] &= 0x3f_ffff,
                _ => (),
            }
            if ih == 2 {
                z = 1.0 - z;
                if carry {
                    z -= scale(1.0, q0);
                }
            }
        }

        if z == 0.0 {
            if iq[JK..jz].iter().any(|&digit| digit != 0) {
                loop {
                    jz -= 1;
                    q0 -= 24;
                    if iq[jz] != 0 {
                        break;
                    }
                }
                break (n, ih);
            }

            // Cancellation consumed the available precision: extend the convolution.
            let mut extra = 1;
            while iq[JK - extra] == 0 {
                extra += 1;
            }
            for (i, term) in q.iter_mut().enumerate().skip(jz + 1).take(extra) {
                *term = limb * f64::from(TWO_OVER_PI[jv + i]) + 0.0;
            }
            jz += extra;
        } else {
            z = scale(z, -q0);
            if z >= TWO24 {
                let carry = (z * TWON24) as i32;
                iq[jz] = (f64::from(carry) * -TWO24 + z) as i32;
                jz += 1;
                q0 = eq;
                iq[jz] = carry;
            } else {
                iq[jz] = z as i32;
            }
            break (n, ih);
        }
    };

    let mut weight = scale(1.0, q0);
    for i in (0..=jz).rev() {
        q[i] = weight * f64::from(iq[i]);
        weight *= TWON24;
    }

    let mut fq = [0.0; 20];
    for i in (0..=jz).rev() {
        let mut term = 0.0;
        #[allow(clippy::assign_op_pattern)] // Keep the WAT operand order.
        for k in 0..=JK.min(jz - i) {
            term = PI_OVER_TWO[k] * q[i + k] + term;
        }
        fq[jz - i] = term;
    }
    let mut y = 0.0;
    for &term in fq[..=jz].iter().rev() {
        y += term;
    }
    (n & 7, if ih != 0 { -y } else { y })
}
