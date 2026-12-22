//! Fungsi WAT yang ditransliterasi literal (stack machine) dan terverifikasi
//! bit-exact terhadap modul asli oleh `scripts/verify-generated-wat.mjs`.

#[allow(warnings)]
mod wat_literal {
    // ---- WAT 536 ----
    pub fn __wat_536(mut l0: f32, mut l1: f32) -> f32 {
        let mut s: Vec<i64> = Vec::new();
        let mut l2: i32 = 0;
        let mut l3: i32 = 0;
        let mut l4: i32 = 0;
        let mut l5: i32 = 0;
        let mut l6: i32 = 0;
        let mut l7: i32 = 0;
        let __r: i64 = '__fn: {
            'b2: {
                'b3: {
                    s.push(f32::to_bits(l1) as i64);
                    {
                        let v = ((s.pop().unwrap() as u32) as i32) as i64;
                        s.push(v);
                    }
                    l2 = *s.last().unwrap() as i32;
                    l6 = *s.last().unwrap() as i32;
                    s.push(1i64);
                    {
                        let v = {
                            let b = s.pop().unwrap();
                            let a = s.pop().unwrap() as i32;
                            let k = ((b as u32) & 31) as u32;
                            (a.wrapping_shl(k)) as i64
                        };
                        s.push(v);
                    }
                    l4 = *s.last().unwrap() as i32;
                    {
                        let v = (if s.pop().unwrap() == 0 { 1i64 } else { 0i64 });
                        s.push(v);
                    }
                    if s.pop().unwrap() != 0 {
                        break 'b3;
                    }
                    s.push(f32::to_bits(l0) as i64);
                    {
                        let v = ((s.pop().unwrap() as u32) as i32) as i64;
                        s.push(v);
                    }
                    l7 = *s.last().unwrap() as i32;
                    s.push(23i64);
                    {
                        let v = {
                            let b = s.pop().unwrap();
                            let a = s.pop().unwrap() as i32;
                            let k = ((b as u32) & 31) as u32;
                            (((a as u32) >> k) as i32) as i64
                        };
                        s.push(v);
                    }
                    s.push(255i64);
                    {
                        let v = {
                            let b = s.pop().unwrap() as i32;
                            let a = s.pop().unwrap() as i32;
                            (a & b) as i64
                        };
                        s.push(v);
                    }
                    l3 = *s.last().unwrap() as i32;
                    s.push(255i64);
                    {
                        let v = {
                            let b = s.pop().unwrap() as i32;
                            let a = s.pop().unwrap() as i32;
                            (if a == b { 1i64 } else { 0i64 })
                        };
                        s.push(v);
                    }
                    if s.pop().unwrap() != 0 {
                        break 'b3;
                    }
                    s.push((l2 as i64));
                    s.push(2147483647i64);
                    {
                        let v = {
                            let b = s.pop().unwrap() as i32;
                            let a = s.pop().unwrap() as i32;
                            (a & b) as i64
                        };
                        s.push(v);
                    }
                    s.push(2139095041i64);
                    {
                        let v = {
                            let b = s.pop().unwrap() as u32;
                            let a = s.pop().unwrap() as u32;
                            (if a < b { 1i64 } else { 0i64 })
                        };
                        s.push(v);
                    }
                    if s.pop().unwrap() != 0 {
                        break 'b2;
                    }
                };
                s.push(f32::to_bits(l0) as i64);
                s.push(f32::to_bits(l1) as i64);
                {
                    let v = {
                        let b = (f32::from_bits(s.pop().unwrap() as u32));
                        let a = (f32::from_bits(s.pop().unwrap() as u32));
                        f32::to_bits(a * b) as i64
                    };
                    s.push(v);
                }
                l0 = f32::from_bits(*s.last().unwrap() as u32);
                s.push(f32::to_bits(l0) as i64);
                {
                    let v = {
                        let b = (f32::from_bits(s.pop().unwrap() as u32));
                        let a = (f32::from_bits(s.pop().unwrap() as u32));
                        f32::to_bits(a / b) as i64
                    };
                    s.push(v);
                }
                return f32::from_bits(s.pop().unwrap() as u32);
            };
            s.push((l4 as i64));
            s.push((l7 as i64));
            s.push(1i64);
            {
                let v = {
                    let b = s.pop().unwrap();
                    let a = s.pop().unwrap() as i32;
                    let k = ((b as u32) & 31) as u32;
                    (a.wrapping_shl(k)) as i64
                };
                s.push(v);
            }
            l2 = *s.last().unwrap() as i32;
            {
                let v = {
                    let b = s.pop().unwrap() as u32;
                    let a = s.pop().unwrap() as u32;
                    (if a >= b { 1i64 } else { 0i64 })
                };
                s.push(v);
            }
            'b4: {
                if s.pop().unwrap() != 0 {
                    s.push(f32::to_bits(l0) as i64);
                    s.push(0i64);
                    {
                        let v = {
                            let b = (f32::from_bits(s.pop().unwrap() as u32));
                            let a = (f32::from_bits(s.pop().unwrap() as u32));
                            f32::to_bits(a * b) as i64
                        };
                        s.push(v);
                    }
                    s.push(f32::to_bits(l0) as i64);
                    s.push((l2 as i64));
                    s.push((l4 as i64));
                    {
                        let v = {
                            let b = s.pop().unwrap() as i32;
                            let a = s.pop().unwrap() as i32;
                            (if a == b { 1i64 } else { 0i64 })
                        };
                        s.push(v);
                    }
                    {
                        let c = s.pop().unwrap() as i32;
                        let b = s.pop().unwrap();
                        let a = s.pop().unwrap();
                        s.push(if c != 0 { a } else { b });
                    }
                    return f32::from_bits(s.pop().unwrap() as u32);
                }
            };
            s.push((l6 as i64));
            s.push(23i64);
            {
                let v = {
                    let b = s.pop().unwrap();
                    let a = s.pop().unwrap() as i32;
                    let k = ((b as u32) & 31) as u32;
                    (((a as u32) >> k) as i32) as i64
                };
                s.push(v);
            }
            s.push(255i64);
            {
                let v = {
                    let b = s.pop().unwrap() as i32;
                    let a = s.pop().unwrap() as i32;
                    (a & b) as i64
                };
                s.push(v);
            }
            l5 = s.pop().unwrap() as i32;
            let r6: i64 = 'b5: {
                s.push((l3 as i64));
                {
                    let v = (if s.pop().unwrap() == 0 { 1i64 } else { 0i64 });
                    s.push(v);
                }
                'b6: {
                    if s.pop().unwrap() != 0 {
                        s.push(0i64);
                        l3 = s.pop().unwrap() as i32;
                        s.push((l7 as i64));
                        s.push(9i64);
                        {
                            let v = {
                                let b = s.pop().unwrap();
                                let a = s.pop().unwrap() as i32;
                                let k = ((b as u32) & 31) as u32;
                                (a.wrapping_shl(k)) as i64
                            };
                            s.push(v);
                        }
                        l2 = *s.last().unwrap() as i32;
                        s.push(0i64);
                        {
                            let v = {
                                let b = s.pop().unwrap() as i32;
                                let a = s.pop().unwrap() as i32;
                                (if a >= b { 1i64 } else { 0i64 })
                            };
                            s.push(v);
                        }
                        'b7: {
                            if s.pop().unwrap() != 0 {
                                'l8: loop {
                                    s.push((l3 as i64));
                                    s.push(1i64);
                                    {
                                        let v = {
                                            let b = s.pop().unwrap() as i32;
                                            let a = s.pop().unwrap() as i32;
                                            a.wrapping_sub(b) as i64
                                        };
                                        s.push(v);
                                    }
                                    l3 = s.pop().unwrap() as i32;
                                    s.push((l2 as i64));
                                    s.push(1i64);
                                    {
                                        let v = {
                                            let b = s.pop().unwrap();
                                            let a = s.pop().unwrap() as i32;
                                            let k = ((b as u32) & 31) as u32;
                                            (a.wrapping_shl(k)) as i64
                                        };
                                        s.push(v);
                                    }
                                    l2 = *s.last().unwrap() as i32;
                                    s.push(0i64);
                                    {
                                        let v = {
                                            let b = s.pop().unwrap() as i32;
                                            let a = s.pop().unwrap() as i32;
                                            (if a >= b { 1i64 } else { 0i64 })
                                        };
                                        s.push(v);
                                    }
                                    if s.pop().unwrap() != 0 {
                                        continue 'l8;
                                    }
                                    break 'l8;
                                }
                            }
                        };
                        s.push((l7 as i64));
                        s.push(1i64);
                        s.push((l3 as i64));
                        {
                            let v = {
                                let b = s.pop().unwrap() as i32;
                                let a = s.pop().unwrap() as i32;
                                a.wrapping_sub(b) as i64
                            };
                            s.push(v);
                        }
                        {
                            let v = {
                                let b = s.pop().unwrap();
                                let a = s.pop().unwrap() as i32;
                                let k = ((b as u32) & 31) as u32;
                                (a.wrapping_shl(k)) as i64
                            };
                            s.push(v);
                        }
                        let rv = s.pop().unwrap();
                        break 'b5 (rv);
                    }
                };
                s.push((l7 as i64));
                s.push(8388607i64);
                {
                    let v = {
                        let b = s.pop().unwrap() as i32;
                        let a = s.pop().unwrap() as i32;
                        (a & b) as i64
                    };
                    s.push(v);
                }
                s.push(8388608i64);
                {
                    let v = {
                        let b = s.pop().unwrap() as i32;
                        let a = s.pop().unwrap() as i32;
                        (a | b) as i64
                    };
                    s.push(v);
                }
                break 'b5 (s.pop().unwrap());
            };
            s.push(r6);
            l2 = s.pop().unwrap() as i32;
            let r14: i64 = 'b9: {
                s.push((l5 as i64));
                {
                    let v = (if s.pop().unwrap() == 0 { 1i64 } else { 0i64 });
                    s.push(v);
                }
                'b10: {
                    if s.pop().unwrap() != 0 {
                        s.push(0i64);
                        l5 = s.pop().unwrap() as i32;
                        s.push((l6 as i64));
                        s.push(9i64);
                        {
                            let v = {
                                let b = s.pop().unwrap();
                                let a = s.pop().unwrap() as i32;
                                let k = ((b as u32) & 31) as u32;
                                (a.wrapping_shl(k)) as i64
                            };
                            s.push(v);
                        }
                        l4 = *s.last().unwrap() as i32;
                        s.push(0i64);
                        {
                            let v = {
                                let b = s.pop().unwrap() as i32;
                                let a = s.pop().unwrap() as i32;
                                (if a >= b { 1i64 } else { 0i64 })
                            };
                            s.push(v);
                        }
                        'b11: {
                            if s.pop().unwrap() != 0 {
                                'l12: loop {
                                    s.push((l5 as i64));
                                    s.push(1i64);
                                    {
                                        let v = {
                                            let b = s.pop().unwrap() as i32;
                                            let a = s.pop().unwrap() as i32;
                                            a.wrapping_sub(b) as i64
                                        };
                                        s.push(v);
                                    }
                                    l5 = s.pop().unwrap() as i32;
                                    s.push((l4 as i64));
                                    s.push(1i64);
                                    {
                                        let v = {
                                            let b = s.pop().unwrap();
                                            let a = s.pop().unwrap() as i32;
                                            let k = ((b as u32) & 31) as u32;
                                            (a.wrapping_shl(k)) as i64
                                        };
                                        s.push(v);
                                    }
                                    l4 = *s.last().unwrap() as i32;
                                    s.push(0i64);
                                    {
                                        let v = {
                                            let b = s.pop().unwrap() as i32;
                                            let a = s.pop().unwrap() as i32;
                                            (if a >= b { 1i64 } else { 0i64 })
                                        };
                                        s.push(v);
                                    }
                                    if s.pop().unwrap() != 0 {
                                        continue 'l12;
                                    }
                                    break 'l12;
                                }
                            }
                        };
                        s.push((l6 as i64));
                        s.push(1i64);
                        s.push((l5 as i64));
                        {
                            let v = {
                                let b = s.pop().unwrap() as i32;
                                let a = s.pop().unwrap() as i32;
                                a.wrapping_sub(b) as i64
                            };
                            s.push(v);
                        }
                        {
                            let v = {
                                let b = s.pop().unwrap();
                                let a = s.pop().unwrap() as i32;
                                let k = ((b as u32) & 31) as u32;
                                (a.wrapping_shl(k)) as i64
                            };
                            s.push(v);
                        }
                        let rv = s.pop().unwrap();
                        break 'b9 (rv);
                    }
                };
                s.push((l6 as i64));
                s.push(8388607i64);
                {
                    let v = {
                        let b = s.pop().unwrap() as i32;
                        let a = s.pop().unwrap() as i32;
                        (a & b) as i64
                    };
                    s.push(v);
                }
                s.push(8388608i64);
                {
                    let v = {
                        let b = s.pop().unwrap() as i32;
                        let a = s.pop().unwrap() as i32;
                        (a | b) as i64
                    };
                    s.push(v);
                }
                break 'b9 (s.pop().unwrap());
            };
            s.push(r14);
            l6 = s.pop().unwrap() as i32;
            s.push((l3 as i64));
            s.push((l5 as i64));
            {
                let v = {
                    let b = s.pop().unwrap() as i32;
                    let a = s.pop().unwrap() as i32;
                    (if a > b { 1i64 } else { 0i64 })
                };
                s.push(v);
            }
            'b13: {
                if s.pop().unwrap() != 0 {
                    'l14: loop {
                        'b15: {
                            s.push((l2 as i64));
                            s.push((l6 as i64));
                            {
                                let v = {
                                    let b = s.pop().unwrap() as i32;
                                    let a = s.pop().unwrap() as i32;
                                    a.wrapping_sub(b) as i64
                                };
                                s.push(v);
                            }
                            l4 = *s.last().unwrap() as i32;
                            s.push(0i64);
                            {
                                let v = {
                                    let b = s.pop().unwrap() as i32;
                                    let a = s.pop().unwrap() as i32;
                                    (if a < b { 1i64 } else { 0i64 })
                                };
                                s.push(v);
                            }
                            if s.pop().unwrap() != 0 {
                                break 'b15;
                            }
                            s.push((l4 as i64));
                            l2 = *s.last().unwrap() as i32;
                            if s.pop().unwrap() != 0 {
                                break 'b15;
                            }
                            s.push(f32::to_bits(l0) as i64);
                            s.push(0i64);
                            {
                                let v = {
                                    let b = (f32::from_bits(s.pop().unwrap() as u32));
                                    let a = (f32::from_bits(s.pop().unwrap() as u32));
                                    f32::to_bits(a * b) as i64
                                };
                                s.push(v);
                            }
                            return f32::from_bits(s.pop().unwrap() as u32);
                        };
                        s.push((l2 as i64));
                        s.push(1i64);
                        {
                            let v = {
                                let b = s.pop().unwrap();
                                let a = s.pop().unwrap() as i32;
                                let k = ((b as u32) & 31) as u32;
                                (a.wrapping_shl(k)) as i64
                            };
                            s.push(v);
                        }
                        l2 = s.pop().unwrap() as i32;
                        s.push((l3 as i64));
                        s.push(1i64);
                        {
                            let v = {
                                let b = s.pop().unwrap() as i32;
                                let a = s.pop().unwrap() as i32;
                                a.wrapping_sub(b) as i64
                            };
                            s.push(v);
                        }
                        l3 = *s.last().unwrap() as i32;
                        s.push((l5 as i64));
                        {
                            let v = {
                                let b = s.pop().unwrap() as i32;
                                let a = s.pop().unwrap() as i32;
                                (if a > b { 1i64 } else { 0i64 })
                            };
                            s.push(v);
                        }
                        if s.pop().unwrap() != 0 {
                            continue 'l14;
                        }
                        break 'l14;
                    }
                    s.push((l5 as i64));
                    l3 = s.pop().unwrap() as i32;
                }
            };
            'b16: {
                s.push((l2 as i64));
                s.push((l6 as i64));
                {
                    let v = {
                        let b = s.pop().unwrap() as i32;
                        let a = s.pop().unwrap() as i32;
                        a.wrapping_sub(b) as i64
                    };
                    s.push(v);
                }
                l4 = *s.last().unwrap() as i32;
                s.push(0i64);
                {
                    let v = {
                        let b = s.pop().unwrap() as i32;
                        let a = s.pop().unwrap() as i32;
                        (if a < b { 1i64 } else { 0i64 })
                    };
                    s.push(v);
                }
                if s.pop().unwrap() != 0 {
                    break 'b16;
                }
                s.push((l4 as i64));
                l2 = *s.last().unwrap() as i32;
                if s.pop().unwrap() != 0 {
                    break 'b16;
                }
                s.push(f32::to_bits(l0) as i64);
                s.push(0i64);
                {
                    let v = {
                        let b = (f32::from_bits(s.pop().unwrap() as u32));
                        let a = (f32::from_bits(s.pop().unwrap() as u32));
                        f32::to_bits(a * b) as i64
                    };
                    s.push(v);
                }
                return f32::from_bits(s.pop().unwrap() as u32);
            };
            s.push((l2 as i64));
            s.push(8388607i64);
            {
                let v = {
                    let b = s.pop().unwrap() as u32;
                    let a = s.pop().unwrap() as u32;
                    (if a <= b { 1i64 } else { 0i64 })
                };
                s.push(v);
            }
            'b17: {
                if s.pop().unwrap() != 0 {
                    'l18: loop {
                        s.push((l3 as i64));
                        s.push(1i64);
                        {
                            let v = {
                                let b = s.pop().unwrap() as i32;
                                let a = s.pop().unwrap() as i32;
                                a.wrapping_sub(b) as i64
                            };
                            s.push(v);
                        }
                        l3 = s.pop().unwrap() as i32;
                        s.push((l2 as i64));
                        l4 = *s.last().unwrap() as i32;
                        s.push(1i64);
                        {
                            let v = {
                                let b = s.pop().unwrap();
                                let a = s.pop().unwrap() as i32;
                                let k = ((b as u32) & 31) as u32;
                                (a.wrapping_shl(k)) as i64
                            };
                            s.push(v);
                        }
                        l2 = s.pop().unwrap() as i32;
                        s.push((l4 as i64));
                        s.push(4194304i64);
                        {
                            let v = {
                                let b = s.pop().unwrap() as u32;
                                let a = s.pop().unwrap() as u32;
                                (if a < b { 1i64 } else { 0i64 })
                            };
                            s.push(v);
                        }
                        if s.pop().unwrap() != 0 {
                            continue 'l18;
                        }
                        break 'l18;
                    }
                }
            };
            s.push((l7 as i64));
            s.push(-2147483648i64);
            {
                let v = {
                    let b = s.pop().unwrap() as i32;
                    let a = s.pop().unwrap() as i32;
                    (a & b) as i64
                };
                s.push(v);
            }
            let r34: i64 = 'b19: {
                s.push((l3 as i64));
                s.push(0i64);
                {
                    let v = {
                        let b = s.pop().unwrap() as i32;
                        let a = s.pop().unwrap() as i32;
                        (if a > b { 1i64 } else { 0i64 })
                    };
                    s.push(v);
                }
                'b20: {
                    if s.pop().unwrap() != 0 {
                        s.push((l2 as i64));
                        s.push(8388608i64);
                        {
                            let v = {
                                let b = s.pop().unwrap() as i32;
                                let a = s.pop().unwrap() as i32;
                                a.wrapping_sub(b) as i64
                            };
                            s.push(v);
                        }
                        s.push((l3 as i64));
                        s.push(23i64);
                        {
                            let v = {
                                let b = s.pop().unwrap();
                                let a = s.pop().unwrap() as i32;
                                let k = ((b as u32) & 31) as u32;
                                (a.wrapping_shl(k)) as i64
                            };
                            s.push(v);
                        }
                        {
                            let v = {
                                let b = s.pop().unwrap() as i32;
                                let a = s.pop().unwrap() as i32;
                                (a | b) as i64
                            };
                            s.push(v);
                        }
                        let rv = s.pop().unwrap();
                        break 'b19 (rv);
                    }
                };
                s.push((l2 as i64));
                s.push(1i64);
                s.push((l3 as i64));
                {
                    let v = {
                        let b = s.pop().unwrap() as i32;
                        let a = s.pop().unwrap() as i32;
                        a.wrapping_sub(b) as i64
                    };
                    s.push(v);
                }
                {
                    let v = {
                        let b = s.pop().unwrap();
                        let a = s.pop().unwrap() as i32;
                        let k = ((b as u32) & 31) as u32;
                        (((a as u32) >> k) as i32) as i64
                    };
                    s.push(v);
                }
                break 'b19 (s.pop().unwrap());
            };
            s.push(r34);
            {
                let v = {
                    let b = s.pop().unwrap() as i32;
                    let a = s.pop().unwrap() as i32;
                    (a | b) as i64
                };
                s.push(v);
            }
            {
                let v = ((s.pop().unwrap() as u32) as i32) as i64;
                s.push(v);
            }
            break '__fn (s.pop().unwrap());
        };
        f32::from_bits(__r as u32)
    }
    pub fn wat_536(mut l0: f32, mut l1: f32) -> f32 {
        std::panic::catch_unwind(|| __wat_536(l0, l1)).unwrap_or_default()
    }
    // ---- WAT 707 ----
    pub fn __wat_707(mut l0: i32) -> i32 {
        let mut s: Vec<i64> = Vec::new();
        let mut l1: i32 = 0;
        let mut l2: i32 = 0;
        let __r: i64 = '__fn: {
            s.push(1i64);
            l1 = s.pop().unwrap() as i32;
            'b2: {
                'b3: {
                    'b4: {
                        s.push((l0 as i64));
                        s.push(10065i64);
                        {
                            let v = {
                                let b = s.pop().unwrap() as i32;
                                let a = s.pop().unwrap() as i32;
                                (if a <= b { 1i64 } else { 0i64 })
                            };
                            s.push(v);
                        }
                        'b5: {
                            if s.pop().unwrap() != 0 {
                                s.push((l0 as i64));
                                s.push(7099i64);
                                {
                                    let v = {
                                        let b = s.pop().unwrap() as i32;
                                        let a = s.pop().unwrap() as i32;
                                        (if a <= b { 1i64 } else { 0i64 })
                                    };
                                    s.push(v);
                                }
                                'b6: {
                                    if s.pop().unwrap() != 0 {
                                        s.push((l0 as i64));
                                        s.push(2216i64);
                                        {
                                            let v = {
                                                let b = s.pop().unwrap() as i32;
                                                let a = s.pop().unwrap() as i32;
                                                (if a == b { 1i64 } else { 0i64 })
                                            };
                                            s.push(v);
                                        }
                                        if s.pop().unwrap() != 0 {
                                            break 'b2;
                                        }
                                        s.push((l0 as i64));
                                        s.push(6298i64);
                                        {
                                            let v = {
                                                let b = s.pop().unwrap() as i32;
                                                let a = s.pop().unwrap() as i32;
                                                (if a == b { 1i64 } else { 0i64 })
                                            };
                                            s.push(v);
                                        }
                                        if s.pop().unwrap() != 0 {
                                            break 'b2;
                                        }
                                        s.push((l0 as i64));
                                        s.push(6966i64);
                                        {
                                            let v = {
                                                let b = s.pop().unwrap() as i32;
                                                let a = s.pop().unwrap() as i32;
                                                (if a != b { 1i64 } else { 0i64 })
                                            };
                                            s.push(v);
                                        }
                                        if s.pop().unwrap() != 0 {
                                            break 'b3;
                                        }
                                        break 'b2;
                                    }
                                };
                                s.push((l0 as i64));
                                s.push(8898i64);
                                {
                                    let v = {
                                        let b = s.pop().unwrap() as i32;
                                        let a = s.pop().unwrap() as i32;
                                        a.wrapping_sub(b) as i64
                                    };
                                    s.push(v);
                                }
                                l2 = *s.last().unwrap() as i32;
                                s.push(6i64);
                                {
                                    let v = {
                                        let b = s.pop().unwrap() as u32;
                                        let a = s.pop().unwrap() as u32;
                                        (if a > b { 1i64 } else { 0i64 })
                                    };
                                    s.push(v);
                                }
                                if s.pop().unwrap() != 0 {
                                    break 'b4;
                                }
                                s.push(1i64);
                                s.push((l2 as i64));
                                {
                                    let v = {
                                        let b = s.pop().unwrap();
                                        let a = s.pop().unwrap() as i32;
                                        let k = ((b as u32) & 31) as u32;
                                        (a.wrapping_shl(k)) as i64
                                    };
                                    s.push(v);
                                }
                                s.push(85i64);
                                {
                                    let v = {
                                        let b = s.pop().unwrap() as i32;
                                        let a = s.pop().unwrap() as i32;
                                        (a & b) as i64
                                    };
                                    s.push(v);
                                }
                                {
                                    let v = (if s.pop().unwrap() == 0 { 1i64 } else { 0i64 });
                                    s.push(v);
                                }
                                if s.pop().unwrap() != 0 {
                                    break 'b4;
                                }
                                break 'b2;
                            }
                        };
                        s.push((l0 as i64));
                        s.push(12889i64);
                        {
                            let v = {
                                let b = s.pop().unwrap() as i32;
                                let a = s.pop().unwrap() as i32;
                                (if a <= b { 1i64 } else { 0i64 })
                            };
                            s.push(v);
                        }
                        'b7: {
                            if s.pop().unwrap() != 0 {
                                s.push((l0 as i64));
                                s.push(10066i64);
                                {
                                    let v = {
                                        let b = s.pop().unwrap() as i32;
                                        let a = s.pop().unwrap() as i32;
                                        (if a == b { 1i64 } else { 0i64 })
                                    };
                                    s.push(v);
                                }
                                if s.pop().unwrap() != 0 {
                                    break 'b2;
                                }
                                s.push((l0 as i64));
                                s.push(10236i64);
                                {
                                    let v = {
                                        let b = s.pop().unwrap() as i32;
                                        let a = s.pop().unwrap() as i32;
                                        (if a == b { 1i64 } else { 0i64 })
                                    };
                                    s.push(v);
                                }
                                if s.pop().unwrap() != 0 {
                                    break 'b2;
                                }
                                s.push((l0 as i64));
                                s.push(11168i64);
                                {
                                    let v = {
                                        let b = s.pop().unwrap() as i32;
                                        let a = s.pop().unwrap() as i32;
                                        (if a != b { 1i64 } else { 0i64 })
                                    };
                                    s.push(v);
                                }
                                if s.pop().unwrap() != 0 {
                                    break 'b3;
                                }
                                break 'b2;
                            }
                        };
                        s.push((l0 as i64));
                        s.push(12890i64);
                        {
                            let v = {
                                let b = s.pop().unwrap() as i32;
                                let a = s.pop().unwrap() as i32;
                                (if a == b { 1i64 } else { 0i64 })
                            };
                            s.push(v);
                        }
                        if s.pop().unwrap() != 0 {
                            break 'b2;
                        }
                        s.push((l0 as i64));
                        s.push(13058i64);
                        {
                            let v = {
                                let b = s.pop().unwrap() as i32;
                                let a = s.pop().unwrap() as i32;
                                (if a == b { 1i64 } else { 0i64 })
                            };
                            s.push(v);
                        }
                        if s.pop().unwrap() != 0 {
                            break 'b2;
                        }
                        s.push((l0 as i64));
                        s.push(13264i64);
                        {
                            let v = {
                                let b = s.pop().unwrap() as i32;
                                let a = s.pop().unwrap() as i32;
                                (if a == b { 1i64 } else { 0i64 })
                            };
                            s.push(v);
                        }
                        if s.pop().unwrap() != 0 {
                            break 'b2;
                        }
                        break 'b3;
                    };
                    s.push((l0 as i64));
                    s.push(7100i64);
                    {
                        let v = {
                            let b = s.pop().unwrap() as i32;
                            let a = s.pop().unwrap() as i32;
                            (if a == b { 1i64 } else { 0i64 })
                        };
                        s.push(v);
                    }
                    if s.pop().unwrap() != 0 {
                        break 'b2;
                    }
                };
                s.push(0i64);
                l1 = s.pop().unwrap() as i32;
            };
            break '__fn (s.pop().unwrap());
        };
        __r as i32
    }
    pub fn wat_707(mut l0: i32) -> i32 {
        std::panic::catch_unwind(|| __wat_707(l0)).unwrap_or_default()
    }
    // ---- WAT 982 ----
    pub fn __wat_982(mut l0: i32, mut l1: i32) -> i32 {
        let mut s: Vec<i64> = Vec::new();
        let __r: i64 = '__fn: {
            let r0: i64 = 'b2: {
                'b3: {
                    'b4: {
                        'b5: {
                            'b6: {
                                'b7: {
                                    'b8: {
                                        'b9: {
                                            'b10: {
                                                'b11: {
                                                    'b12: {
                                                        'b13: {
                                                            'b14: {
                                                                s.push((l1 as i64));
                                                                s.push(32i64);
                                                                {
                                                                    let v = {
                                                                        let b =
                                                                            s.pop().unwrap() as i32;
                                                                        let a =
                                                                            s.pop().unwrap() as i32;
                                                                        (a | b) as i64
                                                                    };
                                                                    s.push(v);
                                                                }
                                                                s.push((l1 as i64));
                                                                s.push((l1 as i64));
                                                                s.push(65i64);
                                                                {
                                                                    let v = {
                                                                        let b =
                                                                            s.pop().unwrap() as i32;
                                                                        let a =
                                                                            s.pop().unwrap() as i32;
                                                                        a.wrapping_sub(b) as i64
                                                                    };
                                                                    s.push(v);
                                                                }
                                                                s.push(26i64);
                                                                {
                                                                    let v = {
                                                                        let b =
                                                                            s.pop().unwrap() as u32;
                                                                        let a =
                                                                            s.pop().unwrap() as u32;
                                                                        (if a < b {
                                                                            1i64
                                                                        } else {
                                                                            0i64
                                                                        })
                                                                    };
                                                                    s.push(v);
                                                                }
                                                                {
                                                                    let c = s.pop().unwrap() as i32;
                                                                    let b = s.pop().unwrap();
                                                                    let a = s.pop().unwrap();
                                                                    s.push(if c != 0 {
                                                                        a
                                                                    } else {
                                                                        b
                                                                    });
                                                                }
                                                                s.push(97i64);
                                                                {
                                                                    let v = {
                                                                        let b =
                                                                            s.pop().unwrap() as i32;
                                                                        let a =
                                                                            s.pop().unwrap() as i32;
                                                                        a.wrapping_sub(b) as i64
                                                                    };
                                                                    s.push(v);
                                                                }
                                                                let sel = s.pop().unwrap() as u32;
                                                                if sel == 0 {
                                                                    break 'b3;
                                                                }
                                                                if sel == 1 {
                                                                    break 'b4;
                                                                }
                                                                if sel == 2 {
                                                                    break 'b14;
                                                                }
                                                                if sel == 3 {
                                                                    break 'b13;
                                                                }
                                                                if sel == 4 {
                                                                    break 'b4;
                                                                }
                                                                if sel == 5 {
                                                                    break 'b4;
                                                                }
                                                                if sel == 6 {
                                                                    break 'b12;
                                                                }
                                                                if sel == 7 {
                                                                    break 'b4;
                                                                }
                                                                if sel == 8 {
                                                                    break 'b4;
                                                                }
                                                                if sel == 9 {
                                                                    break 'b4;
                                                                }
                                                                if sel == 10 {
                                                                    break 'b4;
                                                                }
                                                                if sel == 11 {
                                                                    break 'b11;
                                                                }
                                                                if sel == 12 {
                                                                    break 'b4;
                                                                }
                                                                if sel == 13 {
                                                                    break 'b4;
                                                                }
                                                                if sel == 14 {
                                                                    break 'b4;
                                                                }
                                                                if sel == 15 {
                                                                    break 'b10;
                                                                }
                                                                if sel == 16 {
                                                                    break 'b4;
                                                                }
                                                                if sel == 17 {
                                                                    break 'b4;
                                                                }
                                                                if sel == 18 {
                                                                    break 'b9;
                                                                }
                                                                if sel == 19 {
                                                                    break 'b4;
                                                                }
                                                                if sel == 20 {
                                                                    break 'b8;
                                                                }
                                                                if sel == 21 {
                                                                    break 'b4;
                                                                }
                                                                if sel == 22 {
                                                                    break 'b7;
                                                                }
                                                                if sel == 23 {
                                                                    break 'b6;
                                                                }
                                                                if sel == 24 {
                                                                    break 'b4;
                                                                }
                                                                if sel == 25 {
                                                                    break 'b5;
                                                                }
                                                                break 'b4;
                                                            };
                                                            s.push((l0 as i64));
                                                            s.push(127i64);
                                                            {
                                                                let v = {
                                                                    let b = s.pop().unwrap() as i32;
                                                                    let a = s.pop().unwrap() as i32;
                                                                    (if a == b {
                                                                        1i64
                                                                    } else {
                                                                        0i64
                                                                    })
                                                                };
                                                                s.push(v);
                                                            }
                                                            s.push((l0 as i64));
                                                            s.push(32i64);
                                                            {
                                                                let v = {
                                                                    let b = s.pop().unwrap() as u32;
                                                                    let a = s.pop().unwrap() as u32;
                                                                    (if a < b {
                                                                        1i64
                                                                    } else {
                                                                        0i64
                                                                    })
                                                                };
                                                                s.push(v);
                                                            }
                                                            {
                                                                let v = {
                                                                    let b = s.pop().unwrap() as i32;
                                                                    let a = s.pop().unwrap() as i32;
                                                                    (a | b) as i64
                                                                };
                                                                s.push(v);
                                                            }
                                                            let rv = s.pop().unwrap();
                                                            break 'b2 (rv);
                                                        };
                                                        s.push((l0 as i64));
                                                        s.push(48i64);
                                                        {
                                                            let v = {
                                                                let b = s.pop().unwrap() as i32;
                                                                let a = s.pop().unwrap() as i32;
                                                                a.wrapping_sub(b) as i64
                                                            };
                                                            s.push(v);
                                                        }
                                                        s.push(10i64);
                                                        {
                                                            let v = {
                                                                let b = s.pop().unwrap() as u32;
                                                                let a = s.pop().unwrap() as u32;
                                                                (if a < b { 1i64 } else { 0i64 })
                                                            };
                                                            s.push(v);
                                                        }
                                                        let rv = s.pop().unwrap();
                                                        break 'b2 (rv);
                                                    };
                                                    s.push((l0 as i64));
                                                    s.push(33i64);
                                                    {
                                                        let v = {
                                                            let b = s.pop().unwrap() as i32;
                                                            let a = s.pop().unwrap() as i32;
                                                            a.wrapping_sub(b) as i64
                                                        };
                                                        s.push(v);
                                                    }
                                                    s.push(94i64);
                                                    {
                                                        let v = {
                                                            let b = s.pop().unwrap() as u32;
                                                            let a = s.pop().unwrap() as u32;
                                                            (if a < b { 1i64 } else { 0i64 })
                                                        };
                                                        s.push(v);
                                                    }
                                                    let rv = s.pop().unwrap();
                                                    break 'b2 (rv);
                                                };
                                                s.push((l0 as i64));
                                                s.push(97i64);
                                                {
                                                    let v = {
                                                        let b = s.pop().unwrap() as i32;
                                                        let a = s.pop().unwrap() as i32;
                                                        a.wrapping_sub(b) as i64
                                                    };
                                                    s.push(v);
                                                }
                                                s.push(26i64);
                                                {
                                                    let v = {
                                                        let b = s.pop().unwrap() as u32;
                                                        let a = s.pop().unwrap() as u32;
                                                        (if a < b { 1i64 } else { 0i64 })
                                                    };
                                                    s.push(v);
                                                }
                                                let rv = s.pop().unwrap();
                                                break 'b2 (rv);
                                            };
                                            s.push((l0 as i64));
                                            s.push(33i64);
                                            {
                                                let v = {
                                                    let b = s.pop().unwrap() as i32;
                                                    let a = s.pop().unwrap() as i32;
                                                    a.wrapping_sub(b) as i64
                                                };
                                                s.push(v);
                                            }
                                            s.push(93i64);
                                            {
                                                let v = {
                                                    let b = s.pop().unwrap() as u32;
                                                    let a = s.pop().unwrap() as u32;
                                                    (if a <= b { 1i64 } else { 0i64 })
                                                };
                                                s.push(v);
                                            }
                                            let mut r26: i64 = 0;
                                            'b15: {
                                                if s.pop().unwrap() != 0 {
                                                    s.push((l0 as i64));
                                                    s.push(48i64);
                                                    {
                                                        let v = {
                                                            let b = s.pop().unwrap() as i32;
                                                            let a = s.pop().unwrap() as i32;
                                                            a.wrapping_sub(b) as i64
                                                        };
                                                        s.push(v);
                                                    }
                                                    s.push(10i64);
                                                    {
                                                        let v = {
                                                            let b = s.pop().unwrap() as u32;
                                                            let a = s.pop().unwrap() as u32;
                                                            (if a < b { 1i64 } else { 0i64 })
                                                        };
                                                        s.push(v);
                                                    }
                                                    s.push((l0 as i64));
                                                    s.push(32i64);
                                                    {
                                                        let v = {
                                                            let b = s.pop().unwrap() as i32;
                                                            let a = s.pop().unwrap() as i32;
                                                            (a | b) as i64
                                                        };
                                                        s.push(v);
                                                    }
                                                    s.push(97i64);
                                                    {
                                                        let v = {
                                                            let b = s.pop().unwrap() as i32;
                                                            let a = s.pop().unwrap() as i32;
                                                            a.wrapping_sub(b) as i64
                                                        };
                                                        s.push(v);
                                                    }
                                                    s.push(26i64);
                                                    {
                                                        let v = {
                                                            let b = s.pop().unwrap() as u32;
                                                            let a = s.pop().unwrap() as u32;
                                                            (if a < b { 1i64 } else { 0i64 })
                                                        };
                                                        s.push(v);
                                                    }
                                                    {
                                                        let v = {
                                                            let b = s.pop().unwrap() as i32;
                                                            let a = s.pop().unwrap() as i32;
                                                            (a | b) as i64
                                                        };
                                                        s.push(v);
                                                    }
                                                    r26 = s.pop().unwrap();
                                                } else {
                                                    s.push(1i64);
                                                    r26 = s.pop().unwrap();
                                                }
                                            };
                                            s.push(r26);
                                            {
                                                let v = (if s.pop().unwrap() == 0 {
                                                    1i64
                                                } else {
                                                    0i64
                                                });
                                                s.push(v);
                                            }
                                            let rv = s.pop().unwrap();
                                            break 'b2 (rv);
                                        };
                                        s.push((l0 as i64));
                                        s.push(32i64);
                                        {
                                            let v = {
                                                let b = s.pop().unwrap() as i32;
                                                let a = s.pop().unwrap() as i32;
                                                (if a == b { 1i64 } else { 0i64 })
                                            };
                                            s.push(v);
                                        }
                                        s.push((l0 as i64));
                                        s.push(9i64);
                                        {
                                            let v = {
                                                let b = s.pop().unwrap() as i32;
                                                let a = s.pop().unwrap() as i32;
                                                a.wrapping_sub(b) as i64
                                            };
                                            s.push(v);
                                        }
                                        s.push(5i64);
                                        {
                                            let v = {
                                                let b = s.pop().unwrap() as u32;
                                                let a = s.pop().unwrap() as u32;
                                                (if a < b { 1i64 } else { 0i64 })
                                            };
                                            s.push(v);
                                        }
                                        {
                                            let v = {
                                                let b = s.pop().unwrap() as i32;
                                                let a = s.pop().unwrap() as i32;
                                                (a | b) as i64
                                            };
                                            s.push(v);
                                        }
                                        let rv = s.pop().unwrap();
                                        break 'b2 (rv);
                                    };
                                    s.push((l0 as i64));
                                    s.push(65i64);
                                    {
                                        let v = {
                                            let b = s.pop().unwrap() as i32;
                                            let a = s.pop().unwrap() as i32;
                                            a.wrapping_sub(b) as i64
                                        };
                                        s.push(v);
                                    }
                                    s.push(26i64);
                                    {
                                        let v = {
                                            let b = s.pop().unwrap() as u32;
                                            let a = s.pop().unwrap() as u32;
                                            (if a < b { 1i64 } else { 0i64 })
                                        };
                                        s.push(v);
                                    }
                                    let rv = s.pop().unwrap();
                                    break 'b2 (rv);
                                };
                                s.push((l0 as i64));
                                s.push(48i64);
                                {
                                    let v = {
                                        let b = s.pop().unwrap() as i32;
                                        let a = s.pop().unwrap() as i32;
                                        a.wrapping_sub(b) as i64
                                    };
                                    s.push(v);
                                }
                                s.push(10i64);
                                {
                                    let v = {
                                        let b = s.pop().unwrap() as u32;
                                        let a = s.pop().unwrap() as u32;
                                        (if a < b { 1i64 } else { 0i64 })
                                    };
                                    s.push(v);
                                }
                                s.push((l0 as i64));
                                s.push(32i64);
                                {
                                    let v = {
                                        let b = s.pop().unwrap() as i32;
                                        let a = s.pop().unwrap() as i32;
                                        (a | b) as i64
                                    };
                                    s.push(v);
                                }
                                s.push(97i64);
                                {
                                    let v = {
                                        let b = s.pop().unwrap() as i32;
                                        let a = s.pop().unwrap() as i32;
                                        a.wrapping_sub(b) as i64
                                    };
                                    s.push(v);
                                }
                                s.push(26i64);
                                {
                                    let v = {
                                        let b = s.pop().unwrap() as u32;
                                        let a = s.pop().unwrap() as u32;
                                        (if a < b { 1i64 } else { 0i64 })
                                    };
                                    s.push(v);
                                }
                                {
                                    let v = {
                                        let b = s.pop().unwrap() as i32;
                                        let a = s.pop().unwrap() as i32;
                                        (a | b) as i64
                                    };
                                    s.push(v);
                                }
                                let rv = s.pop().unwrap();
                                break 'b2 (rv);
                            };
                            s.push((l0 as i64));
                            s.push(48i64);
                            {
                                let v = {
                                    let b = s.pop().unwrap() as i32;
                                    let a = s.pop().unwrap() as i32;
                                    a.wrapping_sub(b) as i64
                                };
                                s.push(v);
                            }
                            s.push(10i64);
                            {
                                let v = {
                                    let b = s.pop().unwrap() as u32;
                                    let a = s.pop().unwrap() as u32;
                                    (if a < b { 1i64 } else { 0i64 })
                                };
                                s.push(v);
                            }
                            s.push((l0 as i64));
                            s.push(32i64);
                            {
                                let v = {
                                    let b = s.pop().unwrap() as i32;
                                    let a = s.pop().unwrap() as i32;
                                    (a | b) as i64
                                };
                                s.push(v);
                            }
                            s.push(97i64);
                            {
                                let v = {
                                    let b = s.pop().unwrap() as i32;
                                    let a = s.pop().unwrap() as i32;
                                    a.wrapping_sub(b) as i64
                                };
                                s.push(v);
                            }
                            s.push(6i64);
                            {
                                let v = {
                                    let b = s.pop().unwrap() as u32;
                                    let a = s.pop().unwrap() as u32;
                                    (if a < b { 1i64 } else { 0i64 })
                                };
                                s.push(v);
                            }
                            {
                                let v = {
                                    let b = s.pop().unwrap() as i32;
                                    let a = s.pop().unwrap() as i32;
                                    (a | b) as i64
                                };
                                s.push(v);
                            }
                            let rv = s.pop().unwrap();
                            break 'b2 (rv);
                        };
                        s.push((l0 as i64));
                        {
                            let v = (if s.pop().unwrap() == 0 { 1i64 } else { 0i64 });
                            s.push(v);
                        }
                        let rv = s.pop().unwrap();
                        break 'b2 (rv);
                    };
                    s.push((l0 as i64));
                    s.push((l1 as i64));
                    {
                        let v = {
                            let b = s.pop().unwrap() as i32;
                            let a = s.pop().unwrap() as i32;
                            (if a == b { 1i64 } else { 0i64 })
                        };
                        s.push(v);
                    }
                    return s.pop().unwrap() as i32;
                };
                s.push((l0 as i64));
                s.push(32i64);
                {
                    let v = {
                        let b = s.pop().unwrap() as i32;
                        let a = s.pop().unwrap() as i32;
                        (a | b) as i64
                    };
                    s.push(v);
                }
                s.push(97i64);
                {
                    let v = {
                        let b = s.pop().unwrap() as i32;
                        let a = s.pop().unwrap() as i32;
                        a.wrapping_sub(b) as i64
                    };
                    s.push(v);
                }
                s.push(26i64);
                {
                    let v = {
                        let b = s.pop().unwrap() as u32;
                        let a = s.pop().unwrap() as u32;
                        (if a < b { 1i64 } else { 0i64 })
                    };
                    s.push(v);
                }
                break 'b2 (s.pop().unwrap());
            };
            s.push(r0);
            l0 = *s.last().unwrap() as i32;
            s.push((l0 as i64));
            {
                let v = (if s.pop().unwrap() == 0 { 1i64 } else { 0i64 });
                s.push(v);
            }
            s.push((l1 as i64));
            s.push(97i64);
            {
                let v = {
                    let b = s.pop().unwrap() as i32;
                    let a = s.pop().unwrap() as i32;
                    a.wrapping_sub(b) as i64
                };
                s.push(v);
            }
            s.push(26i64);
            {
                let v = {
                    let b = s.pop().unwrap() as u32;
                    let a = s.pop().unwrap() as u32;
                    (if a < b { 1i64 } else { 0i64 })
                };
                s.push(v);
            }
            {
                let c = s.pop().unwrap() as i32;
                let b = s.pop().unwrap();
                let a = s.pop().unwrap();
                s.push(if c != 0 { a } else { b });
            }
            break '__fn (s.pop().unwrap());
        };
        __r as i32
    }
    pub fn wat_982(mut l0: i32, mut l1: i32) -> i32 {
        std::panic::catch_unwind(|| __wat_982(l0, l1)).unwrap_or_default()
    }
    // ---- WAT 1533 ----
    pub fn __wat_1533(mut l0: f64, mut l1: f64) -> f64 {
        let mut s: Vec<i64> = Vec::new();
        let mut l2: i64 = 0;
        let mut l3: i64 = 0;
        let mut l4: i64 = 0;
        let mut l5: i64 = 0;
        let mut l6: i32 = 0;
        let mut l7: i32 = 0;
        let __r: i64 = '__fn: {
            'b2: {
                'b3: {
                    s.push(f64::to_bits(l1) as i64);
                    {
                        let v = (s.pop().unwrap() as i64);
                        s.push(v);
                    }
                    l2 = *s.last().unwrap() as i64;
                    l4 = *s.last().unwrap() as i64;
                    s.push(1i64);
                    {
                        let v = {
                            let b = s.pop().unwrap();
                            let a = s.pop().unwrap() as i64;
                            let k = ((b as u64) & 63) as u32;
                            (a.wrapping_shl(k)) as i64
                        };
                        s.push(v);
                    }
                    l3 = *s.last().unwrap() as i64;
                    {
                        let v = (if s.pop().unwrap() == 0 { 1i64 } else { 0i64 });
                        s.push(v);
                    }
                    if s.pop().unwrap() != 0 {
                        break 'b3;
                    }
                    s.push((l2 as i64));
                    s.push(9223372036854775807i64);
                    {
                        let v = {
                            let b = s.pop().unwrap() as i64;
                            let a = s.pop().unwrap() as i64;
                            (a & b) as i64
                        };
                        s.push(v);
                    }
                    s.push(9218868437227405312i64);
                    {
                        let v = {
                            let b = s.pop().unwrap() as u64;
                            let a = s.pop().unwrap() as u64;
                            (if a > b { 1i64 } else { 0i64 })
                        };
                        s.push(v);
                    }
                    if s.pop().unwrap() != 0 {
                        break 'b3;
                    }
                    s.push(f64::to_bits(l0) as i64);
                    {
                        let v = (s.pop().unwrap() as i64);
                        s.push(v);
                    }
                    l5 = *s.last().unwrap() as i64;
                    s.push(52i64);
                    {
                        let v = {
                            let b = s.pop().unwrap();
                            let a = s.pop().unwrap() as i64;
                            let k = ((b as u64) & 63) as u32;
                            (((a as u64) >> k) as i64) as i64
                        };
                        s.push(v);
                    }
                    {
                        let v = ((s.pop().unwrap() as i32) as i64);
                        s.push(v);
                    }
                    s.push(2047i64);
                    {
                        let v = {
                            let b = s.pop().unwrap() as i32;
                            let a = s.pop().unwrap() as i32;
                            (a & b) as i64
                        };
                        s.push(v);
                    }
                    l6 = *s.last().unwrap() as i32;
                    s.push(2047i64);
                    {
                        let v = {
                            let b = s.pop().unwrap() as i32;
                            let a = s.pop().unwrap() as i32;
                            (if a != b { 1i64 } else { 0i64 })
                        };
                        s.push(v);
                    }
                    if s.pop().unwrap() != 0 {
                        break 'b2;
                    }
                };
                s.push(f64::to_bits(l0) as i64);
                s.push(f64::to_bits(l1) as i64);
                {
                    let v = {
                        let b = (f64::from_bits(s.pop().unwrap() as u64));
                        let a = (f64::from_bits(s.pop().unwrap() as u64));
                        f64::to_bits(a * b) as i64
                    };
                    s.push(v);
                }
                l0 = f64::from_bits(*s.last().unwrap() as u64);
                s.push(f64::to_bits(l0) as i64);
                {
                    let v = {
                        let b = (f64::from_bits(s.pop().unwrap() as u64));
                        let a = (f64::from_bits(s.pop().unwrap() as u64));
                        f64::to_bits(a / b) as i64
                    };
                    s.push(v);
                }
                return f64::from_bits(s.pop().unwrap() as u64);
            };
            s.push((l3 as i64));
            s.push((l5 as i64));
            s.push(1i64);
            {
                let v = {
                    let b = s.pop().unwrap();
                    let a = s.pop().unwrap() as i64;
                    let k = ((b as u64) & 63) as u32;
                    (a.wrapping_shl(k)) as i64
                };
                s.push(v);
            }
            l2 = *s.last().unwrap() as i64;
            {
                let v = {
                    let b = s.pop().unwrap() as u64;
                    let a = s.pop().unwrap() as u64;
                    (if a >= b { 1i64 } else { 0i64 })
                };
                s.push(v);
            }
            'b4: {
                if s.pop().unwrap() != 0 {
                    s.push(f64::to_bits(l0) as i64);
                    s.push(0i64);
                    {
                        let v = {
                            let b = (f64::from_bits(s.pop().unwrap() as u64));
                            let a = (f64::from_bits(s.pop().unwrap() as u64));
                            f64::to_bits(a * b) as i64
                        };
                        s.push(v);
                    }
                    s.push(f64::to_bits(l0) as i64);
                    s.push((l2 as i64));
                    s.push((l3 as i64));
                    {
                        let v = {
                            let b = s.pop().unwrap() as i64;
                            let a = s.pop().unwrap() as i64;
                            (if a == b { 1i64 } else { 0i64 })
                        };
                        s.push(v);
                    }
                    {
                        let c = s.pop().unwrap() as i32;
                        let b = s.pop().unwrap();
                        let a = s.pop().unwrap();
                        s.push(if c != 0 { a } else { b });
                    }
                    return f64::from_bits(s.pop().unwrap() as u64);
                }
            };
            s.push((l4 as i64));
            s.push(52i64);
            {
                let v = {
                    let b = s.pop().unwrap();
                    let a = s.pop().unwrap() as i64;
                    let k = ((b as u64) & 63) as u32;
                    (((a as u64) >> k) as i64) as i64
                };
                s.push(v);
            }
            {
                let v = ((s.pop().unwrap() as i32) as i64);
                s.push(v);
            }
            s.push(2047i64);
            {
                let v = {
                    let b = s.pop().unwrap() as i32;
                    let a = s.pop().unwrap() as i32;
                    (a & b) as i64
                };
                s.push(v);
            }
            l7 = s.pop().unwrap() as i32;
            let r6: i64 = 'b5: {
                s.push((l6 as i64));
                {
                    let v = (if s.pop().unwrap() == 0 { 1i64 } else { 0i64 });
                    s.push(v);
                }
                'b6: {
                    if s.pop().unwrap() != 0 {
                        s.push(0i64);
                        l6 = s.pop().unwrap() as i32;
                        s.push((l5 as i64));
                        s.push(12i64);
                        {
                            let v = {
                                let b = s.pop().unwrap();
                                let a = s.pop().unwrap() as i64;
                                let k = ((b as u64) & 63) as u32;
                                (a.wrapping_shl(k)) as i64
                            };
                            s.push(v);
                        }
                        l2 = *s.last().unwrap() as i64;
                        s.push(0i64);
                        {
                            let v = {
                                let b = s.pop().unwrap() as i64;
                                let a = s.pop().unwrap() as i64;
                                (if a >= b { 1i64 } else { 0i64 })
                            };
                            s.push(v);
                        }
                        'b7: {
                            if s.pop().unwrap() != 0 {
                                'l8: loop {
                                    s.push((l6 as i64));
                                    s.push(1i64);
                                    {
                                        let v = {
                                            let b = s.pop().unwrap() as i32;
                                            let a = s.pop().unwrap() as i32;
                                            a.wrapping_sub(b) as i64
                                        };
                                        s.push(v);
                                    }
                                    l6 = s.pop().unwrap() as i32;
                                    s.push((l2 as i64));
                                    s.push(1i64);
                                    {
                                        let v = {
                                            let b = s.pop().unwrap();
                                            let a = s.pop().unwrap() as i64;
                                            let k = ((b as u64) & 63) as u32;
                                            (a.wrapping_shl(k)) as i64
                                        };
                                        s.push(v);
                                    }
                                    l2 = *s.last().unwrap() as i64;
                                    s.push(0i64);
                                    {
                                        let v = {
                                            let b = s.pop().unwrap() as i64;
                                            let a = s.pop().unwrap() as i64;
                                            (if a >= b { 1i64 } else { 0i64 })
                                        };
                                        s.push(v);
                                    }
                                    if s.pop().unwrap() != 0 {
                                        continue 'l8;
                                    }
                                    break 'l8;
                                }
                            }
                        };
                        s.push((l5 as i64));
                        s.push(1i64);
                        s.push((l6 as i64));
                        {
                            let v = {
                                let b = s.pop().unwrap() as i32;
                                let a = s.pop().unwrap() as i32;
                                a.wrapping_sub(b) as i64
                            };
                            s.push(v);
                        }
                        {
                            let v = (((s.pop().unwrap() as u32) as u64) as i64);
                            s.push(v);
                        }
                        {
                            let v = {
                                let b = s.pop().unwrap();
                                let a = s.pop().unwrap() as i64;
                                let k = ((b as u64) & 63) as u32;
                                (a.wrapping_shl(k)) as i64
                            };
                            s.push(v);
                        }
                        let rv = s.pop().unwrap();
                        break 'b5 (rv);
                    }
                };
                s.push((l5 as i64));
                s.push(4503599627370495i64);
                {
                    let v = {
                        let b = s.pop().unwrap() as i64;
                        let a = s.pop().unwrap() as i64;
                        (a & b) as i64
                    };
                    s.push(v);
                }
                s.push(4503599627370496i64);
                {
                    let v = {
                        let b = s.pop().unwrap() as i64;
                        let a = s.pop().unwrap() as i64;
                        (a | b) as i64
                    };
                    s.push(v);
                }
                break 'b5 (s.pop().unwrap());
            };
            s.push(r6);
            l2 = s.pop().unwrap() as i64;
            let r14: i64 = 'b9: {
                s.push((l7 as i64));
                {
                    let v = (if s.pop().unwrap() == 0 { 1i64 } else { 0i64 });
                    s.push(v);
                }
                'b10: {
                    if s.pop().unwrap() != 0 {
                        s.push(0i64);
                        l7 = s.pop().unwrap() as i32;
                        s.push((l4 as i64));
                        s.push(12i64);
                        {
                            let v = {
                                let b = s.pop().unwrap();
                                let a = s.pop().unwrap() as i64;
                                let k = ((b as u64) & 63) as u32;
                                (a.wrapping_shl(k)) as i64
                            };
                            s.push(v);
                        }
                        l3 = *s.last().unwrap() as i64;
                        s.push(0i64);
                        {
                            let v = {
                                let b = s.pop().unwrap() as i64;
                                let a = s.pop().unwrap() as i64;
                                (if a >= b { 1i64 } else { 0i64 })
                            };
                            s.push(v);
                        }
                        'b11: {
                            if s.pop().unwrap() != 0 {
                                'l12: loop {
                                    s.push((l7 as i64));
                                    s.push(1i64);
                                    {
                                        let v = {
                                            let b = s.pop().unwrap() as i32;
                                            let a = s.pop().unwrap() as i32;
                                            a.wrapping_sub(b) as i64
                                        };
                                        s.push(v);
                                    }
                                    l7 = s.pop().unwrap() as i32;
                                    s.push((l3 as i64));
                                    s.push(1i64);
                                    {
                                        let v = {
                                            let b = s.pop().unwrap();
                                            let a = s.pop().unwrap() as i64;
                                            let k = ((b as u64) & 63) as u32;
                                            (a.wrapping_shl(k)) as i64
                                        };
                                        s.push(v);
                                    }
                                    l3 = *s.last().unwrap() as i64;
                                    s.push(0i64);
                                    {
                                        let v = {
                                            let b = s.pop().unwrap() as i64;
                                            let a = s.pop().unwrap() as i64;
                                            (if a >= b { 1i64 } else { 0i64 })
                                        };
                                        s.push(v);
                                    }
                                    if s.pop().unwrap() != 0 {
                                        continue 'l12;
                                    }
                                    break 'l12;
                                }
                            }
                        };
                        s.push((l4 as i64));
                        s.push(1i64);
                        s.push((l7 as i64));
                        {
                            let v = {
                                let b = s.pop().unwrap() as i32;
                                let a = s.pop().unwrap() as i32;
                                a.wrapping_sub(b) as i64
                            };
                            s.push(v);
                        }
                        {
                            let v = (((s.pop().unwrap() as u32) as u64) as i64);
                            s.push(v);
                        }
                        {
                            let v = {
                                let b = s.pop().unwrap();
                                let a = s.pop().unwrap() as i64;
                                let k = ((b as u64) & 63) as u32;
                                (a.wrapping_shl(k)) as i64
                            };
                            s.push(v);
                        }
                        let rv = s.pop().unwrap();
                        break 'b9 (rv);
                    }
                };
                s.push((l4 as i64));
                s.push(4503599627370495i64);
                {
                    let v = {
                        let b = s.pop().unwrap() as i64;
                        let a = s.pop().unwrap() as i64;
                        (a & b) as i64
                    };
                    s.push(v);
                }
                s.push(4503599627370496i64);
                {
                    let v = {
                        let b = s.pop().unwrap() as i64;
                        let a = s.pop().unwrap() as i64;
                        (a | b) as i64
                    };
                    s.push(v);
                }
                break 'b9 (s.pop().unwrap());
            };
            s.push(r14);
            l4 = s.pop().unwrap() as i64;
            s.push((l6 as i64));
            s.push((l7 as i64));
            {
                let v = {
                    let b = s.pop().unwrap() as i32;
                    let a = s.pop().unwrap() as i32;
                    (if a > b { 1i64 } else { 0i64 })
                };
                s.push(v);
            }
            'b13: {
                if s.pop().unwrap() != 0 {
                    'l14: loop {
                        'b15: {
                            s.push((l2 as i64));
                            s.push((l4 as i64));
                            {
                                let v = {
                                    let b = s.pop().unwrap() as i64;
                                    let a = s.pop().unwrap() as i64;
                                    a.wrapping_sub(b) as i64
                                };
                                s.push(v);
                            }
                            l3 = *s.last().unwrap() as i64;
                            s.push(0i64);
                            {
                                let v = {
                                    let b = s.pop().unwrap() as i64;
                                    let a = s.pop().unwrap() as i64;
                                    (if a < b { 1i64 } else { 0i64 })
                                };
                                s.push(v);
                            }
                            if s.pop().unwrap() != 0 {
                                break 'b15;
                            }
                            s.push((l3 as i64));
                            l2 = *s.last().unwrap() as i64;
                            s.push(0i64);
                            {
                                let v = {
                                    let b = s.pop().unwrap() as i64;
                                    let a = s.pop().unwrap() as i64;
                                    (if a != b { 1i64 } else { 0i64 })
                                };
                                s.push(v);
                            }
                            if s.pop().unwrap() != 0 {
                                break 'b15;
                            }
                            s.push(f64::to_bits(l0) as i64);
                            s.push(0i64);
                            {
                                let v = {
                                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                                    f64::to_bits(a * b) as i64
                                };
                                s.push(v);
                            }
                            return f64::from_bits(s.pop().unwrap() as u64);
                        };
                        s.push((l2 as i64));
                        s.push(1i64);
                        {
                            let v = {
                                let b = s.pop().unwrap();
                                let a = s.pop().unwrap() as i64;
                                let k = ((b as u64) & 63) as u32;
                                (a.wrapping_shl(k)) as i64
                            };
                            s.push(v);
                        }
                        l2 = s.pop().unwrap() as i64;
                        s.push((l6 as i64));
                        s.push(1i64);
                        {
                            let v = {
                                let b = s.pop().unwrap() as i32;
                                let a = s.pop().unwrap() as i32;
                                a.wrapping_sub(b) as i64
                            };
                            s.push(v);
                        }
                        l6 = *s.last().unwrap() as i32;
                        s.push((l7 as i64));
                        {
                            let v = {
                                let b = s.pop().unwrap() as i32;
                                let a = s.pop().unwrap() as i32;
                                (if a > b { 1i64 } else { 0i64 })
                            };
                            s.push(v);
                        }
                        if s.pop().unwrap() != 0 {
                            continue 'l14;
                        }
                        break 'l14;
                    }
                    s.push((l7 as i64));
                    l6 = s.pop().unwrap() as i32;
                }
            };
            'b16: {
                s.push((l2 as i64));
                s.push((l4 as i64));
                {
                    let v = {
                        let b = s.pop().unwrap() as i64;
                        let a = s.pop().unwrap() as i64;
                        a.wrapping_sub(b) as i64
                    };
                    s.push(v);
                }
                l3 = *s.last().unwrap() as i64;
                s.push(0i64);
                {
                    let v = {
                        let b = s.pop().unwrap() as i64;
                        let a = s.pop().unwrap() as i64;
                        (if a < b { 1i64 } else { 0i64 })
                    };
                    s.push(v);
                }
                if s.pop().unwrap() != 0 {
                    break 'b16;
                }
                s.push((l3 as i64));
                l2 = *s.last().unwrap() as i64;
                s.push(0i64);
                {
                    let v = {
                        let b = s.pop().unwrap() as i64;
                        let a = s.pop().unwrap() as i64;
                        (if a != b { 1i64 } else { 0i64 })
                    };
                    s.push(v);
                }
                if s.pop().unwrap() != 0 {
                    break 'b16;
                }
                s.push(f64::to_bits(l0) as i64);
                s.push(0i64);
                {
                    let v = {
                        let b = (f64::from_bits(s.pop().unwrap() as u64));
                        let a = (f64::from_bits(s.pop().unwrap() as u64));
                        f64::to_bits(a * b) as i64
                    };
                    s.push(v);
                }
                return f64::from_bits(s.pop().unwrap() as u64);
            };
            s.push((l2 as i64));
            s.push(4503599627370495i64);
            {
                let v = {
                    let b = s.pop().unwrap() as u64;
                    let a = s.pop().unwrap() as u64;
                    (if a <= b { 1i64 } else { 0i64 })
                };
                s.push(v);
            }
            'b17: {
                if s.pop().unwrap() != 0 {
                    'l18: loop {
                        s.push((l6 as i64));
                        s.push(1i64);
                        {
                            let v = {
                                let b = s.pop().unwrap() as i32;
                                let a = s.pop().unwrap() as i32;
                                a.wrapping_sub(b) as i64
                            };
                            s.push(v);
                        }
                        l6 = s.pop().unwrap() as i32;
                        s.push((l2 as i64));
                        l3 = *s.last().unwrap() as i64;
                        s.push(1i64);
                        {
                            let v = {
                                let b = s.pop().unwrap();
                                let a = s.pop().unwrap() as i64;
                                let k = ((b as u64) & 63) as u32;
                                (a.wrapping_shl(k)) as i64
                            };
                            s.push(v);
                        }
                        l2 = s.pop().unwrap() as i64;
                        s.push((l3 as i64));
                        s.push(2251799813685248i64);
                        {
                            let v = {
                                let b = s.pop().unwrap() as u64;
                                let a = s.pop().unwrap() as u64;
                                (if a < b { 1i64 } else { 0i64 })
                            };
                            s.push(v);
                        }
                        if s.pop().unwrap() != 0 {
                            continue 'l18;
                        }
                        break 'l18;
                    }
                }
            };
            s.push((l5 as i64));
            s.push(-9223372036854775808i64);
            {
                let v = {
                    let b = s.pop().unwrap() as i64;
                    let a = s.pop().unwrap() as i64;
                    (a & b) as i64
                };
                s.push(v);
            }
            let r34: i64 = 'b19: {
                s.push((l6 as i64));
                s.push(0i64);
                {
                    let v = {
                        let b = s.pop().unwrap() as i32;
                        let a = s.pop().unwrap() as i32;
                        (if a > b { 1i64 } else { 0i64 })
                    };
                    s.push(v);
                }
                'b20: {
                    if s.pop().unwrap() != 0 {
                        s.push((l2 as i64));
                        s.push(4503599627370496i64);
                        {
                            let v = {
                                let b = s.pop().unwrap() as i64;
                                let a = s.pop().unwrap() as i64;
                                a.wrapping_sub(b) as i64
                            };
                            s.push(v);
                        }
                        s.push((l6 as i64));
                        {
                            let v = (((s.pop().unwrap() as u32) as u64) as i64);
                            s.push(v);
                        }
                        s.push(52i64);
                        {
                            let v = {
                                let b = s.pop().unwrap();
                                let a = s.pop().unwrap() as i64;
                                let k = ((b as u64) & 63) as u32;
                                (a.wrapping_shl(k)) as i64
                            };
                            s.push(v);
                        }
                        {
                            let v = {
                                let b = s.pop().unwrap() as i64;
                                let a = s.pop().unwrap() as i64;
                                (a | b) as i64
                            };
                            s.push(v);
                        }
                        let rv = s.pop().unwrap();
                        break 'b19 (rv);
                    }
                };
                s.push((l2 as i64));
                s.push(1i64);
                s.push((l6 as i64));
                {
                    let v = {
                        let b = s.pop().unwrap() as i32;
                        let a = s.pop().unwrap() as i32;
                        a.wrapping_sub(b) as i64
                    };
                    s.push(v);
                }
                {
                    let v = (((s.pop().unwrap() as u32) as u64) as i64);
                    s.push(v);
                }
                {
                    let v = {
                        let b = s.pop().unwrap();
                        let a = s.pop().unwrap() as i64;
                        let k = ((b as u64) & 63) as u32;
                        (((a as u64) >> k) as i64) as i64
                    };
                    s.push(v);
                }
                break 'b19 (s.pop().unwrap());
            };
            s.push(r34);
            {
                let v = {
                    let b = s.pop().unwrap() as i64;
                    let a = s.pop().unwrap() as i64;
                    (a | b) as i64
                };
                s.push(v);
            }
            {
                let v = (s.pop().unwrap() as i64);
                s.push(v);
            }
            break '__fn (s.pop().unwrap());
        };
        f64::from_bits(__r as u64)
    }
    pub fn wat_1533(mut l0: f64, mut l1: f64) -> f64 {
        std::panic::catch_unwind(|| __wat_1533(l0, l1)).unwrap_or_default()
    }
    // ---- WAT 1635 ----
    pub fn __wat_1635(mut l0: i32) -> i32 {
        let mut s: Vec<i64> = Vec::new();
        let mut l1: i32 = 0;
        let mut l2: i32 = 0;
        let __r: i64 = '__fn: {
            s.push(1i64);
            l2 = s.pop().unwrap() as i32;
            'b2: {
                s.push((l0 as i64));
                {
                    let c0 = s.pop().unwrap();
                    s.push((wat_707(c0 as i32)) as i64);
                }
                if s.pop().unwrap() != 0 {
                    break 'b2;
                }
                'b3: {
                    'b4: {
                        s.push((l0 as i64));
                        s.push(2047i64);
                        {
                            let v = {
                                let b = s.pop().unwrap() as i32;
                                let a = s.pop().unwrap() as i32;
                                (if a <= b { 1i64 } else { 0i64 })
                            };
                            s.push(v);
                        }
                        'b5: {
                            if s.pop().unwrap() != 0 {
                                s.push((l0 as i64));
                                s.push(1319i64);
                                {
                                    let v = {
                                        let b = s.pop().unwrap() as i32;
                                        let a = s.pop().unwrap() as i32;
                                        (if a <= b { 1i64 } else { 0i64 })
                                    };
                                    s.push(v);
                                }
                                'b6: {
                                    if s.pop().unwrap() != 0 {
                                        s.push((l0 as i64));
                                        s.push(1011i64);
                                        {
                                            let v = {
                                                let b = s.pop().unwrap() as i32;
                                                let a = s.pop().unwrap() as i32;
                                                (if a <= b { 1i64 } else { 0i64 })
                                            };
                                            s.push(v);
                                        }
                                        'b7: {
                                            if s.pop().unwrap() != 0 {
                                                'b8: {
                                                    s.push((l0 as i64));
                                                    s.push(760i64);
                                                    {
                                                        let v = {
                                                            let b = s.pop().unwrap() as i32;
                                                            let a = s.pop().unwrap() as i32;
                                                            a.wrapping_sub(b) as i64
                                                        };
                                                        s.push(v);
                                                    }
                                                    let sel = s.pop().unwrap() as u32;
                                                    if sel == 0 {
                                                        break 'b2;
                                                    }
                                                    if sel == 1 {
                                                        break 'b3;
                                                    }
                                                    if sel == 2 {
                                                        break 'b3;
                                                    }
                                                    if sel == 3 {
                                                        break 'b3;
                                                    }
                                                    if sel == 4 {
                                                        break 'b3;
                                                    }
                                                    if sel == 5 {
                                                        break 'b3;
                                                    }
                                                    if sel == 6 {
                                                        break 'b2;
                                                    }
                                                    break 'b8;
                                                };
                                                s.push((l0 as i64));
                                                s.push(592i64);
                                                {
                                                    let v = {
                                                        let b = s.pop().unwrap() as i32;
                                                        let a = s.pop().unwrap() as i32;
                                                        (if a == b { 1i64 } else { 0i64 })
                                                    };
                                                    s.push(v);
                                                }
                                                if s.pop().unwrap() != 0 {
                                                    break 'b2;
                                                }
                                                s.push((l0 as i64));
                                                s.push(898i64);
                                                {
                                                    let v = {
                                                        let b = s.pop().unwrap() as i32;
                                                        let a = s.pop().unwrap() as i32;
                                                        (if a != b { 1i64 } else { 0i64 })
                                                    };
                                                    s.push(v);
                                                }
                                                if s.pop().unwrap() != 0 {
                                                    break 'b3;
                                                }
                                                break 'b2;
                                            }
                                        };
                                        'b9: {
                                            s.push((l0 as i64));
                                            s.push(1012i64);
                                            {
                                                let v = {
                                                    let b = s.pop().unwrap() as i32;
                                                    let a = s.pop().unwrap() as i32;
                                                    a.wrapping_sub(b) as i64
                                                };
                                                s.push(v);
                                            }
                                            let sel = s.pop().unwrap() as u32;
                                            if sel == 0 {
                                                break 'b2;
                                            }
                                            if sel == 1 {
                                                break 'b3;
                                            }
                                            if sel == 2 {
                                                break 'b3;
                                            }
                                            if sel == 3 {
                                                break 'b3;
                                            }
                                            if sel == 4 {
                                                break 'b3;
                                            }
                                            if sel == 5 {
                                                break 'b3;
                                            }
                                            if sel == 6 {
                                                break 'b2;
                                            }
                                            break 'b9;
                                        };
                                        'b10: {
                                            s.push((l0 as i64));
                                            s.push(1176i64);
                                            {
                                                let v = {
                                                    let b = s.pop().unwrap() as i32;
                                                    let a = s.pop().unwrap() as i32;
                                                    a.wrapping_sub(b) as i64
                                                };
                                                s.push(v);
                                            }
                                            let sel = s.pop().unwrap() as u32;
                                            if sel == 0 {
                                                break 'b2;
                                            }
                                            if sel == 1 {
                                                break 'b3;
                                            }
                                            if sel == 2 {
                                                break 'b2;
                                            }
                                            break 'b10;
                                        };
                                        s.push((l0 as i64));
                                        s.push(1272i64);
                                        {
                                            let v = {
                                                let b = s.pop().unwrap() as i32;
                                                let a = s.pop().unwrap() as i32;
                                                a.wrapping_sub(b) as i64
                                            };
                                            s.push(v);
                                        }
                                        let sel = s.pop().unwrap() as u32;
                                        if sel == 0 {
                                            break 'b2;
                                        }
                                        if sel == 1 {
                                            break 'b3;
                                        }
                                        if sel == 2 {
                                            break 'b2;
                                        }
                                        break 'b3;
                                    }
                                };
                                s.push((l0 as i64));
                                s.push(1739i64);
                                {
                                    let v = {
                                        let b = s.pop().unwrap() as i32;
                                        let a = s.pop().unwrap() as i32;
                                        (if a <= b { 1i64 } else { 0i64 })
                                    };
                                    s.push(v);
                                }
                                'b11: {
                                    if s.pop().unwrap() != 0 {
                                        s.push((l0 as i64));
                                        s.push(1320i64);
                                        {
                                            let v = {
                                                let b = s.pop().unwrap() as i32;
                                                let a = s.pop().unwrap() as i32;
                                                (if a == b { 1i64 } else { 0i64 })
                                            };
                                            s.push(v);
                                        }
                                        if s.pop().unwrap() != 0 {
                                            break 'b2;
                                        }
                                        s.push((l0 as i64));
                                        s.push(1496i64);
                                        {
                                            let v = {
                                                let b = s.pop().unwrap() as i32;
                                                let a = s.pop().unwrap() as i32;
                                                (if a == b { 1i64 } else { 0i64 })
                                            };
                                            s.push(v);
                                        }
                                        if s.pop().unwrap() != 0 {
                                            break 'b2;
                                        }
                                        s.push((l0 as i64));
                                        s.push(1582i64);
                                        {
                                            let v = {
                                                let b = s.pop().unwrap() as i32;
                                                let a = s.pop().unwrap() as i32;
                                                (if a != b { 1i64 } else { 0i64 })
                                            };
                                            s.push(v);
                                        }
                                        if s.pop().unwrap() != 0 {
                                            break 'b3;
                                        }
                                        break 'b2;
                                    }
                                };
                                s.push((l0 as i64));
                                s.push(1950i64);
                                {
                                    let v = {
                                        let b = s.pop().unwrap() as i32;
                                        let a = s.pop().unwrap() as i32;
                                        a.wrapping_sub(b) as i64
                                    };
                                    s.push(v);
                                }
                                l1 = *s.last().unwrap() as i32;
                                s.push(28i64);
                                {
                                    let v = {
                                        let b = s.pop().unwrap() as u32;
                                        let a = s.pop().unwrap() as u32;
                                        (if a > b { 1i64 } else { 0i64 })
                                    };
                                    s.push(v);
                                }
                                if s.pop().unwrap() != 0 {
                                    break 'b4;
                                }
                                s.push(1i64);
                                s.push((l1 as i64));
                                {
                                    let v = {
                                        let b = s.pop().unwrap();
                                        let a = s.pop().unwrap() as i32;
                                        let k = ((b as u32) & 31) as u32;
                                        (a.wrapping_shl(k)) as i64
                                    };
                                    s.push(v);
                                }
                                s.push(268500993i64);
                                {
                                    let v = {
                                        let b = s.pop().unwrap() as i32;
                                        let a = s.pop().unwrap() as i32;
                                        (a & b) as i64
                                    };
                                    s.push(v);
                                }
                                {
                                    let v = (if s.pop().unwrap() == 0 { 1i64 } else { 0i64 });
                                    s.push(v);
                                }
                                if s.pop().unwrap() != 0 {
                                    break 'b4;
                                }
                                break 'b2;
                            }
                        };
                        'b12: {
                            'b13: {
                                s.push((l0 as i64));
                                s.push(2867i64);
                                {
                                    let v = {
                                        let b = s.pop().unwrap() as i32;
                                        let a = s.pop().unwrap() as i32;
                                        (if a <= b { 1i64 } else { 0i64 })
                                    };
                                    s.push(v);
                                }
                                'b14: {
                                    if s.pop().unwrap() != 0 {
                                        s.push((l0 as i64));
                                        s.push(2383i64);
                                        {
                                            let v = {
                                                let b = s.pop().unwrap() as i32;
                                                let a = s.pop().unwrap() as i32;
                                                (if a <= b { 1i64 } else { 0i64 })
                                            };
                                            s.push(v);
                                        }
                                        'b15: {
                                            if s.pop().unwrap() != 0 {
                                                s.push((l0 as i64));
                                                s.push(2214i64);
                                                {
                                                    let v = {
                                                        let b = s.pop().unwrap() as i32;
                                                        let a = s.pop().unwrap() as i32;
                                                        a.wrapping_sub(b) as i64
                                                    };
                                                    s.push(v);
                                                }
                                                l1 = *s.last().unwrap() as i32;
                                                s.push(16i64);
                                                {
                                                    let v = {
                                                        let b = s.pop().unwrap() as u32;
                                                        let a = s.pop().unwrap() as u32;
                                                        (if a > b { 1i64 } else { 0i64 })
                                                    };
                                                    s.push(v);
                                                }
                                                if s.pop().unwrap() != 0 {
                                                    break 'b12;
                                                }
                                                s.push(1i64);
                                                s.push((l1 as i64));
                                                {
                                                    let v = {
                                                        let b = s.pop().unwrap();
                                                        let a = s.pop().unwrap() as i32;
                                                        let k = ((b as u32) & 31) as u32;
                                                        (a.wrapping_shl(k)) as i64
                                                    };
                                                    s.push(v);
                                                }
                                                s.push(65605i64);
                                                {
                                                    let v = {
                                                        let b = s.pop().unwrap() as i32;
                                                        let a = s.pop().unwrap() as i32;
                                                        (a & b) as i64
                                                    };
                                                    s.push(v);
                                                }
                                                {
                                                    let v = (if s.pop().unwrap() == 0 {
                                                        1i64
                                                    } else {
                                                        0i64
                                                    });
                                                    s.push(v);
                                                }
                                                if s.pop().unwrap() != 0 {
                                                    break 'b12;
                                                }
                                                break 'b2;
                                            }
                                        };
                                        s.push((l0 as i64));
                                        s.push(2384i64);
                                        {
                                            let v = {
                                                let b = s.pop().unwrap() as i32;
                                                let a = s.pop().unwrap() as i32;
                                                a.wrapping_sub(b) as i64
                                            };
                                            s.push(v);
                                        }
                                        l1 = *s.last().unwrap() as i32;
                                        s.push(18i64);
                                        {
                                            let v = {
                                                let b = s.pop().unwrap() as u32;
                                                let a = s.pop().unwrap() as u32;
                                                (if a > b { 1i64 } else { 0i64 })
                                            };
                                            s.push(v);
                                        }
                                        if s.pop().unwrap() != 0 {
                                            break 'b13;
                                        }
                                        s.push(1i64);
                                        s.push((l1 as i64));
                                        {
                                            let v = {
                                                let b = s.pop().unwrap();
                                                let a = s.pop().unwrap() as i32;
                                                let k = ((b as u32) & 31) as u32;
                                                (a.wrapping_shl(k)) as i64
                                            };
                                            s.push(v);
                                        }
                                        s.push(263169i64);
                                        {
                                            let v = {
                                                let b = s.pop().unwrap() as i32;
                                                let a = s.pop().unwrap() as i32;
                                                (a & b) as i64
                                            };
                                            s.push(v);
                                        }
                                        {
                                            let v =
                                                (if s.pop().unwrap() == 0 { 1i64 } else { 0i64 });
                                            s.push(v);
                                        }
                                        if s.pop().unwrap() != 0 {
                                            break 'b13;
                                        }
                                        break 'b2;
                                    }
                                };
                                s.push((l0 as i64));
                                s.push(3229i64);
                                {
                                    let v = {
                                        let b = s.pop().unwrap() as i32;
                                        let a = s.pop().unwrap() as i32;
                                        (if a <= b { 1i64 } else { 0i64 })
                                    };
                                    s.push(v);
                                }
                                'b16: {
                                    if s.pop().unwrap() != 0 {
                                        s.push((l0 as i64));
                                        s.push(3067i64);
                                        {
                                            let v = {
                                                let b = s.pop().unwrap() as i32;
                                                let a = s.pop().unwrap() as i32;
                                                (if a <= b { 1i64 } else { 0i64 })
                                            };
                                            s.push(v);
                                        }
                                        'b17: {
                                            if s.pop().unwrap() != 0 {
                                                s.push((l0 as i64));
                                                s.push(2868i64);
                                                {
                                                    let v = {
                                                        let b = s.pop().unwrap() as i32;
                                                        let a = s.pop().unwrap() as i32;
                                                        (if a == b { 1i64 } else { 0i64 })
                                                    };
                                                    s.push(v);
                                                }
                                                if s.pop().unwrap() != 0 {
                                                    break 'b2;
                                                }
                                                s.push((l0 as i64));
                                                s.push(2984i64);
                                                {
                                                    let v = {
                                                        let b = s.pop().unwrap() as i32;
                                                        let a = s.pop().unwrap() as i32;
                                                        (if a != b { 1i64 } else { 0i64 })
                                                    };
                                                    s.push(v);
                                                }
                                                if s.pop().unwrap() != 0 {
                                                    break 'b3;
                                                }
                                                break 'b2;
                                            }
                                        };
                                        'b18: {
                                            s.push((l0 as i64));
                                            s.push(3068i64);
                                            {
                                                let v = {
                                                    let b = s.pop().unwrap() as i32;
                                                    let a = s.pop().unwrap() as i32;
                                                    a.wrapping_sub(b) as i64
                                                };
                                                s.push(v);
                                            }
                                            let sel = s.pop().unwrap() as u32;
                                            if sel == 0 {
                                                break 'b2;
                                            }
                                            if sel == 1 {
                                                break 'b3;
                                            }
                                            if sel == 2 {
                                                break 'b3;
                                            }
                                            if sel == 3 {
                                                break 'b3;
                                            }
                                            if sel == 4 {
                                                break 'b3;
                                            }
                                            if sel == 5 {
                                                break 'b3;
                                            }
                                            if sel == 6 {
                                                break 'b2;
                                            }
                                            break 'b18;
                                        };
                                        s.push((l0 as i64));
                                        s.push(3118i64);
                                        {
                                            let v = {
                                                let b = s.pop().unwrap() as i32;
                                                let a = s.pop().unwrap() as i32;
                                                (if a != b { 1i64 } else { 0i64 })
                                            };
                                            s.push(v);
                                        }
                                        if s.pop().unwrap() != 0 {
                                            break 'b3;
                                        }
                                        break 'b2;
                                    }
                                };
                                s.push((l0 as i64));
                                s.push(3441i64);
                                {
                                    let v = {
                                        let b = s.pop().unwrap() as i32;
                                        let a = s.pop().unwrap() as i32;
                                        (if a <= b { 1i64 } else { 0i64 })
                                    };
                                    s.push(v);
                                }
                                'b19: {
                                    if s.pop().unwrap() != 0 {
                                        s.push((l0 as i64));
                                        s.push(3230i64);
                                        {
                                            let v = {
                                                let b = s.pop().unwrap() as i32;
                                                let a = s.pop().unwrap() as i32;
                                                (if a == b { 1i64 } else { 0i64 })
                                            };
                                            s.push(v);
                                        }
                                        if s.pop().unwrap() != 0 {
                                            break 'b2;
                                        }
                                        s.push((l0 as i64));
                                        s.push(3250i64);
                                        {
                                            let v = {
                                                let b = s.pop().unwrap() as i32;
                                                let a = s.pop().unwrap() as i32;
                                                (if a != b { 1i64 } else { 0i64 })
                                            };
                                            s.push(v);
                                        }
                                        if s.pop().unwrap() != 0 {
                                            break 'b3;
                                        }
                                        break 'b2;
                                    }
                                };
                                s.push((l0 as i64));
                                s.push(3442i64);
                                {
                                    let v = {
                                        let b = s.pop().unwrap() as i32;
                                        let a = s.pop().unwrap() as i32;
                                        (if a == b { 1i64 } else { 0i64 })
                                    };
                                    s.push(v);
                                }
                                if s.pop().unwrap() != 0 {
                                    break 'b2;
                                }
                                s.push((l0 as i64));
                                s.push(7384i64);
                                {
                                    let v = {
                                        let b = s.pop().unwrap() as i32;
                                        let a = s.pop().unwrap() as i32;
                                        (if a == b { 1i64 } else { 0i64 })
                                    };
                                    s.push(v);
                                }
                                if s.pop().unwrap() != 0 {
                                    break 'b2;
                                }
                                break 'b3;
                            };
                            s.push((l0 as i64));
                            s.push(2574i64);
                            {
                                let v = {
                                    let b = s.pop().unwrap() as i32;
                                    let a = s.pop().unwrap() as i32;
                                    (if a != b { 1i64 } else { 0i64 })
                                };
                                s.push(v);
                            }
                            if s.pop().unwrap() != 0 {
                                break 'b3;
                            }
                            break 'b2;
                        };
                        s.push((l0 as i64));
                        s.push(2048i64);
                        {
                            let v = {
                                let b = s.pop().unwrap() as i32;
                                let a = s.pop().unwrap() as i32;
                                a.wrapping_sub(b) as i64
                            };
                            s.push(v);
                        }
                        let sel = s.pop().unwrap() as u32;
                        if sel == 0 {
                            break 'b2;
                        }
                        if sel == 1 {
                            break 'b3;
                        }
                        if sel == 2 {
                            break 'b3;
                        }
                        if sel == 3 {
                            break 'b3;
                        }
                        if sel == 4 {
                            break 'b3;
                        }
                        if sel == 5 {
                            break 'b3;
                        }
                        if sel == 6 {
                            break 'b3;
                        }
                        if sel == 7 {
                            break 'b3;
                        }
                        if sel == 8 {
                            break 'b3;
                        }
                        if sel == 9 {
                            break 'b3;
                        }
                        if sel == 10 {
                            break 'b3;
                        }
                        if sel == 11 {
                            break 'b3;
                        }
                        if sel == 12 {
                            break 'b3;
                        }
                        if sel == 13 {
                            break 'b3;
                        }
                        if sel == 14 {
                            break 'b3;
                        }
                        if sel == 15 {
                            break 'b3;
                        }
                        if sel == 16 {
                            break 'b2;
                        }
                        break 'b3;
                    };
                    s.push((l0 as i64));
                    s.push(1740i64);
                    {
                        let v = {
                            let b = s.pop().unwrap() as i32;
                            let a = s.pop().unwrap() as i32;
                            (if a == b { 1i64 } else { 0i64 })
                        };
                        s.push(v);
                    }
                    if s.pop().unwrap() != 0 {
                        break 'b2;
                    }
                    s.push((l0 as i64));
                    s.push(1830i64);
                    {
                        let v = {
                            let b = s.pop().unwrap() as i32;
                            let a = s.pop().unwrap() as i32;
                            (if a == b { 1i64 } else { 0i64 })
                        };
                        s.push(v);
                    }
                    if s.pop().unwrap() != 0 {
                        break 'b2;
                    }
                };
                s.push((l0 as i64));
                s.push(3788i64);
                {
                    let v = {
                        let b = s.pop().unwrap() as i32;
                        let a = s.pop().unwrap() as i32;
                        (if a == b { 1i64 } else { 0i64 })
                    };
                    s.push(v);
                }
                s.push((l0 as i64));
                s.push(3650i64);
                {
                    let v = {
                        let b = s.pop().unwrap() as i32;
                        let a = s.pop().unwrap() as i32;
                        a.wrapping_sub(b) as i64
                    };
                    s.push(v);
                }
                s.push(17i64);
                {
                    let v = {
                        let b = s.pop().unwrap() as u32;
                        let a = s.pop().unwrap() as u32;
                        (if a < b { 1i64 } else { 0i64 })
                    };
                    s.push(v);
                }
                {
                    let v = {
                        let b = s.pop().unwrap() as i32;
                        let a = s.pop().unwrap() as i32;
                        (a | b) as i64
                    };
                    s.push(v);
                }
                l2 = s.pop().unwrap() as i32;
            };
            break '__fn (s.pop().unwrap());
        };
        __r as i32
    }
    pub fn wat_1635(mut l0: i32) -> i32 {
        std::panic::catch_unwind(|| __wat_1635(l0)).unwrap_or_default()
    }
    // ---- WAT 2664 ----
    pub fn __wat_2664(mut l0: f64, mut l1: f64, mut l2: i32) -> f64 {
        let mut s: Vec<i64> = Vec::new();
        let mut l3: f64 = 0f64;
        let mut l4: f64 = 0f64;
        let mut l5: i64 = 0;
        let mut l6: i32 = 0;
        let mut l7: i32 = 0;
        let __r: i64 = '__fn: {
            s.push(f64::to_bits(l0) as i64);
            {
                let v = (s.pop().unwrap() as i64);
                s.push(v);
            }
            l5 = *s.last().unwrap() as i64;
            s.push(9223372002495037440i64);
            {
                let v = {
                    let b = s.pop().unwrap() as i64;
                    let a = s.pop().unwrap() as i64;
                    (a & b) as i64
                };
                s.push(v);
            }
            s.push(4604249089280835585i64);
            {
                let v = {
                    let b = s.pop().unwrap() as u64;
                    let a = s.pop().unwrap() as u64;
                    (if a < b { 1i64 } else { 0i64 })
                };
                s.push(v);
            }
            l6 = *s.last().unwrap() as i32;
            {
                let v = (if s.pop().unwrap() == 0 { 1i64 } else { 0i64 });
                s.push(v);
            }
            'b2: {
                if s.pop().unwrap() != 0 {
                    s.push(4605249457297304856i64);
                    s.push(f64::to_bits(l0) as i64);
                    {
                        let v = {
                            let a = (f64::from_bits(s.pop().unwrap() as u64));
                            f64::to_bits(a.abs()) as i64
                        };
                        s.push(v);
                    }
                    {
                        let v = {
                            let b = (f64::from_bits(s.pop().unwrap() as u64));
                            let a = (f64::from_bits(s.pop().unwrap() as u64));
                            f64::to_bits(a - b) as i64
                        };
                        s.push(v);
                    }
                    s.push(4359948597267291143i64);
                    s.push(f64::to_bits(l1) as i64);
                    s.push(f64::to_bits(l1) as i64);
                    {
                        let v = {
                            let a = (f64::from_bits(s.pop().unwrap() as u64));
                            f64::to_bits(-a) as i64
                        };
                        s.push(v);
                    }
                    s.push((l5 as i64));
                    s.push(0i64);
                    {
                        let v = {
                            let b = s.pop().unwrap() as i64;
                            let a = s.pop().unwrap() as i64;
                            (if a >= b { 1i64 } else { 0i64 })
                        };
                        s.push(v);
                    }
                    l7 = *s.last().unwrap() as i32;
                    {
                        let c = s.pop().unwrap() as i32;
                        let b = s.pop().unwrap();
                        let a = s.pop().unwrap();
                        s.push(if c != 0 { a } else { b });
                    }
                    {
                        let v = {
                            let b = (f64::from_bits(s.pop().unwrap() as u64));
                            let a = (f64::from_bits(s.pop().unwrap() as u64));
                            f64::to_bits(a - b) as i64
                        };
                        s.push(v);
                    }
                    {
                        let v = {
                            let b = (f64::from_bits(s.pop().unwrap() as u64));
                            let a = (f64::from_bits(s.pop().unwrap() as u64));
                            f64::to_bits(a + b) as i64
                        };
                        s.push(v);
                    }
                    l0 = f64::from_bits(s.pop().unwrap() as u64);
                    s.push(0i64);
                    l1 = f64::from_bits(s.pop().unwrap() as u64);
                }
            };
            s.push(f64::to_bits(l0) as i64);
            s.push(f64::to_bits(l0) as i64);
            s.push(f64::to_bits(l0) as i64);
            s.push(f64::to_bits(l0) as i64);
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a * b) as i64
                };
                s.push(v);
            }
            l4 = f64::from_bits(*s.last().unwrap() as u64);
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a * b) as i64
                };
                s.push(v);
            }
            l3 = f64::from_bits(*s.last().unwrap() as u64);
            s.push(4599676419421066595i64);
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a * b) as i64
                };
                s.push(v);
            }
            s.push(f64::to_bits(l4) as i64);
            s.push(f64::to_bits(l3) as i64);
            s.push(f64::to_bits(l4) as i64);
            s.push(f64::to_bits(l4) as i64);
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a * b) as i64
                };
                s.push(v);
            }
            l3 = f64::from_bits(*s.last().unwrap() as u64);
            s.push(f64::to_bits(l3) as i64);
            s.push(f64::to_bits(l3) as i64);
            s.push(f64::to_bits(l3) as i64);
            s.push(f64::to_bits(l3) as i64);
            s.push(-4687273268743220365i64);
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a * b) as i64
                };
                s.push(v);
            }
            s.push(4545397049192321702i64);
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a + b) as i64
                };
                s.push(v);
            }
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a * b) as i64
                };
                s.push(v);
            }
            s.push(4558562946408670465i64);
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a + b) as i64
                };
                s.push(v);
            }
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a * b) as i64
                };
                s.push(v);
            }
            s.push(4570429193025094440i64);
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a + b) as i64
                };
                s.push(v);
            }
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a * b) as i64
                };
                s.push(v);
            }
            s.push(4581960672245896759i64);
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a + b) as i64
                };
                s.push(v);
            }
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a * b) as i64
                };
                s.push(v);
            }
            s.push(4593971859893059194i64);
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a + b) as i64
                };
                s.push(v);
            }
            s.push(f64::to_bits(l4) as i64);
            s.push(f64::to_bits(l3) as i64);
            s.push(f64::to_bits(l3) as i64);
            s.push(f64::to_bits(l3) as i64);
            s.push(f64::to_bits(l3) as i64);
            s.push(f64::to_bits(l3) as i64);
            s.push(4538267711989316308i64);
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a * b) as i64
                };
                s.push(v);
            }
            s.push(4544897349388904425i64);
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a + b) as i64
                };
                s.push(v);
            }
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a * b) as i64
                };
                s.push(v);
            }
            s.push(4553182066015801448i64);
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a + b) as i64
                };
                s.push(v);
            }
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a * b) as i64
                };
                s.push(v);
            }
            s.push(4564358403679355669i64);
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a + b) as i64
                };
                s.push(v);
            }
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a * b) as i64
                };
                s.push(v);
            }
            s.push(4576262931677611155i64);
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a + b) as i64
                };
                s.push(v);
            }
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a * b) as i64
                };
                s.push(v);
            }
            s.push(4587938466107703806i64);
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a + b) as i64
                };
                s.push(v);
            }
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a * b) as i64
                };
                s.push(v);
            }
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a + b) as i64
                };
                s.push(v);
            }
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a * b) as i64
                };
                s.push(v);
            }
            s.push(f64::to_bits(l1) as i64);
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a + b) as i64
                };
                s.push(v);
            }
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a * b) as i64
                };
                s.push(v);
            }
            s.push(f64::to_bits(l1) as i64);
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a + b) as i64
                };
                s.push(v);
            }
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a + b) as i64
                };
                s.push(v);
            }
            l3 = f64::from_bits(*s.last().unwrap() as u64);
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a + b) as i64
                };
                s.push(v);
            }
            l1 = f64::from_bits(s.pop().unwrap() as u64);
            s.push((l6 as i64));
            {
                let v = (if s.pop().unwrap() == 0 { 1i64 } else { 0i64 });
                s.push(v);
            }
            'b3: {
                if s.pop().unwrap() != 0 {
                    s.push(1i64);
                    s.push((l2 as i64));
                    s.push(1i64);
                    {
                        let v = {
                            let b = s.pop().unwrap();
                            let a = s.pop().unwrap() as i32;
                            let k = ((b as u32) & 31) as u32;
                            (a.wrapping_shl(k)) as i64
                        };
                        s.push(v);
                    }
                    {
                        let v = {
                            let b = s.pop().unwrap() as i32;
                            let a = s.pop().unwrap() as i32;
                            a.wrapping_sub(b) as i64
                        };
                        s.push(v);
                    }
                    {
                        let v = f64::to_bits((s.pop().unwrap() as i32) as f64) as i64;
                        s.push(v);
                    }
                    l4 = f64::from_bits(*s.last().unwrap() as u64);
                    s.push(f64::to_bits(l0) as i64);
                    s.push(f64::to_bits(l3) as i64);
                    s.push(f64::to_bits(l1) as i64);
                    s.push(f64::to_bits(l1) as i64);
                    {
                        let v = {
                            let b = (f64::from_bits(s.pop().unwrap() as u64));
                            let a = (f64::from_bits(s.pop().unwrap() as u64));
                            f64::to_bits(a * b) as i64
                        };
                        s.push(v);
                    }
                    s.push(f64::to_bits(l1) as i64);
                    s.push(f64::to_bits(l4) as i64);
                    {
                        let v = {
                            let b = (f64::from_bits(s.pop().unwrap() as u64));
                            let a = (f64::from_bits(s.pop().unwrap() as u64));
                            f64::to_bits(a + b) as i64
                        };
                        s.push(v);
                    }
                    {
                        let v = {
                            let b = (f64::from_bits(s.pop().unwrap() as u64));
                            let a = (f64::from_bits(s.pop().unwrap() as u64));
                            f64::to_bits(a / b) as i64
                        };
                        s.push(v);
                    }
                    {
                        let v = {
                            let b = (f64::from_bits(s.pop().unwrap() as u64));
                            let a = (f64::from_bits(s.pop().unwrap() as u64));
                            f64::to_bits(a - b) as i64
                        };
                        s.push(v);
                    }
                    {
                        let v = {
                            let b = (f64::from_bits(s.pop().unwrap() as u64));
                            let a = (f64::from_bits(s.pop().unwrap() as u64));
                            f64::to_bits(a + b) as i64
                        };
                        s.push(v);
                    }
                    l0 = f64::from_bits(*s.last().unwrap() as u64);
                    s.push(f64::to_bits(l0) as i64);
                    {
                        let v = {
                            let b = (f64::from_bits(s.pop().unwrap() as u64));
                            let a = (f64::from_bits(s.pop().unwrap() as u64));
                            f64::to_bits(a + b) as i64
                        };
                        s.push(v);
                    }
                    {
                        let v = {
                            let b = (f64::from_bits(s.pop().unwrap() as u64));
                            let a = (f64::from_bits(s.pop().unwrap() as u64));
                            f64::to_bits(a - b) as i64
                        };
                        s.push(v);
                    }
                    l0 = f64::from_bits(*s.last().unwrap() as u64);
                    s.push(f64::to_bits(l0) as i64);
                    {
                        let v = {
                            let a = (f64::from_bits(s.pop().unwrap() as u64));
                            f64::to_bits(-a) as i64
                        };
                        s.push(v);
                    }
                    s.push((l7 as i64));
                    {
                        let c = s.pop().unwrap() as i32;
                        let b = s.pop().unwrap();
                        let a = s.pop().unwrap();
                        s.push(if c != 0 { a } else { b });
                    }
                    return f64::from_bits(s.pop().unwrap() as u64);
                }
            };
            s.push((l2 as i64));
            let mut r4: i64 = 0;
            'b4: {
                if s.pop().unwrap() != 0 {
                    s.push(-4616189618054758400i64);
                    s.push(f64::to_bits(l1) as i64);
                    {
                        let v = {
                            let b = (f64::from_bits(s.pop().unwrap() as u64));
                            let a = (f64::from_bits(s.pop().unwrap() as u64));
                            f64::to_bits(a / b) as i64
                        };
                        s.push(v);
                    }
                    l4 = f64::from_bits(*s.last().unwrap() as u64);
                    s.push(f64::to_bits(l4) as i64);
                    {
                        let v = (s.pop().unwrap() as i64);
                        s.push(v);
                    }
                    s.push(-4294967296i64);
                    {
                        let v = {
                            let b = s.pop().unwrap() as i64;
                            let a = s.pop().unwrap() as i64;
                            (a & b) as i64
                        };
                        s.push(v);
                    }
                    {
                        let v = (s.pop().unwrap() as i64);
                        s.push(v);
                    }
                    l4 = f64::from_bits(*s.last().unwrap() as u64);
                    s.push(f64::to_bits(l3) as i64);
                    s.push(f64::to_bits(l1) as i64);
                    {
                        let v = (s.pop().unwrap() as i64);
                        s.push(v);
                    }
                    s.push(-4294967296i64);
                    {
                        let v = {
                            let b = s.pop().unwrap() as i64;
                            let a = s.pop().unwrap() as i64;
                            (a & b) as i64
                        };
                        s.push(v);
                    }
                    {
                        let v = (s.pop().unwrap() as i64);
                        s.push(v);
                    }
                    l1 = f64::from_bits(*s.last().unwrap() as u64);
                    s.push(f64::to_bits(l0) as i64);
                    {
                        let v = {
                            let b = (f64::from_bits(s.pop().unwrap() as u64));
                            let a = (f64::from_bits(s.pop().unwrap() as u64));
                            f64::to_bits(a - b) as i64
                        };
                        s.push(v);
                    }
                    {
                        let v = {
                            let b = (f64::from_bits(s.pop().unwrap() as u64));
                            let a = (f64::from_bits(s.pop().unwrap() as u64));
                            f64::to_bits(a - b) as i64
                        };
                        s.push(v);
                    }
                    {
                        let v = {
                            let b = (f64::from_bits(s.pop().unwrap() as u64));
                            let a = (f64::from_bits(s.pop().unwrap() as u64));
                            f64::to_bits(a * b) as i64
                        };
                        s.push(v);
                    }
                    s.push(f64::to_bits(l4) as i64);
                    s.push(f64::to_bits(l1) as i64);
                    {
                        let v = {
                            let b = (f64::from_bits(s.pop().unwrap() as u64));
                            let a = (f64::from_bits(s.pop().unwrap() as u64));
                            f64::to_bits(a * b) as i64
                        };
                        s.push(v);
                    }
                    s.push(4607182418800017408i64);
                    {
                        let v = {
                            let b = (f64::from_bits(s.pop().unwrap() as u64));
                            let a = (f64::from_bits(s.pop().unwrap() as u64));
                            f64::to_bits(a + b) as i64
                        };
                        s.push(v);
                    }
                    {
                        let v = {
                            let b = (f64::from_bits(s.pop().unwrap() as u64));
                            let a = (f64::from_bits(s.pop().unwrap() as u64));
                            f64::to_bits(a + b) as i64
                        };
                        s.push(v);
                    }
                    {
                        let v = {
                            let b = (f64::from_bits(s.pop().unwrap() as u64));
                            let a = (f64::from_bits(s.pop().unwrap() as u64));
                            f64::to_bits(a * b) as i64
                        };
                        s.push(v);
                    }
                    s.push(f64::to_bits(l4) as i64);
                    {
                        let v = {
                            let b = (f64::from_bits(s.pop().unwrap() as u64));
                            let a = (f64::from_bits(s.pop().unwrap() as u64));
                            f64::to_bits(a + b) as i64
                        };
                        s.push(v);
                    }
                    r4 = s.pop().unwrap();
                } else {
                    s.push(f64::to_bits(l1) as i64);
                    r4 = s.pop().unwrap();
                }
            };
            s.push(r4);
            break '__fn (s.pop().unwrap());
        };
        f64::from_bits(__r as u64)
    }
    pub fn wat_2664(mut l0: f64, mut l1: f64, mut l2: i32) -> f64 {
        std::panic::catch_unwind(|| __wat_2664(l0, l1, l2)).unwrap_or_default()
    }
}
pub use wat_literal::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wat_536_matches_reference_bits() {
        let cases: [(u32, u32, u32); 8] = [
            (0x0000_0000, 0x0000_0000, 0xffc0_0000),
            (0x3f80_0000, 0x4000_0000, 0x3f80_0000),
            (0x4000_0000, 0x4040_0000, 0x4000_0000),
            (0x40d1_1400, 0xa366_6a00, 0x2308_8800),
            (0x7f80_0000, 0x3f80_0000, 0xffc0_0000),
            (0x0000_0001, 0x3f80_0000, 0x0000_0001),
            (0xc0b8_6400, 0x171a_da00, 0x96ac_8800),
            (0x7fc0_0001, 0x3f80_0000, 0x7fc0_0001),
        ];
        for (a, b, want) in cases {
            let got = wat_536(f32::from_bits(a), f32::from_bits(b)).to_bits();
            assert_eq!(got, want, "536({a:08x},{b:08x})");
        }
    }

    #[test]
    fn wat_982_matches_reference_bits() {
        let cases: [(i32, i32, i32); 6] = [
            (0, 0, 1),
            (97, 97, 1),
            (122, 122, 0),
            (48, 48, 1),
            (32, 32, 1),
            (-1, -1, 1),
        ];
        for (a, b, want) in cases {
            assert_eq!(wat_982(a, b), want, "982({a},{b})");
        }
    }

    #[test]
    fn wat_2664_matches_reference_bits() {
        let cases: [(u64, u64, i32, u64); 5] = [
            (
                0x0000_0000_0000_0000,
                0x0000_0000_0000_0000,
                0,
                0x0000_0000_0000_0000,
            ),
            (
                0x3fe0_0000_0000_0000,
                0x0000_0000_0000_0000,
                0,
                0x3fe1_7b4f_5bf3_474a,
            ),
            (
                0x3fe0_0000_0000_0000,
                0x3ff0_0000_0000_0000,
                0,
                0x3ffc_bda7_adf9_a3a5,
            ),
            (
                0x3ff0_0000_0000_0000,
                0x0000_0000_0000_0000,
                1,
                0xbfe4_8c05_d04e_1cfe,
            ),
            (
                0xbff0_0000_0000_0000,
                0x3fe0_0000_0000_0000,
                3,
                0x4016_7e5c_09fa_87d2,
            ),
        ];
        for (a, b, k, want) in cases {
            let got = wat_2664(f64::from_bits(a), f64::from_bits(b), k).to_bits();
            assert_eq!(got, want, "2664({a:016x},{b:016x},{k})");
        }
    }
}
