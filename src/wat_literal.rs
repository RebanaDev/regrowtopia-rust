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
                    break 'b3;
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
                break 'b2;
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
            let mut r6: i64 = 0;
            'b5: {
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
                        r6 = s.pop().unwrap();
                        break 'b5;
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
                r6 = s.pop().unwrap();
            };
            s.push(r6);
            l2 = s.pop().unwrap() as i32;
            let mut r14: i64 = 0;
            'b9: {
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
                        r14 = s.pop().unwrap();
                        break 'b9;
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
                r14 = s.pop().unwrap();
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
                            break 'b15;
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
                break 'b16;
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
            let mut r34: i64 = 0;
            'b19: {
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
                        r34 = s.pop().unwrap();
                        break 'b19;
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
                r34 = s.pop().unwrap();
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
                        break 'b4;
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
                    break 'b3;
                };
                s.push(0i64);
                l1 = s.pop().unwrap() as i32;
                break 'b2;
            };
            s.push((l1 as i64));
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
            let mut r0: i64 = 0;
            'b2: {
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
                                                                break 'b14;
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
                                                            r0 = s.pop().unwrap();
                                                            break 'b2;
                                                            break 'b13;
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
                                                        r0 = s.pop().unwrap();
                                                        break 'b2;
                                                        break 'b12;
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
                                                    r0 = s.pop().unwrap();
                                                    break 'b2;
                                                    break 'b11;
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
                                                r0 = s.pop().unwrap();
                                                break 'b2;
                                                break 'b10;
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
                                            r0 = s.pop().unwrap();
                                            break 'b2;
                                            break 'b9;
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
                                        r0 = s.pop().unwrap();
                                        break 'b2;
                                        break 'b8;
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
                                    r0 = s.pop().unwrap();
                                    break 'b2;
                                    break 'b7;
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
                                r0 = s.pop().unwrap();
                                break 'b2;
                                break 'b6;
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
                            r0 = s.pop().unwrap();
                            break 'b2;
                            break 'b5;
                        };
                        s.push((l0 as i64));
                        {
                            let v = (if s.pop().unwrap() == 0 { 1i64 } else { 0i64 });
                            s.push(v);
                        }
                        r0 = s.pop().unwrap();
                        break 'b2;
                        break 'b4;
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
                    break 'b3;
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
                r0 = s.pop().unwrap();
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
                    break 'b3;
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
                break 'b2;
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
            let mut r6: i64 = 0;
            'b5: {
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
                        r6 = s.pop().unwrap();
                        break 'b5;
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
                r6 = s.pop().unwrap();
            };
            s.push(r6);
            l2 = s.pop().unwrap() as i64;
            let mut r14: i64 = 0;
            'b9: {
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
                        r14 = s.pop().unwrap();
                        break 'b9;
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
                r14 = s.pop().unwrap();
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
                            break 'b15;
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
                break 'b16;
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
            let mut r34: i64 = 0;
            'b19: {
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
                        r34 = s.pop().unwrap();
                        break 'b19;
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
                r34 = s.pop().unwrap();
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
                                break 'b13;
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
                            break 'b12;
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
                        break 'b4;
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
                    break 'b3;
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
                break 'b2;
            };
            s.push((l2 as i64));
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
    // ---- WAT 424 ----
    pub fn __wat_424(mut l0: i32, mut l1: i32, mut l2: f32) -> i32 {
        let mut s: Vec<i64> = Vec::new();
        let mut l3: i32 = 0;
        let mut l4: i32 = 0;
        let mut l5: i32 = 0;
        let __r: i64 = '__fn: {
            'b2: {
                let mut r2: i64 = 0;
                'b3: {
                    s.push((l1 as i64));
                    s.push(-1i64);
                    {
                        let v = {
                            let b = s.pop().unwrap() as i32;
                            let a = s.pop().unwrap() as i32;
                            (if a != b { 1i64 } else { 0i64 })
                        };
                        s.push(v);
                    }
                    'b4: {
                        if s.pop().unwrap() != 0 {
                            s.push((l0 as i64));
                            s.push(255i64);
                            {
                                let v = {
                                    let b = s.pop().unwrap() as i32;
                                    let a = s.pop().unwrap() as i32;
                                    (a & b) as i64
                                };
                                s.push(v);
                            }
                            s.push((l1 as i64));
                            s.push(-1i64);
                            {
                                let v = {
                                    let b = s.pop().unwrap() as i32;
                                    let a = s.pop().unwrap() as i32;
                                    (a ^ b) as i64
                                };
                                s.push(v);
                            }
                            l1 = *s.last().unwrap() as i32;
                            s.push(255i64);
                            {
                                let v = {
                                    let b = s.pop().unwrap() as i32;
                                    let a = s.pop().unwrap() as i32;
                                    (a & b) as i64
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
                            l3 = *s.last().unwrap() as i32;
                            s.push(0i64);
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
                            {
                                let c = s.pop().unwrap() as i32;
                                let b = s.pop().unwrap();
                                let a = s.pop().unwrap();
                                s.push(if c != 0 { a } else { b });
                            }
                            l3 = s.pop().unwrap() as i32;
                            s.push((l0 as i64));
                            s.push(24i64);
                            {
                                let v = {
                                    let b = s.pop().unwrap();
                                    let a = s.pop().unwrap() as i32;
                                    let k = ((b as u32) & 31) as u32;
                                    (((a as u32) >> k) as i32) as i64
                                };
                                s.push(v);
                            }
                            s.push((l1 as i64));
                            s.push(24i64);
                            {
                                let v = {
                                    let b = s.pop().unwrap();
                                    let a = s.pop().unwrap() as i32;
                                    let k = ((b as u32) & 31) as u32;
                                    (((a as u32) >> k) as i32) as i64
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
                            l4 = *s.last().unwrap() as i32;
                            s.push(0i64);
                            s.push((l4 as i64));
                            s.push(0i64);
                            {
                                let v = {
                                    let b = s.pop().unwrap() as i32;
                                    let a = s.pop().unwrap() as i32;
                                    (if a > b { 1i64 } else { 0i64 })
                                };
                                s.push(v);
                            }
                            {
                                let c = s.pop().unwrap() as i32;
                                let b = s.pop().unwrap();
                                let a = s.pop().unwrap();
                                s.push(if c != 0 { a } else { b });
                            }
                            l4 = s.pop().unwrap() as i32;
                            s.push((l0 as i64));
                            s.push(16i64);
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
                            s.push((l1 as i64));
                            s.push(16i64);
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
                            {
                                let v = {
                                    let b = s.pop().unwrap() as i32;
                                    let a = s.pop().unwrap() as i32;
                                    a.wrapping_sub(b) as i64
                                };
                                s.push(v);
                            }
                            l5 = *s.last().unwrap() as i32;
                            s.push(0i64);
                            s.push((l5 as i64));
                            s.push(0i64);
                            {
                                let v = {
                                    let b = s.pop().unwrap() as i32;
                                    let a = s.pop().unwrap() as i32;
                                    (if a > b { 1i64 } else { 0i64 })
                                };
                                s.push(v);
                            }
                            {
                                let c = s.pop().unwrap() as i32;
                                let b = s.pop().unwrap();
                                let a = s.pop().unwrap();
                                s.push(if c != 0 { a } else { b });
                            }
                            l5 = s.pop().unwrap() as i32;
                            s.push((l0 as i64));
                            s.push(8i64);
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
                            s.push((l1 as i64));
                            s.push(8i64);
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
                            {
                                let v = {
                                    let b = s.pop().unwrap() as i32;
                                    let a = s.pop().unwrap() as i32;
                                    a.wrapping_sub(b) as i64
                                };
                                s.push(v);
                            }
                            l0 = *s.last().unwrap() as i32;
                            s.push(0i64);
                            s.push((l0 as i64));
                            s.push(0i64);
                            {
                                let v = {
                                    let b = s.pop().unwrap() as i32;
                                    let a = s.pop().unwrap() as i32;
                                    (if a > b { 1i64 } else { 0i64 })
                                };
                                s.push(v);
                            }
                            {
                                let c = s.pop().unwrap() as i32;
                                let b = s.pop().unwrap();
                                let a = s.pop().unwrap();
                                s.push(if c != 0 { a } else { b });
                            }
                            r2 = s.pop().unwrap();
                            break 'b3;
                        }
                    };
                    s.push(f32::to_bits(l2) as i64);
                    s.push(1065353216i64);
                    {
                        let v = {
                            let b = (f32::from_bits(s.pop().unwrap() as u32));
                            let a = (f32::from_bits(s.pop().unwrap() as u32));
                            (if a == b { 1i64 } else { 0i64 })
                        };
                        s.push(v);
                    }
                    if s.pop().unwrap() != 0 {
                        break 'b2;
                    }
                    s.push((l0 as i64));
                    s.push(255i64);
                    {
                        let v = {
                            let b = s.pop().unwrap() as i32;
                            let a = s.pop().unwrap() as i32;
                            (a & b) as i64
                        };
                        s.push(v);
                    }
                    l3 = s.pop().unwrap() as i32;
                    s.push((l0 as i64));
                    s.push(24i64);
                    {
                        let v = {
                            let b = s.pop().unwrap();
                            let a = s.pop().unwrap() as i32;
                            let k = ((b as u32) & 31) as u32;
                            (((a as u32) >> k) as i32) as i64
                        };
                        s.push(v);
                    }
                    l4 = s.pop().unwrap() as i32;
                    s.push((l0 as i64));
                    s.push(16i64);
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
                    s.push((l0 as i64));
                    s.push(8i64);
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
                    r2 = s.pop().unwrap();
                };
                s.push(r2);
                l0 = s.pop().unwrap() as i32;
                s.push(f32::to_bits(l2) as i64);
                s.push((l3 as i64));
                {
                    let v = f32::to_bits((s.pop().unwrap() as u32) as f32) as i64;
                    s.push(v);
                }
                {
                    let v = {
                        let b = (f32::from_bits(s.pop().unwrap() as u32));
                        let a = (f32::from_bits(s.pop().unwrap() as u32));
                        f32::to_bits(a * b) as i64
                    };
                    s.push(v);
                }
                {
                    let v = ((f32::from_bits(s.pop().unwrap() as u32)) as u32 as i32) as i64;
                    s.push(v);
                }
                s.push((l5 as i64));
                s.push(16i64);
                {
                    let v = {
                        let b = s.pop().unwrap();
                        let a = s.pop().unwrap() as i32;
                        let k = ((b as u32) & 31) as u32;
                        (a.wrapping_shl(k)) as i64
                    };
                    s.push(v);
                }
                s.push((l0 as i64));
                s.push(8i64);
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
                        a.wrapping_add(b) as i64
                    };
                    s.push(v);
                }
                s.push((l4 as i64));
                s.push(24i64);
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
                        a.wrapping_add(b) as i64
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
                l0 = s.pop().unwrap() as i32;
                break 'b2;
            };
            s.push((l0 as i64));
            break '__fn (s.pop().unwrap());
        };
        __r as i32
    }
    pub fn wat_424(mut l0: i32, mut l1: i32, mut l2: f32) -> i32 {
        std::panic::catch_unwind(|| __wat_424(l0, l1, l2)).unwrap_or_default()
    }
    // ---- WAT 820 ----
    pub fn __wat_820(mut l0: f64) -> f32 {
        let mut s: Vec<i64> = Vec::new();
        let mut l1: f64 = 0f64;
        let mut l2: f64 = 0f64;
        let __r: i64 = '__fn: {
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
            l1 = f64::from_bits(*s.last().unwrap() as u64);
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a * b) as i64
                };
                s.push(v);
            }
            l2 = f64::from_bits(*s.last().unwrap() as u64);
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
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a * b) as i64
                };
                s.push(v);
            }
            s.push(f64::to_bits(l1) as i64);
            s.push(4523528857797215911i64);
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a * b) as i64
                };
                s.push(v);
            }
            s.push(-4671920590191663244i64);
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
            s.push(f64::to_bits(l2) as i64);
            s.push(f64::to_bits(l1) as i64);
            s.push(4575957459108035506i64);
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a * b) as i64
                };
                s.push(v);
            }
            s.push(-4628199217070101385i64);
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
                    f64::to_bits(a + b) as i64
                };
                s.push(v);
            }
            {
                let v = f32::to_bits(f64::from_bits(s.pop().unwrap() as u64) as f32) as i64;
                s.push(v);
            }
            break '__fn (s.pop().unwrap());
        };
        f32::from_bits(__r as u32)
    }
    pub fn wat_820(mut l0: f64) -> f32 {
        std::panic::catch_unwind(|| __wat_820(l0)).unwrap_or_default()
    }
    // ---- WAT 822 ----
    pub fn __wat_822(mut l0: f64) -> f32 {
        let mut s: Vec<i64> = Vec::new();
        let mut l1: f64 = 0f64;
        let __r: i64 = '__fn: {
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
            l0 = f64::from_bits(*s.last().unwrap() as u64);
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
            l1 = f64::from_bits(*s.last().unwrap() as u64);
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a * b) as i64
                };
                s.push(v);
            }
            s.push(f64::to_bits(l0) as i64);
            s.push(4537820015003324521i64);
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a * b) as i64
                };
                s.push(v);
            }
            s.push(-4659325074521776601i64);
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
            s.push(4586165614292580930i64);
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a * b) as i64
                };
                s.push(v);
            }
            s.push(f64::to_bits(l0) as i64);
            s.push(-4620693217731649919i64);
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
                    f64::to_bits(a + b) as i64
                };
                s.push(v);
            }
            {
                let v = f32::to_bits(f64::from_bits(s.pop().unwrap() as u64) as f32) as i64;
                s.push(v);
            }
            break '__fn (s.pop().unwrap());
        };
        f32::from_bits(__r as u32)
    }
    pub fn wat_822(mut l0: f64) -> f32 {
        std::panic::catch_unwind(|| __wat_822(l0)).unwrap_or_default()
    }
    // ---- WAT 857 ----
    pub fn __wat_857(mut l0: f64, mut l1: i32) -> f64 {
        let mut s: Vec<i64> = Vec::new();
        let __r: i64 = '__fn: {
            'b2: {
                s.push((l1 as i64));
                s.push(1024i64);
                {
                    let v = {
                        let b = s.pop().unwrap() as i32;
                        let a = s.pop().unwrap() as i32;
                        (if a >= b { 1i64 } else { 0i64 })
                    };
                    s.push(v);
                }
                'b3: {
                    if s.pop().unwrap() != 0 {
                        s.push(f64::to_bits(l0) as i64);
                        s.push(9214364837600034816i64);
                        {
                            let v = {
                                let b = (f64::from_bits(s.pop().unwrap() as u64));
                                let a = (f64::from_bits(s.pop().unwrap() as u64));
                                f64::to_bits(a * b) as i64
                            };
                            s.push(v);
                        }
                        l0 = f64::from_bits(s.pop().unwrap() as u64);
                        s.push((l1 as i64));
                        s.push(2047i64);
                        {
                            let v = {
                                let b = s.pop().unwrap() as u32;
                                let a = s.pop().unwrap() as u32;
                                (if a < b { 1i64 } else { 0i64 })
                            };
                            s.push(v);
                        }
                        'b4: {
                            if s.pop().unwrap() != 0 {
                                s.push((l1 as i64));
                                s.push(1023i64);
                                {
                                    let v = {
                                        let b = s.pop().unwrap() as i32;
                                        let a = s.pop().unwrap() as i32;
                                        a.wrapping_sub(b) as i64
                                    };
                                    s.push(v);
                                }
                                l1 = s.pop().unwrap() as i32;
                                break 'b2;
                            }
                        };
                        s.push(f64::to_bits(l0) as i64);
                        s.push(9214364837600034816i64);
                        {
                            let v = {
                                let b = (f64::from_bits(s.pop().unwrap() as u64));
                                let a = (f64::from_bits(s.pop().unwrap() as u64));
                                f64::to_bits(a * b) as i64
                            };
                            s.push(v);
                        }
                        l0 = f64::from_bits(s.pop().unwrap() as u64);
                        s.push(3069i64);
                        s.push((l1 as i64));
                        s.push((l1 as i64));
                        s.push(3069i64);
                        {
                            let v = {
                                let b = s.pop().unwrap() as u32;
                                let a = s.pop().unwrap() as u32;
                                (if a >= b { 1i64 } else { 0i64 })
                            };
                            s.push(v);
                        }
                        {
                            let c = s.pop().unwrap() as i32;
                            let b = s.pop().unwrap();
                            let a = s.pop().unwrap();
                            s.push(if c != 0 { a } else { b });
                        }
                        s.push(2046i64);
                        {
                            let v = {
                                let b = s.pop().unwrap() as i32;
                                let a = s.pop().unwrap() as i32;
                                a.wrapping_sub(b) as i64
                            };
                            s.push(v);
                        }
                        l1 = s.pop().unwrap() as i32;
                        break 'b2;
                    }
                };
                s.push((l1 as i64));
                s.push(-1023i64);
                {
                    let v = {
                        let b = s.pop().unwrap() as i32;
                        let a = s.pop().unwrap() as i32;
                        (if a > b { 1i64 } else { 0i64 })
                    };
                    s.push(v);
                }
                if s.pop().unwrap() != 0 {
                    break 'b2;
                }
                s.push(f64::to_bits(l0) as i64);
                s.push(243194379878006784i64);
                {
                    let v = {
                        let b = (f64::from_bits(s.pop().unwrap() as u64));
                        let a = (f64::from_bits(s.pop().unwrap() as u64));
                        f64::to_bits(a * b) as i64
                    };
                    s.push(v);
                }
                l0 = f64::from_bits(s.pop().unwrap() as u64);
                s.push((l1 as i64));
                s.push(-1992i64);
                {
                    let v = {
                        let b = s.pop().unwrap() as u32;
                        let a = s.pop().unwrap() as u32;
                        (if a > b { 1i64 } else { 0i64 })
                    };
                    s.push(v);
                }
                'b5: {
                    if s.pop().unwrap() != 0 {
                        s.push((l1 as i64));
                        s.push(969i64);
                        {
                            let v = {
                                let b = s.pop().unwrap() as i32;
                                let a = s.pop().unwrap() as i32;
                                a.wrapping_add(b) as i64
                            };
                            s.push(v);
                        }
                        l1 = s.pop().unwrap() as i32;
                        break 'b2;
                    }
                };
                s.push(f64::to_bits(l0) as i64);
                s.push(243194379878006784i64);
                {
                    let v = {
                        let b = (f64::from_bits(s.pop().unwrap() as u64));
                        let a = (f64::from_bits(s.pop().unwrap() as u64));
                        f64::to_bits(a * b) as i64
                    };
                    s.push(v);
                }
                l0 = f64::from_bits(s.pop().unwrap() as u64);
                s.push(-2960i64);
                s.push((l1 as i64));
                s.push((l1 as i64));
                s.push(-2960i64);
                {
                    let v = {
                        let b = s.pop().unwrap() as u32;
                        let a = s.pop().unwrap() as u32;
                        (if a <= b { 1i64 } else { 0i64 })
                    };
                    s.push(v);
                }
                {
                    let c = s.pop().unwrap() as i32;
                    let b = s.pop().unwrap();
                    let a = s.pop().unwrap();
                    s.push(if c != 0 { a } else { b });
                }
                s.push(1938i64);
                {
                    let v = {
                        let b = s.pop().unwrap() as i32;
                        let a = s.pop().unwrap() as i32;
                        a.wrapping_add(b) as i64
                    };
                    s.push(v);
                }
                l1 = s.pop().unwrap() as i32;
                break 'b2;
            };
            s.push(f64::to_bits(l0) as i64);
            s.push((l1 as i64));
            s.push(1023i64);
            {
                let v = {
                    let b = s.pop().unwrap() as i32;
                    let a = s.pop().unwrap() as i32;
                    a.wrapping_add(b) as i64
                };
                s.push(v);
            }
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
                let v = (s.pop().unwrap() as i64);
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
            break '__fn (s.pop().unwrap());
        };
        f64::from_bits(__r as u64)
    }
    pub fn wat_857(mut l0: f64, mut l1: i32) -> f64 {
        std::panic::catch_unwind(|| __wat_857(l0, l1)).unwrap_or_default()
    }
    // ---- WAT 880 ----
    pub fn __wat_880(mut l0: i32) -> i32 {
        let mut s: Vec<i64> = Vec::new();
        let mut l1: i32 = 0;
        let __r: i64 = '__fn: {
            s.push(1i64);
            l1 = s.pop().unwrap() as i32;
            'b2: {
                'b3: {
                    s.push((l0 as i64));
                    s.push(5979i64);
                    {
                        let v = {
                            let b = s.pop().unwrap() as i32;
                            let a = s.pop().unwrap() as i32;
                            (if a <= b { 1i64 } else { 0i64 })
                        };
                        s.push(v);
                    }
                    'b4: {
                        if s.pop().unwrap() != 0 {
                            s.push((l0 as i64));
                            s.push(4427i64);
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
                                    s.push(2407i64);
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
                                            s.push(242i64);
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
                                            s.push(1796i64);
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
                                    s.push(2408i64);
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
                                    s.push(2950i64);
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
                            s.push(5259i64);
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
                                    s.push(4428i64);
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
                                    s.push(4802i64);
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
                            s.push(5260i64);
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
                            s.push(5814i64);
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
                    s.push(11549i64);
                    {
                        let v = {
                            let b = s.pop().unwrap() as i32;
                            let a = s.pop().unwrap() as i32;
                            (if a <= b { 1i64 } else { 0i64 })
                        };
                        s.push(v);
                    }
                    'b8: {
                        if s.pop().unwrap() != 0 {
                            s.push((l0 as i64));
                            s.push(9639i64);
                            {
                                let v = {
                                    let b = s.pop().unwrap() as i32;
                                    let a = s.pop().unwrap() as i32;
                                    (if a <= b { 1i64 } else { 0i64 })
                                };
                                s.push(v);
                            }
                            'b9: {
                                if s.pop().unwrap() != 0 {
                                    s.push((l0 as i64));
                                    s.push(5980i64);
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
                                    s.push(7188i64);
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
                            s.push(9640i64);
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
                            s.push(10410i64);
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
                    s.push(11901i64);
                    {
                        let v = {
                            let b = s.pop().unwrap() as i32;
                            let a = s.pop().unwrap() as i32;
                            (if a <= b { 1i64 } else { 0i64 })
                        };
                        s.push(v);
                    }
                    'b10: {
                        if s.pop().unwrap() != 0 {
                            s.push((l0 as i64));
                            s.push(11550i64);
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
                            s.push(11586i64);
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
                    s.push(11902i64);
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
                    s.push(12654i64);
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
                s.push(0i64);
                l1 = s.pop().unwrap() as i32;
                break 'b2;
            };
            s.push((l1 as i64));
            break '__fn (s.pop().unwrap());
        };
        __r as i32
    }
    pub fn wat_880(mut l0: i32) -> i32 {
        std::panic::catch_unwind(|| __wat_880(l0)).unwrap_or_default()
    }
    // ---- WAT 895 ----
    pub fn __wat_895(mut l0: i32, mut l1: i32, mut l2: f32) -> i32 {
        let mut s: Vec<i64> = Vec::new();
        let mut l3: i32 = 0;
        let __r: i64 = '__fn: {
            s.push((l1 as i64));
            s.push(255i64);
            {
                let v = {
                    let b = s.pop().unwrap() as i32;
                    let a = s.pop().unwrap() as i32;
                    (a & b) as i64
                };
                s.push(v);
            }
            s.push((l0 as i64));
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
            {
                let v = {
                    let b = s.pop().unwrap() as i32;
                    let a = s.pop().unwrap() as i32;
                    a.wrapping_sub(b) as i64
                };
                s.push(v);
            }
            {
                let v = f32::to_bits((s.pop().unwrap() as i32) as f32) as i64;
                s.push(v);
            }
            s.push(f32::to_bits(l2) as i64);
            {
                let v = {
                    let b = (f32::from_bits(s.pop().unwrap() as u32));
                    let a = (f32::from_bits(s.pop().unwrap() as u32));
                    f32::to_bits(a * b) as i64
                };
                s.push(v);
            }
            s.push((l3 as i64));
            {
                let v = f32::to_bits((s.pop().unwrap() as u32) as f32) as i64;
                s.push(v);
            }
            {
                let v = {
                    let b = (f32::from_bits(s.pop().unwrap() as u32));
                    let a = (f32::from_bits(s.pop().unwrap() as u32));
                    f32::to_bits(a + b) as i64
                };
                s.push(v);
            }
            {
                let v = ((f32::from_bits(s.pop().unwrap() as u32)) as i32) as i64;
                s.push(v);
            }
            s.push((l1 as i64));
            s.push(24i64);
            {
                let v = {
                    let b = s.pop().unwrap();
                    let a = s.pop().unwrap() as i32;
                    let k = ((b as u32) & 31) as u32;
                    (((a as u32) >> k) as i32) as i64
                };
                s.push(v);
            }
            s.push((l0 as i64));
            s.push(24i64);
            {
                let v = {
                    let b = s.pop().unwrap();
                    let a = s.pop().unwrap() as i32;
                    let k = ((b as u32) & 31) as u32;
                    (((a as u32) >> k) as i32) as i64
                };
                s.push(v);
            }
            l3 = *s.last().unwrap() as i32;
            {
                let v = {
                    let b = s.pop().unwrap() as i32;
                    let a = s.pop().unwrap() as i32;
                    a.wrapping_sub(b) as i64
                };
                s.push(v);
            }
            {
                let v = f32::to_bits((s.pop().unwrap() as i32) as f32) as i64;
                s.push(v);
            }
            s.push(f32::to_bits(l2) as i64);
            {
                let v = {
                    let b = (f32::from_bits(s.pop().unwrap() as u32));
                    let a = (f32::from_bits(s.pop().unwrap() as u32));
                    f32::to_bits(a * b) as i64
                };
                s.push(v);
            }
            s.push((l3 as i64));
            {
                let v = f32::to_bits((s.pop().unwrap() as u32) as f32) as i64;
                s.push(v);
            }
            {
                let v = {
                    let b = (f32::from_bits(s.pop().unwrap() as u32));
                    let a = (f32::from_bits(s.pop().unwrap() as u32));
                    f32::to_bits(a + b) as i64
                };
                s.push(v);
            }
            {
                let v = ((f32::from_bits(s.pop().unwrap() as u32)) as i32) as i64;
                s.push(v);
            }
            s.push(24i64);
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
                    a.wrapping_add(b) as i64
                };
                s.push(v);
            }
            s.push((l1 as i64));
            s.push(16i64);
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
            s.push((l0 as i64));
            s.push(16i64);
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
            {
                let v = {
                    let b = s.pop().unwrap() as i32;
                    let a = s.pop().unwrap() as i32;
                    a.wrapping_sub(b) as i64
                };
                s.push(v);
            }
            {
                let v = f32::to_bits((s.pop().unwrap() as i32) as f32) as i64;
                s.push(v);
            }
            s.push(f32::to_bits(l2) as i64);
            {
                let v = {
                    let b = (f32::from_bits(s.pop().unwrap() as u32));
                    let a = (f32::from_bits(s.pop().unwrap() as u32));
                    f32::to_bits(a * b) as i64
                };
                s.push(v);
            }
            s.push((l3 as i64));
            {
                let v = f32::to_bits((s.pop().unwrap() as u32) as f32) as i64;
                s.push(v);
            }
            {
                let v = {
                    let b = (f32::from_bits(s.pop().unwrap() as u32));
                    let a = (f32::from_bits(s.pop().unwrap() as u32));
                    f32::to_bits(a + b) as i64
                };
                s.push(v);
            }
            {
                let v = ((f32::from_bits(s.pop().unwrap() as u32)) as i32) as i64;
                s.push(v);
            }
            s.push(16i64);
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
                    a.wrapping_add(b) as i64
                };
                s.push(v);
            }
            s.push((l1 as i64));
            s.push(8i64);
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
            s.push((l0 as i64));
            s.push(8i64);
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
            l0 = *s.last().unwrap() as i32;
            {
                let v = {
                    let b = s.pop().unwrap() as i32;
                    let a = s.pop().unwrap() as i32;
                    a.wrapping_sub(b) as i64
                };
                s.push(v);
            }
            {
                let v = f32::to_bits((s.pop().unwrap() as i32) as f32) as i64;
                s.push(v);
            }
            s.push(f32::to_bits(l2) as i64);
            {
                let v = {
                    let b = (f32::from_bits(s.pop().unwrap() as u32));
                    let a = (f32::from_bits(s.pop().unwrap() as u32));
                    f32::to_bits(a * b) as i64
                };
                s.push(v);
            }
            s.push((l0 as i64));
            {
                let v = f32::to_bits((s.pop().unwrap() as u32) as f32) as i64;
                s.push(v);
            }
            {
                let v = {
                    let b = (f32::from_bits(s.pop().unwrap() as u32));
                    let a = (f32::from_bits(s.pop().unwrap() as u32));
                    f32::to_bits(a + b) as i64
                };
                s.push(v);
            }
            {
                let v = ((f32::from_bits(s.pop().unwrap() as u32)) as i32) as i64;
                s.push(v);
            }
            s.push(8i64);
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
                    a.wrapping_add(b) as i64
                };
                s.push(v);
            }
            break '__fn (s.pop().unwrap());
        };
        __r as i32
    }
    pub fn wat_895(mut l0: i32, mut l1: i32, mut l2: f32) -> i32 {
        std::panic::catch_unwind(|| __wat_895(l0, l1, l2)).unwrap_or_default()
    }
    // ---- WAT 1005 ----
    pub fn __wat_1005(mut l0: f32) -> f32 {
        let mut s: Vec<i64> = Vec::new();
        let mut l1: f32 = 0f32;
        let mut l2: i32 = 0;
        let mut l3: i32 = 0;
        let __r: i64 = '__fn: {
            s.push(f32::to_bits(l0) as i64);
            {
                let v = ((s.pop().unwrap() as u32) as i32) as i64;
                s.push(v);
            }
            l3 = *s.last().unwrap() as i32;
            s.push(2147483647i64);
            {
                let v = {
                    let b = s.pop().unwrap() as i32;
                    let a = s.pop().unwrap() as i32;
                    (a & b) as i64
                };
                s.push(v);
            }
            l2 = *s.last().unwrap() as i32;
            s.push(1065353216i64);
            {
                let v = {
                    let b = s.pop().unwrap() as u32;
                    let a = s.pop().unwrap() as u32;
                    (if a >= b { 1i64 } else { 0i64 })
                };
                s.push(v);
            }
            'b2: {
                if s.pop().unwrap() != 0 {
                    s.push((l2 as i64));
                    s.push(1065353216i64);
                    {
                        let v = {
                            let b = s.pop().unwrap() as i32;
                            let a = s.pop().unwrap() as i32;
                            (if a == b { 1i64 } else { 0i64 })
                        };
                        s.push(v);
                    }
                    'b3: {
                        if s.pop().unwrap() != 0 {
                            s.push(0i64);
                            s.push(1078530010i64);
                            s.push((l3 as i64));
                            s.push(0i64);
                            {
                                let v = {
                                    let b = s.pop().unwrap() as i32;
                                    let a = s.pop().unwrap() as i32;
                                    (if a >= b { 1i64 } else { 0i64 })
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
                    s.push(0i64);
                    s.push(f32::to_bits(l0) as i64);
                    s.push(f32::to_bits(l0) as i64);
                    {
                        let v = {
                            let b = (f32::from_bits(s.pop().unwrap() as u32));
                            let a = (f32::from_bits(s.pop().unwrap() as u32));
                            f32::to_bits(a - b) as i64
                        };
                        s.push(v);
                    }
                    {
                        let v = {
                            let b = (f32::from_bits(s.pop().unwrap() as u32));
                            let a = (f32::from_bits(s.pop().unwrap() as u32));
                            f32::to_bits(a / b) as i64
                        };
                        s.push(v);
                    }
                    return f32::from_bits(s.pop().unwrap() as u32);
                }
            };
            let mut r4: i64 = 0;
            'b4: {
                s.push((l2 as i64));
                s.push(1056964607i64);
                {
                    let v = {
                        let b = s.pop().unwrap() as u32;
                        let a = s.pop().unwrap() as u32;
                        (if a <= b { 1i64 } else { 0i64 })
                    };
                    s.push(v);
                }
                'b5: {
                    if s.pop().unwrap() != 0 {
                        s.push(1070141402i64);
                        s.push((l2 as i64));
                        s.push(847249409i64);
                        {
                            let v = {
                                let b = s.pop().unwrap() as u32;
                                let a = s.pop().unwrap() as u32;
                                (if a < b { 1i64 } else { 0i64 })
                            };
                            s.push(v);
                        }
                        if s.pop().unwrap() != 0 {
                            r4 = s.pop().unwrap();
                            break 'b4;
                        }
                        s.pop();
                        s.push(866263400i64);
                        s.push(f32::to_bits(l0) as i64);
                        s.push(f32::to_bits(l0) as i64);
                        s.push(f32::to_bits(l0) as i64);
                        {
                            let v = {
                                let b = (f32::from_bits(s.pop().unwrap() as u32));
                                let a = (f32::from_bits(s.pop().unwrap() as u32));
                                f32::to_bits(a * b) as i64
                            };
                            s.push(v);
                        }
                        l1 = f32::from_bits(*s.last().unwrap() as u32);
                        s.push(f32::to_bits(l1) as i64);
                        s.push(f32::to_bits(l1) as i64);
                        s.push(3155022699i64);
                        {
                            let v = {
                                let b = (f32::from_bits(s.pop().unwrap() as u32));
                                let a = (f32::from_bits(s.pop().unwrap() as u32));
                                f32::to_bits(a * b) as i64
                            };
                            s.push(v);
                        }
                        s.push(3173979066i64);
                        {
                            let v = {
                                let b = (f32::from_bits(s.pop().unwrap() as u32));
                                let a = (f32::from_bits(s.pop().unwrap() as u32));
                                f32::to_bits(a + b) as i64
                            };
                            s.push(v);
                        }
                        {
                            let v = {
                                let b = (f32::from_bits(s.pop().unwrap() as u32));
                                let a = (f32::from_bits(s.pop().unwrap() as u32));
                                f32::to_bits(a * b) as i64
                            };
                            s.push(v);
                        }
                        s.push(1042983541i64);
                        {
                            let v = {
                                let b = (f32::from_bits(s.pop().unwrap() as u32));
                                let a = (f32::from_bits(s.pop().unwrap() as u32));
                                f32::to_bits(a + b) as i64
                            };
                            s.push(v);
                        }
                        {
                            let v = {
                                let b = (f32::from_bits(s.pop().unwrap() as u32));
                                let a = (f32::from_bits(s.pop().unwrap() as u32));
                                f32::to_bits(a * b) as i64
                            };
                            s.push(v);
                        }
                        s.push(f32::to_bits(l1) as i64);
                        s.push(3207914926i64);
                        {
                            let v = {
                                let b = (f32::from_bits(s.pop().unwrap() as u32));
                                let a = (f32::from_bits(s.pop().unwrap() as u32));
                                f32::to_bits(a * b) as i64
                            };
                            s.push(v);
                        }
                        s.push(1065353216i64);
                        {
                            let v = {
                                let b = (f32::from_bits(s.pop().unwrap() as u32));
                                let a = (f32::from_bits(s.pop().unwrap() as u32));
                                f32::to_bits(a + b) as i64
                            };
                            s.push(v);
                        }
                        {
                            let v = {
                                let b = (f32::from_bits(s.pop().unwrap() as u32));
                                let a = (f32::from_bits(s.pop().unwrap() as u32));
                                f32::to_bits(a / b) as i64
                            };
                            s.push(v);
                        }
                        {
                            let v = {
                                let b = (f32::from_bits(s.pop().unwrap() as u32));
                                let a = (f32::from_bits(s.pop().unwrap() as u32));
                                f32::to_bits(a * b) as i64
                            };
                            s.push(v);
                        }
                        {
                            let v = {
                                let b = (f32::from_bits(s.pop().unwrap() as u32));
                                let a = (f32::from_bits(s.pop().unwrap() as u32));
                                f32::to_bits(a - b) as i64
                            };
                            s.push(v);
                        }
                        s.push(f32::to_bits(l0) as i64);
                        {
                            let v = {
                                let b = (f32::from_bits(s.pop().unwrap() as u32));
                                let a = (f32::from_bits(s.pop().unwrap() as u32));
                                f32::to_bits(a - b) as i64
                            };
                            s.push(v);
                        }
                        s.push(1070141402i64);
                        {
                            let v = {
                                let b = (f32::from_bits(s.pop().unwrap() as u32));
                                let a = (f32::from_bits(s.pop().unwrap() as u32));
                                f32::to_bits(a + b) as i64
                            };
                            s.push(v);
                        }
                        return f32::from_bits(s.pop().unwrap() as u32);
                    }
                };
                s.push((l3 as i64));
                s.push(0i64);
                {
                    let v = {
                        let b = s.pop().unwrap() as i32;
                        let a = s.pop().unwrap() as i32;
                        (if a < b { 1i64 } else { 0i64 })
                    };
                    s.push(v);
                }
                'b6: {
                    if s.pop().unwrap() != 0 {
                        s.push(1070141402i64);
                        s.push(f32::to_bits(l0) as i64);
                        s.push(1065353216i64);
                        {
                            let v = {
                                let b = (f32::from_bits(s.pop().unwrap() as u32));
                                let a = (f32::from_bits(s.pop().unwrap() as u32));
                                f32::to_bits(a + b) as i64
                            };
                            s.push(v);
                        }
                        s.push(1056964608i64);
                        {
                            let v = {
                                let b = (f32::from_bits(s.pop().unwrap() as u32));
                                let a = (f32::from_bits(s.pop().unwrap() as u32));
                                f32::to_bits(a * b) as i64
                            };
                            s.push(v);
                        }
                        l0 = f32::from_bits(*s.last().unwrap() as u32);
                        {
                            let v = {
                                let a = (f32::from_bits(s.pop().unwrap() as u32));
                                f32::to_bits(a.sqrt()) as i64
                            };
                            s.push(v);
                        }
                        l1 = f32::from_bits(*s.last().unwrap() as u32);
                        s.push(f32::to_bits(l1) as i64);
                        s.push(f32::to_bits(l0) as i64);
                        s.push(f32::to_bits(l0) as i64);
                        s.push(f32::to_bits(l0) as i64);
                        s.push(3155022699i64);
                        {
                            let v = {
                                let b = (f32::from_bits(s.pop().unwrap() as u32));
                                let a = (f32::from_bits(s.pop().unwrap() as u32));
                                f32::to_bits(a * b) as i64
                            };
                            s.push(v);
                        }
                        s.push(3173979066i64);
                        {
                            let v = {
                                let b = (f32::from_bits(s.pop().unwrap() as u32));
                                let a = (f32::from_bits(s.pop().unwrap() as u32));
                                f32::to_bits(a + b) as i64
                            };
                            s.push(v);
                        }
                        {
                            let v = {
                                let b = (f32::from_bits(s.pop().unwrap() as u32));
                                let a = (f32::from_bits(s.pop().unwrap() as u32));
                                f32::to_bits(a * b) as i64
                            };
                            s.push(v);
                        }
                        s.push(1042983541i64);
                        {
                            let v = {
                                let b = (f32::from_bits(s.pop().unwrap() as u32));
                                let a = (f32::from_bits(s.pop().unwrap() as u32));
                                f32::to_bits(a + b) as i64
                            };
                            s.push(v);
                        }
                        {
                            let v = {
                                let b = (f32::from_bits(s.pop().unwrap() as u32));
                                let a = (f32::from_bits(s.pop().unwrap() as u32));
                                f32::to_bits(a * b) as i64
                            };
                            s.push(v);
                        }
                        s.push(f32::to_bits(l0) as i64);
                        s.push(3207914926i64);
                        {
                            let v = {
                                let b = (f32::from_bits(s.pop().unwrap() as u32));
                                let a = (f32::from_bits(s.pop().unwrap() as u32));
                                f32::to_bits(a * b) as i64
                            };
                            s.push(v);
                        }
                        s.push(1065353216i64);
                        {
                            let v = {
                                let b = (f32::from_bits(s.pop().unwrap() as u32));
                                let a = (f32::from_bits(s.pop().unwrap() as u32));
                                f32::to_bits(a + b) as i64
                            };
                            s.push(v);
                        }
                        {
                            let v = {
                                let b = (f32::from_bits(s.pop().unwrap() as u32));
                                let a = (f32::from_bits(s.pop().unwrap() as u32));
                                f32::to_bits(a / b) as i64
                            };
                            s.push(v);
                        }
                        {
                            let v = {
                                let b = (f32::from_bits(s.pop().unwrap() as u32));
                                let a = (f32::from_bits(s.pop().unwrap() as u32));
                                f32::to_bits(a * b) as i64
                            };
                            s.push(v);
                        }
                        s.push(3013747048i64);
                        {
                            let v = {
                                let b = (f32::from_bits(s.pop().unwrap() as u32));
                                let a = (f32::from_bits(s.pop().unwrap() as u32));
                                f32::to_bits(a + b) as i64
                            };
                            s.push(v);
                        }
                        {
                            let v = {
                                let b = (f32::from_bits(s.pop().unwrap() as u32));
                                let a = (f32::from_bits(s.pop().unwrap() as u32));
                                f32::to_bits(a + b) as i64
                            };
                            s.push(v);
                        }
                        {
                            let v = {
                                let b = (f32::from_bits(s.pop().unwrap() as u32));
                                let a = (f32::from_bits(s.pop().unwrap() as u32));
                                f32::to_bits(a - b) as i64
                            };
                            s.push(v);
                        }
                        l0 = f32::from_bits(*s.last().unwrap() as u32);
                        s.push(f32::to_bits(l0) as i64);
                        {
                            let v = {
                                let b = (f32::from_bits(s.pop().unwrap() as u32));
                                let a = (f32::from_bits(s.pop().unwrap() as u32));
                                f32::to_bits(a + b) as i64
                            };
                            s.push(v);
                        }
                        return f32::from_bits(s.pop().unwrap() as u32);
                    }
                };
                s.push(1065353216i64);
                s.push(f32::to_bits(l0) as i64);
                {
                    let v = {
                        let b = (f32::from_bits(s.pop().unwrap() as u32));
                        let a = (f32::from_bits(s.pop().unwrap() as u32));
                        f32::to_bits(a - b) as i64
                    };
                    s.push(v);
                }
                s.push(1056964608i64);
                {
                    let v = {
                        let b = (f32::from_bits(s.pop().unwrap() as u32));
                        let a = (f32::from_bits(s.pop().unwrap() as u32));
                        f32::to_bits(a * b) as i64
                    };
                    s.push(v);
                }
                l0 = f32::from_bits(*s.last().unwrap() as u32);
                {
                    let v = {
                        let a = (f32::from_bits(s.pop().unwrap() as u32));
                        f32::to_bits(a.sqrt()) as i64
                    };
                    s.push(v);
                }
                l1 = f32::from_bits(*s.last().unwrap() as u32);
                s.push(f32::to_bits(l0) as i64);
                s.push(f32::to_bits(l0) as i64);
                s.push(f32::to_bits(l0) as i64);
                s.push(3155022699i64);
                {
                    let v = {
                        let b = (f32::from_bits(s.pop().unwrap() as u32));
                        let a = (f32::from_bits(s.pop().unwrap() as u32));
                        f32::to_bits(a * b) as i64
                    };
                    s.push(v);
                }
                s.push(3173979066i64);
                {
                    let v = {
                        let b = (f32::from_bits(s.pop().unwrap() as u32));
                        let a = (f32::from_bits(s.pop().unwrap() as u32));
                        f32::to_bits(a + b) as i64
                    };
                    s.push(v);
                }
                {
                    let v = {
                        let b = (f32::from_bits(s.pop().unwrap() as u32));
                        let a = (f32::from_bits(s.pop().unwrap() as u32));
                        f32::to_bits(a * b) as i64
                    };
                    s.push(v);
                }
                s.push(1042983541i64);
                {
                    let v = {
                        let b = (f32::from_bits(s.pop().unwrap() as u32));
                        let a = (f32::from_bits(s.pop().unwrap() as u32));
                        f32::to_bits(a + b) as i64
                    };
                    s.push(v);
                }
                {
                    let v = {
                        let b = (f32::from_bits(s.pop().unwrap() as u32));
                        let a = (f32::from_bits(s.pop().unwrap() as u32));
                        f32::to_bits(a * b) as i64
                    };
                    s.push(v);
                }
                s.push(f32::to_bits(l0) as i64);
                s.push(3207914926i64);
                {
                    let v = {
                        let b = (f32::from_bits(s.pop().unwrap() as u32));
                        let a = (f32::from_bits(s.pop().unwrap() as u32));
                        f32::to_bits(a * b) as i64
                    };
                    s.push(v);
                }
                s.push(1065353216i64);
                {
                    let v = {
                        let b = (f32::from_bits(s.pop().unwrap() as u32));
                        let a = (f32::from_bits(s.pop().unwrap() as u32));
                        f32::to_bits(a + b) as i64
                    };
                    s.push(v);
                }
                {
                    let v = {
                        let b = (f32::from_bits(s.pop().unwrap() as u32));
                        let a = (f32::from_bits(s.pop().unwrap() as u32));
                        f32::to_bits(a / b) as i64
                    };
                    s.push(v);
                }
                {
                    let v = {
                        let b = (f32::from_bits(s.pop().unwrap() as u32));
                        let a = (f32::from_bits(s.pop().unwrap() as u32));
                        f32::to_bits(a * b) as i64
                    };
                    s.push(v);
                }
                s.push(f32::to_bits(l0) as i64);
                s.push(f32::to_bits(l1) as i64);
                {
                    let v = ((s.pop().unwrap() as u32) as i32) as i64;
                    s.push(v);
                }
                s.push(-4096i64);
                {
                    let v = {
                        let b = s.pop().unwrap() as i32;
                        let a = s.pop().unwrap() as i32;
                        (a & b) as i64
                    };
                    s.push(v);
                }
                {
                    let v = ((s.pop().unwrap() as u32) as i32) as i64;
                    s.push(v);
                }
                l0 = f32::from_bits(*s.last().unwrap() as u32);
                s.push(f32::to_bits(l0) as i64);
                {
                    let v = {
                        let b = (f32::from_bits(s.pop().unwrap() as u32));
                        let a = (f32::from_bits(s.pop().unwrap() as u32));
                        f32::to_bits(a * b) as i64
                    };
                    s.push(v);
                }
                {
                    let v = {
                        let b = (f32::from_bits(s.pop().unwrap() as u32));
                        let a = (f32::from_bits(s.pop().unwrap() as u32));
                        f32::to_bits(a - b) as i64
                    };
                    s.push(v);
                }
                s.push(f32::to_bits(l1) as i64);
                s.push(f32::to_bits(l0) as i64);
                {
                    let v = {
                        let b = (f32::from_bits(s.pop().unwrap() as u32));
                        let a = (f32::from_bits(s.pop().unwrap() as u32));
                        f32::to_bits(a + b) as i64
                    };
                    s.push(v);
                }
                {
                    let v = {
                        let b = (f32::from_bits(s.pop().unwrap() as u32));
                        let a = (f32::from_bits(s.pop().unwrap() as u32));
                        f32::to_bits(a / b) as i64
                    };
                    s.push(v);
                }
                {
                    let v = {
                        let b = (f32::from_bits(s.pop().unwrap() as u32));
                        let a = (f32::from_bits(s.pop().unwrap() as u32));
                        f32::to_bits(a + b) as i64
                    };
                    s.push(v);
                }
                s.push(f32::to_bits(l0) as i64);
                {
                    let v = {
                        let b = (f32::from_bits(s.pop().unwrap() as u32));
                        let a = (f32::from_bits(s.pop().unwrap() as u32));
                        f32::to_bits(a + b) as i64
                    };
                    s.push(v);
                }
                l0 = f32::from_bits(*s.last().unwrap() as u32);
                s.push(f32::to_bits(l0) as i64);
                {
                    let v = {
                        let b = (f32::from_bits(s.pop().unwrap() as u32));
                        let a = (f32::from_bits(s.pop().unwrap() as u32));
                        f32::to_bits(a + b) as i64
                    };
                    s.push(v);
                }
                r4 = s.pop().unwrap();
            };
            s.push(r4);
            break '__fn (s.pop().unwrap());
        };
        f32::from_bits(__r as u32)
    }
    pub fn wat_1005(mut l0: f32) -> f32 {
        std::panic::catch_unwind(|| __wat_1005(l0)).unwrap_or_default()
    }
    // ---- WAT 1025 ----
    pub fn __wat_1025(mut l0: i32) -> i32 {
        let mut s: Vec<i64> = Vec::new();
        let mut l1: i32 = 0;
        let __r: i64 = '__fn: {
            s.push(1i64);
            l1 = s.pop().unwrap() as i32;
            'b2: {
                'b3: {
                    s.push((l0 as i64));
                    s.push(2573i64);
                    {
                        let v = {
                            let b = s.pop().unwrap() as i32;
                            let a = s.pop().unwrap() as i32;
                            (if a <= b { 1i64 } else { 0i64 })
                        };
                        s.push(v);
                    }
                    'b4: {
                        if s.pop().unwrap() != 0 {
                            'b5: {
                                s.push((l0 as i64));
                                s.push(1740i64);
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
                                    break 'b3;
                                }
                                if sel == 17 {
                                    break 'b3;
                                }
                                if sel == 18 {
                                    break 'b2;
                                }
                                break 'b5;
                                break 'b5;
                            };
                            s.push((l0 as i64));
                            s.push(1496i64);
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
                    s.push(2574i64);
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
                    break 'b3;
                };
                s.push(0i64);
                l1 = s.pop().unwrap() as i32;
                break 'b2;
            };
            s.push((l1 as i64));
            break '__fn (s.pop().unwrap());
        };
        __r as i32
    }
    pub fn wat_1025(mut l0: i32) -> i32 {
        std::panic::catch_unwind(|| __wat_1025(l0)).unwrap_or_default()
    }
    // ---- WAT 1338 ----
    pub fn __wat_1338(mut l0: f64, mut l1: f64, mut l2: i32) -> f64 {
        let mut s: Vec<i64> = Vec::new();
        let mut l3: f64 = 0f64;
        let mut l4: f64 = 0f64;
        let mut l5: f64 = 0f64;
        let __r: i64 = '__fn: {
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
            l3 = f64::from_bits(*s.last().unwrap() as u64);
            s.push(f64::to_bits(l3) as i64);
            s.push(f64::to_bits(l3) as i64);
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
                    f64::to_bits(a * b) as i64
                };
                s.push(v);
            }
            s.push(f64::to_bits(l3) as i64);
            s.push(4460209850635244924i64);
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a * b) as i64
                };
                s.push(v);
            }
            s.push(-4730215680275931925i64);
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
            s.push(f64::to_bits(l3) as i64);
            s.push(f64::to_bits(l3) as i64);
            s.push(4523617212983017085i64);
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a * b) as i64
                };
                s.push(v);
            }
            s.push(-4671919876304969259i64);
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
            s.push(4575957461383575718i64);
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
            l5 = f64::from_bits(s.pop().unwrap() as u64);
            s.push(f64::to_bits(l0) as i64);
            s.push(f64::to_bits(l3) as i64);
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a * b) as i64
                };
                s.push(v);
            }
            l4 = f64::from_bits(s.pop().unwrap() as u64);
            s.push((l2 as i64));
            {
                let v = (if s.pop().unwrap() == 0 { 1i64 } else { 0i64 });
                s.push(v);
            }
            'b2: {
                if s.pop().unwrap() != 0 {
                    s.push(f64::to_bits(l4) as i64);
                    s.push(f64::to_bits(l3) as i64);
                    s.push(f64::to_bits(l5) as i64);
                    {
                        let v = {
                            let b = (f64::from_bits(s.pop().unwrap() as u64));
                            let a = (f64::from_bits(s.pop().unwrap() as u64));
                            f64::to_bits(a * b) as i64
                        };
                        s.push(v);
                    }
                    s.push(-4628199217061079735i64);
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
                    s.push(f64::to_bits(l0) as i64);
                    {
                        let v = {
                            let b = (f64::from_bits(s.pop().unwrap() as u64));
                            let a = (f64::from_bits(s.pop().unwrap() as u64));
                            f64::to_bits(a + b) as i64
                        };
                        s.push(v);
                    }
                    return f64::from_bits(s.pop().unwrap() as u64);
                }
            };
            s.push(f64::to_bits(l0) as i64);
            s.push(f64::to_bits(l3) as i64);
            s.push(f64::to_bits(l1) as i64);
            s.push(4602678819172646912i64);
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a * b) as i64
                };
                s.push(v);
            }
            s.push(f64::to_bits(l4) as i64);
            s.push(f64::to_bits(l5) as i64);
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
            s.push(f64::to_bits(l1) as i64);
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a - b) as i64
                };
                s.push(v);
            }
            s.push(f64::to_bits(l4) as i64);
            s.push(4595172819793696073i64);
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
                    f64::to_bits(a - b) as i64
                };
                s.push(v);
            }
            break '__fn (s.pop().unwrap());
        };
        f64::from_bits(__r as u64)
    }
    pub fn wat_1338(mut l0: f64, mut l1: f64, mut l2: i32) -> f64 {
        std::panic::catch_unwind(|| __wat_1338(l0, l1, l2)).unwrap_or_default()
    }
    // ---- WAT 1340 ----
    pub fn __wat_1340(mut l0: f64, mut l1: f64) -> f64 {
        let mut s: Vec<i64> = Vec::new();
        let mut l2: f64 = 0f64;
        let mut l3: f64 = 0f64;
        let mut l4: f64 = 0f64;
        let __r: i64 = '__fn: {
            s.push(4607182418800017408i64);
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
            l2 = f64::from_bits(*s.last().unwrap() as u64);
            s.push(4602678819172646912i64);
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a * b) as i64
                };
                s.push(v);
            }
            l3 = f64::from_bits(*s.last().unwrap() as u64);
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a - b) as i64
                };
                s.push(v);
            }
            l4 = f64::from_bits(*s.last().unwrap() as u64);
            s.push(4607182418800017408i64);
            s.push(f64::to_bits(l4) as i64);
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a - b) as i64
                };
                s.push(v);
            }
            s.push(f64::to_bits(l3) as i64);
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a - b) as i64
                };
                s.push(v);
            }
            s.push(f64::to_bits(l2) as i64);
            s.push(f64::to_bits(l2) as i64);
            s.push(f64::to_bits(l2) as i64);
            s.push(f64::to_bits(l2) as i64);
            s.push(4537941361668330896i64);
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a * b) as i64
                };
                s.push(v);
            }
            s.push(-4659324094485802633i64);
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
            s.push(4586165620538955084i64);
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
            s.push(f64::to_bits(l2) as i64);
            s.push(f64::to_bits(l2) as i64);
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
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a * b) as i64
                };
                s.push(v);
            }
            s.push(f64::to_bits(l2) as i64);
            s.push(f64::to_bits(l2) as i64);
            s.push(-4780295122622859052i64);
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a * b) as i64
                };
                s.push(v);
            }
            s.push(4477121870137962948i64);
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
            s.push(-4714566979978243411i64);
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
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a + b) as i64
                };
                s.push(v);
            }
            break '__fn (s.pop().unwrap());
        };
        f64::from_bits(__r as u64)
    }
    pub fn wat_1340(mut l0: f64, mut l1: f64) -> f64 {
        std::panic::catch_unwind(|| __wat_1340(l0, l1)).unwrap_or_default()
    }
    // ---- WAT 1364 ----
    pub fn __wat_1364(mut l0: f64) -> f64 {
        let mut s: Vec<i64> = Vec::new();
        let __r: i64 = '__fn: {
            s.push(f64::to_bits(l0) as i64);
            s.push(f64::to_bits(l0) as i64);
            s.push(f64::to_bits(l0) as i64);
            s.push(f64::to_bits(l0) as i64);
            s.push(f64::to_bits(l0) as i64);
            s.push(f64::to_bits(l0) as i64);
            s.push(4540259411154564873i64);
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a * b) as i64
                };
                s.push(v);
            }
            s.push(4560439845004096136i64);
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
            s.push(-4637438604930937029i64);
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
            s.push(4596417465768494165i64);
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
            s.push(-4623835544539140227i64);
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
            s.push(4595172819793696085i64);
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
            s.push(f64::to_bits(l0) as i64);
            s.push(f64::to_bits(l0) as i64);
            s.push(f64::to_bits(l0) as i64);
            s.push(f64::to_bits(l0) as i64);
            s.push(4590215604441354882i64);
            {
                let v = {
                    let b = (f64::from_bits(s.pop().unwrap() as u64));
                    let a = (f64::from_bits(s.pop().unwrap() as u64));
                    f64::to_bits(a * b) as i64
                };
                s.push(v);
            }
            s.push(-4618997306433404583i64);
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
            s.push(4611733184086379208i64);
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
            s.push(-4610777653840302773i64);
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
                    f64::to_bits(a / b) as i64
                };
                s.push(v);
            }
            break '__fn (s.pop().unwrap());
        };
        f64::from_bits(__r as u64)
    }
    pub fn wat_1364(mut l0: f64) -> f64 {
        std::panic::catch_unwind(|| __wat_1364(l0)).unwrap_or_default()
    }
    // ---- WAT 1371 ----
    pub fn __wat_1371(mut l0: i32) -> i32 {
        let mut s: Vec<i64> = Vec::new();
        let mut l1: i32 = 0;
        let __r: i64 = '__fn: {
            s.push(1i64);
            l1 = s.pop().unwrap() as i32;
            'b2: {
                'b3: {
                    s.push((l0 as i64));
                    s.push(8495i64);
                    {
                        let v = {
                            let b = s.pop().unwrap() as i32;
                            let a = s.pop().unwrap() as i32;
                            (if a <= b { 1i64 } else { 0i64 })
                        };
                        s.push(v);
                    }
                    'b4: {
                        if s.pop().unwrap() != 0 {
                            s.push((l0 as i64));
                            s.push(7102i64);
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
                            s.push(7216i64);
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
                    s.push(8496i64);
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
                    s.push(11814i64);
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
                s.push(0i64);
                l1 = s.pop().unwrap() as i32;
                break 'b2;
            };
            s.push((l1 as i64));
            break '__fn (s.pop().unwrap());
        };
        __r as i32
    }
    pub fn wat_1371(mut l0: i32) -> i32 {
        std::panic::catch_unwind(|| __wat_1371(l0)).unwrap_or_default()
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

    #[test]
    fn wat_424_matches_reference_bits() {
        let cases: [(u32, u32, u32, u32); 7] = [
            (0x0000_0000, 0x0000_0000, 0x0000_0000, 0x0000_0000),
            (0x0000_0001, 0xffff_ffff, 0x7f80_0000, 0xffff_ffff),
            (0x0000_0001, 0xffff_ffff, 0x3f80_0000, 0x0000_0001),
            (0x1234_5678, 0xffff_ffff, 0x3f00_0000, 0x1234_563c),
            (0x1234_5678, 0x9abc_def0, 0x4000_0000, 0x0000_35d2),
            (0xffff_ffff, 0x0000_0000, 0x3f80_0000, 0x0000_0000),
            (0x7fff_ffff, 0x8000_0000, 0xbf80_0000, 0x0000_0000),
        ];
        for (c, o, f, want) in cases {
            let got = wat_424(c as i32, o as i32, f32::from_bits(f)) as u32;
            assert_eq!(got, want, "424({c:08x},{o:08x},{f:08x})");
        }
    }

    #[test]
    fn wat_820_matches_reference_bits() {
        let cases: [(u64, u32); 7] = [
            (0x0000_0000_0000_0000, 0x0000_0000),
            (0x3ff0_0000_0000_0000, 0x3f57_6aa5),
            (0x4000_0000_0000_0000, 0x3f68_c9e4),
            (0xc000_0000_0000_0000, 0xbf68_c9e4),
            (0x3fe0_0000_0000_0000, 0x3ef5_7744),
            (0xbff0_0000_0000_0000, 0xbf57_6aa5),
            (0x7ff0_0000_0000_0000, 0x7f80_0000),
        ];
        for (x, want) in cases {
            let got = wat_820(f64::from_bits(x)).to_bits();
            assert_eq!(got, want, "820({x:016x})");
        }
    }

    #[test]
    fn wat_822_matches_reference_bits() {
        let cases: [(u64, u32); 7] = [
            (0x0000_0000_0000_0000, 0x3f80_0000),
            (0x3ff0_0000_0000_0000, 0x3f0a_5141),
            (0x4000_0000_0000_0000, 0xbed4_f969),
            (0xc000_0000_0000_0000, 0xbed4_f969),
            (0x3fe0_0000_0000_0000, 0x3f60_a940),
            (0xbff0_0000_0000_0000, 0x3f0a_5141),
            (0x7ff0_0000_0000_0000, 0xffc0_0000),
        ];
        for (x, want) in cases {
            let got = wat_822(f64::from_bits(x)).to_bits();
            assert_eq!(got, want, "822({x:016x})");
        }
    }

    #[test]
    fn wat_857_matches_reference_bits() {
        let cases: [(u64, i32, u64); 5] = [
            (0x0000_0000_0000_0000, 0, 0x0000_0000_0000_0000),
            (0x3ff0_0000_0000_0000, 0, 0x3ff0_0000_0000_0000),
            (0x4000_0000_0000_0000, 1, 0x4010_0000_0000_0000),
            (0x3fe0_0000_0000_0000, 2, 0x4000_0000_0000_0000),
            (0xbff0_0000_0000_0000, 3, 0xc020_0000_0000_0000),
        ];
        for (x, k, want) in cases {
            let got = wat_857(f64::from_bits(x), k).to_bits();
            assert_eq!(got, want, "857({x:016x},{k})");
        }
    }

    #[test]
    fn wat_880_matches_reference_bits() {
        for id in [242, 1796, 2408, 2950, 4428, 4802, 5260, 5814, 5980, 7188, 9640, 10410, 11550, 11586, 11902, 12654] {
            assert_eq!(wat_880(id), 1, "880({id})");
        }
        for id in [241, 5979, 12655, 0, -1, i32::MAX] {
            assert_eq!(wat_880(id), 0, "880({id})");
        }
    }

    #[test]
    fn wat_895_matches_reference_bits() {
        let cases: [(u32, u32, u32, u32); 4] = [
            (0x0000_0000, 0x0000_0000, 0x0000_0000, 0x0000_0000),
            (0x0000_0001, 0x0000_0002, 0x3f80_0000, 0x0000_0002),
            (0xffff_ffff, 0xffff_ffff, 0x3f80_0000, 0xffff_ffff),
            (0x1234_5678, 0x8765_4321, 0x3f00_0000, 0x4c4c_4c4c),
        ];
        for (a, b, f, want) in cases {
            let got = wat_895(a as i32, b as i32, f32::from_bits(f)) as u32;
            assert_eq!(got, want, "895({a:08x},{b:08x},{f:08x})");
        }
    }

    #[test]
    fn wat_1005_matches_reference_bits() {
        let cases: [(u32, u32); 7] = [
            (0x0000_0000, 0x3fc9_0fda),
            (0x3f80_0000, 0x0000_0000),
            (0x4000_0000, 0xffc0_0000),
            (0xc000_0000, 0xffc0_0000),
            (0x7f80_0000, 0xffc0_0000),
            (0x0000_0001, 0x3fc9_0fda),
            (0xbf80_0000, 0x4049_0fda),
        ];
        for (x, want) in cases {
            let got = wat_1005(f32::from_bits(x)).to_bits();
            assert_eq!(got, want, "1005({x:08x})");
        }
    }

    #[test]
    fn wat_1025_matches_reference_bits() {
        for id in [1740, 1758, 1496, 2574, 3230] {
            assert_eq!(wat_1025(id), 1, "1025({id})");
        }
        for id in [2573, 1739, 2575, 0, -1] {
            assert_eq!(wat_1025(id), 0, "1025({id})");
        }
    }

    #[test]
    fn wat_1338_matches_reference_bits() {
        let cases: [(u64, u64, i32, u64); 3] = [
            (0x0000_0000_0000_0000, 0x0000_0000_0000_0000, 0, 0x0000_0000_0000_0000),
            (0x3ff0_0000_0000_0000, 0x4000_0000_0000_0000, 1, 0x3ffd_76aa_4784_872e),
            (0x3fe0_0000_0000_0000, 0x3ff0_0000_0000_0000, 2, 0x3ff5_abba_1d12_c17c),
        ];
        for (x, y, k, want) in cases {
            let got = wat_1338(f64::from_bits(x), f64::from_bits(y), k).to_bits();
            assert_eq!(got, want, "1338({x:016x},{y:016x},{k})");
        }
    }

    #[test]
    fn wat_1340_matches_reference_bits() {
        let cases: [(u64, u64, u64); 3] = [
            (0x0000_0000_0000_0000, 0x0000_0000_0000_0000, 0x3ff0_0000_0000_0000),
            (0x3ff0_0000_0000_0000, 0x4000_0000_0000_0000, 0xbff7_5aeb_f825_7cc3),
            (0x3fe0_0000_0000_0000, 0x3ff0_0000_0000_0000, 0x3fd8_2a50_0cb6_fa9f),
        ];
        for (x, y, want) in cases {
            let got = wat_1340(f64::from_bits(x), f64::from_bits(y)).to_bits();
            assert_eq!(got, want, "1340({x:016x},{y:016x})");
        }
    }

    #[test]
    fn wat_1364_matches_reference_bits() {
        let cases: [(u64, u64); 5] = [
            (0x0000_0000_0000_0000, 0x0000_0000_0000_0000),
            (0x3ff0_0000_0000_0000, 0x3fdf_4e6a_3d37_ca5a),
            (0x4000_0000_0000_0000, 0x4020_784b_b376_1b20),
            (0xbff0_0000_0000_0000, 0xbfbe_5e4c_6891_a7dd),
            (0x3fe0_0000_0000_0000, 0x3fbc_5831_ac9a_ccb2),
        ];
        for (x, want) in cases {
            let got = wat_1364(f64::from_bits(x)).to_bits();
            assert_eq!(got, want, "1364({x:016x})");
        }
    }

    #[test]
    fn wat_1371_matches_reference_bits() {
        for id in [7102, 7216, 8496, 11814] {
            assert_eq!(wat_1371(id), 1, "1371({id})");
        }
        for id in [7101, 8495, 11815, 0, -1] {
            assert_eq!(wat_1371(id), 0, "1371({id})");
        }
    }
}
