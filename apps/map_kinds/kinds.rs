#![allow(unused_mut, unused_variables, unused_imports, unused_parens, unused_braces, unused_assignments, dead_code, non_snake_case, non_camel_case_types, unreachable_code, while_true)]
use std::cell::RefCell;
use std::rc::Rc;
fn zero_from_0(mut x: &Rc<Vec<std::cell::Cell<u32>>>, mut v1: i32) -> () {
    loop {
        let v2: i32 = (x.len() as i32);
        let v3: bool = v1 < v2;
        if v3 {
            x[v1 as usize].set(0u32);
            let mut i: i32 = v1.wrapping_add(1i32);
            v1 = i;
            continue;
        }
        return ();
    }
}
fn fill_1(mut v0: &Rc<Vec<std::cell::Cell<i32>>>, mut v1: i32) -> () {
    loop {
        let v2: bool = v1 < 65536i32;
        if v2 {
            v0[v1 as usize].set(0i32);
            let mut i: i32 = v1.wrapping_add(1i32);
            v1 = i;
            continue;
        }
        return ();
    }
}
fn varint_from_4(mut b: &Rc<RefCell<Vec<u8>>>, mut v1: i32, mut v2: u64, mut v3: i32) -> (u64, i32) {
    let b_ref = b.borrow();
    loop {
        let mut c: u8 = b_ref[v1 as usize];
        let v5: u8 = c & 127u8;
        let v6: u64 = (v5 as u64);
        let v7: u64 = v6.wrapping_shl((v3) as u32);
        let mut value: u64 = v2 | v7;
        let v9: bool = c < 128u8;
        if v9 {
            let v10: i32 = v1.wrapping_add(1i32);
            return (value, v10);
        } else {
            let mut i: i32 = v1.wrapping_add(1i32);
            let mut shift: i32 = v3.wrapping_add(7i32);
            (v1, v2, v3) = (i, value, shift);
            continue;
        }
    }
}
fn varint_3(mut b: &Rc<RefCell<Vec<u8>>>, mut i: i32) -> (u64, i32) {
    let mut value: u64 = 0u64;
    let mut shift: i32 = 0i32;
    varint_from_4(b, i, value, shift)
}
fn next_5(mut b: &Rc<RefCell<Vec<u8>>>, mut v1: i32, mut start: i32, mut v3: i32, mut v4: i32, mut v5: i32) -> (i32, i32, i32) {
    loop {
        let v6: bool = start >= v1;
        if v6 {
            return (v3, v4, v5);
        } else {
            let (mut v7, mut f_v8): (u64, i32) = varint_3(b, start);
            let v9: u64 = v7.wrapping_shr((3i32) as u32);
            let f_v10: i32 = (v9 as i32);
            let f_v11: u64 = v7 & 7u64;
            let v12: bool = f_v11 == 0u64;
            let (mut i, mut s_v41, mut s_v42, mut s_v43): (i32, i32, i32, i32) = if v12 {
                let (mut v13, mut v14): (u64, i32) = varint_3(b, f_v8);
                let v15: bool = f_v10 == 1i32;
                let (mut v17, mut v18, mut v19): (i32, i32, i32) = if v15 {
                    let v16: i32 = (v13 as i32);
                    (v16, v4, v5)
                } else {
                    (v3, v4, v5)
                };
                (v14, v17, v18, v19)
            } else {
                let v20: bool = f_v11 == 2u64;
                if v20 {
                    let (mut v21, mut v22): (u64, i32) = varint_3(b, f_v8);
                    let v23: i32 = (v21 as i32);
                    let v24: i32 = v22.wrapping_add(v23);
                    let v25: bool = f_v10 == 3i32;
                    let (mut v26, mut v27, mut v28): (i32, i32, i32) = if v25 {
                        (v3, v22, v24)
                    } else {
                        (v3, v4, v5)
                    };
                    (v24, v26, v27, v28)
                } else {
                    let v29: bool = f_v11 == 5u64;
                    let v35: i32 = if v29 {
                        let v30: i32 = f_v8.wrapping_add(4i32);
                        v30
                    } else {
                        let v31: bool = f_v11 == 1u64;
                        if v31 {
                            let v32: i32 = f_v8.wrapping_add(8i32);
                            v32
                        } else {
                            std::panic::panic_any::<std::string::String>(format!("{}", { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("map: appearances.dat has an unknown protobuf wire type"); } LIT.with(|lit| lit.clone()) }))
                        }
                    };
                    (v35, v3, v4, v5)
                }
            };
            (start, v3, v4, v5) = (i, s_v41, s_v42, s_v43);
            continue;
        }
    }
}
fn next_7(mut b: &Rc<RefCell<Vec<u8>>>, mut v1: i32, mut v2: &Rc<Vec<std::cell::Cell<i32>>>, mut v3: i32, mut start: i32) -> () {
    loop {
        let v5: bool = start >= v1;
        if v5 {
            return ();
        } else {
            let (mut v6, mut f_v7): (u64, i32) = varint_3(b, start);
            let v8: u64 = v6.wrapping_shr((3i32) as u32);
            let f_v9: i32 = (v8 as i32);
            let f_v10: u64 = v6 & 7u64;
            let v11: bool = f_v10 == 0u64;
            let mut i: i32 = if v11 {
                let (mut v12, mut v13): (u64, i32) = varint_3(b, f_v7);
                let v14: bool = f_v9 == 1i32;
                if v14 {
                    let v15: i32 = (v12 as i32);
                    v2[v3 as usize].set(v15);
                    ()
                };
                v13
            } else {
                let v16: bool = f_v10 == 2u64;
                if v16 {
                    let (mut v17, mut v18): (u64, i32) = varint_3(b, f_v7);
                    let v19: i32 = (v17 as i32);
                    let v20: i32 = v18.wrapping_add(v19);
                    v20
                } else {
                    let v21: bool = f_v10 == 5u64;
                    let v27: i32 = if v21 {
                        let v22: i32 = f_v7.wrapping_add(4i32);
                        v22
                    } else {
                        let v23: bool = f_v10 == 1u64;
                        if v23 {
                            let v24: i32 = f_v7.wrapping_add(8i32);
                            v24
                        } else {
                            std::panic::panic_any::<std::string::String>(format!("{}", { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("map: appearances.dat has an unknown protobuf wire type"); } LIT.with(|lit| lit.clone()) }))
                        }
                    };
                    v27
                }
            };
            start = i;
            continue;
        }
        return ();
    }
}
fn next_6(mut b: &Rc<RefCell<Vec<u8>>>, mut v1: i32, mut v2: &Rc<Vec<std::cell::Cell<u32>>>, mut v3: &Rc<Vec<std::cell::Cell<u32>>>, mut v4: &Rc<Vec<std::cell::Cell<u32>>>, mut v5: &Rc<Vec<std::cell::Cell<i32>>>, mut v6: &Rc<Vec<std::cell::Cell<u32>>>, mut v7: i32, mut v8: &Rc<RefCell<Vec<u8>>>, mut v9: &Rc<Vec<std::cell::Cell<u32>>>, mut v10: &Rc<Vec<std::cell::Cell<u32>>>, mut v11: &Rc<Vec<std::cell::Cell<u32>>>, mut v12: &Rc<Vec<std::cell::Cell<i32>>>, mut v13: &Rc<Vec<std::cell::Cell<u32>>>, mut v14: i32, mut start: i32) -> () {
    loop {
        let v16: bool = start >= v1;
        if v16 {
            return ();
        } else {
            let (mut v17, mut f_v18): (u64, i32) = varint_3(b, start);
            let v19: u64 = v17.wrapping_shr((3i32) as u32);
            let f_v20: i32 = (v19 as i32);
            let f_v21: u64 = v17 & 7u64;
            let v22: bool = f_v21 == 0u64;
            let i_v69: i32 = if v22 {
                let (mut v23, mut v24): (u64, i32) = varint_3(b, f_v18);
                let v25: bool = f_v20 == 27i32;
                if v25 {
                    let w_v26: i32 = v7.wrapping_shr((5i32) as u32);
                    let v27: u32 = v6[w_v26 as usize].get();
                    let v28: i32 = v7 & 31i32;
                    let v29: u32 = 1u32.wrapping_shl((v28) as u32);
                    let v30: u32 = v27 | v29;
                    v6[w_v26 as usize].set(v30);
                    ()
                };
                let v31: bool = v23 != 0u64;
                if v31 {
                    let v32: bool = f_v20 == 13i32;
                    if v32 {
                        let w_v33: i32 = v7.wrapping_shr((5i32) as u32);
                        let v34: u32 = v2[w_v33 as usize].get();
                        let v35: i32 = v7 & 31i32;
                        let v36: u32 = 1u32.wrapping_shl((v35) as u32);
                        let v37: u32 = v34 | v36;
                        v2[w_v33 as usize].set(v37);
                        ()
                    };
                    let v38: bool = f_v20 == 15i32;
                    if v38 {
                        let w_v39: i32 = v7.wrapping_shr((5i32) as u32);
                        let v40: u32 = v3[w_v39 as usize].get();
                        let v41: i32 = v7 & 31i32;
                        let v42: u32 = 1u32.wrapping_shl((v41) as u32);
                        let v43: u32 = v40 | v42;
                        v3[w_v39 as usize].set(v43);
                        ()
                    }
                };
                v24
            } else {
                let v44: bool = f_v21 == 2u64;
                if v44 {
                    let (mut v45, mut i_v46): (u64, i32) = varint_3(b, f_v18);
                    let v47: i32 = (v45 as i32);
                    let v48: i32 = i_v46.wrapping_add(v47);
                    let v49: bool = f_v20 == 27i32;
                    if v49 {
                        let w_v50: i32 = v14.wrapping_shr((5i32) as u32);
                        let v51: u32 = v13[w_v50 as usize].get();
                        let v52: i32 = v14 & 31i32;
                        let v53: u32 = 1u32.wrapping_shl((v52) as u32);
                        let v54: u32 = v51 | v53;
                        v13[w_v50 as usize].set(v54);
                        ()
                    };
                    let v55: bool = f_v20 == 1i32;
                    if v55 {
                        let w_v56: i32 = v14.wrapping_shr((5i32) as u32);
                        let v57: u32 = v11[w_v56 as usize].get();
                        let v58: i32 = v14 & 31i32;
                        let v59: u32 = 1u32.wrapping_shl((v58) as u32);
                        let v60: u32 = v57 | v59;
                        v11[w_v56 as usize].set(v60);
                        next_7(v8, v48, v12, v14, i_v46)
                    };
                    v48
                } else {
                    let v61: bool = f_v21 == 5u64;
                    let v67: i32 = if v61 {
                        let v62: i32 = f_v18.wrapping_add(4i32);
                        v62
                    } else {
                        let v63: bool = f_v21 == 1u64;
                        if v63 {
                            let v64: i32 = f_v18.wrapping_add(8i32);
                            v64
                        } else {
                            std::panic::panic_any::<std::string::String>(format!("{}", { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("map: appearances.dat has an unknown protobuf wire type"); } LIT.with(|lit| lit.clone()) }))
                        }
                    };
                    v67
                }
            };
            start = i_v69;
            continue;
        }
        return ();
    }
}
fn next_2(mut b: &Rc<RefCell<Vec<u8>>>, mut v1: i32, mut v2: &Rc<RefCell<Vec<u8>>>, mut v3: &Rc<Vec<std::cell::Cell<u32>>>, mut v4: &Rc<Vec<std::cell::Cell<u32>>>, mut v5: &Rc<Vec<std::cell::Cell<u32>>>, mut v6: &Rc<Vec<std::cell::Cell<i32>>>, mut v7: &Rc<Vec<std::cell::Cell<u32>>>, mut start: i32) -> () {
    loop {
        let v9: bool = start >= v1;
        if v9 {
            return ();
        } else {
            let (mut v10, mut f_v11): (u64, i32) = varint_3(b, start);
            let v12: u64 = v10.wrapping_shr((3i32) as u32);
            let f_v13: i32 = (v12 as i32);
            let f_v14: u64 = v10 & 7u64;
            let v15: bool = f_v14 == 0u64;
            let i_v43: i32 = if v15 {
                let (mut v16, mut v17): (u64, i32) = varint_3(b, f_v11);
                v17
            } else {
                let v18: bool = f_v14 == 2u64;
                if v18 {
                    let (mut v19, mut i_v20): (u64, i32) = varint_3(b, f_v11);
                    let v21: i32 = (v19 as i32);
                    let v22: i32 = i_v20.wrapping_add(v21);
                    let v23: bool = f_v13 == 1i32;
                    if v23 {
                        let s_v24: i32 = -1i32;
                        let s_v25: i32 = -1i32;
                        let s_v26: i32 = -1i32;
                        let (mut v27, mut i_v28, mut v29): (i32, i32, i32) = next_5(v2, v22, i_v20, s_v24, s_v25, s_v26);
                        let v30: bool = v27 >= 0i32;
                        let v32: bool = if v30 {
                            let v31: bool = v27 < 65536i32;
                            v31
                        } else {
                            false
                        };
                        let v34: bool = if v32 {
                            let v33: bool = i_v28 >= 0i32;
                            v33
                        } else {
                            false
                        };
                        if v34 {
                            next_6(v2, v29, v3, v4, v5, v6, v7, v27, v2, v3, v4, v5, v6, v7, v27, i_v28)
                        }
                    };
                    v22
                } else {
                    let v35: bool = f_v14 == 5u64;
                    let v41: i32 = if v35 {
                        let v36: i32 = f_v11.wrapping_add(4i32);
                        v36
                    } else {
                        let v37: bool = f_v14 == 1u64;
                        if v37 {
                            let v38: i32 = f_v11.wrapping_add(8i32);
                            v38
                        } else {
                            std::panic::panic_any::<std::string::String>(format!("{}", { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("map: appearances.dat has an unknown protobuf wire type"); } LIT.with(|lit| lit.clone()) }))
                        }
                    };
                    v41
                }
            };
            start = i_v43;
            continue;
        }
        return ();
    }
}
fn closure0() -> Rc<dyn Fn(Rc<RefCell<Vec<u8>>>) -> Rc<RefCell<Vec<(Rc<Vec<std::cell::Cell<u32>>>, i32, Rc<Vec<std::cell::Cell<u32>>>, i32, Rc<Vec<std::cell::Cell<u32>>>, i32, Rc<Vec<std::cell::Cell<i32>>>, Rc<Vec<std::cell::Cell<u32>>>, i32)>>>> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(Rc<RefCell<Vec<u8>>>) -> Rc<RefCell<Vec<(Rc<Vec<std::cell::Cell<u32>>>, i32, Rc<Vec<std::cell::Cell<u32>>>, i32, Rc<Vec<std::cell::Cell<u32>>>, i32, Rc<Vec<std::cell::Cell<i32>>>, Rc<Vec<std::cell::Cell<u32>>>, i32)>>>> = Rc::new(move |mut v0: Rc<RefCell<Vec<u8>>>| -> Rc<RefCell<Vec<(Rc<Vec<std::cell::Cell<u32>>>, i32, Rc<Vec<std::cell::Cell<u32>>>, i32, Rc<Vec<std::cell::Cell<u32>>>, i32, Rc<Vec<std::cell::Cell<i32>>>, Rc<Vec<std::cell::Cell<u32>>>, i32)>>> {
        let mut v1: Rc<Vec<std::cell::Cell<u32>>> = Rc::new(vec![std::cell::Cell::new(<u32>::default()); 2048i32 as usize]);
        let v2: i32 = 0i32;
        zero_from_0(&v1, v2);
        let v3: Rc<Vec<std::cell::Cell<u32>>> = Rc::new(vec![std::cell::Cell::new(<u32>::default()); 2048i32 as usize]);
        let v4: i32 = 0i32;
        zero_from_0(&v3, v4);
        let v5: Rc<Vec<std::cell::Cell<u32>>> = Rc::new(vec![std::cell::Cell::new(<u32>::default()); 2048i32 as usize]);
        let v6: i32 = 0i32;
        zero_from_0(&v5, v6);
        let v7: Rc<Vec<std::cell::Cell<i32>>> = Rc::new(vec![std::cell::Cell::new(<i32>::default()); 65536i32 as usize]);
        let v8: i32 = 0i32;
        fill_1(&v7, v8);
        let v9: Rc<Vec<std::cell::Cell<u32>>> = Rc::new(vec![std::cell::Cell::new(<u32>::default()); 2048i32 as usize]);
        let v10: i32 = 0i32;
        zero_from_0(&v9, v10);
        let v11: i32 = (v0.borrow().len() as i32);
        let v12: i32 = 0i32;
        next_2(&v0, v11, &v0, &v1, &v3, &v5, &v7, &v9, v12);
        let v13: Rc<RefCell<Vec<(Rc<Vec<std::cell::Cell<u32>>>, i32, Rc<Vec<std::cell::Cell<u32>>>, i32, Rc<Vec<std::cell::Cell<u32>>>, i32, Rc<Vec<std::cell::Cell<i32>>>, Rc<Vec<std::cell::Cell<u32>>>, i32)>>> = Rc::new(RefCell::new(vec![(v1, 65536i32, v3, 65536i32, v5, 65536i32, v7, v9, 65536i32)]));
        v13
    }); } CLOSURE.with(|closure| closure.clone())
}
pub fn map_kinds_rows(v0: Rc<RefCell<Vec<u8>>>) -> Rc<RefCell<Vec<(Rc<Vec<std::cell::Cell<u32>>>, i32, Rc<Vec<std::cell::Cell<u32>>>, i32, Rc<Vec<std::cell::Cell<u32>>>, i32, Rc<Vec<std::cell::Cell<i32>>>, Rc<Vec<std::cell::Cell<u32>>>, i32)>>> { closure0()(v0) }
