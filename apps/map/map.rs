#![allow(unused_mut, unused_variables, unused_imports, unused_parens, unused_braces, unused_assignments, dead_code, non_snake_case, non_camel_case_types, unreachable_code, while_true)]
use std::cell::RefCell;
use std::rc::Rc;
trait SpiralArray<T> { fn sa_len(&self) -> usize; fn sa_get(&self, i: usize) -> T; fn sa_set(&self, i: usize, v: T); fn sa_to_vec(&self) -> Vec<T>; fn sa_with_slice<R>(&self, f: impl FnOnce(&[T]) -> R) -> R; fn sa_from_vec(v: Vec<T>) -> Self; }
impl<T: Clone> SpiralArray<T> for Rc<RefCell<Vec<T>>> { fn sa_len(&self) -> usize { self.borrow().len() } fn sa_get(&self, i: usize) -> T { self.borrow()[i].clone() } fn sa_set(&self, i: usize, v: T) { self.borrow_mut()[i] = v; } fn sa_to_vec(&self) -> Vec<T> { self.borrow().clone() } fn sa_with_slice<R>(&self, f: impl FnOnce(&[T]) -> R) -> R { f(&self.borrow()) } fn sa_from_vec(v: Vec<T>) -> Self { Rc::new(RefCell::new(v)) } }
impl<T: Copy> SpiralArray<T> for Rc<Vec<std::cell::Cell<T>>> { fn sa_len(&self) -> usize { self.len() } fn sa_get(&self, i: usize) -> T { self[i].get() } fn sa_set(&self, i: usize, v: T) { self[i].set(v) } fn sa_to_vec(&self) -> Vec<T> { self.iter().map(std::cell::Cell::get).collect() } fn sa_with_slice<R>(&self, f: impl FnOnce(&[T]) -> R) -> R { let copy: Vec<T> = self.iter().map(std::cell::Cell::get).collect(); f(&copy) } fn sa_from_vec(v: Vec<T>) -> Self { Rc::new(v.into_iter().map(std::cell::Cell::new).collect()) } }
fn string_concat(parts: &[&str]) -> Rc<str> {
    let mut joined = Rc::<[u8]>::new_uninit_slice(parts.iter().map(|part| part.len()).sum());
    let bytes = Rc::get_mut(&mut joined).unwrap().as_mut_ptr() as *mut u8;
    let mut at = 0;
    for part in parts {
        unsafe { std::ptr::copy_nonoverlapping(part.as_ptr(), bytes.add(at), part.len()) };
        at += part.len();
    }
    unsafe { Rc::from_raw(Rc::into_raw(joined.assume_init()) as *const str) }
}
fn get_environment_variable_0(mut x: Rc<str>) -> Rc<str> {
    let mut v1: Rc<str> = Rc::<str>::from(std::env::var(&*x).unwrap_or_default());
    v1
}
fn method1(mut v0: Vec<u8>) -> Vec<u8> {
    v0
}
fn zero_from_2(mut x: &Rc<Vec<std::cell::Cell<u32>>>, mut v1: i32) -> () {
    loop {
        let mut v2: i32 = (x.len() as i32);
        let mut v3: bool = v1 < v2;
        if v3 {
            x[v1 as usize].set(0u32);
            let mut i: i32 = v1.wrapping_add(1i32);
            v1 = i;
            continue;
        }
        return ();
    }
}
fn fill_3(mut v0: &Rc<Vec<std::cell::Cell<i32>>>, mut v1: i32) -> () {
    loop {
        let mut v2: bool = v1 < 65536i32;
        if v2 {
            v0[v1 as usize].set(0i32);
            let mut i: i32 = v1.wrapping_add(1i32);
            v1 = i;
            continue;
        }
        return ();
    }
}
fn varint_from_6(mut b: &Rc<RefCell<Vec<u8>>>, mut v1: i32, mut v2: u64, mut v3: i32) -> (u64, i32) {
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
fn varint_5(mut b: &Rc<RefCell<Vec<u8>>>, mut i: i32) -> (u64, i32) {
    let mut value: u64 = 0u64;
    let mut shift: i32 = 0i32;
    varint_from_6(b, i, value, shift)
}
fn next_7(mut b: &Rc<RefCell<Vec<u8>>>, mut v1: i32, mut start: i32, mut v3: i32, mut v4: i32, mut v5: i32) -> (i32, i32, i32) {
    loop {
        let v6: bool = start >= v1;
        if v6 {
            return (v3, v4, v5);
        } else {
            let (mut v7, mut f_v8): (u64, i32) = varint_5(b, start);
            let v9: u64 = v7.wrapping_shr((3i32) as u32);
            let f_v10: i32 = (v9 as i32);
            let f_v11: u64 = v7 & 7u64;
            let v12: bool = f_v11 == 0u64;
            let (mut i, mut s_v41, mut s_v42, mut s_v43): (i32, i32, i32, i32) = if v12 {
                let (mut v13, mut v14): (u64, i32) = varint_5(b, f_v8);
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
                    let (mut v21, mut v22): (u64, i32) = varint_5(b, f_v8);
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
fn next_9(mut b: &Rc<RefCell<Vec<u8>>>, mut v1: i32, mut v2: &Rc<Vec<std::cell::Cell<i32>>>, mut v3: i32, mut start: i32) -> () {
    loop {
        let v5: bool = start >= v1;
        if v5 {
            return ();
        } else {
            let (mut v6, mut f_v7): (u64, i32) = varint_5(b, start);
            let v8: u64 = v6.wrapping_shr((3i32) as u32);
            let f_v9: i32 = (v8 as i32);
            let f_v10: u64 = v6 & 7u64;
            let v11: bool = f_v10 == 0u64;
            let mut i: i32 = if v11 {
                let (mut v12, mut v13): (u64, i32) = varint_5(b, f_v7);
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
                    let (mut v17, mut v18): (u64, i32) = varint_5(b, f_v7);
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
fn next_8(mut b: &Rc<RefCell<Vec<u8>>>, mut v1: i32, mut v2: &Rc<Vec<std::cell::Cell<u32>>>, mut v3: &Rc<Vec<std::cell::Cell<u32>>>, mut v4: &Rc<Vec<std::cell::Cell<u32>>>, mut v5: &Rc<Vec<std::cell::Cell<i32>>>, mut v6: &Rc<Vec<std::cell::Cell<u32>>>, mut v7: i32, mut v8: &Rc<RefCell<Vec<u8>>>, mut v9: &Rc<Vec<std::cell::Cell<u32>>>, mut v10: &Rc<Vec<std::cell::Cell<u32>>>, mut v11: &Rc<Vec<std::cell::Cell<u32>>>, mut v12: &Rc<Vec<std::cell::Cell<i32>>>, mut v13: &Rc<Vec<std::cell::Cell<u32>>>, mut v14: i32, mut start: i32) -> () {
    loop {
        let v16: bool = start >= v1;
        if v16 {
            return ();
        } else {
            let (mut v17, mut f_v18): (u64, i32) = varint_5(b, start);
            let v19: u64 = v17.wrapping_shr((3i32) as u32);
            let f_v20: i32 = (v19 as i32);
            let f_v21: u64 = v17 & 7u64;
            let v22: bool = f_v21 == 0u64;
            let i_v69: i32 = if v22 {
                let (mut v23, mut v24): (u64, i32) = varint_5(b, f_v18);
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
                    let (mut v45, mut i_v46): (u64, i32) = varint_5(b, f_v18);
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
                        next_9(v8, v48, v12, v14, i_v46)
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
fn next_4(mut b: &Rc<RefCell<Vec<u8>>>, mut v1: i32, mut v2: &Rc<RefCell<Vec<u8>>>, mut v3: &Rc<Vec<std::cell::Cell<u32>>>, mut v4: &Rc<Vec<std::cell::Cell<u32>>>, mut v5: &Rc<Vec<std::cell::Cell<u32>>>, mut v6: &Rc<Vec<std::cell::Cell<i32>>>, mut v7: &Rc<Vec<std::cell::Cell<u32>>>, mut start: i32) -> () {
    loop {
        let v9: bool = start >= v1;
        if v9 {
            return ();
        } else {
            let (mut v10, mut f_v11): (u64, i32) = varint_5(b, start);
            let v12: u64 = v10.wrapping_shr((3i32) as u32);
            let f_v13: i32 = (v12 as i32);
            let f_v14: u64 = v10 & 7u64;
            let v15: bool = f_v14 == 0u64;
            let i_v43: i32 = if v15 {
                let (mut v16, mut v17): (u64, i32) = varint_5(b, f_v11);
                v17
            } else {
                let v18: bool = f_v14 == 2u64;
                if v18 {
                    let (mut v19, mut i_v20): (u64, i32) = varint_5(b, f_v11);
                    let v21: i32 = (v19 as i32);
                    let v22: i32 = i_v20.wrapping_add(v21);
                    let v23: bool = f_v13 == 1i32;
                    if v23 {
                        let s_v24: i32 = -1i32;
                        let s_v25: i32 = -1i32;
                        let s_v26: i32 = -1i32;
                        let (mut v27, mut i_v28, mut v29): (i32, i32, i32) = next_7(v2, v22, i_v20, s_v24, s_v25, s_v26);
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
                            next_8(v2, v29, v3, v4, v5, v6, v7, v27, v2, v3, v4, v5, v6, v7, v27, i_v28)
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
fn fill_from_10(mut x: &Rc<Vec<std::cell::Cell<bool>>>, mut value: bool, mut v2: i32) -> () {
    loop {
        let mut v3: i32 = (x.len() as i32);
        let mut v4: bool = v2 < v3;
        if v4 {
            x[v2 as usize].set(value);
            let mut i: i32 = v2.wrapping_add(1i32);
            v2 = i;
            continue;
        }
        return ();
    }
}
fn matches_from_13(mut text: &Rc<RefCell<Vec<u8>>>, mut pattern: &Rc<RefCell<Vec<u8>>>, mut i: i32, mut v3: i32) -> bool {
    let text_ref = text.borrow();
    let pattern_ref = pattern.borrow();
    loop {
        let mut v4: i32 = (pattern_ref.len() as i32);
        let v5: bool = v3 >= v4;
        if v5 {
            return true;
        } else {
            let v6: i32 = i.wrapping_add(v3);
            let v7: i32 = (text_ref.len() as i32);
            let v8: bool = v6 >= v7;
            if v8 {
                return false;
            } else {
                let v9: u8 = text_ref[v6 as usize];
                let v10: u8 = pattern_ref[v3 as usize];
                let v11: bool = v9 != v10;
                if v11 {
                    return false;
                } else {
                    let mut k: i32 = v3.wrapping_add(1i32);
                    v3 = k;
                    continue;
                }
            }
        }
    }
}
fn find_from_12(mut text: &Rc<RefCell<Vec<u8>>>, mut i_v1: i32, mut stop: i32, mut pattern: &Rc<RefCell<Vec<u8>>>) -> i32 {
    loop {
        let mut v4: bool = i_v1 >= stop;
        if v4 {
            return -1i32;
        } else {
            let mut k: i32 = 0i32;
            let v6: bool = matches_from_13(text, pattern, i_v1, k);
            if v6 {
                return i_v1;
            } else {
                let i_v7: i32 = i_v1.wrapping_add(1i32);
                i_v1 = i_v7;
                continue;
            }
        }
    }
}
fn find_byte_14(mut text: &Rc<RefCell<Vec<u8>>>, mut v1: i32, mut wanted: u8) -> i32 {
    let text_ref = text.borrow();
    loop {
        let mut v3: i32 = (text_ref.len() as i32);
        let mut v4: bool = v1 >= v3;
        if v4 {
            return -1i32;
        } else {
            let v5: u8 = text_ref[v1 as usize];
            let v6: bool = v5 == wanted;
            if v6 {
                return v1;
            } else {
                let mut i: i32 = v1.wrapping_add(1i32);
                v1 = i;
                continue;
            }
        }
    }
}
fn digits_from_16(mut text: &Rc<RefCell<Vec<u8>>>, mut from: i32, mut v2: i32, mut v3: i32) -> i32 {
    let text_ref = text.borrow();
    loop {
        let mut v4: i32 = (text_ref.len() as i32);
        let v5: bool = v2 < v4;
        let mut c: u8 = if v5 {
            let v6: u8 = text_ref[v2 as usize];
            v6
        } else {
            0u8
        };
        let v8: bool = c >= 48u8;
        let v10: bool = if v8 {
            let v9: bool = c <= 57u8;
            v9
        } else {
            false
        };
        if v10 {
            let mut k: i32 = v2.wrapping_add(1i32);
            let v12: i32 = v3.wrapping_mul(10i32);
            let v13: u8 = c.wrapping_sub(48u8);
            let v14: i32 = (v13 as i32);
            let mut value: i32 = v12.wrapping_add(v14);
            (v2, v3) = (k, value);
            continue;
        } else {
            let v17: bool = v2 > from;
            let v19: bool = if v17 {
                let v18: bool = c == 34u8;
                v18
            } else {
                false
            };
            if v19 {
                return v3;
            } else {
                return -1i32;
            }
        }
    }
}
fn attribute_from_15(mut text: &Rc<RefCell<Vec<u8>>>, mut i_v1: i32, mut stop: i32, mut pattern: &Rc<RefCell<Vec<u8>>>) -> i32 {
    loop {
        let mut at: i32 = find_from_12(text, i_v1, stop, pattern);
        let v5: bool = at < 0i32;
        let value_v29: i32 = if v5 {
            -1i32
        } else {
            let v6: bool = at == 0i32;
            let v23: bool = if v6 {
                true
            } else {
                let v7: i32 = at.wrapping_sub(1i32);
                let v8: u8 = text.borrow()[v7 as usize];
                let v9: bool = v8 >= 48u8;
                let v11: bool = if v9 {
                    let v10: bool = v8 <= 57u8;
                    v10
                } else {
                    false
                };
                let v15: bool = if v11 {
                    true
                } else {
                    let v12: bool = v8 >= 65u8;
                    if v12 {
                        let v13: bool = v8 <= 90u8;
                        v13
                    } else {
                        false
                    }
                };
                let v19: bool = if v15 {
                    true
                } else {
                    let v16: bool = v8 >= 97u8;
                    if v16 {
                        let v17: bool = v8 <= 122u8;
                        v17
                    } else {
                        false
                    }
                };
                let v21: bool = if v19 {
                    true
                } else {
                    let v20: bool = v8 == 95u8;
                    v20
                };
                let v22: bool = v21 == false;
                v22
            };
            if v23 {
                let v24: i32 = (pattern.borrow().len() as i32);
                let mut from: i32 = at.wrapping_add(v24);
                let value_v26: i32 = 0i32;
                digits_from_16(text, from, from, value_v26)
            } else {
                -1i32
            }
        };
        let v31: bool = if v5 {
            true
        } else {
            let v30: bool = value_v29 >= 0i32;
            v30
        };
        if v31 {
            return value_v29;
        } else {
            let i_v32: i32 = at.wrapping_add(1i32);
            i_v1 = i_v32;
            continue;
        }
    }
}
fn mark_ids_17(mut exits: &Rc<Vec<std::cell::Cell<bool>>>, mut v1: i32, mut high: i32) -> () {
    loop {
        let mut v3: bool = v1 <= high;
        if v3 {
            let mut v4: bool = v1 >= 0i32;
            let v6: bool = if v4 {
                let v5: bool = v1 < 65536i32;
                v5
            } else {
                false
            };
            if v6 {
                exits[v1 as usize].set(true);
                ()
            };
            let mut identity: i32 = v1.wrapping_add(1i32);
            v1 = identity;
            continue;
        }
        return ();
    }
}
fn items_from_11(mut text: &Rc<RefCell<Vec<u8>>>, mut exits: &Rc<Vec<std::cell::Cell<bool>>>, mut pattern_v2: &Rc<RefCell<Vec<u8>>>, mut pattern_v3: &Rc<RefCell<Vec<u8>>>, mut pattern_v4: &Rc<RefCell<Vec<u8>>>, mut pattern_v5: &Rc<RefCell<Vec<u8>>>, mut pattern_v6: &Rc<RefCell<Vec<u8>>>, mut pattern_v7: &Rc<RefCell<Vec<u8>>>, mut i_v8: i32) -> () {
    loop {
        let mut stop: i32 = (text.borrow().len() as i32);
        let mut open_at: i32 = find_from_12(text, i_v8, stop, pattern_v2);
        let v11: bool = open_at >= 0i32;
        if v11 {
            let v12: i32 = (pattern_v2.borrow().len() as i32);
            let mut after: i32 = open_at.wrapping_add(v12);
            let v14: bool = after < stop;
            let v30: bool = if v14 {
                let v15: u8 = text.borrow()[after as usize];
                let v16: bool = v15 >= 48u8;
                let v18: bool = if v16 {
                    let v17: bool = v15 <= 57u8;
                    v17
                } else {
                    false
                };
                let v22: bool = if v18 {
                    true
                } else {
                    let v19: bool = v15 >= 65u8;
                    if v19 {
                        let v20: bool = v15 <= 90u8;
                        v20
                    } else {
                        false
                    }
                };
                let v26: bool = if v22 {
                    true
                } else {
                    let v23: bool = v15 >= 97u8;
                    if v23 {
                        let v24: bool = v15 <= 122u8;
                        v24
                    } else {
                        false
                    }
                };
                let v28: bool = if v26 {
                    true
                } else {
                    let v27: bool = v15 == 95u8;
                    v27
                };
                let v29: bool = v28 == false;
                v29
            } else {
                false
            };
            let mut next: i32 = if v30 {
                let mut wanted: u8 = 62u8;
                let mut head_end: i32 = find_byte_14(text, after, wanted);
                let v33: bool = head_end < 0i32;
                if v33 {
                    -1i32
                } else {
                    let v34: i32 = head_end.wrapping_sub(1i32);
                    let v35: u8 = text.borrow()[v34 as usize];
                    let v36: bool = v35 == 47u8;
                    if v36 {
                        let v37: i32 = open_at.wrapping_add(1i32);
                        v37
                    } else {
                        let i_v38: i32 = head_end.wrapping_add(1i32);
                        let mut close_at: i32 = find_from_12(text, i_v38, stop, pattern_v3);
                        let v40: bool = close_at < 0i32;
                        if v40 {
                            let v41: i32 = open_at.wrapping_add(1i32);
                            v41
                        } else {
                            let v42: i32 = find_from_12(text, i_v38, close_at, pattern_v4);
                            let v43: bool = v42 >= 0i32;
                            if v43 {
                                let mut single: i32 = attribute_from_15(text, after, head_end, pattern_v5);
                                let v45: bool = single >= 0i32;
                                if v45 {
                                    mark_ids_17(exits, single, single)
                                } else {
                                    let mut low: i32 = attribute_from_15(text, after, head_end, pattern_v6);
                                    let mut high: i32 = attribute_from_15(text, after, head_end, pattern_v7);
                                    let v48: bool = low >= 0i32;
                                    let v50: bool = if v48 {
                                        let v49: bool = high >= 0i32;
                                        v49
                                    } else {
                                        false
                                    };
                                    if v50 {
                                        mark_ids_17(exits, low, high)
                                    }
                                }
                            };
                            let v51: i32 = (pattern_v3.borrow().len() as i32);
                            let v52: i32 = close_at.wrapping_add(v51);
                            v52
                        }
                    }
                }
            } else {
                let v56: i32 = open_at.wrapping_add(1i32);
                v56
            };
            let v58: bool = next >= 0i32;
            if v58 {
                i_v8 = next;
                continue;
            }
        }
        return ();
    }
}
fn merge_from_18(mut marks_v0: &Rc<Vec<std::cell::Cell<u32>>>, mut marks_v1: i32, mut overrides: &Rc<Vec<std::cell::Cell<bool>>>, mut v3: i32) -> () {
    loop {
        let mut v4: bool = v3 < 65536i32;
        if v4 {
            let v5: bool = overrides[v3 as usize].get();
            if v5 {
                let mut w: i32 = v3.wrapping_shr((5i32) as u32);
                let v7: u32 = marks_v0[w as usize].get();
                let v8: i32 = v3 & 31i32;
                let v9: u32 = 1u32.wrapping_shl((v8) as u32);
                let v10: u32 = v7 | v9;
                marks_v0[w as usize].set(v10);
                ()
            };
            let mut identity: i32 = v3.wrapping_add(1i32);
            v3 = identity;
            continue;
        }
        return ();
    }
}
fn fill_19(mut v0: &Rc<Vec<std::cell::Cell<i32>>>, mut v1: i32) -> () {
    loop {
        let mut v2: bool = v1 < 256i32;
        if v2 {
            v0[v1 as usize].set(0i32);
            let mut i: i32 = v1.wrapping_add(1i32);
            v1 = i;
            continue;
        }
        return ();
    }
}
fn fill_20(mut v0: &Rc<Vec<std::cell::Cell<i32>>>, mut v1: i32) -> () {
    loop {
        let mut v2: bool = v1 < 256i32;
        if v2 {
            v0[v1 as usize].set(-1i32);
            let mut i: i32 = v1.wrapping_add(1i32);
            v1 = i;
            continue;
        }
        return ();
    }
}
fn fill_21(mut v0: &Rc<Vec<std::cell::Cell<bool>>>, mut v1: i32) -> () {
    loop {
        let mut v2: bool = v1 < 256i32;
        if v2 {
            v0[v1 as usize].set(false);
            let mut i: i32 = v1.wrapping_add(1i32);
            v1 = i;
            continue;
        }
        return ();
    }
}
fn fill_22(mut v0: &Rc<Vec<std::cell::Cell<bool>>>, mut v1: i32) -> () {
    loop {
        let mut v2: bool = v1 < 8281i32;
        if v2 {
            v0[v1 as usize].set(true);
            let mut i: i32 = v1.wrapping_add(1i32);
            v1 = i;
            continue;
        }
        return ();
    }
}
fn fill_23(mut v0: &Rc<Vec<std::cell::Cell<bool>>>, mut v1: i32) -> () {
    loop {
        let mut v2: bool = v1 < 8281i32;
        if v2 {
            v0[v1 as usize].set(false);
            let mut i: i32 = v1.wrapping_add(1i32);
            v1 = i;
            continue;
        }
        return ();
    }
}
fn props_end_25(mut b: &Rc<RefCell<Vec<u8>>>, mut v1: i32) -> i32 {
    let b_ref = b.borrow();
    loop {
        let mut c: u8 = b_ref[v1 as usize];
        let mut v3: bool = c == 253u8;
        if v3 {
            let i_v4: i32 = v1.wrapping_add(2i32);
            v1 = i_v4;
            continue;
        } else {
            let v6: bool = c == 254u8;
            let v8: bool = if v6 {
                true
            } else {
                let v7: bool = c == 255u8;
                v7
            };
            if v8 {
                return v1;
            } else {
                let i_v9: i32 = v1.wrapping_add(1i32);
                v1 = i_v9;
                continue;
            }
        }
    }
}
fn prop_26(mut b: &Rc<RefCell<Vec<u8>>>, mut v1: i32, mut v2: i32) -> i32 {
    let b_ref = b.borrow();
    loop {
        let mut v3: u8 = b_ref[v1 as usize];
        let mut v4: bool = v3 == 253u8;
        let mut at: i32 = if v4 {
            let v5: i32 = v1.wrapping_add(1i32);
            v5
        } else {
            v1
        };
        let v7: bool = v2 == 0i32;
        if v7 {
            let v8: u8 = b_ref[at as usize];
            let v9: i32 = (v8 as i32);
            return v9;
        } else {
            let mut i: i32 = at.wrapping_add(1i32);
            let mut k: i32 = v2.wrapping_sub(1i32);
            (v1, v2) = (i, k);
            continue;
        }
    }
}
fn prop_count_from_27(mut b: &Rc<RefCell<Vec<u8>>>, mut v1: i32, mut stop: i32, mut v3: i32) -> i32 {
    let b_ref = b.borrow();
    loop {
        let mut v4: bool = v1 >= stop;
        if v4 {
            return v3;
        } else {
            let v5: u8 = b_ref[v1 as usize];
            let v6: bool = v5 == 253u8;
            if v6 {
                let i_v7: i32 = v1.wrapping_add(2i32);
                let total_v8: i32 = v3.wrapping_add(1i32);
                (v1, v3) = (i_v7, total_v8);
                continue;
            } else {
                let i_v10: i32 = v1.wrapping_add(1i32);
                let total_v11: i32 = v3.wrapping_add(1i32);
                (v1, v3) = (i_v10, total_v11);
                continue;
            }
        }
    }
}
fn tile_attributes_28(mut m_v0: &Rc<RefCell<Vec<u8>>>, mut m_v1: &Rc<Vec<std::cell::Cell<u32>>>, mut m_v2: i32, mut m_v3: &Rc<Vec<std::cell::Cell<u32>>>, mut m_v4: i32, mut m_v5: &Rc<Vec<std::cell::Cell<u32>>>, mut m_v6: i32, mut m_v7: &Rc<Vec<std::cell::Cell<i32>>>, mut m_v8: &Rc<Vec<std::cell::Cell<u32>>>, mut m_v9: i32, mut m_v10: &Rc<Vec<std::cell::Cell<bool>>>, mut m_v11: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v12: &Rc<Vec<std::cell::Cell<i32>>>, mut t_v13: &Rc<Vec<std::cell::Cell<i32>>>, mut t_v14: &Rc<Vec<std::cell::Cell<i32>>>, mut t_v15: &Rc<Vec<std::cell::Cell<i32>>>, mut t_v16: &Rc<Vec<std::cell::Cell<i32>>>, mut t_v17: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v18: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v19: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v20: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v21: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v22: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v23: &Rc<Vec<std::cell::Cell<i32>>>, mut t_v24: &Rc<Vec<std::cell::Cell<i32>>>, mut t_v25: &Rc<Vec<std::cell::Cell<i32>>>, mut t_v26: &Rc<Vec<std::cell::Cell<i32>>>, mut t_v27: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v28: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v29: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v30: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v31: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v32: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v33: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v34: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v35: &Rc<Vec<std::cell::Cell<bool>>>, mut n_v36: i32, mut n_v37: i32, mut n_v38: i32, mut count: i32, mut k_v40: i32) -> () {
    loop {
        let v41: bool = k_v40 >= 0i32;
        let v43: bool = if v41 {
            let v42: bool = k_v40 < count;
            v42
        } else {
            false
        };
        if v43 {
            let v44: i32 = prop_26(m_v0, n_v37, k_v40);
            let v45: bool = v44 == 3i32;
            let mut offset: i32 = if v45 {
                let k_v46: i32 = k_v40.wrapping_add(1i32);
                let v47: i32 = prop_26(m_v0, n_v37, k_v46);
                let v48: i32 = v47.wrapping_rem(2i32);
                let v49: bool = v48 == 1i32;
                if v49 {
                    t_v22[n_v36 as usize].set(true);
                    ()
                };
                let v50: i32 = k_v40.wrapping_add(5i32);
                v50
            } else {
                let v51: bool = v44 == 9i32;
                if v51 {
                    let k_v52: i32 = k_v40.wrapping_add(1i32);
                    let v53: i32 = prop_26(m_v0, n_v37, k_v52);
                    let k_v54: i32 = k_v52.wrapping_add(1i32);
                    let v55: i32 = prop_26(m_v0, n_v37, k_v54);
                    let v56: i32 = 256i32.wrapping_mul(v55);
                    let v57: i32 = v53.wrapping_add(v56);
                    let v58: bool = v57 >= 0i32;
                    let v60: bool = if v58 {
                        let v59: bool = v57 < 65536i32;
                        v59
                    } else {
                        false
                    };
                    if v60 {
                        let v61: i32 = v57.wrapping_shr((5i32) as u32);
                        let v62: u32 = m_v5[v61 as usize].get();
                        let v63: i32 = v57 & 31i32;
                        let v64: u32 = 1u32.wrapping_shl((v63) as u32);
                        let v65: u32 = v62 & v64;
                        let v66: bool = v65 != 0u32;
                        if v66 {
                            t_v17[n_v36 as usize].set(true);
                            ()
                        };
                        let v67: u32 = m_v1[v61 as usize].get();
                        let v68: u32 = v67 & v64;
                        let v69: bool = v68 != 0u32;
                        if v69 {
                            t_v18[n_v36 as usize].set(true);
                            ()
                        };
                        let v70: u32 = m_v3[v61 as usize].get();
                        let v71: u32 = v70 & v64;
                        let v72: bool = v71 != 0u32;
                        if v72 {
                            t_v19[n_v36 as usize].set(true);
                            ()
                        };
                        let v73: bool = m_v10[v57 as usize].get();
                        if v73 {
                            t_v20[n_v36 as usize].set(true);
                            ()
                        };
                        let v74: bool = m_v11[v57 as usize].get();
                        if v74 {
                            t_v21[n_v36 as usize].set(true);
                            ()
                        };
                        let v75: u32 = m_v8[v61 as usize].get();
                        let v76: u32 = v75 & v64;
                        let v77: bool = v76 != 0u32;
                        if v77 {
                            let v78: i32 = t_v26[n_v36 as usize].get();
                            let v79: i32 = v78.wrapping_add(1i32);
                            t_v26[n_v36 as usize].set(v79);
                            ()
                        };
                        let mut speed: i32 = m_v7[v57 as usize].get();
                        let v81: bool = speed > 0i32;
                        if v81 {
                            t_v24[n_v36 as usize].set(speed);
                            ()
                        }
                    };
                    let v82: i32 = k_v40.wrapping_add(3i32);
                    v82
                } else {
                    -1i32
                }
            };
            k_v40 = offset;
            continue;
        }
        return ();
    }
}
fn nearest_tile_below_29(mut kinds: &Rc<Vec<std::cell::Cell<i32>>>, mut v1: i32) -> i32 {
    loop {
        let mut v2: bool = v1 < 0i32;
        if v2 {
            return -1i32;
        } else {
            let mut v3: i32 = kinds[v1 as usize].get();
            let mut v4: bool = v3 == 5i32;
            let v6: bool = if v4 {
                true
            } else {
                let v5: bool = v3 == 14i32;
                v5
            };
            if v6 {
                return v1;
            } else {
                let mut d: i32 = v1.wrapping_sub(1i32);
                v1 = d;
                continue;
            }
        }
    }
}
fn walk_from_24(mut b: &Rc<RefCell<Vec<u8>>>, mut m_v1: &Rc<Vec<std::cell::Cell<u32>>>, mut m_v2: i32, mut m_v3: &Rc<Vec<std::cell::Cell<u32>>>, mut m_v4: i32, mut m_v5: &Rc<Vec<std::cell::Cell<u32>>>, mut m_v6: i32, mut m_v7: &Rc<Vec<std::cell::Cell<i32>>>, mut m_v8: &Rc<Vec<std::cell::Cell<u32>>>, mut m_v9: i32, mut m_v10: &Rc<Vec<std::cell::Cell<bool>>>, mut m_v11: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v12: &Rc<Vec<std::cell::Cell<i32>>>, mut t_v13: &Rc<Vec<std::cell::Cell<i32>>>, mut t_v14: &Rc<Vec<std::cell::Cell<i32>>>, mut t_v15: &Rc<Vec<std::cell::Cell<i32>>>, mut t_v16: &Rc<Vec<std::cell::Cell<i32>>>, mut t_v17: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v18: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v19: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v20: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v21: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v22: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v23: &Rc<Vec<std::cell::Cell<i32>>>, mut t_v24: &Rc<Vec<std::cell::Cell<i32>>>, mut t_v25: &Rc<Vec<std::cell::Cell<i32>>>, mut t_v26: &Rc<Vec<std::cell::Cell<i32>>>, mut t_v27: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v28: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v29: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v30: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v31: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v32: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v33: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v34: &Rc<Vec<std::cell::Cell<bool>>>, mut t_v35: &Rc<Vec<std::cell::Cell<bool>>>, mut v36: i32, mut v37: i32) -> () {
    loop {
        let v38: i32 = (b.borrow().len() as i32);
        let v39: bool = v36 < v38;
        if v39 {
            let mut c: u8 = b.borrow()[v36 as usize];
            let v41: bool = c == 254u8;
            let (mut i_v185, mut depth): (i32, i32) = if v41 {
                let v42: i32 = v36.wrapping_add(1i32);
                let v43: u8 = b.borrow()[v42 as usize];
                let v44: i32 = (v43 as i32);
                let i_v45: i32 = v36.wrapping_add(2i32);
                let n_v46: i32 = v37.wrapping_add(1i32);
                let n_v47: i32 = props_end_25(b, i_v45);
                t_v12[n_v46 as usize].set(v44);
                let v48: bool = v44 == 4i32;
                if v48 {
                    let k_v49: i32 = 0i32;
                    let v50: i32 = prop_26(b, i_v45, k_v49);
                    let k_v51: i32 = 1i32;
                    let v52: i32 = prop_26(b, i_v45, k_v51);
                    let v53: i32 = 256i32.wrapping_mul(v52);
                    let v54: i32 = v50.wrapping_add(v53);
                    t_v13[n_v46 as usize].set(v54);
                    let k_v55: i32 = 2i32;
                    let v56: i32 = prop_26(b, i_v45, k_v55);
                    let k_v57: i32 = 3i32;
                    let v58: i32 = prop_26(b, i_v45, k_v57);
                    let v59: i32 = 256i32.wrapping_mul(v58);
                    let v60: i32 = v56.wrapping_add(v59);
                    t_v14[n_v46 as usize].set(v60);
                    let k_v61: i32 = 4i32;
                    let v62: i32 = prop_26(b, i_v45, k_v61);
                    t_v15[n_v46 as usize].set(v62);
                    ()
                } else {
                    let v63: bool = v44 == 5i32;
                    let v65: bool = if v63 {
                        true
                    } else {
                        let v64: bool = v44 == 14i32;
                        v64
                    };
                    if v65 {
                        t_v23[n_v46 as usize].set(-1i32);
                        let v66: bool = n_v46 >= 1i32;
                        let v70: bool = if v66 {
                            let v67: i32 = n_v46.wrapping_sub(1i32);
                            let v68: i32 = t_v12[v67 as usize].get();
                            let v69: bool = v68 == 4i32;
                            v69
                        } else {
                            false
                        };
                        if v70 {
                            let v71: i32 = n_v46.wrapping_sub(1i32);
                            let v72: i32 = t_v13[v71 as usize].get();
                            let k_v73: i32 = 0i32;
                            let v74: i32 = prop_26(b, i_v45, k_v73);
                            let v75: i32 = v72.wrapping_add(v74);
                            let v76: i32 = v75.wrapping_sub(1933i32);
                            let v77: i32 = t_v14[v71 as usize].get();
                            let k_v78: i32 = 1i32;
                            let v79: i32 = prop_26(b, i_v45, k_v78);
                            let v80: i32 = v77.wrapping_add(v79);
                            let v81: i32 = v80.wrapping_sub(1350i32);
                            let v82: i32 = t_v15[v71 as usize].get();
                            let v83: bool = v82 == 7i32;
                            let v91: bool = if v83 {
                                let v84: bool = v76 >= -45i32;
                                let v86: bool = if v84 {
                                    let v85: bool = v76 <= 45i32;
                                    v85
                                } else {
                                    false
                                };
                                let v88: bool = if v86 {
                                    let v87: bool = v81 >= -45i32;
                                    v87
                                } else {
                                    false
                                };
                                if v88 {
                                    let v89: bool = v81 <= 45i32;
                                    v89
                                } else {
                                    false
                                }
                            } else {
                                false
                            };
                            let mut cell: i32 = if v91 {
                                let v92: i32 = v81.wrapping_add(45i32);
                                let v93: i32 = v92.wrapping_mul(91i32);
                                let v94: i32 = v93.wrapping_add(v76);
                                let v95: i32 = v94.wrapping_add(45i32);
                                v95
                            } else {
                                -1i32
                            };
                            let v97: bool = cell >= 0i32;
                            if v97 {
                                t_v17[n_v46 as usize].set(false);
                                t_v18[n_v46 as usize].set(false);
                                t_v19[n_v46 as usize].set(false);
                                t_v20[n_v46 as usize].set(false);
                                t_v21[n_v46 as usize].set(false);
                                t_v22[n_v46 as usize].set(false);
                                t_v23[n_v46 as usize].set(cell);
                                t_v24[n_v46 as usize].set(0i32);
                                t_v25[n_v46 as usize].set(0i32);
                                t_v26[n_v46 as usize].set(0i32);
                                let total_v98: i32 = 0i32;
                                let mut count: i32 = prop_count_from_27(b, i_v45, n_v47, total_v98);
                                let v100: i32 = t_v12[n_v46 as usize].get();
                                let v101: bool = v100 == 14i32;
                                let mut offset: i32 = if v101 {
                                    6i32
                                } else {
                                    2i32
                                };
                                tile_attributes_28(b, m_v1, m_v2, m_v3, m_v4, m_v5, m_v6, m_v7, m_v8, m_v9, m_v10, m_v11, t_v12, t_v13, t_v14, t_v15, t_v16, t_v17, t_v18, t_v19, t_v20, t_v21, t_v22, t_v23, t_v24, t_v25, t_v26, t_v27, t_v28, t_v29, t_v30, t_v31, t_v32, t_v33, t_v34, t_v35, n_v46, i_v45, n_v47, count, offset)
                            }
                        }
                    } else {
                        let v103: bool = v44 == 6i32;
                        if v103 {
                            let total_v104: i32 = 0i32;
                            let v105: i32 = prop_count_from_27(b, i_v45, n_v47, total_v104);
                            let v106: bool = v105 >= 2i32;
                            let v113: i32 = if v106 {
                                let k_v107: i32 = 0i32;
                                let v108: i32 = prop_26(b, i_v45, k_v107);
                                let k_v109: i32 = 1i32;
                                let v110: i32 = prop_26(b, i_v45, k_v109);
                                let v111: i32 = 256i32.wrapping_mul(v110);
                                let v112: i32 = v108.wrapping_add(v111);
                                v112
                            } else {
                                -1i32
                            };
                            t_v16[n_v46 as usize].set(v113);
                            ()
                        }
                    }
                };
                (n_v47, n_v46)
            } else {
                let v114: bool = c == 255u8;
                if v114 {
                    let v115: bool = v37 >= 0i32;
                    if v115 {
                        let mut kind: i32 = t_v12[v37 as usize].get();
                        let v117: bool = kind == 6i32;
                        if v117 {
                            let mut d: i32 = v37.wrapping_sub(1i32);
                            let mut tile: i32 = nearest_tile_below_29(t_v12, d);
                            let v120: bool = tile >= 0i32;
                            let v123: bool = if v120 {
                                let v121: i32 = t_v23[tile as usize].get();
                                let v122: bool = v121 >= 0i32;
                                v122
                            } else {
                                false
                            };
                            if v123 {
                                let v124: i32 = t_v16[v37 as usize].get();
                                let v125: bool = v124 >= 0i32;
                                let v127: bool = if v125 {
                                    let v126: bool = v124 < 65536i32;
                                    v126
                                } else {
                                    false
                                };
                                if v127 {
                                    let v128: i32 = v124.wrapping_shr((5i32) as u32);
                                    let v129: u32 = m_v5[v128 as usize].get();
                                    let v130: i32 = v124 & 31i32;
                                    let v131: u32 = 1u32.wrapping_shl((v130) as u32);
                                    let v132: u32 = v129 & v131;
                                    let v133: bool = v132 != 0u32;
                                    if v133 {
                                        t_v17[tile as usize].set(true);
                                        ()
                                    };
                                    let v134: u32 = m_v1[v128 as usize].get();
                                    let v135: u32 = v134 & v131;
                                    let v136: bool = v135 != 0u32;
                                    if v136 {
                                        t_v18[tile as usize].set(true);
                                        ()
                                    };
                                    let v137: u32 = m_v3[v128 as usize].get();
                                    let v138: u32 = v137 & v131;
                                    let v139: bool = v138 != 0u32;
                                    if v139 {
                                        t_v19[tile as usize].set(true);
                                        ()
                                    };
                                    let v140: bool = m_v10[v124 as usize].get();
                                    if v140 {
                                        t_v20[tile as usize].set(true);
                                        ()
                                    };
                                    let v141: bool = m_v11[v124 as usize].get();
                                    if v141 {
                                        t_v21[tile as usize].set(true);
                                        ()
                                    };
                                    let v142: u32 = m_v8[v128 as usize].get();
                                    let v143: u32 = v142 & v131;
                                    let v144: bool = v143 != 0u32;
                                    if v144 {
                                        let v145: i32 = t_v26[tile as usize].get();
                                        let v146: i32 = v145.wrapping_add(1i32);
                                        t_v26[tile as usize].set(v146);
                                        ()
                                    };
                                    let v147: i32 = m_v7[v124 as usize].get();
                                    let v148: i32 = t_v25[tile as usize].get();
                                    let v149: bool = v148 == 0i32;
                                    let v151: bool = if v149 {
                                        let v150: bool = v147 > 0i32;
                                        v150
                                    } else {
                                        false
                                    };
                                    if v151 {
                                        t_v25[tile as usize].set(v147);
                                        ()
                                    }
                                }
                            }
                        } else {
                            let v152: bool = kind == 5i32;
                            let v154: bool = if v152 {
                                true
                            } else {
                                let v153: bool = kind == 14i32;
                                v153
                            };
                            let v157: bool = if v154 {
                                let v155: i32 = t_v23[v37 as usize].get();
                                let v156: bool = v155 >= 0i32;
                                v156
                            } else {
                                false
                            };
                            if v157 {
                                let v158: i32 = t_v23[v37 as usize].get();
                                let v159: bool = t_v17[v37 as usize].get();
                                let mut walkable: bool = if v159 {
                                    let v160: bool = t_v18[v37 as usize].get();
                                    let v161: bool = v160 == false;
                                    v161
                                } else {
                                    false
                                };
                                t_v30[v158 as usize].set(walkable);
                                let v163: bool = walkable == false;
                                let v165: bool = if v163 {
                                    true
                                } else {
                                    let v164: bool = t_v20[v37 as usize].get();
                                    v164
                                };
                                let v167: bool = if v165 {
                                    true
                                } else {
                                    let v166: bool = t_v21[v37 as usize].get();
                                    v166
                                };
                                t_v27[v158 as usize].set(v167);
                                let v168: bool = t_v19[v37 as usize].get();
                                t_v28[v158 as usize].set(v168);
                                let v169: bool = t_v20[v37 as usize].get();
                                t_v31[v158 as usize].set(v169);
                                let v170: bool = t_v21[v37 as usize].get();
                                t_v32[v158 as usize].set(v170);
                                let v171: i32 = t_v26[v37 as usize].get();
                                let v172: bool = v171 >= 3i32;
                                t_v33[v158 as usize].set(v172);
                                let v173: bool = t_v22[v37 as usize].get();
                                t_v34[v158 as usize].set(v173);
                                let v174: bool = kind == 14i32;
                                t_v35[v158 as usize].set(v174);
                                let mut attribute_speed: i32 = t_v24[v37 as usize].get();
                                let v176: bool = attribute_speed > 0i32;
                                let v178: i32 = if v176 {
                                    attribute_speed
                                } else {
                                    let v177: i32 = t_v25[v37 as usize].get();
                                    v177
                                };
                                let v179: bool = v178 == 100i32;
                                t_v29[v158 as usize].set(v179);
                                ()
                            }
                        }
                    };
                    let v180: i32 = v36.wrapping_add(1i32);
                    let v181: i32 = v37.wrapping_sub(1i32);
                    (v180, v181)
                } else {
                    let v182: i32 = v36.wrapping_add(1i32);
                    (v182, v37)
                }
            };
            (v36, v37) = (i_v185, depth);
            continue;
        }
        return ();
    }
}
fn fill_30(mut v0: &Rc<Vec<std::cell::Cell<u32>>>, mut v1: i32) -> () {
    loop {
        let mut v2: bool = v1 < 273i32;
        if v2 {
            v0[v1 as usize].set(0u32);
            let mut i: i32 = v1.wrapping_add(1i32);
            v1 = i;
            continue;
        }
        return ();
    }
}
fn row_bits_32(mut cells: &Rc<Vec<std::cell::Cell<bool>>>, mut row: i32, mut first: i32, mut v3: i32, mut v4: u32) -> u32 {
    loop {
        let v5: bool = v3 >= 32i32;
        if v5 {
            return v4;
        } else {
            let mut bit: i32 = v3.wrapping_add(1i32);
            let v7: i32 = first.wrapping_add(v3);
            let v8: bool = v7 < 91i32;
            let v12: bool = if v8 {
                let v9: i32 = row.wrapping_mul(91i32);
                let v10: i32 = v9.wrapping_add(v7);
                let v11: bool = cells[v10 as usize].get();
                v11
            } else {
                false
            };
            let v14: u32 = if v12 {
                let v13: u32 = 1u32.wrapping_shl((v3) as u32);
                v13
            } else {
                0u32
            };
            let mut acc: u32 = v4 | v14;
            (v3, v4) = (bit, acc);
            continue;
        }
    }
}
fn words_from_31(mut cells: &Rc<Vec<std::cell::Cell<bool>>>, mut words: &Rc<Vec<std::cell::Cell<u32>>>, mut v2: i32) -> () {
    loop {
        let mut v3: i32 = (words.len() as i32);
        let mut v4: bool = v2 < v3;
        if v4 {
            let mut row: i32 = v2.wrapping_div(3i32);
            let v6: i32 = v2.wrapping_rem(3i32);
            let mut first: i32 = v6.wrapping_mul(32i32);
            let mut bit: i32 = 0i32;
            let mut acc: u32 = 0u32;
            let v10: u32 = row_bits_32(cells, row, first, bit, acc);
            words[v2 as usize].set(v10);
            let mut cell: i32 = v2.wrapping_add(1i32);
            v2 = cell;
            continue;
        }
        return ();
    }
}
fn fill_34(mut v0: &Rc<RefCell<Vec<(i32, Rc<str>)>>>, mut v1: i32) -> () {
    loop {
        let mut v2: bool = v1 < 91i32;
        if v2 {
            let mut v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
            v0.borrow_mut()[v1 as usize] = (0i32, v3);
            let mut i: i32 = v1.wrapping_add(1i32);
            v1 = i;
            continue;
        }
        return ();
    }
}
fn fill_35(mut v0: &Rc<Vec<std::cell::Cell<u32>>>, mut v1: i32, mut v2: &Rc<RefCell<Vec<(i32, Rc<str>)>>>, mut v3: i32) -> () {
    loop {
        let mut v4: bool = v3 < 91i32;
        if v4 {
            let v5: i32 = v3.wrapping_mul(3i32);
            let v6: i32 = v5.wrapping_add(v1);
            let mut backend: u32 = v0[v6 as usize].get();
            let mut a: Rc<str> = Rc::<str>::from((backend).to_string());
            let v9: Rc<str> = string_concat(&[&*a, "u32"]);
            v2.borrow_mut()[v3 as usize] = (v3, v9);
            let mut i: i32 = v3.wrapping_add(1i32);
            v3 = i;
            continue;
        }
        return ();
    }
}
fn item_chain_37(mut items: &Rc<RefCell<Vec<(i32, Rc<str>)>>>, mut lo_v1: i32, mut hi: i32) -> Rc<str> {
    let mut v3: bool = lo_v1 == hi;
    if v3 {
        let (mut v4, mut v5): (i32, Rc<str>) = items.borrow()[lo_v1 as usize].clone();
        v5
    } else {
        let v6: i32 = lo_v1.wrapping_add(hi);
        let mut mid: i32 = v6.wrapping_div(2i32);
        let lo_v8: i32 = mid.wrapping_add(1i32);
        let (mut v9, mut v10): (i32, Rc<str>) = items.borrow()[lo_v8 as usize].clone();
        let mut backend: i32 = v9.wrapping_sub(1i32);
        let b_v12: Rc<str> = Rc::<str>::from((backend).to_string());
        let b_v14: Rc<str> = item_chain_37(items, lo_v1, mid);
        let b_v15: Rc<str> = item_chain_37(items, lo_v8, hi);
        let v20: Rc<str> = string_concat(&["if row <= ", &*b_v12, " then ", &*b_v14, " else ", &*b_v15]);
        v20
    }
}
fn fill_38(mut v0: i32, mut v1: &Rc<RefCell<Vec<(i32, Rc<str>)>>>, mut v2: i32) -> () {
    loop {
        let mut v3: bool = v2 < v0;
        if v3 {
            let mut v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
            v1.borrow_mut()[v2 as usize] = (0i32, v4);
            let mut i: i32 = v2.wrapping_add(1i32);
            v2 = i;
            continue;
        }
        return ();
    }
}
fn fill_40(mut v0: i32, mut v1: &Rc<RefCell<Vec<(i32, Rc<str>)>>>, mut v2: i32, mut v3: &Rc<RefCell<Vec<(i32, Rc<str>)>>>, mut v4: i32) -> () {
    loop {
        let v5: bool = v4 < v0;
        if v5 {
            let v6: i32 = v2.wrapping_add(v4);
            let (mut v7, mut v8): (i32, Rc<str>) = v1.borrow()[v6 as usize].clone();
            v3.borrow_mut()[v4 as usize] = (v7, v8);
            let mut i: i32 = v4.wrapping_add(1i32);
            v4 = i;
            continue;
        }
        return ();
    }
}
fn fill_39(mut v0: i32, mut a_v1: Rc<str>, mut v2: &Rc<RefCell<Vec<(i32, Rc<str>)>>>, mut v3: &Rc<RefCell<Vec<(i32, Rc<str>)>>>, mut backend_v4: i32) -> () {
    loop {
        let v5: bool = backend_v4 < v0;
        if v5 {
            let lo_v6: i32 = backend_v4.wrapping_mul(4i32);
            let v7: i32 = (v2.borrow().len() as i32);
            let v8: i32 = v7.wrapping_sub(lo_v6);
            let v9: bool = v8 < 4i32;
            let mut count: i32 = if v9 {
                v8
            } else {
                4i32
            };
            let mut x: Rc<RefCell<Vec<(i32, Rc<str>)>>> = Rc::new(RefCell::new(vec![<(i32, Rc<str>)>::default(); count as usize]));
            let i_v12: i32 = 0i32;
            fill_38(count, &x, i_v12);
            let i_v13: i32 = 0i32;
            fill_40(count, v2, lo_v6, &x, i_v13);
            let b_v15: Rc<str> = Rc::<str>::from((backend_v4).to_string());
            let b_v16: Rc<str> = string_concat(&[&*a_v1, "_", &*b_v15]);
            let lo_v17: i32 = 0i32;
            let v18: i32 = (x.borrow().len() as i32);
            let mut hi: i32 = v18.wrapping_sub(1i32);
            let b_v20: Rc<str> = item_chain_37(&x, lo_v17, hi);
            let backend_v22: Rc<str> = string_concat(&["let ", &*b_v16, " (row : i32) : u32 ="]);
            println!("{}", backend_v22);
            let backend_v23: Rc<str> = string_concat(&["    ", &*b_v20]);
            println!("{}", backend_v23);
            let (mut v24, mut v25): (i32, Rc<str>) = x.borrow()[0i32 as usize].clone();
            let v26: Rc<str> = string_concat(&[&*b_v16, " row"]);
            v3.borrow_mut()[backend_v4 as usize] = (v24, v26);
            let i_v27: i32 = backend_v4.wrapping_add(1i32);
            backend_v4 = i_v27;
            continue;
        }
        return ();
    }
}
fn emit_level_36(mut b_v0: Rc<str>, mut backend_v1: i32, mut items: Rc<RefCell<Vec<(i32, Rc<str>)>>>) -> () {
    loop {
        let mut v3: i32 = (items.borrow().len() as i32);
        let mut v4: bool = v3 <= 4i32;
        if v4 {
            let mut lo: i32 = 0i32;
            let mut hi: i32 = v3.wrapping_sub(1i32);
            let b_v7: Rc<str> = item_chain_37(&items, lo, hi);
            let backend_v9: Rc<str> = string_concat(&["let ", &*b_v0, " (row : i32) : u32 ="]);
            println!("{}", backend_v9);
            let backend_v10: Rc<str> = string_concat(&["    ", &*b_v7]);
            println!("{}", backend_v10);
            return ();
        } else {
            let mut level: i32 = backend_v1.wrapping_add(1i32);
            let v12: i32 = v3.wrapping_add(4i32);
            let v13: i32 = v12.wrapping_sub(1i32);
            let v14: i32 = v13.wrapping_div(4i32);
            let b_v16: Rc<str> = Rc::<str>::from((backend_v1).to_string());
            let v17: Rc<str> = string_concat(&[&*b_v0, "_", &*b_v16]);
            let mut x: Rc<RefCell<Vec<(i32, Rc<str>)>>> = Rc::new(RefCell::new(vec![<(i32, Rc<str>)>::default(); v14 as usize]));
            let i_v19: i32 = 0i32;
            fill_38(v14, &x, i_v19);
            let i_v20: i32 = 0i32;
            fill_39(v14, v17, &items, &x, i_v20);
            (backend_v1, items) = (level, x);
            continue;
        }
        return ();
    }
}
fn each_word_33(mut v0: &Rc<Vec<std::cell::Cell<u32>>>, mut backend: i32) -> () {
    loop {
        let mut v2: bool = backend < 3i32;
        if v2 {
            let mut b: Rc<str> = Rc::<str>::from((backend).to_string());
            let mut base: Rc<str> = string_concat(&["arena_spot_bits_", &*b]);
            let mut level: i32 = 0i32;
            let mut x: Rc<RefCell<Vec<(i32, Rc<str>)>>> = Rc::new(RefCell::new(vec![<(i32, Rc<str>)>::default(); 91i32 as usize]));
            let i_v7: i32 = 0i32;
            fill_34(&x, i_v7);
            let mut i_v8: i32 = 0i32;
            fill_35(v0, backend, &x, i_v8);
            emit_level_36(base, level, x);
            let mut word: i32 = backend.wrapping_add(1i32);
            backend = word;
            continue;
        }
        return ();
    }
}
fn outside_choice_41(mut outside_blocked: bool, mut backend_v1: i32) -> Rc<str> {
    let backend_v8: u32 = if outside_blocked {
        let mut v2: i32 = backend_v1.wrapping_mul(32i32);
        let mut valid: i32 = 91i32.wrapping_sub(v2);
        let mut v4: bool = valid >= 32i32;
        if v4 {
            4294967295u32
        } else {
            let v5: u32 = 1u32.wrapping_shl((valid) as u32);
            let v6: u32 = v5.wrapping_sub(1u32);
            v6
        }
    } else {
        0u32
    };
    let a_v9: Rc<str> = Rc::<str>::from((backend_v8).to_string());
    let mut value: Rc<str> = string_concat(&[&*a_v9, "u32"]);
    let v11: bool = backend_v1 == 2i32;
    if v11 {
        value
    } else {
        let b_v12: Rc<str> = Rc::<str>::from((backend_v1).to_string());
        let mut word: i32 = backend_v1.wrapping_add(1i32);
        let b_v15: Rc<str> = outside_choice_41(outside_blocked, word);
        let v20: Rc<str> = string_concat(&["if word = ", &*b_v12, " then ", &*value, " else ", &*b_v15]);
        v20
    }
}
fn word_choice_42(mut a_v0: Rc<str>, mut backend: i32) -> Rc<str> {
    let b_v3: Rc<str> = Rc::<str>::from((backend).to_string());
    let mut part: Rc<str> = string_concat(&[&*a_v0, "_", &*b_v3, " row"]);
    let v6: bool = backend == 2i32;
    if v6 {
        part
    } else {
        let mut word: i32 = backend.wrapping_add(1i32);
        let b_v9: Rc<str> = word_choice_42(a_v0, word);
        let v14: Rc<str> = string_concat(&["if word = ", &*b_v3, " then ", &*part, " else ", &*b_v9]);
        v14
    }
}
fn each_word_43(mut v0: &Rc<Vec<std::cell::Cell<u32>>>, mut backend: i32) -> () {
    loop {
        let mut v2: bool = backend < 3i32;
        if v2 {
            let mut b: Rc<str> = Rc::<str>::from((backend).to_string());
            let mut base: Rc<str> = string_concat(&["arena_road_bits_", &*b]);
            let mut level: i32 = 0i32;
            let mut x: Rc<RefCell<Vec<(i32, Rc<str>)>>> = Rc::new(RefCell::new(vec![<(i32, Rc<str>)>::default(); 91i32 as usize]));
            let i_v7: i32 = 0i32;
            fill_34(&x, i_v7);
            let mut i_v8: i32 = 0i32;
            fill_35(v0, backend, &x, i_v8);
            emit_level_36(base, level, x);
            let mut word: i32 = backend.wrapping_add(1i32);
            backend = word;
            continue;
        }
        return ();
    }
}
fn each_word_44(mut v0: &Rc<Vec<std::cell::Cell<u32>>>, mut backend: i32) -> () {
    loop {
        let mut v2: bool = backend < 3i32;
        if v2 {
            let mut b: Rc<str> = Rc::<str>::from((backend).to_string());
            let mut base: Rc<str> = string_concat(&["arena_sight_bits_", &*b]);
            let mut level: i32 = 0i32;
            let mut x: Rc<RefCell<Vec<(i32, Rc<str>)>>> = Rc::new(RefCell::new(vec![<(i32, Rc<str>)>::default(); 91i32 as usize]));
            let i_v7: i32 = 0i32;
            fill_34(&x, i_v7);
            let mut i_v8: i32 = 0i32;
            fill_35(v0, backend, &x, i_v8);
            emit_level_36(base, level, x);
            let mut word: i32 = backend.wrapping_add(1i32);
            backend = word;
            continue;
        }
        return ();
    }
}
fn last_of_47(mut cells: &Rc<Vec<std::cell::Cell<bool>>>, mut row: i32, mut v2: i32) -> i32 {
    loop {
        let mut column: i32 = v2.wrapping_add(1i32);
        let mut v4: bool = column < 91i32;
        let v8: bool = if v4 {
            let v5: i32 = row.wrapping_mul(91i32);
            let v6: i32 = v5.wrapping_add(column);
            let v7: bool = cells[v6 as usize].get();
            v7
        } else {
            false
        };
        if v8 {
            v2 = column;
            continue;
        } else {
            return v2;
        }
    }
}
fn spans_from_46(mut cells: &Rc<Vec<std::cell::Cell<bool>>>, mut row: i32, mut column_v2: i32, mut a_v3: Rc<str>) -> Rc<str> {
    loop {
        let mut v4: bool = column_v2 >= 91i32;
        if v4 {
            return a_v3;
        } else {
            let v5: bool = column_v2 < 91i32;
            let v9: bool = if v5 {
                let v6: i32 = row.wrapping_mul(91i32);
                let v7: i32 = v6.wrapping_add(column_v2);
                let v8: bool = cells[v7 as usize].get();
                v8
            } else {
                false
            };
            let v10: bool = v9 == false;
            let (mut column_v49, mut text): (i32, Rc<str>) = if v10 {
                let v11: i32 = column_v2.wrapping_add(1i32);
                (v11, a_v3)
            } else {
                let mut last: i32 = last_of_47(cells, row, column_v2);
                let v13: i32 = last.wrapping_add(1i32);
                let v14: bool = last == column_v2;
                let b_v44: Rc<str> = if v14 {
                    let backend_v15: i32 = column_v2.wrapping_sub(45i32);
                    let v16: bool = backend_v15 < 0i32;
                    let b_v22: Rc<str> = if v16 {
                        let backend_v17: i32 = backend_v15.wrapping_neg();
                        let b_v18: Rc<str> = Rc::<str>::from((backend_v17).to_string());
                        let v20: Rc<str> = string_concat(&["(0 - ", &*b_v18, ")"]);
                        v20
                    } else {
                        let v21: Rc<str> = Rc::<str>::from((backend_v15).to_string());
                        v21
                    };
                    let v23: Rc<str> = string_concat(&["dx = ", &*b_v22]);
                    v23
                } else {
                    let backend_v24: i32 = column_v2.wrapping_sub(45i32);
                    let v25: bool = backend_v24 < 0i32;
                    let b_v31: Rc<str> = if v25 {
                        let backend_v26: i32 = backend_v24.wrapping_neg();
                        let b_v27: Rc<str> = Rc::<str>::from((backend_v26).to_string());
                        let v29: Rc<str> = string_concat(&["(0 - ", &*b_v27, ")"]);
                        v29
                    } else {
                        let v30: Rc<str> = Rc::<str>::from((backend_v24).to_string());
                        v30
                    };
                    let a_v33: Rc<str> = string_concat(&["(dx >= ", &*b_v31, " && dx <= "]);
                    let backend_v34: i32 = last.wrapping_sub(45i32);
                    let v35: bool = backend_v34 < 0i32;
                    let b_v41: Rc<str> = if v35 {
                        let backend_v36: i32 = backend_v34.wrapping_neg();
                        let b_v37: Rc<str> = Rc::<str>::from((backend_v36).to_string());
                        let v39: Rc<str> = string_concat(&["(0 - ", &*b_v37, ")"]);
                        v39
                    } else {
                        let v40: Rc<str> = Rc::<str>::from((backend_v34).to_string());
                        v40
                    };
                    let v43: Rc<str> = string_concat(&[&*a_v33, &*b_v41, ")"]);
                    v43
                };
                let v45: bool = &*a_v3 == "";
                let v48: Rc<str> = if v45 {
                    b_v44
                } else {
                    let v47: Rc<str> = string_concat(&[&*a_v3, " || ", &*b_v44]);
                    v47
                };
                (v13, v48)
            };
            (column_v2, a_v3) = (column_v49, text);
            continue;
        }
    }
}
fn span_rows_from_45(mut cells: &Rc<Vec<std::cell::Cell<bool>>>, mut row_v1: i32, mut v2: i32) -> i32 {
    loop {
        let mut v3: bool = row_v1 >= 91i32;
        if v3 {
            return v2;
        } else {
            let row_v4: i32 = row_v1.wrapping_add(1i32);
            let mut column: i32 = 0i32;
            let mut text: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
            let v7: Rc<str> = spans_from_46(cells, row_v1, column, text);
            let v8: bool = &*v7 == "";
            let mut count: i32 = if v8 {
                v2
            } else {
                let v9: i32 = v2.wrapping_add(1i32);
                v9
            };
            (row_v1, v2) = (row_v4, count);
            continue;
        }
    }
}
fn span_row_from_49(mut cells: &Rc<Vec<std::cell::Cell<bool>>>, mut row_v1: i32, mut n_v2: i32) -> i32 {
    loop {
        let mut column: i32 = 0i32;
        let mut text: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
        let v5: Rc<str> = spans_from_46(cells, row_v1, column, text);
        let v6: bool = &*v5 == "";
        if v6 {
            let row_v7: i32 = row_v1.wrapping_add(1i32);
            row_v1 = row_v7;
            continue;
        } else {
            let v9: bool = n_v2 == 0i32;
            if v9 {
                return row_v1;
            } else {
                let row_v10: i32 = row_v1.wrapping_add(1i32);
                let n_v11: i32 = n_v2.wrapping_sub(1i32);
                (row_v1, n_v2) = (row_v10, n_v11);
                continue;
            }
        }
    }
}
fn fill_48(mut v0: i32, mut cells: &Rc<Vec<std::cell::Cell<bool>>>, mut v2: &Rc<RefCell<Vec<(i32, Rc<str>)>>>, mut n: i32) -> () {
    loop {
        let mut v4: bool = n < v0;
        if v4 {
            let row_v5: i32 = 0i32;
            let row_v6: i32 = span_row_from_49(cells, row_v5, n);
            let mut column: i32 = 0i32;
            let mut text: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
            let v9: Rc<str> = spans_from_46(cells, row_v6, column, text);
            v2.borrow_mut()[n as usize] = (row_v6, v9);
            let mut i: i32 = n.wrapping_add(1i32);
            n = i;
            continue;
        }
        return ();
    }
}
fn fill_50(mut v0: i32, mut v1: &Rc<RefCell<Vec<(i32, Rc<str>)>>>, mut v2: &Rc<RefCell<Vec<(i32, Rc<str>)>>>, mut v3: i32) -> () {
    loop {
        let mut v4: bool = v3 < v0;
        if v4 {
            let (mut backend_v5, mut v6): (i32, Rc<str>) = v1.borrow()[v3 as usize].clone();
            let (mut v7, mut b_v8): (i32, Rc<str>) = v1.borrow()[v3 as usize].clone();
            let v9: i32 = (b_v8.clone().len() as i32);
            let v10: bool = v9 <= 100i32;
            let v17: Rc<str> = if v10 {
                b_v8
            } else {
                let b_v11: Rc<str> = Rc::<str>::from((backend_v5).to_string());
                let mut helper: Rc<str> = string_concat(&["arena_protection_zone_dy", &*b_v11]);
                let backend_v14: Rc<str> = string_concat(&["let ", &*helper, " (dx : i32) : bool ="]);
                println!("{}", backend_v14);
                let backend_v15: Rc<str> = string_concat(&["    ", &*b_v8]);
                println!("{}", backend_v15);
                let v16: Rc<str> = string_concat(&[&*helper, " dx"]);
                v16
            };
            v2.borrow_mut()[v3 as usize] = (backend_v5, v17);
            let mut i: i32 = v3.wrapping_add(1i32);
            v3 = i;
            continue;
        }
        return ();
    }
}
fn zone_end_52(mut clauses: &Rc<RefCell<Vec<(i32, Rc<str>)>>>, mut v1: i32, mut v2: i32) -> i32 {
    let clauses_ref = clauses.borrow();
    loop {
        let mut next: i32 = v1.wrapping_add(1i32);
        let mut v4: i32 = (clauses_ref.len() as i32);
        let v5: bool = next >= v4;
        let v12: bool = if v5 {
            true
        } else {
            let (mut v6, mut v7): (i32, Rc<str>) = clauses_ref[next as usize].clone();
            let v8: i32 = (v7.len() as i32);
            let v9: i32 = v8.wrapping_add(20i32);
            let v10: i32 = v2.wrapping_add(v9);
            let v11: bool = v10 > 150i32;
            v11
        };
        if v12 {
            return v1;
        } else {
            let (mut v13, mut v14): (i32, Rc<str>) = clauses_ref[next as usize].clone();
            let v15: i32 = (v14.len() as i32);
            let v16: i32 = v15.wrapping_add(20i32);
            let mut used: i32 = v2.wrapping_add(v16);
            (v1, v2) = (next, used);
            continue;
        }
    }
}
fn build_53(mut v0: &Rc<RefCell<Vec<(i32, Rc<str>)>>>, mut v1: i32, mut v2: i32, mut b_v3: Rc<str>) -> Rc<str> {
    let v0_ref = v0.borrow();
    loop {
        let mut v4: bool = v2 < v1;
        if v4 {
            return b_v3;
        } else {
            let mut i: i32 = v2.wrapping_sub(1i32);
            let (mut v6, mut v7): (i32, Rc<str>) = v0_ref[v2 as usize].clone();
            let backend_v8: i32 = v6.wrapping_sub(45i32);
            let v9: bool = backend_v8 < 0i32;
            let b_v15: Rc<str> = if v9 {
                let backend_v10: i32 = backend_v8.wrapping_neg();
                let b_v11: Rc<str> = Rc::<str>::from((backend_v10).to_string());
                let v13: Rc<str> = string_concat(&["(0 - ", &*b_v11, ")"]);
                v13
            } else {
                let v14: Rc<str> = Rc::<str>::from((backend_v8).to_string());
                v14
            };
            let (mut v17, mut b_v18): (i32, Rc<str>) = v0_ref[v2 as usize].clone();
            let mut text: Rc<str> = string_concat(&["if dy = ", &*b_v15, " then ", &*b_v18, " else ", &*b_v3]);
            (v2, b_v3) = (i, text);
            continue;
        }
    }
}
fn emit_zone_from_51(mut name: Rc<str>, mut clauses: &Rc<RefCell<Vec<(i32, Rc<str>)>>>, mut hi_v2: i32, mut backend_v3: i32) -> () {
    let mut v4: i32 = (clauses.borrow().len() as i32);
    let v5: bool = hi_v2 < v4;
    if v5 {
        let (mut v6, mut v7): (i32, Rc<str>) = clauses.borrow()[hi_v2 as usize].clone();
        let v8: i32 = (v7.len() as i32);
        let mut used: i32 = v8.wrapping_add(20i32);
        let hi_v10: i32 = zone_end_52(clauses, hi_v2, used);
        let mut lo: i32 = hi_v10.wrapping_add(1i32);
        let mut k: i32 = backend_v3.wrapping_add(1i32);
        emit_zone_from_51(name.clone(), clauses, lo, k);
        let v13: bool = backend_v3 == 0i32;
        let b_v17: Rc<str> = if v13 {
            name.clone()
        } else {
            let b_v15: Rc<str> = Rc::<str>::from((backend_v3).to_string());
            let v16: Rc<str> = string_concat(&[&*name, "_", &*b_v15]);
            v16
        };
        let v18: bool = lo >= v4;
        let mut text: Rc<str> = if v18 {
            let v19: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("false"); } LIT.with(|lit| lit.clone()) };
            v19
        } else {
            let v20: bool = k == 0i32;
            let a_v24: Rc<str> = if v20 {
                name
            } else {
                let b_v22: Rc<str> = Rc::<str>::from((k).to_string());
                let v23: Rc<str> = string_concat(&[&*name, "_", &*b_v22]);
                v23
            };
            let v25: Rc<str> = string_concat(&[&*a_v24, " dx dy"]);
            v25
        };
        let b_v27: Rc<str> = build_53(clauses, hi_v2, hi_v10, text);
        let backend_v29: Rc<str> = string_concat(&["let ", &*b_v17, " (dx : i32) (dy : i32) : bool ="]);
        println!("{}", backend_v29);
        let backend_v30: Rc<str> = string_concat(&["    ", &*b_v27]);
        println!("{}", backend_v30);
        ()
    }
}
fn pad_55(mut b: Rc<str>) -> Rc<str> {
    loop {
        let mut v1: i32 = (b.clone().len() as i32);
        let mut v2: bool = v1 >= 4i32;
        if v2 {
            return b;
        } else {
            let mut text: Rc<str> = string_concat(&[" ", &*b]);
            b = text;
            continue;
        }
    }
}
fn marks_from_56(mut cells: &Rc<Vec<std::cell::Cell<bool>>>, mut row: i32, mut v2: i32, mut a: Rc<str>) -> Rc<str> {
    loop {
        let mut v4: bool = v2 >= 91i32;
        if v4 {
            return a;
        } else {
            let mut column: i32 = v2.wrapping_add(1i32);
            let v6: bool = v2 < 91i32;
            let v10: bool = if v6 {
                let v7: i32 = row.wrapping_mul(91i32);
                let v8: i32 = v7.wrapping_add(v2);
                let v9: bool = cells[v8 as usize].get();
                v9
            } else {
                false
            };
            let mut b: Rc<str> = if v10 {
                let v11: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("."); } LIT.with(|lit| lit.clone()) };
                v11
            } else {
                let v12: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("#"); } LIT.with(|lit| lit.clone()) };
                v12
            };
            let mut text: Rc<str> = string_concat(&[&*a, &*b]);
            (v2, a) = (column, text);
            continue;
        }
    }
}
fn dump_rows_54(mut cells: &Rc<Vec<std::cell::Cell<bool>>>, mut row_v1: i32) -> () {
    loop {
        let mut v2: bool = row_v1 < 91i32;
        if v2 {
            let backend_v3: i32 = row_v1.wrapping_sub(45i32);
            let mut v4: bool = backend_v3 < 0i32;
            let mut digits: Rc<str> = if v4 {
                let backend_v5: i32 = backend_v3.wrapping_neg();
                let b_v6: Rc<str> = Rc::<str>::from((backend_v5).to_string());
                let v7: Rc<str> = string_concat(&["-", &*b_v6]);
                v7
            } else {
                let b_v8: Rc<str> = Rc::<str>::from((backend_v3).to_string());
                let v9: Rc<str> = string_concat(&["+", &*b_v8]);
                v9
            };
            let a_v11: Rc<str> = pad_55(digits);
            let mut column: i32 = 0i32;
            let mut text: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
            let b_v15: Rc<str> = marks_from_56(cells, row_v1, column, text);
            let backend_v16: Rc<str> = string_concat(&[&*a_v11, " ", &*b_v15]);
            println!("{}", backend_v16);
            let row_v17: i32 = row_v1.wrapping_add(1i32);
            row_v1 = row_v17;
            continue;
        }
        return ();
    }
}
fn exit_count_57(mut exits: &Rc<Vec<std::cell::Cell<bool>>>, mut v1: i32, mut v2: i32) -> i32 {
    loop {
        let mut v3: bool = v1 >= 65536i32;
        if v3 {
            return v2;
        } else {
            let mut identity: i32 = v1.wrapping_add(1i32);
            let v5: bool = exits[v1 as usize].get();
            let mut total: i32 = if v5 {
                let v6: i32 = v2.wrapping_add(1i32);
                v6
            } else {
                v2
            };
            (v1, v2) = (identity, total);
            continue;
        }
    }
}
fn listed_rows_59(mut cells: &Rc<Vec<std::cell::Cell<bool>>>, mut b_v1: Rc<str>, mut column: i32, mut v3: i32) -> () {
    loop {
        let mut v4: bool = v3 < 91i32;
        if v4 {
            let v5: bool = column < 91i32;
            let v9: bool = if v5 {
                let v6: i32 = v3.wrapping_mul(91i32);
                let v7: i32 = v6.wrapping_add(column);
                let v8: bool = cells[v7 as usize].get();
                v8
            } else {
                false
            };
            if v9 {
                let backend_v10: i32 = 1888i32.wrapping_add(column);
                let backend_v11: i32 = 1305i32.wrapping_add(v3);
                let a_v12: Rc<str> = Rc::<str>::from((backend_v10).to_string());
                let b_v14: Rc<str> = Rc::<str>::from((backend_v11).to_string());
                let backend_v17: Rc<str> = string_concat(&[&*a_v12, ",", &*b_v14, " ", &*b_v1]);
                println!("{}", backend_v17);
                ()
            };
            let mut row: i32 = v3.wrapping_add(1i32);
            v3 = row;
            continue;
        }
        return ();
    }
}
fn listed_columns_58(mut cells: &Rc<Vec<std::cell::Cell<bool>>>, mut label: Rc<str>, mut column_v2: i32) -> () {
    loop {
        let mut v3: bool = column_v2 < 91i32;
        if v3 {
            let mut row: i32 = 0i32;
            listed_rows_59(cells, label.clone(), column_v2, row);
            let column_v5: i32 = column_v2.wrapping_add(1i32);
            column_v2 = column_v5;
            continue;
        }
        return ();
    }
}
fn any_from_60(mut cells: &Rc<Vec<std::cell::Cell<bool>>>, mut v1: i32) -> bool {
    loop {
        let mut v2: i32 = (cells.len() as i32);
        let mut v3: bool = v1 >= v2;
        if v3 {
            return false;
        } else {
            let mut v4: bool = cells[v1 as usize].get();
            if v4 {
                return true;
            } else {
                let mut i: i32 = v1.wrapping_add(1i32);
                v1 = i;
                continue;
            }
        }
    }
}
fn spiral_main() -> i32 {
    let var_v0: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_MAP_APPEARANCES"); } LIT.with(|lit| lit.clone()) };
    let backend_v1: Rc<str> = get_environment_variable_0(var_v0);
    let mut v3: Result<Vec<u8>, std::io::Error> = std::fs::read(&*backend_v1);
    let backend_v5: Vec<u8> = v3.unwrap();
    let vec_v6: Vec<u8> = method1(backend_v5);
    let v7: Rc<RefCell<Vec<u8>>> = SpiralArray::sa_from_vec(vec_v6);
    let words_v8: Rc<Vec<std::cell::Cell<u32>>> = Rc::new(vec![std::cell::Cell::new(<u32>::default()); 2048i32 as usize]);
    let i_v9: i32 = 0i32;
    zero_from_2(&words_v8, i_v9);
    let words_v10: Rc<Vec<std::cell::Cell<u32>>> = Rc::new(vec![std::cell::Cell::new(<u32>::default()); 2048i32 as usize]);
    let i_v11: i32 = 0i32;
    zero_from_2(&words_v10, i_v11);
    let words_v12: Rc<Vec<std::cell::Cell<u32>>> = Rc::new(vec![std::cell::Cell::new(<u32>::default()); 2048i32 as usize]);
    let i_v13: i32 = 0i32;
    zero_from_2(&words_v12, i_v13);
    let x_v14: Rc<Vec<std::cell::Cell<i32>>> = Rc::new(vec![std::cell::Cell::new(<i32>::default()); 65536i32 as usize]);
    let i_v15: i32 = 0i32;
    fill_3(&x_v14, i_v15);
    let words_v16: Rc<Vec<std::cell::Cell<u32>>> = Rc::new(vec![std::cell::Cell::new(<u32>::default()); 2048i32 as usize]);
    let i_v17: i32 = 0i32;
    zero_from_2(&words_v16, i_v17);
    let v18: i32 = (v7.borrow().len() as i32);
    let i_v19: i32 = 0i32;
    next_4(&v7, v18, &v7, &words_v8, &words_v10, &words_v12, &x_v14, &words_v16, i_v19);
    let mut kinds_row: Rc<RefCell<Vec<(Rc<Vec<std::cell::Cell<u32>>>, i32, Rc<Vec<std::cell::Cell<u32>>>, i32, Rc<Vec<std::cell::Cell<u32>>>, i32, Rc<Vec<std::cell::Cell<i32>>>, Rc<Vec<std::cell::Cell<u32>>>, i32)>>> = Rc::new(RefCell::new(vec![(words_v8, 65536i32, words_v10, 65536i32, words_v12, 65536i32, x_v14, words_v16, 65536i32)]));
    let (mut v21, mut v22, mut marks_v23, mut marks_v24, mut v25, mut v26, mut v27, mut v28, mut v29): (Rc<Vec<std::cell::Cell<u32>>>, i32, Rc<Vec<std::cell::Cell<u32>>>, i32, Rc<Vec<std::cell::Cell<u32>>>, i32, Rc<Vec<std::cell::Cell<i32>>>, Rc<Vec<std::cell::Cell<u32>>>, i32) = kinds_row.borrow()[0i32 as usize].clone();
    let var_v30: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_MAP_ITEMS"); } LIT.with(|lit| lit.clone()) };
    let backend_v31: Rc<str> = get_environment_variable_0(var_v30);
    let v33: Result<Vec<u8>, std::io::Error> = std::fs::read(&*backend_v31);
    let backend_v35: Vec<u8> = v33.unwrap();
    let vec_v36: Vec<u8> = method1(backend_v35);
    let s_v37: Rc<RefCell<Vec<u8>>> = SpiralArray::sa_from_vec(vec_v36);
    let x_v38: Rc<Vec<std::cell::Cell<bool>>> = Rc::new(vec![std::cell::Cell::new(<bool>::default()); 65536i32 as usize]);
    let value_v39: bool = false;
    let i_v40: i32 = 0i32;
    fill_from_10(&x_v38, value_v39, i_v40);
    let v41: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("<item"); } LIT.with(|lit| lit.clone()) };
    let s_v42: Rc<RefCell<Vec<u8>>> = Rc::new(RefCell::new(v41.as_bytes().to_vec()));
    let v43: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("</item>"); } LIT.with(|lit| lit.clone()) };
    let s_v44: Rc<RefCell<Vec<u8>>> = Rc::new(RefCell::new(v43.as_bytes().to_vec()));
    let v45: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("key=\"floorchange\""); } LIT.with(|lit| lit.clone()) };
    let s_v46: Rc<RefCell<Vec<u8>>> = Rc::new(RefCell::new(v45.as_bytes().to_vec()));
    let v47: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("id=\""); } LIT.with(|lit| lit.clone()) };
    let s_v48: Rc<RefCell<Vec<u8>>> = Rc::new(RefCell::new(v47.as_bytes().to_vec()));
    let v49: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("fromid=\""); } LIT.with(|lit| lit.clone()) };
    let s_v50: Rc<RefCell<Vec<u8>>> = Rc::new(RefCell::new(v49.as_bytes().to_vec()));
    let v51: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("toid=\""); } LIT.with(|lit| lit.clone()) };
    let s_v52: Rc<RefCell<Vec<u8>>> = Rc::new(RefCell::new(v51.as_bytes().to_vec()));
    let from_v53: i32 = 0i32;
    items_from_11(&s_v37, &x_v38, &s_v42, &s_v44, &s_v46, &s_v48, &s_v50, &s_v52, from_v53);
    let x_v54: Rc<Vec<std::cell::Cell<bool>>> = Rc::new(vec![std::cell::Cell::new(<bool>::default()); 65536i32 as usize]);
    let value_v55: bool = false;
    let i_v56: i32 = 0i32;
    fill_from_10(&x_v54, value_v55, i_v56);
    let s_v57: Rc<RefCell<Vec<u8>>> = Rc::new(RefCell::new(v41.as_bytes().to_vec()));
    let s_v58: Rc<RefCell<Vec<u8>>> = Rc::new(RefCell::new(v43.as_bytes().to_vec()));
    let v59: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("value=\"teleport\""); } LIT.with(|lit| lit.clone()) };
    let s_v60: Rc<RefCell<Vec<u8>>> = Rc::new(RefCell::new(v59.as_bytes().to_vec()));
    let s_v61: Rc<RefCell<Vec<u8>>> = Rc::new(RefCell::new(v47.as_bytes().to_vec()));
    let s_v62: Rc<RefCell<Vec<u8>>> = Rc::new(RefCell::new(v49.as_bytes().to_vec()));
    let s_v63: Rc<RefCell<Vec<u8>>> = Rc::new(RefCell::new(v51.as_bytes().to_vec()));
    let from_v64: i32 = 0i32;
    items_from_11(&s_v37, &x_v54, &s_v57, &s_v58, &s_v60, &s_v61, &s_v62, &s_v63, from_v64);
    let x_v65: Rc<Vec<std::cell::Cell<bool>>> = Rc::new(vec![std::cell::Cell::new(<bool>::default()); 65536i32 as usize]);
    let value_v66: bool = false;
    let i_v67: i32 = 0i32;
    fill_from_10(&x_v65, value_v66, i_v67);
    let s_v68: Rc<RefCell<Vec<u8>>> = Rc::new(RefCell::new(v41.as_bytes().to_vec()));
    let s_v69: Rc<RefCell<Vec<u8>>> = Rc::new(RefCell::new(v43.as_bytes().to_vec()));
    let v70: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("key=\"blockProjectile\" value=\"1\""); } LIT.with(|lit| lit.clone()) };
    let s_v71: Rc<RefCell<Vec<u8>>> = Rc::new(RefCell::new(v70.as_bytes().to_vec()));
    let s_v72: Rc<RefCell<Vec<u8>>> = Rc::new(RefCell::new(v47.as_bytes().to_vec()));
    let s_v73: Rc<RefCell<Vec<u8>>> = Rc::new(RefCell::new(v49.as_bytes().to_vec()));
    let s_v74: Rc<RefCell<Vec<u8>>> = Rc::new(RefCell::new(v51.as_bytes().to_vec()));
    let from_v75: i32 = 0i32;
    items_from_11(&s_v37, &x_v65, &s_v68, &s_v69, &s_v71, &s_v72, &s_v73, &s_v74, from_v75);
    let identity_v76: i32 = 0i32;
    merge_from_18(&marks_v23, marks_v24, &x_v65, identity_v76);
    let var_v77: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_MAP_OTBM"); } LIT.with(|lit| lit.clone()) };
    let backend_v78: Rc<str> = get_environment_variable_0(var_v77);
    let v80: Result<Vec<u8>, std::io::Error> = std::fs::read(&*backend_v78);
    let backend_v82: Vec<u8> = v80.unwrap();
    let vec_v83: Vec<u8> = method1(backend_v82);
    let m_v84: Rc<RefCell<Vec<u8>>> = SpiralArray::sa_from_vec(vec_v83);
    let (mut m_v85, mut m_v86, mut m_v87, mut m_v88, mut m_v89, mut m_v90, mut m_v91, mut m_v92, mut m_v93): (Rc<Vec<std::cell::Cell<u32>>>, i32, Rc<Vec<std::cell::Cell<u32>>>, i32, Rc<Vec<std::cell::Cell<u32>>>, i32, Rc<Vec<std::cell::Cell<i32>>>, Rc<Vec<std::cell::Cell<u32>>>, i32) = kinds_row.borrow()[0i32 as usize].clone();
    let x_v94: Rc<Vec<std::cell::Cell<i32>>> = Rc::new(vec![std::cell::Cell::new(<i32>::default()); 256i32 as usize]);
    let i_v95: i32 = 0i32;
    fill_19(&x_v94, i_v95);
    let x_v96: Rc<Vec<std::cell::Cell<i32>>> = Rc::new(vec![std::cell::Cell::new(<i32>::default()); 256i32 as usize]);
    let i_v97: i32 = 0i32;
    fill_19(&x_v96, i_v97);
    let x_v98: Rc<Vec<std::cell::Cell<i32>>> = Rc::new(vec![std::cell::Cell::new(<i32>::default()); 256i32 as usize]);
    let i_v99: i32 = 0i32;
    fill_19(&x_v98, i_v99);
    let x_v100: Rc<Vec<std::cell::Cell<i32>>> = Rc::new(vec![std::cell::Cell::new(<i32>::default()); 256i32 as usize]);
    let i_v101: i32 = 0i32;
    fill_19(&x_v100, i_v101);
    let x_v102: Rc<Vec<std::cell::Cell<i32>>> = Rc::new(vec![std::cell::Cell::new(<i32>::default()); 256i32 as usize]);
    let i_v103: i32 = 0i32;
    fill_20(&x_v102, i_v103);
    let x_v104: Rc<Vec<std::cell::Cell<bool>>> = Rc::new(vec![std::cell::Cell::new(<bool>::default()); 256i32 as usize]);
    let i_v105: i32 = 0i32;
    fill_21(&x_v104, i_v105);
    let x_v106: Rc<Vec<std::cell::Cell<bool>>> = Rc::new(vec![std::cell::Cell::new(<bool>::default()); 256i32 as usize]);
    let i_v107: i32 = 0i32;
    fill_21(&x_v106, i_v107);
    let x_v108: Rc<Vec<std::cell::Cell<bool>>> = Rc::new(vec![std::cell::Cell::new(<bool>::default()); 256i32 as usize]);
    let i_v109: i32 = 0i32;
    fill_21(&x_v108, i_v109);
    let x_v110: Rc<Vec<std::cell::Cell<bool>>> = Rc::new(vec![std::cell::Cell::new(<bool>::default()); 256i32 as usize]);
    let i_v111: i32 = 0i32;
    fill_21(&x_v110, i_v111);
    let x_v112: Rc<Vec<std::cell::Cell<bool>>> = Rc::new(vec![std::cell::Cell::new(<bool>::default()); 256i32 as usize]);
    let i_v113: i32 = 0i32;
    fill_21(&x_v112, i_v113);
    let x_v114: Rc<Vec<std::cell::Cell<bool>>> = Rc::new(vec![std::cell::Cell::new(<bool>::default()); 256i32 as usize]);
    let i_v115: i32 = 0i32;
    fill_21(&x_v114, i_v115);
    let x_v116: Rc<Vec<std::cell::Cell<i32>>> = Rc::new(vec![std::cell::Cell::new(<i32>::default()); 256i32 as usize]);
    let i_v117: i32 = 0i32;
    fill_20(&x_v116, i_v117);
    let x_v118: Rc<Vec<std::cell::Cell<i32>>> = Rc::new(vec![std::cell::Cell::new(<i32>::default()); 256i32 as usize]);
    let i_v119: i32 = 0i32;
    fill_19(&x_v118, i_v119);
    let x_v120: Rc<Vec<std::cell::Cell<i32>>> = Rc::new(vec![std::cell::Cell::new(<i32>::default()); 256i32 as usize]);
    let i_v121: i32 = 0i32;
    fill_19(&x_v120, i_v121);
    let x_v122: Rc<Vec<std::cell::Cell<i32>>> = Rc::new(vec![std::cell::Cell::new(<i32>::default()); 256i32 as usize]);
    let i_v123: i32 = 0i32;
    fill_19(&x_v122, i_v123);
    let x_v124: Rc<Vec<std::cell::Cell<bool>>> = Rc::new(vec![std::cell::Cell::new(<bool>::default()); 8281i32 as usize]);
    let i_v125: i32 = 0i32;
    fill_22(&x_v124, i_v125);
    let x_v126: Rc<Vec<std::cell::Cell<bool>>> = Rc::new(vec![std::cell::Cell::new(<bool>::default()); 8281i32 as usize]);
    let i_v127: i32 = 0i32;
    fill_23(&x_v126, i_v127);
    let x_v128: Rc<Vec<std::cell::Cell<bool>>> = Rc::new(vec![std::cell::Cell::new(<bool>::default()); 8281i32 as usize]);
    let i_v129: i32 = 0i32;
    fill_23(&x_v128, i_v129);
    let x_v130: Rc<Vec<std::cell::Cell<bool>>> = Rc::new(vec![std::cell::Cell::new(<bool>::default()); 8281i32 as usize]);
    let i_v131: i32 = 0i32;
    fill_23(&x_v130, i_v131);
    let x_v132: Rc<Vec<std::cell::Cell<bool>>> = Rc::new(vec![std::cell::Cell::new(<bool>::default()); 8281i32 as usize]);
    let i_v133: i32 = 0i32;
    fill_23(&x_v132, i_v133);
    let x_v134: Rc<Vec<std::cell::Cell<bool>>> = Rc::new(vec![std::cell::Cell::new(<bool>::default()); 8281i32 as usize]);
    let i_v135: i32 = 0i32;
    fill_23(&x_v134, i_v135);
    let x_v136: Rc<Vec<std::cell::Cell<bool>>> = Rc::new(vec![std::cell::Cell::new(<bool>::default()); 8281i32 as usize]);
    let i_v137: i32 = 0i32;
    fill_23(&x_v136, i_v137);
    let x_v138: Rc<Vec<std::cell::Cell<bool>>> = Rc::new(vec![std::cell::Cell::new(<bool>::default()); 8281i32 as usize]);
    let i_v139: i32 = 0i32;
    fill_23(&x_v138, i_v139);
    let x_v140: Rc<Vec<std::cell::Cell<bool>>> = Rc::new(vec![std::cell::Cell::new(<bool>::default()); 8281i32 as usize]);
    let i_v141: i32 = 0i32;
    fill_23(&x_v140, i_v141);
    let i_v142: i32 = 4i32;
    let mut depth: i32 = -1i32;
    walk_from_24(&m_v84, &m_v85, m_v86, &m_v87, m_v88, &m_v89, m_v90, &m_v91, &m_v92, m_v93, &x_v38, &x_v54, &x_v94, &x_v96, &x_v98, &x_v100, &x_v102, &x_v104, &x_v106, &x_v108, &x_v110, &x_v112, &x_v114, &x_v116, &x_v118, &x_v120, &x_v122, &x_v124, &x_v126, &x_v128, &x_v130, &x_v132, &x_v134, &x_v136, &x_v138, &x_v140, i_v142, depth);
    let v144: Rc<RefCell<Vec<(Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>)>>> = Rc::new(RefCell::new(vec![(x_v124, x_v126, x_v128, x_v130, x_v132, x_v134, x_v136, x_v138, x_v140)]));
    let (mut grid_v145, mut grid_v146, mut grid_v147, mut grid_v148, mut grid_v149, mut grid_v150, mut grid_v151, mut grid_v152, mut grid_v153): (Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>, Rc<Vec<std::cell::Cell<bool>>>) = v144.borrow()[0i32 as usize].clone();
    let x_v154: Rc<Vec<std::cell::Cell<u32>>> = Rc::new(vec![std::cell::Cell::new(<u32>::default()); 273i32 as usize]);
    let i_v155: i32 = 0i32;
    fill_30(&x_v154, i_v155);
    let cell_v156: i32 = 0i32;
    words_from_31(&grid_v145, &x_v154, cell_v156);
    let word_v157: i32 = 0i32;
    each_word_33(&x_v154, word_v157);
    let v158: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("let arena_spot_bits_outside (word : i32) : u32 ="); } LIT.with(|lit| lit.clone()) };
    println!("{}", v158);
    let outside_blocked_v159: bool = true;
    let word_v160: i32 = 0i32;
    let b_v161: Rc<str> = outside_choice_41(outside_blocked_v159, word_v160);
    let backend_v162: Rc<str> = string_concat(&["    ", &*b_v161]);
    println!("{}", backend_v162);
    let v163: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("let arena_spot_bits (word : i32) (row : i32) : u32 ="); } LIT.with(|lit| lit.clone()) };
    println!("{}", v163);
    let table_v164: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("arena_spot_bits"); } LIT.with(|lit| lit.clone()) };
    let word_v165: i32 = 0i32;
    let b_v166: Rc<str> = word_choice_42(table_v164, word_v165);
    let backend_v168: Rc<str> = string_concat(&["    if row < 0 || row > 90 then arena_spot_bits_outside word else ", &*b_v166]);
    println!("{}", backend_v168);
    let x_v169: Rc<Vec<std::cell::Cell<u32>>> = Rc::new(vec![std::cell::Cell::new(<u32>::default()); 273i32 as usize]);
    let i_v170: i32 = 0i32;
    fill_30(&x_v169, i_v170);
    let cell_v171: i32 = 0i32;
    words_from_31(&grid_v147, &x_v169, cell_v171);
    let word_v172: i32 = 0i32;
    each_word_43(&x_v169, word_v172);
    let v173: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("let arena_road_bits_outside (word : i32) : u32 ="); } LIT.with(|lit| lit.clone()) };
    println!("{}", v173);
    let outside_blocked_v174: bool = false;
    let word_v175: i32 = 0i32;
    let b_v176: Rc<str> = outside_choice_41(outside_blocked_v174, word_v175);
    let backend_v177: Rc<str> = string_concat(&["    ", &*b_v176]);
    println!("{}", backend_v177);
    let v178: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("let arena_road_bits (word : i32) (row : i32) : u32 ="); } LIT.with(|lit| lit.clone()) };
    println!("{}", v178);
    let table_v179: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("arena_road_bits"); } LIT.with(|lit| lit.clone()) };
    let word_v180: i32 = 0i32;
    let b_v181: Rc<str> = word_choice_42(table_v179, word_v180);
    let backend_v183: Rc<str> = string_concat(&["    if row < 0 || row > 90 then arena_road_bits_outside word else ", &*b_v181]);
    println!("{}", backend_v183);
    let x_v184: Rc<Vec<std::cell::Cell<u32>>> = Rc::new(vec![std::cell::Cell::new(<u32>::default()); 273i32 as usize]);
    let i_v185: i32 = 0i32;
    fill_30(&x_v184, i_v185);
    let cell_v186: i32 = 0i32;
    words_from_31(&grid_v146, &x_v184, cell_v186);
    let word_v187: i32 = 0i32;
    each_word_44(&x_v184, word_v187);
    let v188: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("let arena_sight_bits_outside (word : i32) : u32 ="); } LIT.with(|lit| lit.clone()) };
    println!("{}", v188);
    let outside_blocked_v189: bool = false;
    let word_v190: i32 = 0i32;
    let b_v191: Rc<str> = outside_choice_41(outside_blocked_v189, word_v190);
    let backend_v192: Rc<str> = string_concat(&["    ", &*b_v191]);
    println!("{}", backend_v192);
    let v193: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("let arena_sight_bits (word : i32) (row : i32) : u32 ="); } LIT.with(|lit| lit.clone()) };
    println!("{}", v193);
    let table_v194: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("arena_sight_bits"); } LIT.with(|lit| lit.clone()) };
    let word_v195: i32 = 0i32;
    let b_v196: Rc<str> = word_choice_42(table_v194, word_v195);
    let backend_v198: Rc<str> = string_concat(&["    if row < 0 || row > 90 then arena_sight_bits_outside word else ", &*b_v196]);
    println!("{}", backend_v198);
    let row_v199: i32 = 0i32;
    let mut count: i32 = 0i32;
    let v201: i32 = span_rows_from_45(&grid_v152, row_v199, count);
    let x_v202: Rc<RefCell<Vec<(i32, Rc<str>)>>> = Rc::new(RefCell::new(vec![<(i32, Rc<str>)>::default(); v201 as usize]));
    let i_v203: i32 = 0i32;
    fill_38(v201, &x_v202, i_v203);
    let i_v204: i32 = 0i32;
    fill_48(v201, &grid_v152, &x_v202, i_v204);
    let v205: i32 = (x_v202.borrow().len() as i32);
    let x_v206: Rc<RefCell<Vec<(i32, Rc<str>)>>> = Rc::new(RefCell::new(vec![<(i32, Rc<str>)>::default(); v205 as usize]));
    let i_v207: i32 = 0i32;
    fill_38(v205, &x_v206, i_v207);
    let i_v208: i32 = 0i32;
    fill_50(v205, &x_v202, &x_v206, i_v208);
    let v209: i32 = (x_v206.borrow().len() as i32);
    let v210: bool = v209 == 0i32;
    if v210 {
        let v211: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("let arena_protection_zone (dx : i32) (dy : i32) : bool ="); } LIT.with(|lit| lit.clone()) };
        println!("{}", v211);
        let v212: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("    false"); } LIT.with(|lit| lit.clone()) };
        println!("{}", v212);
        ()
    } else {
        let mut name: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("arena_protection_zone"); } LIT.with(|lit| lit.clone()) };
        let mut lo: i32 = 0i32;
        let mut k: i32 = 0i32;
        emit_zone_from_51(name, &x_v206, lo, k)
    };
    let v216: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("walkability around 1933,1350,7 radius 45 (# blocked, . walkable)"); } LIT.with(|lit| lit.clone()) };
    println!("{}", v216);
    let row_v217: i32 = 0i32;
    dump_rows_54(&grid_v148, row_v217);
    let identity_v218: i32 = 0i32;
    let mut total: i32 = 0i32;
    let backend_v220: i32 = exit_count_57(&x_v38, identity_v218, total);
    let b_v221: Rc<str> = Rc::<str>::from((backend_v220).to_string());
    let backend_v223: Rc<str> = string_concat(&["floor-change tiles on floor 7 within radius 45 of 1933,1350 (from ", &*b_v221, " floorchange item ids)"]);
    println!("{}", backend_v223);
    let label_v224: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("floorchange"); } LIT.with(|lit| lit.clone()) };
    let column_v225: i32 = 0i32;
    listed_columns_58(&grid_v149, label_v224, column_v225);
    let label_v226: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("teleport"); } LIT.with(|lit| lit.clone()) };
    let column_v227: i32 = 0i32;
    listed_columns_58(&grid_v150, label_v226, column_v227);
    let i_v228: i32 = 0i32;
    let v229: bool = any_from_60(&grid_v149, i_v228);
    let v230: bool = v229 == false;
    let v234: bool = if v230 {
        true
    } else {
        let i_v231: i32 = 0i32;
        let v232: bool = any_from_60(&grid_v151, i_v231);
        let v233: bool = v232 == false;
        v233
    };
    if v234 {
        let v235: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
        println!("{}", v235);
        ()
    };
    let label_v236: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("height3"); } LIT.with(|lit| lit.clone()) };
    let column_v237: i32 = 0i32;
    listed_columns_58(&grid_v151, label_v236, column_v237);
    let i_v238: i32 = 0i32;
    let v239: bool = any_from_60(&grid_v151, i_v238);
    let v242: bool = if v239 {
        true
    } else {
        let i_v240: i32 = 0i32;
        any_from_60(&grid_v152, i_v240)
    };
    let v245: bool = if v242 {
        true
    } else {
        let i_v243: i32 = 0i32;
        any_from_60(&grid_v153, i_v243)
    };
    if v245 {
        let v246: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
        println!("{}", v246);
        ()
    };
    let label_v247: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("protection-zone"); } LIT.with(|lit| lit.clone()) };
    let column_v248: i32 = 0i32;
    listed_columns_58(&grid_v152, label_v247, column_v248);
    let label_v249: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("house"); } LIT.with(|lit| lit.clone()) };
    let column_v250: i32 = 0i32;
    listed_columns_58(&grid_v153, label_v249, column_v250);
    0
}
fn main() { #[cfg(target_arch = "wasm32")] { spiral_main(); return; }
    let main = std::thread::Builder::new().stack_size(1 << 30).spawn(spiral_main).unwrap();
    std::process::exit(match main.join() { Ok(code) => code, Err(_) => 1 });
}
