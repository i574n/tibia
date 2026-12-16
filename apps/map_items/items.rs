#![allow(unused_mut, unused_variables, unused_imports, unused_parens, unused_braces, unused_assignments, dead_code, non_snake_case, non_camel_case_types, unreachable_code, while_true)]
use std::cell::RefCell;
use std::rc::Rc;
pub trait SpiralStrArgument { fn spiral_rc(&self) -> Rc<str>; } impl SpiralStrArgument for str { fn spiral_rc(&self) -> Rc<str> { Rc::from(self) } } impl SpiralStrArgument for Rc<str> { fn spiral_rc(&self) -> Rc<str> { Rc::clone(self) } } impl SpiralStrArgument for String { fn spiral_rc(&self) -> Rc<str> { Rc::from(self.as_str()) } } impl SpiralStrArgument for std::borrow::Cow<'_, str> { fn spiral_rc(&self) -> Rc<str> { Rc::from(self.as_ref()) } } impl SpiralStrArgument for Box<str> { fn spiral_rc(&self) -> Rc<str> { Rc::from(&**self) } } impl<T: SpiralStrArgument + ?Sized> SpiralStrArgument for &T { fn spiral_rc(&self) -> Rc<str> { (**self).spiral_rc() } }
fn fill_from_0(mut x: &Rc<Vec<std::cell::Cell<bool>>>, mut value: bool, mut v2: i32) -> () {
    loop {
        let mut v3: i32 = (x.len() as i32);
        let v4: bool = v2 < v3;
        if v4 {
            x[v2 as usize].set(value);
            let mut i: i32 = v2.wrapping_add(1i32);
            v2 = i;
            continue;
        }
        return ();
    }
}
fn matches_from_3(mut text: &Rc<RefCell<Vec<u8>>>, mut pattern: &Rc<RefCell<Vec<u8>>>, mut i: i32, mut v3: i32) -> bool {
    let text_ref = text.borrow();
    let pattern_ref = pattern.borrow();
    loop {
        let v4: i32 = (pattern_ref.len() as i32);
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
fn find_from_2(mut text: &Rc<RefCell<Vec<u8>>>, mut i_v1: i32, mut stop: i32, mut pattern: &Rc<RefCell<Vec<u8>>>) -> i32 {
    loop {
        let v4: bool = i_v1 >= stop;
        if v4 {
            return -1i32;
        } else {
            let mut k: i32 = 0i32;
            let v6: bool = matches_from_3(text, pattern, i_v1, k);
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
fn find_byte_4(mut text: &Rc<RefCell<Vec<u8>>>, mut v1: i32, mut wanted: u8) -> i32 {
    let text_ref = text.borrow();
    loop {
        let mut v3: i32 = (text_ref.len() as i32);
        let v4: bool = v1 >= v3;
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
fn digits_from_6(mut text: &Rc<RefCell<Vec<u8>>>, mut from: i32, mut v2: i32, mut v3: i32) -> i32 {
    let text_ref = text.borrow();
    loop {
        let v4: i32 = (text_ref.len() as i32);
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
fn attribute_from_5(mut text: &Rc<RefCell<Vec<u8>>>, mut i_v1: i32, mut stop: i32, mut pattern: &Rc<RefCell<Vec<u8>>>) -> i32 {
    loop {
        let mut at: i32 = find_from_2(text, i_v1, stop, pattern);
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
                digits_from_6(text, from, from, value_v26)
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
fn mark_ids_7(mut exits: &Rc<Vec<std::cell::Cell<bool>>>, mut v1: i32, mut high: i32) -> () {
    loop {
        let mut v3: bool = v1 <= high;
        if v3 {
            let v4: bool = v1 >= 0i32;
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
fn items_from_1(mut text: &Rc<RefCell<Vec<u8>>>, mut exits: &Rc<Vec<std::cell::Cell<bool>>>, mut pattern_v2: &Rc<RefCell<Vec<u8>>>, mut pattern_v3: &Rc<RefCell<Vec<u8>>>, mut pattern_v4: &Rc<RefCell<Vec<u8>>>, mut pattern_v5: &Rc<RefCell<Vec<u8>>>, mut pattern_v6: &Rc<RefCell<Vec<u8>>>, mut pattern_v7: &Rc<RefCell<Vec<u8>>>, mut i_v8: i32) -> () {
    loop {
        let mut stop: i32 = (text.borrow().len() as i32);
        let mut open_at: i32 = find_from_2(text, i_v8, stop, pattern_v2);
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
                let mut head_end: i32 = find_byte_4(text, after, wanted);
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
                        let mut close_at: i32 = find_from_2(text, i_v38, stop, pattern_v3);
                        let v40: bool = close_at < 0i32;
                        if v40 {
                            let v41: i32 = open_at.wrapping_add(1i32);
                            v41
                        } else {
                            let v42: i32 = find_from_2(text, i_v38, close_at, pattern_v4);
                            let v43: bool = v42 >= 0i32;
                            if v43 {
                                let mut single: i32 = attribute_from_5(text, after, head_end, pattern_v5);
                                let v45: bool = single >= 0i32;
                                if v45 {
                                    mark_ids_7(exits, single, single)
                                } else {
                                    let mut low: i32 = attribute_from_5(text, after, head_end, pattern_v6);
                                    let mut high: i32 = attribute_from_5(text, after, head_end, pattern_v7);
                                    let v48: bool = low >= 0i32;
                                    let v50: bool = if v48 {
                                        let v49: bool = high >= 0i32;
                                        v49
                                    } else {
                                        false
                                    };
                                    if v50 {
                                        mark_ids_7(exits, low, high)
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
fn closure0() -> Rc<dyn Fn(Rc<RefCell<Vec<u8>>>, Rc<str>) -> Rc<Vec<std::cell::Cell<bool>>>> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(Rc<RefCell<Vec<u8>>>, Rc<str>) -> Rc<Vec<std::cell::Cell<bool>>>> = Rc::new(move |mut v0: Rc<RefCell<Vec<u8>>>, mut v1: Rc<str>| -> Rc<Vec<std::cell::Cell<bool>>> {
        let mut v2: Rc<Vec<std::cell::Cell<bool>>> = Rc::new(vec![std::cell::Cell::new(<bool>::default()); 65536i32 as usize]);
        let mut v3: bool = false;
        let v4: i32 = 0i32;
        fill_from_0(&v2, v3, v4);
        let v5: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("<item"); } LIT.with(|lit| lit.clone()) };
        let v6: Rc<RefCell<Vec<u8>>> = Rc::new(RefCell::new(v5.as_bytes().to_vec()));
        let v7: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("</item>"); } LIT.with(|lit| lit.clone()) };
        let v8: Rc<RefCell<Vec<u8>>> = Rc::new(RefCell::new(v7.as_bytes().to_vec()));
        let v9: Rc<RefCell<Vec<u8>>> = Rc::new(RefCell::new(v1.as_bytes().to_vec()));
        let v10: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("id=\""); } LIT.with(|lit| lit.clone()) };
        let v11: Rc<RefCell<Vec<u8>>> = Rc::new(RefCell::new(v10.as_bytes().to_vec()));
        let v12: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("fromid=\""); } LIT.with(|lit| lit.clone()) };
        let v13: Rc<RefCell<Vec<u8>>> = Rc::new(RefCell::new(v12.as_bytes().to_vec()));
        let v14: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("toid=\""); } LIT.with(|lit| lit.clone()) };
        let v15: Rc<RefCell<Vec<u8>>> = Rc::new(RefCell::new(v14.as_bytes().to_vec()));
        let v16: i32 = 0i32;
        items_from_1(&v0, &v2, &v6, &v8, &v9, &v11, &v13, &v15, v16);
        v2
    }); } CLOSURE.with(|closure| closure.clone())
}
pub fn map_items_ids_of(v0: Rc<RefCell<Vec<u8>>>, v1: &(impl SpiralStrArgument + ?Sized)) -> Rc<Vec<std::cell::Cell<bool>>> { closure0()(v0, v1.spiral_rc()) }
