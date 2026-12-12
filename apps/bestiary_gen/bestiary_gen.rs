#![allow(unused_mut, unused_variables, unused_imports, unused_parens, unused_braces, unused_assignments, dead_code, non_snake_case, non_camel_case_types, unreachable_code, while_true)]
use std::cell::RefCell;
use std::rc::Rc;
fn string_slice(value: &str, from: i64, to: i64) -> Rc<str> {
    let bytes = value.as_bytes();
    let length = bytes.len() as i64;
    if from < 0 || from > length || to < from - 1 || to >= length { std::process::abort(); }
    if to < from { return { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) }; }
    if (bytes[from as usize] & 0xC0) == 0x80 || (to + 1 < length && (bytes[(to + 1) as usize] & 0xC0) == 0x80) { std::process::exit(3); }
    let slice = &bytes[from as usize..(to + 1) as usize];
    match std::str::from_utf8(slice) { Ok(text) => Rc::<str>::from(text), Err(error) => Rc::<str>::from(std::str::from_utf8(&slice[..error.valid_up_to()]).unwrap_or("")) }
}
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
#[derive(Clone)]
enum US0 {
    US0_Attack,
    US0_Defense,
}
fn get_environment_variable_0(mut x: Rc<str>) -> Rc<str> {
    let mut v1: Rc<str> = Rc::<str>::from(std::env::var(&*x).unwrap_or_default());
    v1
}
fn method1(mut v0: Vec<u8>) -> Vec<u8> {
    v0
}
fn method3(mut v0: Option<usize>) -> Option<usize> {
    v0
}
fn loop_5(mut backend_v0: Rc<str>) -> Rc<str> {
    loop {
        let mut search: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(","); } LIT.with(|lit| lit.clone()) };
        let mut v2: bool = backend_v0.ends_with(&*search);
        if v2 {
            let v3: i32 = (backend_v0.clone().len() as i32);
            let mut v4: i32 = v3.wrapping_sub(1i32);
            let backend_v5: i32 = v4.wrapping_sub(1i32);
            let mut text: Rc<str> = string_slice(&backend_v0, 0i32 as i64, backend_v5 as i64);
            backend_v0 = text;
            continue;
        } else {
            return backend_v0;
        }
    }
}
fn scalar_from_4(mut lines: &Rc<RefCell<Vec<Rc<str>>>>, mut backend_v1: Rc<str>, mut v2: i32) -> Rc<str> {
    loop {
        let v3: i32 = (lines.borrow().len() as i32);
        let mut v4: bool = v2 >= v3;
        if v4 {
            let mut v5: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
            return v5;
        } else {
            let backend_v6: Rc<str> = lines.borrow()[v2 as usize].clone();
            let backend_v7: Rc<str> = Rc::<str>::from((backend_v6).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            let v8: bool = backend_v7.starts_with(&*backend_v1);
            if v8 {
                let backend_v9: Rc<str> = lines.borrow()[v2 as usize].clone();
                let backend_v10: Rc<str> = Rc::<str>::from((backend_v9).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                let backend_v11: i32 = (backend_v1.len() as i32);
                let v12: i32 = (backend_v10.clone().len() as i32);
                let backend_v13: i32 = v12.wrapping_sub(backend_v11);
                let x_v14: usize = ((backend_v11) as usize);
                let backend_v15: i32 = backend_v11.wrapping_add(backend_v13);
                let x_v16: usize = ((backend_v15) as usize);
                let backend_v17: Rc<str> = Rc::<str>::from(&(backend_v10)[x_v14..x_v16]);
                let mut text: Rc<str> = Rc::<str>::from((backend_v17).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                return loop_5(text);
            } else {
                let mut i: i32 = v2.wrapping_add(1i32);
                v2 = i;
                continue;
            }
        }
    }
}
fn loop_6(mut backend_v0: Rc<str>) -> Rc<str> {
    loop {
        let mut search: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\")"); } LIT.with(|lit| lit.clone()) };
        let mut v2: bool = backend_v0.ends_with(&*search);
        if v2 {
            let v3: i32 = (backend_v0.clone().len() as i32);
            let mut v4: i32 = v3.wrapping_sub(2i32);
            let backend_v5: i32 = v4.wrapping_sub(1i32);
            let mut text: Rc<str> = string_slice(&backend_v0, 0i32 as i64, backend_v5 as i64);
            backend_v0 = text;
            continue;
        } else {
            return backend_v0;
        }
    }
}
fn digits_from_7(mut body: Rc<str>, mut v1: i32, mut v2: i32) -> i32 {
    loop {
        let v3: i32 = (body.clone().len() as i32);
        let mut v4: bool = v1 >= v3;
        if v4 {
            return v2;
        } else {
            let mut v5: u8 = body.clone().as_bytes()[v1 as usize];
            let mut v6: bool = b'0' == v5;
            let mut d: i32 = if v6 {
                0i32
            } else {
                let mut v7: bool = b'1' == v5;
                if v7 {
                    1i32
                } else {
                    let v8: bool = b'2' == v5;
                    if v8 {
                        2i32
                    } else {
                        let mut v9: bool = b'3' == v5;
                        if v9 {
                            3i32
                        } else {
                            let mut v10: bool = b'4' == v5;
                            if v10 {
                                4i32
                            } else {
                                let mut v11: bool = b'5' == v5;
                                if v11 {
                                    5i32
                                } else {
                                    let v12: bool = b'6' == v5;
                                    if v12 {
                                        6i32
                                    } else {
                                        let mut v13: bool = b'7' == v5;
                                        if v13 {
                                            7i32
                                        } else {
                                            let mut v14: bool = b'8' == v5;
                                            if v14 {
                                                8i32
                                            } else {
                                                let mut v15: bool = b'9' == v5;
                                                if v15 {
                                                    9i32
                                                } else {
                                                    -1i32
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            };
            let mut v26: bool = d < 0i32;
            if v26 {
                return v2;
            } else {
                let mut i: i32 = v1.wrapping_add(1i32);
                let mut v28: i32 = v2.wrapping_mul(10i32);
                let mut acc: i32 = v28.wrapping_add(d);
                (v1, v2) = (i, acc);
                continue;
            }
        }
    }
}
fn header_from_8(mut lines: &Rc<RefCell<Vec<Rc<str>>>>, mut header: Rc<str>, mut v2: i32) -> i32 {
    loop {
        let v3: i32 = (lines.borrow().len() as i32);
        let mut v4: bool = v2 >= v3;
        if v4 {
            return -1i32;
        } else {
            let mut backend: Rc<str> = lines.borrow()[v2 as usize].clone();
            let mut v6: Rc<str> = Rc::<str>::from((backend).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            let mut v7: bool = &*v6 == &*header;
            if v7 {
                return v2;
            } else {
                let mut i: i32 = v2.wrapping_add(1i32);
                v2 = i;
                continue;
            }
        }
    }
}
fn entries_in_9(mut lines: &Rc<RefCell<Vec<Rc<str>>>>, mut v1: i32, mut v2: i32) -> i32 {
    loop {
        let v3: i32 = (lines.borrow().len() as i32);
        let mut v4: bool = v1 < v3;
        let mut v13: bool = if v4 {
            let backend_v5: Rc<str> = lines.borrow()[v1 as usize].clone();
            let mut v6: Rc<str> = Rc::<str>::from((backend_v5).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            let mut v7: bool = &*v6 == "}";
            let mut v11: bool = if v7 {
                let search_v8: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\t"); } LIT.with(|lit| lit.clone()) };
                let mut v9: bool = backend_v5.starts_with(&*search_v8);
                let mut v10: bool = v9 == false;
                v10
            } else {
                false
            };
            let v12: bool = v11 == false;
            v12
        } else {
            false
        };
        let mut v14: bool = v13 == false;
        if v14 {
            return v2;
        } else {
            let mut i: i32 = v1.wrapping_add(1i32);
            let backend_v16: Rc<str> = lines.borrow()[v1 as usize].clone();
            let backend_v17: Rc<str> = Rc::<str>::from((backend_v16).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            let search_v18: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("{"); } LIT.with(|lit| lit.clone()) };
            let v19: bool = backend_v17.starts_with(&*search_v18);
            let mut c: i32 = if v19 {
                let mut v20: i32 = v2.wrapping_add(1i32);
                v20
            } else {
                v2
            };
            (v1, v2) = (i, c);
            continue;
        }
    }
}
fn nth_entry_11(mut lines: &Rc<RefCell<Vec<Rc<str>>>>, mut v1: i32, mut v2: i32) -> Rc<str> {
    loop {
        let backend_v3: Rc<str> = lines.borrow()[v1 as usize].clone();
        let backend_v4: Rc<str> = Rc::<str>::from((backend_v3).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
        let mut v5: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("{"); } LIT.with(|lit| lit.clone()) };
        let mut e: bool = backend_v4.starts_with(&*v5);
        let v8: bool = if e {
            let mut v7: bool = v2 == 1i32;
            v7
        } else {
            false
        };
        if v8 {
            let mut v9: Rc<str> = lines.borrow()[v1 as usize].clone();
            return v9;
        } else {
            let mut i: i32 = v1.wrapping_add(1i32);
            let mut j: i32 = if e {
                let mut v11: i32 = v2.wrapping_sub(1i32);
                v11
            } else {
                v2
            };
            (v1, v2) = (i, j);
            continue;
        }
    }
}
fn closure0() -> Rc<dyn Fn((usize)) -> i32> {
    thread_local!{ static CLOSURE: Rc<dyn Fn((usize)) -> i32> = Rc::new(move |mut v0: (usize)| -> i32 {
        let mut v1: usize = (v0);
        let mut v2: i32 = ((v1) as i32);
        v2
    }); } CLOSURE.with(|closure| closure.clone())
}
fn value_end_from_12(mut rest: Rc<str>, mut v1: i32) -> i32 {
    loop {
        let mut v2: i32 = (rest.clone().len() as i32);
        let v3: bool = v1 >= v2;
        if v3 {
            return v1;
        } else {
            let mut v4: u8 = rest.clone().as_bytes()[v1 as usize];
            let mut v5: bool = v4 == b',';
            let mut v7: bool = if v5 {
                true
            } else {
                let mut v6: bool = v4 == b'}';
                v6
            };
            if v7 {
                return v1;
            } else {
                let mut i: i32 = v1.wrapping_add(1i32);
                v1 = i;
                continue;
            }
        }
    }
}
fn defs_upto_10(mut lines: &Rc<RefCell<Vec<Rc<str>>>>, mut a_v1: Rc<str>, mut k_v2: US0, mut i_v3: i32, mut j_v4: i32, mut c: i32) -> Rc<str> {
    let mut v6: bool = j_v4 > c;
    if v6 {
        let mut v7: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
        v7
    } else {
        let backend_v8: Rc<str> = nth_entry_11(lines, i_v3, j_v4);
        let a_v9: Rc<str> = string_concat(&[&*a_v1, "_"]);
        let b_v13: Rc<str> = match &k_v2 {
            US0::US0_Attack => {
                let mut v10: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("attack"); } LIT.with(|lit| lit.clone()) };
                v10
            }
            US0::US0_Defense => {
                let mut v11: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("defense"); } LIT.with(|lit| lit.clone()) };
                v11
            }
        };
        let b_v16: Rc<str> = Rc::<str>::from((j_v4).to_string());
        let a_v19: Rc<str> = string_concat(&["\n\n:= ", &*a_v9, &*b_v13, "_", &*b_v16, " () : "]);
        let b_v23: Rc<str> = match &k_v2 {
            US0::US0_Attack => {
                let mut v20: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("timed offense"); } LIT.with(|lit| lit.clone()) };
                v20
            }
            US0::US0_Defense => {
                let v21: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("timed defense"); } LIT.with(|lit| lit.clone()) };
                v21
            }
        };
        let a_v25: Rc<str> = string_concat(&[&*a_v19, &*b_v23, " = "]);
        let b_v3099: Rc<str> = match &k_v2 {
            US0::US0_Attack => {
                let search_v26: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" interval = "); } LIT.with(|lit| lit.clone()) };
                let backend_v27: Option<usize> = backend_v8.find(&*search_v26);
                let x_v28: Option<usize> = method3(backend_v27);
                let mut v29: Rc<dyn Fn((usize)) -> i32> = closure0();
                let mut v30: Option<i32> = x_v28.map(|x| v29(x));
                let at_v32: i32 = v30.unwrap_or(-1i32);
                let mut v33: bool = at_v32 < 0i32;
                let backend_v68: Rc<str> = if v33 {
                    let v34: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                    v34
                } else {
                    let backend_v35: i32 = at_v32.wrapping_add(12i32);
                    let v36: i32 = (backend_v8.clone().len() as i32);
                    let backend_v37: i32 = v36.wrapping_sub(backend_v35);
                    let x_v38: usize = ((backend_v35) as usize);
                    let backend_v39: i32 = backend_v35.wrapping_add(backend_v37);
                    let x_v40: usize = ((backend_v39) as usize);
                    let backend_v41: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v38..x_v40]);
                    let search_v42: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                    let v43: bool = backend_v41.starts_with(&*search_v42);
                    if v43 {
                        let v44: i32 = (backend_v41.clone().len() as i32);
                        let backend_v45: i32 = v44.wrapping_sub(1i32);
                        let x_v46: usize = ((1i32) as usize);
                        let backend_v47: i32 = 1i32.wrapping_add(backend_v45);
                        let x_v48: usize = ((backend_v47) as usize);
                        let tail_v49: Rc<str> = Rc::<str>::from(&(backend_v41)[x_v46..x_v48]);
                        let backend_v50: Option<usize> = tail_v49.find(&*search_v42);
                        let x_v51: Option<usize> = method3(backend_v50);
                        let mut v52: Option<i32> = x_v51.map(|x| v29(x));
                        let close_v54: i32 = v52.unwrap_or(-1i32);
                        let mut v55: bool = close_v54 < 0i32;
                        if v55 {
                            let v56: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                            v56
                        } else {
                            let x_v57: usize = ((0i32) as usize);
                            let x_v58: usize = ((close_v54) as usize);
                            let v59: Rc<str> = Rc::<str>::from(&(tail_v49)[x_v57..x_v58]);
                            v59
                        }
                    } else {
                        let i_v61: i32 = 0i32;
                        let backend_v62: i32 = value_end_from_12(backend_v41.clone(), i_v61);
                        let x_v63: usize = ((0i32) as usize);
                        let x_v64: usize = ((backend_v62) as usize);
                        let backend_v65: Rc<str> = Rc::<str>::from(&(backend_v41)[x_v63..x_v64]);
                        let v66: Rc<str> = Rc::<str>::from((backend_v65).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                        v66
                    }
                };
                let t_v69: Rc<str> = Rc::<str>::from((backend_v68).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                let v70: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
                let mut v71: bool = t_v69.starts_with(&*v70);
                let backend_v85: i32 = if v71 {
                    let v72: i32 = (t_v69.clone().len() as i32);
                    let backend_v73: i32 = v72.wrapping_sub(1i32);
                    let x_v74: usize = ((1i32) as usize);
                    let backend_v75: i32 = 1i32.wrapping_add(backend_v73);
                    let x_v76: usize = ((backend_v75) as usize);
                    let body_v77: Rc<str> = Rc::<str>::from(&(t_v69)[x_v74..x_v76]);
                    let i_v78: i32 = 0i32;
                    let acc_v79: i32 = 0i32;
                    let v80: i32 = digits_from_7(body_v77, i_v78, acc_v79);
                    let v81: i32 = v80.wrapping_neg();
                    v81
                } else {
                    let i_v82: i32 = 0i32;
                    let acc_v83: i32 = 0i32;
                    digits_from_7(t_v69, i_v82, acc_v83)
                };
                let mut v86: bool = backend_v85 < 0i32;
                let a_v92: Rc<str> = if v86 {
                    let backend_v87: i32 = backend_v85.wrapping_neg();
                    let b_v88: Rc<str> = Rc::<str>::from((backend_v87).to_string());
                    let v90: Rc<str> = string_concat(&["(0 - ", &*b_v88, ")"]);
                    v90
                } else {
                    let v91: Rc<str> = Rc::<str>::from((backend_v85).to_string());
                    v91
                };
                let a_v93: Rc<str> = string_concat(&[&*a_v92, " "]);
                let search_v94: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" chance = "); } LIT.with(|lit| lit.clone()) };
                let backend_v95: Option<usize> = backend_v8.find(&*search_v94);
                let x_v96: Option<usize> = method3(backend_v95);
                let mut v97: Option<i32> = x_v96.map(|x| v29(x));
                let at_v99: i32 = v97.unwrap_or(-1i32);
                let v100: bool = at_v99 < 0i32;
                let backend_v135: Rc<str> = if v100 {
                    let mut v101: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                    v101
                } else {
                    let backend_v102: i32 = at_v99.wrapping_add(10i32);
                    let v103: i32 = (backend_v8.clone().len() as i32);
                    let backend_v104: i32 = v103.wrapping_sub(backend_v102);
                    let x_v105: usize = ((backend_v102) as usize);
                    let backend_v106: i32 = backend_v102.wrapping_add(backend_v104);
                    let x_v107: usize = ((backend_v106) as usize);
                    let backend_v108: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v105..x_v107]);
                    let v109: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                    let v110: bool = backend_v108.starts_with(&*v109);
                    if v110 {
                        let v111: i32 = (backend_v108.clone().len() as i32);
                        let backend_v112: i32 = v111.wrapping_sub(1i32);
                        let x_v113: usize = ((1i32) as usize);
                        let backend_v114: i32 = 1i32.wrapping_add(backend_v112);
                        let x_v115: usize = ((backend_v114) as usize);
                        let tail_v116: Rc<str> = Rc::<str>::from(&(backend_v108)[x_v113..x_v115]);
                        let backend_v117: Option<usize> = tail_v116.find(&*v109);
                        let x_v118: Option<usize> = method3(backend_v117);
                        let mut v119: Option<i32> = x_v118.map(|x| v29(x));
                        let close_v121: i32 = v119.unwrap_or(-1i32);
                        let v122: bool = close_v121 < 0i32;
                        if v122 {
                            let mut v123: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                            v123
                        } else {
                            let x_v124: usize = ((0i32) as usize);
                            let x_v125: usize = ((close_v121) as usize);
                            let v126: Rc<str> = Rc::<str>::from(&(tail_v116)[x_v124..x_v125]);
                            v126
                        }
                    } else {
                        let i_v128: i32 = 0i32;
                        let backend_v129: i32 = value_end_from_12(backend_v108.clone(), i_v128);
                        let x_v130: usize = ((0i32) as usize);
                        let x_v131: usize = ((backend_v129) as usize);
                        let backend_v132: Rc<str> = Rc::<str>::from(&(backend_v108)[x_v130..x_v131]);
                        let v133: Rc<str> = Rc::<str>::from((backend_v132).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                        v133
                    }
                };
                let t_v136: Rc<str> = Rc::<str>::from((backend_v135).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                let v137: bool = t_v136.starts_with(&*v70);
                let backend_v151: i32 = if v137 {
                    let mut v138: i32 = (t_v136.clone().len() as i32);
                    let backend_v139: i32 = v138.wrapping_sub(1i32);
                    let x_v140: usize = ((1i32) as usize);
                    let backend_v141: i32 = 1i32.wrapping_add(backend_v139);
                    let x_v142: usize = ((backend_v141) as usize);
                    let body_v143: Rc<str> = Rc::<str>::from(&(t_v136)[x_v140..x_v142]);
                    let i_v144: i32 = 0i32;
                    let acc_v145: i32 = 0i32;
                    let mut v146: i32 = digits_from_7(body_v143, i_v144, acc_v145);
                    let v147: i32 = v146.wrapping_neg();
                    v147
                } else {
                    let i_v148: i32 = 0i32;
                    let acc_v149: i32 = 0i32;
                    digits_from_7(t_v136, i_v148, acc_v149)
                };
                let mut v152: bool = backend_v151 < 0i32;
                let b_v158: Rc<str> = if v152 {
                    let backend_v153: i32 = backend_v151.wrapping_neg();
                    let b_v154: Rc<str> = Rc::<str>::from((backend_v153).to_string());
                    let v156: Rc<str> = string_concat(&["(0 - ", &*b_v154, ")"]);
                    v156
                } else {
                    let mut v157: Rc<str> = Rc::<str>::from((backend_v151).to_string());
                    v157
                };
                let a_v161: Rc<str> = string_concat(&["offense_at ", &*a_v93, &*b_v158, " ("]);
                let search_v162: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" name = "); } LIT.with(|lit| lit.clone()) };
                let backend_v163: Option<usize> = backend_v8.find(&*search_v162);
                let x_v164: Option<usize> = method3(backend_v163);
                let mut v165: Option<i32> = x_v164.map(|x| v29(x));
                let at_v167: i32 = v165.unwrap_or(-1i32);
                let mut v168: bool = at_v167 < 0i32;
                let mut name: Rc<str> = if v168 {
                    let v169: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                    v169
                } else {
                    let backend_v170: i32 = at_v167.wrapping_add(8i32);
                    let v171: i32 = (backend_v8.clone().len() as i32);
                    let backend_v172: i32 = v171.wrapping_sub(backend_v170);
                    let x_v173: usize = ((backend_v170) as usize);
                    let backend_v174: i32 = backend_v170.wrapping_add(backend_v172);
                    let x_v175: usize = ((backend_v174) as usize);
                    let backend_v176: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v173..x_v175]);
                    let v177: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                    let v178: bool = backend_v176.starts_with(&*v177);
                    if v178 {
                        let v179: i32 = (backend_v176.clone().len() as i32);
                        let backend_v180: i32 = v179.wrapping_sub(1i32);
                        let x_v181: usize = ((1i32) as usize);
                        let backend_v182: i32 = 1i32.wrapping_add(backend_v180);
                        let x_v183: usize = ((backend_v182) as usize);
                        let tail_v184: Rc<str> = Rc::<str>::from(&(backend_v176)[x_v181..x_v183]);
                        let backend_v185: Option<usize> = tail_v184.find(&*v177);
                        let x_v186: Option<usize> = method3(backend_v185);
                        let mut v187: Option<i32> = x_v186.map(|x| v29(x));
                        let close_v189: i32 = v187.unwrap_or(-1i32);
                        let v190: bool = close_v189 < 0i32;
                        if v190 {
                            let v191: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                            v191
                        } else {
                            let x_v192: usize = ((0i32) as usize);
                            let x_v193: usize = ((close_v189) as usize);
                            let v194: Rc<str> = Rc::<str>::from(&(tail_v184)[x_v192..x_v193]);
                            v194
                        }
                    } else {
                        let i_v196: i32 = 0i32;
                        let backend_v197: i32 = value_end_from_12(backend_v176.clone(), i_v196);
                        let x_v198: usize = ((0i32) as usize);
                        let x_v199: usize = ((backend_v197) as usize);
                        let backend_v200: Rc<str> = Rc::<str>::from(&(backend_v176)[x_v198..x_v199]);
                        let v201: Rc<str> = Rc::<str>::from((backend_v200).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                        v201
                    }
                };
                let mut v204: bool = &*name == "melee";
                let b_v2383: Rc<str> = if v204 {
                    let search_v205: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" minDamage = "); } LIT.with(|lit| lit.clone()) };
                    let backend_v206: Option<usize> = backend_v8.find(&*search_v205);
                    let x_v207: Option<usize> = method3(backend_v206);
                    let mut v208: Option<i32> = x_v207.map(|x| v29(x));
                    let at_v210: i32 = v208.unwrap_or(-1i32);
                    let mut v211: bool = at_v210 < 0i32;
                    let backend_v246: Rc<str> = if v211 {
                        let v212: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                        v212
                    } else {
                        let backend_v213: i32 = at_v210.wrapping_add(13i32);
                        let v214: i32 = (backend_v8.clone().len() as i32);
                        let backend_v215: i32 = v214.wrapping_sub(backend_v213);
                        let x_v216: usize = ((backend_v213) as usize);
                        let backend_v217: i32 = backend_v213.wrapping_add(backend_v215);
                        let x_v218: usize = ((backend_v217) as usize);
                        let backend_v219: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v216..x_v218]);
                        let v220: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                        let v221: bool = backend_v219.starts_with(&*v220);
                        if v221 {
                            let mut v222: i32 = (backend_v219.clone().len() as i32);
                            let backend_v223: i32 = v222.wrapping_sub(1i32);
                            let x_v224: usize = ((1i32) as usize);
                            let backend_v225: i32 = 1i32.wrapping_add(backend_v223);
                            let x_v226: usize = ((backend_v225) as usize);
                            let tail_v227: Rc<str> = Rc::<str>::from(&(backend_v219)[x_v224..x_v226]);
                            let backend_v228: Option<usize> = tail_v227.find(&*v220);
                            let x_v229: Option<usize> = method3(backend_v228);
                            let mut v230: Option<i32> = x_v229.map(|x| v29(x));
                            let close_v232: i32 = v230.unwrap_or(-1i32);
                            let v233: bool = close_v232 < 0i32;
                            if v233 {
                                let v234: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                v234
                            } else {
                                let x_v235: usize = ((0i32) as usize);
                                let x_v236: usize = ((close_v232) as usize);
                                let v237: Rc<str> = Rc::<str>::from(&(tail_v227)[x_v235..x_v236]);
                                v237
                            }
                        } else {
                            let i_v239: i32 = 0i32;
                            let backend_v240: i32 = value_end_from_12(backend_v219.clone(), i_v239);
                            let x_v241: usize = ((0i32) as usize);
                            let x_v242: usize = ((backend_v240) as usize);
                            let backend_v243: Rc<str> = Rc::<str>::from(&(backend_v219)[x_v241..x_v242]);
                            let v244: Rc<str> = Rc::<str>::from((backend_v243).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                            v244
                        }
                    };
                    let t_v247: Rc<str> = Rc::<str>::from((backend_v246).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                    let v248: bool = t_v247.starts_with(&*v70);
                    let backend_v262: i32 = if v248 {
                        let v249: i32 = (t_v247.clone().len() as i32);
                        let backend_v250: i32 = v249.wrapping_sub(1i32);
                        let x_v251: usize = ((1i32) as usize);
                        let backend_v252: i32 = 1i32.wrapping_add(backend_v250);
                        let x_v253: usize = ((backend_v252) as usize);
                        let body_v254: Rc<str> = Rc::<str>::from(&(t_v247)[x_v251..x_v253]);
                        let i_v255: i32 = 0i32;
                        let acc_v256: i32 = 0i32;
                        let v257: i32 = digits_from_7(body_v254, i_v255, acc_v256);
                        let v258: i32 = v257.wrapping_neg();
                        v258
                    } else {
                        let i_v259: i32 = 0i32;
                        let acc_v260: i32 = 0i32;
                        digits_from_7(t_v247, i_v259, acc_v260)
                    };
                    let v263: bool = backend_v262 < 0i32;
                    let b_v269: Rc<str> = if v263 {
                        let backend_v264: i32 = backend_v262.wrapping_neg();
                        let b_v265: Rc<str> = Rc::<str>::from((backend_v264).to_string());
                        let v267: Rc<str> = string_concat(&["(0 - ", &*b_v265, ")"]);
                        v267
                    } else {
                        let v268: Rc<str> = Rc::<str>::from((backend_v262).to_string());
                        v268
                    };
                    let a_v271: Rc<str> = string_concat(&["(hits ", &*b_v269, " "]);
                    let search_v272: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" maxDamage = "); } LIT.with(|lit| lit.clone()) };
                    let backend_v273: Option<usize> = backend_v8.find(&*search_v272);
                    let x_v274: Option<usize> = method3(backend_v273);
                    let mut v275: Option<i32> = x_v274.map(|x| v29(x));
                    let at_v277: i32 = v275.unwrap_or(-1i32);
                    let v278: bool = at_v277 < 0i32;
                    let backend_v313: Rc<str> = if v278 {
                        let v279: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                        v279
                    } else {
                        let backend_v280: i32 = at_v277.wrapping_add(13i32);
                        let v281: i32 = (backend_v8.clone().len() as i32);
                        let backend_v282: i32 = v281.wrapping_sub(backend_v280);
                        let x_v283: usize = ((backend_v280) as usize);
                        let backend_v284: i32 = backend_v280.wrapping_add(backend_v282);
                        let x_v285: usize = ((backend_v284) as usize);
                        let backend_v286: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v283..x_v285]);
                        let v287: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                        let v288: bool = backend_v286.starts_with(&*v287);
                        if v288 {
                            let v289: i32 = (backend_v286.clone().len() as i32);
                            let backend_v290: i32 = v289.wrapping_sub(1i32);
                            let x_v291: usize = ((1i32) as usize);
                            let backend_v292: i32 = 1i32.wrapping_add(backend_v290);
                            let x_v293: usize = ((backend_v292) as usize);
                            let tail_v294: Rc<str> = Rc::<str>::from(&(backend_v286)[x_v291..x_v293]);
                            let backend_v295: Option<usize> = tail_v294.find(&*v287);
                            let x_v296: Option<usize> = method3(backend_v295);
                            let mut v297: Option<i32> = x_v296.map(|x| v29(x));
                            let close_v299: i32 = v297.unwrap_or(-1i32);
                            let v300: bool = close_v299 < 0i32;
                            if v300 {
                                let v301: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                v301
                            } else {
                                let x_v302: usize = ((0i32) as usize);
                                let x_v303: usize = ((close_v299) as usize);
                                let v304: Rc<str> = Rc::<str>::from(&(tail_v294)[x_v302..x_v303]);
                                v304
                            }
                        } else {
                            let i_v306: i32 = 0i32;
                            let backend_v307: i32 = value_end_from_12(backend_v286.clone(), i_v306);
                            let x_v308: usize = ((0i32) as usize);
                            let x_v309: usize = ((backend_v307) as usize);
                            let backend_v310: Rc<str> = Rc::<str>::from(&(backend_v286)[x_v308..x_v309]);
                            let mut v311: Rc<str> = Rc::<str>::from((backend_v310).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                            v311
                        }
                    };
                    let t_v314: Rc<str> = Rc::<str>::from((backend_v313).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                    let v315: bool = t_v314.starts_with(&*v70);
                    let backend_v329: i32 = if v315 {
                        let v316: i32 = (t_v314.clone().len() as i32);
                        let backend_v317: i32 = v316.wrapping_sub(1i32);
                        let x_v318: usize = ((1i32) as usize);
                        let backend_v319: i32 = 1i32.wrapping_add(backend_v317);
                        let x_v320: usize = ((backend_v319) as usize);
                        let body_v321: Rc<str> = Rc::<str>::from(&(t_v314)[x_v318..x_v320]);
                        let i_v322: i32 = 0i32;
                        let acc_v323: i32 = 0i32;
                        let v324: i32 = digits_from_7(body_v321, i_v322, acc_v323);
                        let v325: i32 = v324.wrapping_neg();
                        v325
                    } else {
                        let i_v326: i32 = 0i32;
                        let acc_v327: i32 = 0i32;
                        digits_from_7(t_v314, i_v326, acc_v327)
                    };
                    let v330: bool = backend_v329 < 0i32;
                    let b_v336: Rc<str> = if v330 {
                        let backend_v331: i32 = backend_v329.wrapping_neg();
                        let b_v332: Rc<str> = Rc::<str>::from((backend_v331).to_string());
                        let v334: Rc<str> = string_concat(&["(0 - ", &*b_v332, ")"]);
                        v334
                    } else {
                        let v335: Rc<str> = Rc::<str>::from((backend_v329).to_string());
                        v335
                    };
                    let v340: Rc<str> = string_concat(&["strike Physical ", &*a_v271, &*b_v336, ") Melee"]);
                    v340
                } else {
                    let backend_v341: Option<usize> = backend_v8.find(&*search_v162);
                    let x_v342: Option<usize> = method3(backend_v341);
                    let mut v343: Option<i32> = x_v342.map(|x| v29(x));
                    let at_v345: i32 = v343.unwrap_or(-1i32);
                    let v346: bool = at_v345 < 0i32;
                    let v381: Rc<str> = if v346 {
                        let v347: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                        v347
                    } else {
                        let backend_v348: i32 = at_v345.wrapping_add(8i32);
                        let v349: i32 = (backend_v8.clone().len() as i32);
                        let backend_v350: i32 = v349.wrapping_sub(backend_v348);
                        let x_v351: usize = ((backend_v348) as usize);
                        let backend_v352: i32 = backend_v348.wrapping_add(backend_v350);
                        let x_v353: usize = ((backend_v352) as usize);
                        let backend_v354: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v351..x_v353]);
                        let v355: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                        let v356: bool = backend_v354.starts_with(&*v355);
                        if v356 {
                            let v357: i32 = (backend_v354.clone().len() as i32);
                            let backend_v358: i32 = v357.wrapping_sub(1i32);
                            let x_v359: usize = ((1i32) as usize);
                            let backend_v360: i32 = 1i32.wrapping_add(backend_v358);
                            let x_v361: usize = ((backend_v360) as usize);
                            let tail_v362: Rc<str> = Rc::<str>::from(&(backend_v354)[x_v359..x_v361]);
                            let backend_v363: Option<usize> = tail_v362.find(&*v355);
                            let x_v364: Option<usize> = method3(backend_v363);
                            let mut v365: Option<i32> = x_v364.map(|x| v29(x));
                            let close_v367: i32 = v365.unwrap_or(-1i32);
                            let v368: bool = close_v367 < 0i32;
                            if v368 {
                                let v369: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                v369
                            } else {
                                let x_v370: usize = ((0i32) as usize);
                                let x_v371: usize = ((close_v367) as usize);
                                let v372: Rc<str> = Rc::<str>::from(&(tail_v362)[x_v370..x_v371]);
                                v372
                            }
                        } else {
                            let i_v374: i32 = 0i32;
                            let backend_v375: i32 = value_end_from_12(backend_v354.clone(), i_v374);
                            let x_v376: usize = ((0i32) as usize);
                            let x_v377: usize = ((backend_v375) as usize);
                            let backend_v378: Rc<str> = Rc::<str>::from(&(backend_v354)[x_v376..x_v377]);
                            let v379: Rc<str> = Rc::<str>::from((backend_v378).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                            v379
                        }
                    };
                    let mut v382: bool = &*v381 == "combat";
                    let mut v460: bool = if v382 {
                        let search_v383: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" type = "); } LIT.with(|lit| lit.clone()) };
                        let backend_v384: Option<usize> = backend_v8.find(&*search_v383);
                        let x_v385: Option<usize> = method3(backend_v384);
                        let mut v386: Option<i32> = x_v385.map(|x| v29(x));
                        let at_v388: i32 = v386.unwrap_or(-1i32);
                        let v389: bool = at_v388 < 0i32;
                        let v424: Rc<str> = if v389 {
                            let v390: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                            v390
                        } else {
                            let backend_v391: i32 = at_v388.wrapping_add(8i32);
                            let v392: i32 = (backend_v8.clone().len() as i32);
                            let backend_v393: i32 = v392.wrapping_sub(backend_v391);
                            let x_v394: usize = ((backend_v391) as usize);
                            let backend_v395: i32 = backend_v391.wrapping_add(backend_v393);
                            let x_v396: usize = ((backend_v395) as usize);
                            let backend_v397: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v394..x_v396]);
                            let v398: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                            let v399: bool = backend_v397.starts_with(&*v398);
                            if v399 {
                                let v400: i32 = (backend_v397.clone().len() as i32);
                                let backend_v401: i32 = v400.wrapping_sub(1i32);
                                let x_v402: usize = ((1i32) as usize);
                                let backend_v403: i32 = 1i32.wrapping_add(backend_v401);
                                let x_v404: usize = ((backend_v403) as usize);
                                let tail_v405: Rc<str> = Rc::<str>::from(&(backend_v397)[x_v402..x_v404]);
                                let backend_v406: Option<usize> = tail_v405.find(&*v398);
                                let x_v407: Option<usize> = method3(backend_v406);
                                let mut v408: Option<i32> = x_v407.map(|x| v29(x));
                                let close_v410: i32 = v408.unwrap_or(-1i32);
                                let v411: bool = close_v410 < 0i32;
                                if v411 {
                                    let v412: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                    v412
                                } else {
                                    let x_v413: usize = ((0i32) as usize);
                                    let x_v414: usize = ((close_v410) as usize);
                                    let v415: Rc<str> = Rc::<str>::from(&(tail_v405)[x_v413..x_v414]);
                                    v415
                                }
                            } else {
                                let i_v417: i32 = 0i32;
                                let backend_v418: i32 = value_end_from_12(backend_v397.clone(), i_v417);
                                let x_v419: usize = ((0i32) as usize);
                                let x_v420: usize = ((backend_v418) as usize);
                                let backend_v421: Rc<str> = Rc::<str>::from(&(backend_v397)[x_v419..x_v420]);
                                let v422: Rc<str> = Rc::<str>::from((backend_v421).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                v422
                            }
                        };
                        let v425: bool = "COMBAT_PHYSICALDAMAGE" == &*v424;
                        let d_v440: Rc<str> = if v425 {
                            let v426: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Physical"); } LIT.with(|lit| lit.clone()) };
                            v426
                        } else {
                            let v427: bool = "COMBAT_FIREDAMAGE" == &*v424;
                            if v427 {
                                let v428: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Fire"); } LIT.with(|lit| lit.clone()) };
                                v428
                            } else {
                                let v429: bool = "COMBAT_ENERGYDAMAGE" == &*v424;
                                if v429 {
                                    let v430: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Energy"); } LIT.with(|lit| lit.clone()) };
                                    v430
                                } else {
                                    let v431: bool = "COMBAT_EARTHDAMAGE" == &*v424;
                                    if v431 {
                                        let v432: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Earth"); } LIT.with(|lit| lit.clone()) };
                                        v432
                                    } else {
                                        let v433: bool = "COMBAT_ICEDAMAGE" == &*v424;
                                        if v433 {
                                            let v434: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Ice"); } LIT.with(|lit| lit.clone()) };
                                            v434
                                        } else {
                                            let v435: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                            v435
                                        }
                                    }
                                }
                            }
                        };
                        let v441: bool = &*d_v440 != "";
                        let v458: Rc<str> = if v441 {
                            d_v440
                        } else {
                            let v442: bool = "COMBAT_HOLYDAMAGE" == &*v424;
                            if v442 {
                                let v443: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Holy"); } LIT.with(|lit| lit.clone()) };
                                v443
                            } else {
                                let v444: bool = "COMBAT_DEATHDAMAGE" == &*v424;
                                if v444 {
                                    let v445: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Death"); } LIT.with(|lit| lit.clone()) };
                                    v445
                                } else {
                                    let v446: bool = "COMBAT_DROWNDAMAGE" == &*v424;
                                    if v446 {
                                        let v447: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Drown"); } LIT.with(|lit| lit.clone()) };
                                        v447
                                    } else {
                                        let v448: bool = "COMBAT_LIFEDRAIN" == &*v424;
                                        if v448 {
                                            let v449: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("LifeDrain"); } LIT.with(|lit| lit.clone()) };
                                            v449
                                        } else {
                                            let v450: bool = "COMBAT_MANADRAIN" == &*v424;
                                            if v450 {
                                                let v451: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("ManaDrain"); } LIT.with(|lit| lit.clone()) };
                                                v451
                                            } else {
                                                let v452: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                v452
                                            }
                                        }
                                    }
                                }
                            }
                        };
                        let v459: bool = &*v458 != "";
                        v459
                    } else {
                        false
                    };
                    if v460 {
                        let v461: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" type = "); } LIT.with(|lit| lit.clone()) };
                        let backend_v462: Option<usize> = backend_v8.find(&*v461);
                        let x_v463: Option<usize> = method3(backend_v462);
                        let mut v464: Option<i32> = x_v463.map(|x| v29(x));
                        let at_v466: i32 = v464.unwrap_or(-1i32);
                        let v467: bool = at_v466 < 0i32;
                        let v502: Rc<str> = if v467 {
                            let v468: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                            v468
                        } else {
                            let backend_v469: i32 = at_v466.wrapping_add(8i32);
                            let v470: i32 = (backend_v8.clone().len() as i32);
                            let backend_v471: i32 = v470.wrapping_sub(backend_v469);
                            let x_v472: usize = ((backend_v469) as usize);
                            let backend_v473: i32 = backend_v469.wrapping_add(backend_v471);
                            let x_v474: usize = ((backend_v473) as usize);
                            let backend_v475: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v472..x_v474]);
                            let v476: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                            let v477: bool = backend_v475.starts_with(&*v476);
                            if v477 {
                                let v478: i32 = (backend_v475.clone().len() as i32);
                                let backend_v479: i32 = v478.wrapping_sub(1i32);
                                let x_v480: usize = ((1i32) as usize);
                                let backend_v481: i32 = 1i32.wrapping_add(backend_v479);
                                let x_v482: usize = ((backend_v481) as usize);
                                let tail_v483: Rc<str> = Rc::<str>::from(&(backend_v475)[x_v480..x_v482]);
                                let backend_v484: Option<usize> = tail_v483.find(&*v476);
                                let x_v485: Option<usize> = method3(backend_v484);
                                let mut v486: Option<i32> = x_v485.map(|x| v29(x));
                                let close_v488: i32 = v486.unwrap_or(-1i32);
                                let v489: bool = close_v488 < 0i32;
                                if v489 {
                                    let v490: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                    v490
                                } else {
                                    let x_v491: usize = ((0i32) as usize);
                                    let x_v492: usize = ((close_v488) as usize);
                                    let v493: Rc<str> = Rc::<str>::from(&(tail_v483)[x_v491..x_v492]);
                                    v493
                                }
                            } else {
                                let i_v495: i32 = 0i32;
                                let backend_v496: i32 = value_end_from_12(backend_v475.clone(), i_v495);
                                let x_v497: usize = ((0i32) as usize);
                                let x_v498: usize = ((backend_v496) as usize);
                                let backend_v499: Rc<str> = Rc::<str>::from(&(backend_v475)[x_v497..x_v498]);
                                let v500: Rc<str> = Rc::<str>::from((backend_v499).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                v500
                            }
                        };
                        let v503: bool = "COMBAT_PHYSICALDAMAGE" == &*v502;
                        let d_v518: Rc<str> = if v503 {
                            let v504: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Physical"); } LIT.with(|lit| lit.clone()) };
                            v504
                        } else {
                            let v505: bool = "COMBAT_FIREDAMAGE" == &*v502;
                            if v505 {
                                let v506: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Fire"); } LIT.with(|lit| lit.clone()) };
                                v506
                            } else {
                                let v507: bool = "COMBAT_ENERGYDAMAGE" == &*v502;
                                if v507 {
                                    let v508: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Energy"); } LIT.with(|lit| lit.clone()) };
                                    v508
                                } else {
                                    let v509: bool = "COMBAT_EARTHDAMAGE" == &*v502;
                                    if v509 {
                                        let v510: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Earth"); } LIT.with(|lit| lit.clone()) };
                                        v510
                                    } else {
                                        let v511: bool = "COMBAT_ICEDAMAGE" == &*v502;
                                        if v511 {
                                            let v512: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Ice"); } LIT.with(|lit| lit.clone()) };
                                            v512
                                        } else {
                                            let v513: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                            v513
                                        }
                                    }
                                }
                            }
                        };
                        let v519: bool = &*d_v518 != "";
                        let b_v536: Rc<str> = if v519 {
                            d_v518
                        } else {
                            let v520: bool = "COMBAT_HOLYDAMAGE" == &*v502;
                            if v520 {
                                let v521: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Holy"); } LIT.with(|lit| lit.clone()) };
                                v521
                            } else {
                                let v522: bool = "COMBAT_DEATHDAMAGE" == &*v502;
                                if v522 {
                                    let v523: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Death"); } LIT.with(|lit| lit.clone()) };
                                    v523
                                } else {
                                    let v524: bool = "COMBAT_DROWNDAMAGE" == &*v502;
                                    if v524 {
                                        let v525: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Drown"); } LIT.with(|lit| lit.clone()) };
                                        v525
                                    } else {
                                        let v526: bool = "COMBAT_LIFEDRAIN" == &*v502;
                                        if v526 {
                                            let v527: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("LifeDrain"); } LIT.with(|lit| lit.clone()) };
                                            v527
                                        } else {
                                            let v528: bool = "COMBAT_MANADRAIN" == &*v502;
                                            if v528 {
                                                let v529: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("ManaDrain"); } LIT.with(|lit| lit.clone()) };
                                                v529
                                            } else {
                                                let v530: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                v530
                                            }
                                        }
                                    }
                                }
                            }
                        };
                        let a_v538: Rc<str> = string_concat(&["strike ", &*b_v536, " "]);
                        let v539: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" minDamage = "); } LIT.with(|lit| lit.clone()) };
                        let backend_v540: Option<usize> = backend_v8.find(&*v539);
                        let x_v541: Option<usize> = method3(backend_v540);
                        let mut v542: Option<i32> = x_v541.map(|x| v29(x));
                        let at_v544: i32 = v542.unwrap_or(-1i32);
                        let v545: bool = at_v544 < 0i32;
                        let backend_v580: Rc<str> = if v545 {
                            let v546: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                            v546
                        } else {
                            let backend_v547: i32 = at_v544.wrapping_add(13i32);
                            let v548: i32 = (backend_v8.clone().len() as i32);
                            let backend_v549: i32 = v548.wrapping_sub(backend_v547);
                            let x_v550: usize = ((backend_v547) as usize);
                            let backend_v551: i32 = backend_v547.wrapping_add(backend_v549);
                            let x_v552: usize = ((backend_v551) as usize);
                            let backend_v553: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v550..x_v552]);
                            let v554: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                            let v555: bool = backend_v553.starts_with(&*v554);
                            if v555 {
                                let v556: i32 = (backend_v553.clone().len() as i32);
                                let backend_v557: i32 = v556.wrapping_sub(1i32);
                                let x_v558: usize = ((1i32) as usize);
                                let backend_v559: i32 = 1i32.wrapping_add(backend_v557);
                                let x_v560: usize = ((backend_v559) as usize);
                                let tail_v561: Rc<str> = Rc::<str>::from(&(backend_v553)[x_v558..x_v560]);
                                let backend_v562: Option<usize> = tail_v561.find(&*v554);
                                let x_v563: Option<usize> = method3(backend_v562);
                                let mut v564: Option<i32> = x_v563.map(|x| v29(x));
                                let close_v566: i32 = v564.unwrap_or(-1i32);
                                let v567: bool = close_v566 < 0i32;
                                if v567 {
                                    let v568: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                    v568
                                } else {
                                    let x_v569: usize = ((0i32) as usize);
                                    let x_v570: usize = ((close_v566) as usize);
                                    let v571: Rc<str> = Rc::<str>::from(&(tail_v561)[x_v569..x_v570]);
                                    v571
                                }
                            } else {
                                let i_v573: i32 = 0i32;
                                let backend_v574: i32 = value_end_from_12(backend_v553.clone(), i_v573);
                                let x_v575: usize = ((0i32) as usize);
                                let x_v576: usize = ((backend_v574) as usize);
                                let backend_v577: Rc<str> = Rc::<str>::from(&(backend_v553)[x_v575..x_v576]);
                                let v578: Rc<str> = Rc::<str>::from((backend_v577).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                v578
                            }
                        };
                        let t_v581: Rc<str> = Rc::<str>::from((backend_v580).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                        let v582: bool = t_v581.starts_with(&*v70);
                        let backend_v596: i32 = if v582 {
                            let v583: i32 = (t_v581.clone().len() as i32);
                            let backend_v584: i32 = v583.wrapping_sub(1i32);
                            let x_v585: usize = ((1i32) as usize);
                            let backend_v586: i32 = 1i32.wrapping_add(backend_v584);
                            let x_v587: usize = ((backend_v586) as usize);
                            let body_v588: Rc<str> = Rc::<str>::from(&(t_v581)[x_v585..x_v587]);
                            let i_v589: i32 = 0i32;
                            let acc_v590: i32 = 0i32;
                            let v591: i32 = digits_from_7(body_v588, i_v589, acc_v590);
                            let v592: i32 = v591.wrapping_neg();
                            v592
                        } else {
                            let i_v593: i32 = 0i32;
                            let acc_v594: i32 = 0i32;
                            digits_from_7(t_v581, i_v593, acc_v594)
                        };
                        let v597: bool = backend_v596 < 0i32;
                        let b_v603: Rc<str> = if v597 {
                            let backend_v598: i32 = backend_v596.wrapping_neg();
                            let b_v599: Rc<str> = Rc::<str>::from((backend_v598).to_string());
                            let v601: Rc<str> = string_concat(&["(0 - ", &*b_v599, ")"]);
                            v601
                        } else {
                            let v602: Rc<str> = Rc::<str>::from((backend_v596).to_string());
                            v602
                        };
                        let a_v605: Rc<str> = string_concat(&["(hits ", &*b_v603, " "]);
                        let v606: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" maxDamage = "); } LIT.with(|lit| lit.clone()) };
                        let backend_v607: Option<usize> = backend_v8.find(&*v606);
                        let x_v608: Option<usize> = method3(backend_v607);
                        let mut v609: Option<i32> = x_v608.map(|x| v29(x));
                        let at_v611: i32 = v609.unwrap_or(-1i32);
                        let v612: bool = at_v611 < 0i32;
                        let backend_v647: Rc<str> = if v612 {
                            let v613: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                            v613
                        } else {
                            let backend_v614: i32 = at_v611.wrapping_add(13i32);
                            let v615: i32 = (backend_v8.clone().len() as i32);
                            let backend_v616: i32 = v615.wrapping_sub(backend_v614);
                            let x_v617: usize = ((backend_v614) as usize);
                            let backend_v618: i32 = backend_v614.wrapping_add(backend_v616);
                            let x_v619: usize = ((backend_v618) as usize);
                            let backend_v620: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v617..x_v619]);
                            let v621: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                            let v622: bool = backend_v620.starts_with(&*v621);
                            if v622 {
                                let v623: i32 = (backend_v620.clone().len() as i32);
                                let backend_v624: i32 = v623.wrapping_sub(1i32);
                                let x_v625: usize = ((1i32) as usize);
                                let backend_v626: i32 = 1i32.wrapping_add(backend_v624);
                                let x_v627: usize = ((backend_v626) as usize);
                                let tail_v628: Rc<str> = Rc::<str>::from(&(backend_v620)[x_v625..x_v627]);
                                let backend_v629: Option<usize> = tail_v628.find(&*v621);
                                let x_v630: Option<usize> = method3(backend_v629);
                                let mut v631: Option<i32> = x_v630.map(|x| v29(x));
                                let close_v633: i32 = v631.unwrap_or(-1i32);
                                let v634: bool = close_v633 < 0i32;
                                if v634 {
                                    let v635: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                    v635
                                } else {
                                    let x_v636: usize = ((0i32) as usize);
                                    let x_v637: usize = ((close_v633) as usize);
                                    let v638: Rc<str> = Rc::<str>::from(&(tail_v628)[x_v636..x_v637]);
                                    v638
                                }
                            } else {
                                let i_v640: i32 = 0i32;
                                let backend_v641: i32 = value_end_from_12(backend_v620.clone(), i_v640);
                                let x_v642: usize = ((0i32) as usize);
                                let x_v643: usize = ((backend_v641) as usize);
                                let backend_v644: Rc<str> = Rc::<str>::from(&(backend_v620)[x_v642..x_v643]);
                                let v645: Rc<str> = Rc::<str>::from((backend_v644).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                v645
                            }
                        };
                        let t_v648: Rc<str> = Rc::<str>::from((backend_v647).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                        let v649: bool = t_v648.starts_with(&*v70);
                        let backend_v663: i32 = if v649 {
                            let v650: i32 = (t_v648.clone().len() as i32);
                            let backend_v651: i32 = v650.wrapping_sub(1i32);
                            let x_v652: usize = ((1i32) as usize);
                            let backend_v653: i32 = 1i32.wrapping_add(backend_v651);
                            let x_v654: usize = ((backend_v653) as usize);
                            let body_v655: Rc<str> = Rc::<str>::from(&(t_v648)[x_v652..x_v654]);
                            let i_v656: i32 = 0i32;
                            let acc_v657: i32 = 0i32;
                            let v658: i32 = digits_from_7(body_v655, i_v656, acc_v657);
                            let v659: i32 = v658.wrapping_neg();
                            v659
                        } else {
                            let i_v660: i32 = 0i32;
                            let acc_v661: i32 = 0i32;
                            digits_from_7(t_v648, i_v660, acc_v661)
                        };
                        let v664: bool = backend_v663 < 0i32;
                        let b_v670: Rc<str> = if v664 {
                            let backend_v665: i32 = backend_v663.wrapping_neg();
                            let b_v666: Rc<str> = Rc::<str>::from((backend_v665).to_string());
                            let v668: Rc<str> = string_concat(&["(0 - ", &*b_v666, ")"]);
                            v668
                        } else {
                            let v669: Rc<str> = Rc::<str>::from((backend_v663).to_string());
                            v669
                        };
                        let a_v674: Rc<str> = string_concat(&[&*a_v538, &*a_v605, &*b_v670, ") "]);
                        let search_v675: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" length = "); } LIT.with(|lit| lit.clone()) };
                        let backend_v676: Option<usize> = backend_v8.find(&*search_v675);
                        let x_v677: Option<usize> = method3(backend_v676);
                        let mut v678: Option<i32> = x_v677.map(|x| v29(x));
                        let mut v680: i32 = v678.unwrap_or(-1i32);
                        let v681: bool = v680 >= 0i32;
                        let b_v1154: Rc<str> = if v681 {
                            let backend_v682: Option<usize> = backend_v8.find(&*search_v675);
                            let x_v683: Option<usize> = method3(backend_v682);
                            let mut v684: Option<i32> = x_v683.map(|x| v29(x));
                            let at_v686: i32 = v684.unwrap_or(-1i32);
                            let v687: bool = at_v686 < 0i32;
                            let backend_v722: Rc<str> = if v687 {
                                let v688: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                v688
                            } else {
                                let backend_v689: i32 = at_v686.wrapping_add(10i32);
                                let v690: i32 = (backend_v8.clone().len() as i32);
                                let backend_v691: i32 = v690.wrapping_sub(backend_v689);
                                let x_v692: usize = ((backend_v689) as usize);
                                let backend_v693: i32 = backend_v689.wrapping_add(backend_v691);
                                let x_v694: usize = ((backend_v693) as usize);
                                let backend_v695: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v692..x_v694]);
                                let v696: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                let v697: bool = backend_v695.starts_with(&*v696);
                                if v697 {
                                    let v698: i32 = (backend_v695.clone().len() as i32);
                                    let backend_v699: i32 = v698.wrapping_sub(1i32);
                                    let x_v700: usize = ((1i32) as usize);
                                    let backend_v701: i32 = 1i32.wrapping_add(backend_v699);
                                    let x_v702: usize = ((backend_v701) as usize);
                                    let tail_v703: Rc<str> = Rc::<str>::from(&(backend_v695)[x_v700..x_v702]);
                                    let backend_v704: Option<usize> = tail_v703.find(&*v696);
                                    let x_v705: Option<usize> = method3(backend_v704);
                                    let mut v706: Option<i32> = x_v705.map(|x| v29(x));
                                    let close_v708: i32 = v706.unwrap_or(-1i32);
                                    let v709: bool = close_v708 < 0i32;
                                    if v709 {
                                        let v710: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                        v710
                                    } else {
                                        let x_v711: usize = ((0i32) as usize);
                                        let x_v712: usize = ((close_v708) as usize);
                                        let v713: Rc<str> = Rc::<str>::from(&(tail_v703)[x_v711..x_v712]);
                                        v713
                                    }
                                } else {
                                    let i_v715: i32 = 0i32;
                                    let backend_v716: i32 = value_end_from_12(backend_v695.clone(), i_v715);
                                    let x_v717: usize = ((0i32) as usize);
                                    let x_v718: usize = ((backend_v716) as usize);
                                    let backend_v719: Rc<str> = Rc::<str>::from(&(backend_v695)[x_v717..x_v718]);
                                    let v720: Rc<str> = Rc::<str>::from((backend_v719).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                    v720
                                }
                            };
                            let t_v723: Rc<str> = Rc::<str>::from((backend_v722).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                            let v724: bool = t_v723.starts_with(&*v70);
                            let backend_v738: i32 = if v724 {
                                let v725: i32 = (t_v723.clone().len() as i32);
                                let backend_v726: i32 = v725.wrapping_sub(1i32);
                                let x_v727: usize = ((1i32) as usize);
                                let backend_v728: i32 = 1i32.wrapping_add(backend_v726);
                                let x_v729: usize = ((backend_v728) as usize);
                                let body_v730: Rc<str> = Rc::<str>::from(&(t_v723)[x_v727..x_v729]);
                                let i_v731: i32 = 0i32;
                                let acc_v732: i32 = 0i32;
                                let v733: i32 = digits_from_7(body_v730, i_v731, acc_v732);
                                let v734: i32 = v733.wrapping_neg();
                                v734
                            } else {
                                let i_v735: i32 = 0i32;
                                let acc_v736: i32 = 0i32;
                                digits_from_7(t_v723, i_v735, acc_v736)
                            };
                            let v739: bool = backend_v738 < 0i32;
                            let b_v745: Rc<str> = if v739 {
                                let backend_v740: i32 = backend_v738.wrapping_neg();
                                let b_v741: Rc<str> = Rc::<str>::from((backend_v740).to_string());
                                let v743: Rc<str> = string_concat(&["(0 - ", &*b_v741, ")"]);
                                v743
                            } else {
                                let v744: Rc<str> = Rc::<str>::from((backend_v738).to_string());
                                v744
                            };
                            let len_v747: Rc<str> = string_concat(&["(tiles ", &*b_v745, ")"]);
                            let search_v748: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" spread = "); } LIT.with(|lit| lit.clone()) };
                            let backend_v749: Option<usize> = backend_v8.find(&*search_v748);
                            let x_v750: Option<usize> = method3(backend_v749);
                            let mut v751: Option<i32> = x_v750.map(|x| v29(x));
                            let at_v753: i32 = v751.unwrap_or(-1i32);
                            let v754: bool = at_v753 < 0i32;
                            let backend_v789: Rc<str> = if v754 {
                                let v755: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                v755
                            } else {
                                let backend_v756: i32 = at_v753.wrapping_add(10i32);
                                let v757: i32 = (backend_v8.clone().len() as i32);
                                let backend_v758: i32 = v757.wrapping_sub(backend_v756);
                                let x_v759: usize = ((backend_v756) as usize);
                                let backend_v760: i32 = backend_v756.wrapping_add(backend_v758);
                                let x_v761: usize = ((backend_v760) as usize);
                                let backend_v762: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v759..x_v761]);
                                let v763: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                let v764: bool = backend_v762.starts_with(&*v763);
                                if v764 {
                                    let v765: i32 = (backend_v762.clone().len() as i32);
                                    let backend_v766: i32 = v765.wrapping_sub(1i32);
                                    let x_v767: usize = ((1i32) as usize);
                                    let backend_v768: i32 = 1i32.wrapping_add(backend_v766);
                                    let x_v769: usize = ((backend_v768) as usize);
                                    let tail_v770: Rc<str> = Rc::<str>::from(&(backend_v762)[x_v767..x_v769]);
                                    let backend_v771: Option<usize> = tail_v770.find(&*v763);
                                    let x_v772: Option<usize> = method3(backend_v771);
                                    let mut v773: Option<i32> = x_v772.map(|x| v29(x));
                                    let close_v775: i32 = v773.unwrap_or(-1i32);
                                    let v776: bool = close_v775 < 0i32;
                                    if v776 {
                                        let v777: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                        v777
                                    } else {
                                        let x_v778: usize = ((0i32) as usize);
                                        let x_v779: usize = ((close_v775) as usize);
                                        let v780: Rc<str> = Rc::<str>::from(&(tail_v770)[x_v778..x_v779]);
                                        v780
                                    }
                                } else {
                                    let i_v782: i32 = 0i32;
                                    let backend_v783: i32 = value_end_from_12(backend_v762.clone(), i_v782);
                                    let x_v784: usize = ((0i32) as usize);
                                    let x_v785: usize = ((backend_v783) as usize);
                                    let backend_v786: Rc<str> = Rc::<str>::from(&(backend_v762)[x_v784..x_v785]);
                                    let v787: Rc<str> = Rc::<str>::from((backend_v786).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                    v787
                                }
                            };
                            let t_v790: Rc<str> = Rc::<str>::from((backend_v789).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                            let v791: bool = t_v790.starts_with(&*v70);
                            let v805: i32 = if v791 {
                                let v792: i32 = (t_v790.clone().len() as i32);
                                let backend_v793: i32 = v792.wrapping_sub(1i32);
                                let x_v794: usize = ((1i32) as usize);
                                let backend_v795: i32 = 1i32.wrapping_add(backend_v793);
                                let x_v796: usize = ((backend_v795) as usize);
                                let body_v797: Rc<str> = Rc::<str>::from(&(t_v790)[x_v794..x_v796]);
                                let i_v798: i32 = 0i32;
                                let acc_v799: i32 = 0i32;
                                let v800: i32 = digits_from_7(body_v797, i_v798, acc_v799);
                                let v801: i32 = v800.wrapping_neg();
                                v801
                            } else {
                                let i_v802: i32 = 0i32;
                                let acc_v803: i32 = 0i32;
                                digits_from_7(t_v790, i_v802, acc_v803)
                            };
                            let v806: bool = v805 == 0i32;
                            if v806 {
                                let v808: Rc<str> = string_concat(&["(beam ", &*len_v747, ")"]);
                                v808
                            } else {
                                let a_v810: Rc<str> = string_concat(&["(wave ", &*len_v747, " "]);
                                let backend_v811: Option<usize> = backend_v8.find(&*search_v748);
                                let x_v812: Option<usize> = method3(backend_v811);
                                let mut v813: Option<i32> = x_v812.map(|x| v29(x));
                                let at_v815: i32 = v813.unwrap_or(-1i32);
                                let v816: bool = at_v815 < 0i32;
                                let backend_v851: Rc<str> = if v816 {
                                    let v817: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                    v817
                                } else {
                                    let backend_v818: i32 = at_v815.wrapping_add(10i32);
                                    let v819: i32 = (backend_v8.clone().len() as i32);
                                    let backend_v820: i32 = v819.wrapping_sub(backend_v818);
                                    let x_v821: usize = ((backend_v818) as usize);
                                    let backend_v822: i32 = backend_v818.wrapping_add(backend_v820);
                                    let x_v823: usize = ((backend_v822) as usize);
                                    let backend_v824: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v821..x_v823]);
                                    let v825: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                    let v826: bool = backend_v824.starts_with(&*v825);
                                    if v826 {
                                        let v827: i32 = (backend_v824.clone().len() as i32);
                                        let backend_v828: i32 = v827.wrapping_sub(1i32);
                                        let x_v829: usize = ((1i32) as usize);
                                        let backend_v830: i32 = 1i32.wrapping_add(backend_v828);
                                        let x_v831: usize = ((backend_v830) as usize);
                                        let tail_v832: Rc<str> = Rc::<str>::from(&(backend_v824)[x_v829..x_v831]);
                                        let backend_v833: Option<usize> = tail_v832.find(&*v825);
                                        let x_v834: Option<usize> = method3(backend_v833);
                                        let mut v835: Option<i32> = x_v834.map(|x| v29(x));
                                        let close_v837: i32 = v835.unwrap_or(-1i32);
                                        let v838: bool = close_v837 < 0i32;
                                        if v838 {
                                            let v839: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                            v839
                                        } else {
                                            let x_v840: usize = ((0i32) as usize);
                                            let x_v841: usize = ((close_v837) as usize);
                                            let v842: Rc<str> = Rc::<str>::from(&(tail_v832)[x_v840..x_v841]);
                                            v842
                                        }
                                    } else {
                                        let i_v844: i32 = 0i32;
                                        let backend_v845: i32 = value_end_from_12(backend_v824.clone(), i_v844);
                                        let x_v846: usize = ((0i32) as usize);
                                        let x_v847: usize = ((backend_v845) as usize);
                                        let backend_v848: Rc<str> = Rc::<str>::from(&(backend_v824)[x_v846..x_v847]);
                                        let v849: Rc<str> = Rc::<str>::from((backend_v848).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                        v849
                                    }
                                };
                                let t_v852: Rc<str> = Rc::<str>::from((backend_v851).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                let v853: bool = t_v852.starts_with(&*v70);
                                let backend_v867: i32 = if v853 {
                                    let v854: i32 = (t_v852.clone().len() as i32);
                                    let backend_v855: i32 = v854.wrapping_sub(1i32);
                                    let x_v856: usize = ((1i32) as usize);
                                    let backend_v857: i32 = 1i32.wrapping_add(backend_v855);
                                    let x_v858: usize = ((backend_v857) as usize);
                                    let body_v859: Rc<str> = Rc::<str>::from(&(t_v852)[x_v856..x_v858]);
                                    let i_v860: i32 = 0i32;
                                    let acc_v861: i32 = 0i32;
                                    let v862: i32 = digits_from_7(body_v859, i_v860, acc_v861);
                                    let v863: i32 = v862.wrapping_neg();
                                    v863
                                } else {
                                    let i_v864: i32 = 0i32;
                                    let acc_v865: i32 = 0i32;
                                    digits_from_7(t_v852, i_v864, acc_v865)
                                };
                                let v868: bool = backend_v867 < 0i32;
                                let b_v874: Rc<str> = if v868 {
                                    let backend_v869: i32 = backend_v867.wrapping_neg();
                                    let b_v870: Rc<str> = Rc::<str>::from((backend_v869).to_string());
                                    let v872: Rc<str> = string_concat(&["(0 - ", &*b_v870, ")"]);
                                    v872
                                } else {
                                    let v873: Rc<str> = Rc::<str>::from((backend_v867).to_string());
                                    v873
                                };
                                let v876: Rc<str> = string_concat(&[&*a_v810, &*b_v874, ")"]);
                                v876
                            }
                        } else {
                            let search_v878: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" radius = "); } LIT.with(|lit| lit.clone()) };
                            let backend_v879: Option<usize> = backend_v8.find(&*search_v878);
                            let x_v880: Option<usize> = method3(backend_v879);
                            let mut v881: Option<i32> = x_v880.map(|x| v29(x));
                            let mut v883: i32 = v881.unwrap_or(-1i32);
                            let v884: bool = v883 >= 0i32;
                            if v884 {
                                let backend_v885: Option<usize> = backend_v8.find(&*search_v878);
                                let x_v886: Option<usize> = method3(backend_v885);
                                let mut v887: Option<i32> = x_v886.map(|x| v29(x));
                                let at_v889: i32 = v887.unwrap_or(-1i32);
                                let v890: bool = at_v889 < 0i32;
                                let backend_v925: Rc<str> = if v890 {
                                    let v891: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                    v891
                                } else {
                                    let backend_v892: i32 = at_v889.wrapping_add(10i32);
                                    let v893: i32 = (backend_v8.clone().len() as i32);
                                    let backend_v894: i32 = v893.wrapping_sub(backend_v892);
                                    let x_v895: usize = ((backend_v892) as usize);
                                    let backend_v896: i32 = backend_v892.wrapping_add(backend_v894);
                                    let x_v897: usize = ((backend_v896) as usize);
                                    let backend_v898: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v895..x_v897]);
                                    let v899: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                    let v900: bool = backend_v898.starts_with(&*v899);
                                    if v900 {
                                        let v901: i32 = (backend_v898.clone().len() as i32);
                                        let backend_v902: i32 = v901.wrapping_sub(1i32);
                                        let x_v903: usize = ((1i32) as usize);
                                        let backend_v904: i32 = 1i32.wrapping_add(backend_v902);
                                        let x_v905: usize = ((backend_v904) as usize);
                                        let tail_v906: Rc<str> = Rc::<str>::from(&(backend_v898)[x_v903..x_v905]);
                                        let backend_v907: Option<usize> = tail_v906.find(&*v899);
                                        let x_v908: Option<usize> = method3(backend_v907);
                                        let mut v909: Option<i32> = x_v908.map(|x| v29(x));
                                        let close_v911: i32 = v909.unwrap_or(-1i32);
                                        let v912: bool = close_v911 < 0i32;
                                        if v912 {
                                            let v913: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                            v913
                                        } else {
                                            let x_v914: usize = ((0i32) as usize);
                                            let x_v915: usize = ((close_v911) as usize);
                                            let v916: Rc<str> = Rc::<str>::from(&(tail_v906)[x_v914..x_v915]);
                                            v916
                                        }
                                    } else {
                                        let i_v918: i32 = 0i32;
                                        let backend_v919: i32 = value_end_from_12(backend_v898.clone(), i_v918);
                                        let x_v920: usize = ((0i32) as usize);
                                        let x_v921: usize = ((backend_v919) as usize);
                                        let backend_v922: Rc<str> = Rc::<str>::from(&(backend_v898)[x_v920..x_v921]);
                                        let v923: Rc<str> = Rc::<str>::from((backend_v922).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                        v923
                                    }
                                };
                                let t_v926: Rc<str> = Rc::<str>::from((backend_v925).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                let v927: bool = t_v926.starts_with(&*v70);
                                let backend_v941: i32 = if v927 {
                                    let v928: i32 = (t_v926.clone().len() as i32);
                                    let backend_v929: i32 = v928.wrapping_sub(1i32);
                                    let x_v930: usize = ((1i32) as usize);
                                    let backend_v931: i32 = 1i32.wrapping_add(backend_v929);
                                    let x_v932: usize = ((backend_v931) as usize);
                                    let body_v933: Rc<str> = Rc::<str>::from(&(t_v926)[x_v930..x_v932]);
                                    let i_v934: i32 = 0i32;
                                    let acc_v935: i32 = 0i32;
                                    let v936: i32 = digits_from_7(body_v933, i_v934, acc_v935);
                                    let v937: i32 = v936.wrapping_neg();
                                    v937
                                } else {
                                    let i_v938: i32 = 0i32;
                                    let acc_v939: i32 = 0i32;
                                    digits_from_7(t_v926, i_v938, acc_v939)
                                };
                                let v942: bool = backend_v941 < 0i32;
                                let b_v948: Rc<str> = if v942 {
                                    let backend_v943: i32 = backend_v941.wrapping_neg();
                                    let b_v944: Rc<str> = Rc::<str>::from((backend_v943).to_string());
                                    let v946: Rc<str> = string_concat(&["(0 - ", &*b_v944, ")"]);
                                    v946
                                } else {
                                    let v947: Rc<str> = Rc::<str>::from((backend_v941).to_string());
                                    v947
                                };
                                let radius_v950: Rc<str> = string_concat(&["(tiles ", &*b_v948, ")"]);
                                let search_v951: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" target = "); } LIT.with(|lit| lit.clone()) };
                                let backend_v952: Option<usize> = backend_v8.find(&*search_v951);
                                let x_v953: Option<usize> = method3(backend_v952);
                                let mut v954: Option<i32> = x_v953.map(|x| v29(x));
                                let at_v956: i32 = v954.unwrap_or(-1i32);
                                let v957: bool = at_v956 < 0i32;
                                let v992: Rc<str> = if v957 {
                                    let v958: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                    v958
                                } else {
                                    let backend_v959: i32 = at_v956.wrapping_add(10i32);
                                    let v960: i32 = (backend_v8.clone().len() as i32);
                                    let backend_v961: i32 = v960.wrapping_sub(backend_v959);
                                    let x_v962: usize = ((backend_v959) as usize);
                                    let backend_v963: i32 = backend_v959.wrapping_add(backend_v961);
                                    let x_v964: usize = ((backend_v963) as usize);
                                    let backend_v965: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v962..x_v964]);
                                    let v966: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                    let v967: bool = backend_v965.starts_with(&*v966);
                                    if v967 {
                                        let v968: i32 = (backend_v965.clone().len() as i32);
                                        let backend_v969: i32 = v968.wrapping_sub(1i32);
                                        let x_v970: usize = ((1i32) as usize);
                                        let backend_v971: i32 = 1i32.wrapping_add(backend_v969);
                                        let x_v972: usize = ((backend_v971) as usize);
                                        let tail_v973: Rc<str> = Rc::<str>::from(&(backend_v965)[x_v970..x_v972]);
                                        let backend_v974: Option<usize> = tail_v973.find(&*v966);
                                        let x_v975: Option<usize> = method3(backend_v974);
                                        let mut v976: Option<i32> = x_v975.map(|x| v29(x));
                                        let close_v978: i32 = v976.unwrap_or(-1i32);
                                        let v979: bool = close_v978 < 0i32;
                                        if v979 {
                                            let v980: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                            v980
                                        } else {
                                            let x_v981: usize = ((0i32) as usize);
                                            let x_v982: usize = ((close_v978) as usize);
                                            let v983: Rc<str> = Rc::<str>::from(&(tail_v973)[x_v981..x_v982]);
                                            v983
                                        }
                                    } else {
                                        let i_v985: i32 = 0i32;
                                        let backend_v986: i32 = value_end_from_12(backend_v965.clone(), i_v985);
                                        let x_v987: usize = ((0i32) as usize);
                                        let x_v988: usize = ((backend_v986) as usize);
                                        let backend_v989: Rc<str> = Rc::<str>::from(&(backend_v965)[x_v987..x_v988]);
                                        let v990: Rc<str> = Rc::<str>::from((backend_v989).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                        v990
                                    }
                                };
                                let mut v993: bool = &*v992 == "true";
                                let mut v1001: bool = if v993 {
                                    true
                                } else {
                                    let search_v994: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" range = "); } LIT.with(|lit| lit.clone()) };
                                    let backend_v995: Option<usize> = backend_v8.find(&*search_v994);
                                    let x_v996: Option<usize> = method3(backend_v995);
                                    let mut v997: Option<i32> = x_v996.map(|x| v29(x));
                                    let v999: i32 = v997.unwrap_or(-1i32);
                                    let v1000: bool = v999 >= 0i32;
                                    v1000
                                };
                                if v1001 {
                                    let v1002: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" range = "); } LIT.with(|lit| lit.clone()) };
                                    let backend_v1003: Option<usize> = backend_v8.find(&*v1002);
                                    let x_v1004: Option<usize> = method3(backend_v1003);
                                    let mut v1005: Option<i32> = x_v1004.map(|x| v29(x));
                                    let at_v1007: i32 = v1005.unwrap_or(-1i32);
                                    let v1008: bool = at_v1007 < 0i32;
                                    let backend_v1043: Rc<str> = if v1008 {
                                        let v1009: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                        v1009
                                    } else {
                                        let backend_v1010: i32 = at_v1007.wrapping_add(9i32);
                                        let v1011: i32 = (backend_v8.clone().len() as i32);
                                        let backend_v1012: i32 = v1011.wrapping_sub(backend_v1010);
                                        let x_v1013: usize = ((backend_v1010) as usize);
                                        let backend_v1014: i32 = backend_v1010.wrapping_add(backend_v1012);
                                        let x_v1015: usize = ((backend_v1014) as usize);
                                        let backend_v1016: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v1013..x_v1015]);
                                        let v1017: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                        let v1018: bool = backend_v1016.starts_with(&*v1017);
                                        if v1018 {
                                            let v1019: i32 = (backend_v1016.clone().len() as i32);
                                            let backend_v1020: i32 = v1019.wrapping_sub(1i32);
                                            let x_v1021: usize = ((1i32) as usize);
                                            let backend_v1022: i32 = 1i32.wrapping_add(backend_v1020);
                                            let x_v1023: usize = ((backend_v1022) as usize);
                                            let tail_v1024: Rc<str> = Rc::<str>::from(&(backend_v1016)[x_v1021..x_v1023]);
                                            let backend_v1025: Option<usize> = tail_v1024.find(&*v1017);
                                            let x_v1026: Option<usize> = method3(backend_v1025);
                                            let mut v1027: Option<i32> = x_v1026.map(|x| v29(x));
                                            let close_v1029: i32 = v1027.unwrap_or(-1i32);
                                            let v1030: bool = close_v1029 < 0i32;
                                            if v1030 {
                                                let v1031: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                v1031
                                            } else {
                                                let x_v1032: usize = ((0i32) as usize);
                                                let x_v1033: usize = ((close_v1029) as usize);
                                                let v1034: Rc<str> = Rc::<str>::from(&(tail_v1024)[x_v1032..x_v1033]);
                                                v1034
                                            }
                                        } else {
                                            let i_v1036: i32 = 0i32;
                                            let backend_v1037: i32 = value_end_from_12(backend_v1016.clone(), i_v1036);
                                            let x_v1038: usize = ((0i32) as usize);
                                            let x_v1039: usize = ((backend_v1037) as usize);
                                            let backend_v1040: Rc<str> = Rc::<str>::from(&(backend_v1016)[x_v1038..x_v1039]);
                                            let v1041: Rc<str> = Rc::<str>::from((backend_v1040).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                            v1041
                                        }
                                    };
                                    let t_v1044: Rc<str> = Rc::<str>::from((backend_v1043).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                    let v1045: bool = t_v1044.starts_with(&*v70);
                                    let backend_v1059: i32 = if v1045 {
                                        let v1046: i32 = (t_v1044.clone().len() as i32);
                                        let backend_v1047: i32 = v1046.wrapping_sub(1i32);
                                        let x_v1048: usize = ((1i32) as usize);
                                        let backend_v1049: i32 = 1i32.wrapping_add(backend_v1047);
                                        let x_v1050: usize = ((backend_v1049) as usize);
                                        let body_v1051: Rc<str> = Rc::<str>::from(&(t_v1044)[x_v1048..x_v1050]);
                                        let i_v1052: i32 = 0i32;
                                        let acc_v1053: i32 = 0i32;
                                        let v1054: i32 = digits_from_7(body_v1051, i_v1052, acc_v1053);
                                        let v1055: i32 = v1054.wrapping_neg();
                                        v1055
                                    } else {
                                        let i_v1056: i32 = 0i32;
                                        let acc_v1057: i32 = 0i32;
                                        digits_from_7(t_v1044, i_v1056, acc_v1057)
                                    };
                                    let v1060: bool = backend_v1059 < 0i32;
                                    let b_v1066: Rc<str> = if v1060 {
                                        let backend_v1061: i32 = backend_v1059.wrapping_neg();
                                        let b_v1062: Rc<str> = Rc::<str>::from((backend_v1061).to_string());
                                        let v1064: Rc<str> = string_concat(&["(0 - ", &*b_v1062, ")"]);
                                        v1064
                                    } else {
                                        let v1065: Rc<str> = Rc::<str>::from((backend_v1059).to_string());
                                        v1065
                                    };
                                    let v1072: Rc<str> = string_concat(&["(burst (tiles ", &*b_v1066, ") ", &*radius_v950, ")"]);
                                    v1072
                                } else {
                                    let v1074: Rc<str> = string_concat(&["(ring ", &*radius_v950, ")"]);
                                    v1074
                                }
                            } else {
                                let v1076: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" range = "); } LIT.with(|lit| lit.clone()) };
                                let backend_v1077: Option<usize> = backend_v8.find(&*v1076);
                                let x_v1078: Option<usize> = method3(backend_v1077);
                                let mut v1079: Option<i32> = x_v1078.map(|x| v29(x));
                                let mut v1081: i32 = v1079.unwrap_or(-1i32);
                                let v1082: bool = v1081 >= 0i32;
                                if v1082 {
                                    let backend_v1083: Option<usize> = backend_v8.find(&*v1076);
                                    let x_v1084: Option<usize> = method3(backend_v1083);
                                    let mut v1085: Option<i32> = x_v1084.map(|x| v29(x));
                                    let at_v1087: i32 = v1085.unwrap_or(-1i32);
                                    let v1088: bool = at_v1087 < 0i32;
                                    let backend_v1123: Rc<str> = if v1088 {
                                        let v1089: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                        v1089
                                    } else {
                                        let backend_v1090: i32 = at_v1087.wrapping_add(9i32);
                                        let v1091: i32 = (backend_v8.clone().len() as i32);
                                        let backend_v1092: i32 = v1091.wrapping_sub(backend_v1090);
                                        let x_v1093: usize = ((backend_v1090) as usize);
                                        let backend_v1094: i32 = backend_v1090.wrapping_add(backend_v1092);
                                        let x_v1095: usize = ((backend_v1094) as usize);
                                        let backend_v1096: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v1093..x_v1095]);
                                        let v1097: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                        let v1098: bool = backend_v1096.starts_with(&*v1097);
                                        if v1098 {
                                            let v1099: i32 = (backend_v1096.clone().len() as i32);
                                            let backend_v1100: i32 = v1099.wrapping_sub(1i32);
                                            let x_v1101: usize = ((1i32) as usize);
                                            let backend_v1102: i32 = 1i32.wrapping_add(backend_v1100);
                                            let x_v1103: usize = ((backend_v1102) as usize);
                                            let tail_v1104: Rc<str> = Rc::<str>::from(&(backend_v1096)[x_v1101..x_v1103]);
                                            let backend_v1105: Option<usize> = tail_v1104.find(&*v1097);
                                            let x_v1106: Option<usize> = method3(backend_v1105);
                                            let mut v1107: Option<i32> = x_v1106.map(|x| v29(x));
                                            let close_v1109: i32 = v1107.unwrap_or(-1i32);
                                            let v1110: bool = close_v1109 < 0i32;
                                            if v1110 {
                                                let v1111: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                v1111
                                            } else {
                                                let x_v1112: usize = ((0i32) as usize);
                                                let x_v1113: usize = ((close_v1109) as usize);
                                                let v1114: Rc<str> = Rc::<str>::from(&(tail_v1104)[x_v1112..x_v1113]);
                                                v1114
                                            }
                                        } else {
                                            let i_v1116: i32 = 0i32;
                                            let backend_v1117: i32 = value_end_from_12(backend_v1096.clone(), i_v1116);
                                            let x_v1118: usize = ((0i32) as usize);
                                            let x_v1119: usize = ((backend_v1117) as usize);
                                            let backend_v1120: Rc<str> = Rc::<str>::from(&(backend_v1096)[x_v1118..x_v1119]);
                                            let v1121: Rc<str> = Rc::<str>::from((backend_v1120).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                            v1121
                                        }
                                    };
                                    let t_v1124: Rc<str> = Rc::<str>::from((backend_v1123).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                    let v1125: bool = t_v1124.starts_with(&*v70);
                                    let backend_v1139: i32 = if v1125 {
                                        let v1126: i32 = (t_v1124.clone().len() as i32);
                                        let backend_v1127: i32 = v1126.wrapping_sub(1i32);
                                        let x_v1128: usize = ((1i32) as usize);
                                        let backend_v1129: i32 = 1i32.wrapping_add(backend_v1127);
                                        let x_v1130: usize = ((backend_v1129) as usize);
                                        let body_v1131: Rc<str> = Rc::<str>::from(&(t_v1124)[x_v1128..x_v1130]);
                                        let i_v1132: i32 = 0i32;
                                        let acc_v1133: i32 = 0i32;
                                        let v1134: i32 = digits_from_7(body_v1131, i_v1132, acc_v1133);
                                        let v1135: i32 = v1134.wrapping_neg();
                                        v1135
                                    } else {
                                        let i_v1136: i32 = 0i32;
                                        let acc_v1137: i32 = 0i32;
                                        digits_from_7(t_v1124, i_v1136, acc_v1137)
                                    };
                                    let v1140: bool = backend_v1139 < 0i32;
                                    let b_v1146: Rc<str> = if v1140 {
                                        let backend_v1141: i32 = backend_v1139.wrapping_neg();
                                        let b_v1142: Rc<str> = Rc::<str>::from((backend_v1141).to_string());
                                        let v1144: Rc<str> = string_concat(&["(0 - ", &*b_v1142, ")"]);
                                        v1144
                                    } else {
                                        let v1145: Rc<str> = Rc::<str>::from((backend_v1139).to_string());
                                        v1145
                                    };
                                    let v1150: Rc<str> = string_concat(&["(missile (tiles ", &*b_v1146, "))"]);
                                    v1150
                                } else {
                                    let v1151: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Melee"); } LIT.with(|lit| lit.clone()) };
                                    v1151
                                }
                            }
                        };
                        let v1155: Rc<str> = string_concat(&[&*a_v674, &*b_v1154]);
                        v1155
                    } else {
                        let v1156: bool = "firefield" == &*name;
                        let v1165: Rc<str> = if v1156 {
                            let v1157: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Fire"); } LIT.with(|lit| lit.clone()) };
                            v1157
                        } else {
                            let v1158: bool = "energyfield" == &*name;
                            if v1158 {
                                let v1159: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Energy"); } LIT.with(|lit| lit.clone()) };
                                v1159
                            } else {
                                let v1160: bool = "poisonfield" == &*name;
                                if v1160 {
                                    let v1161: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Earth"); } LIT.with(|lit| lit.clone()) };
                                    v1161
                                } else {
                                    let v1162: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                    v1162
                                }
                            }
                        };
                        let v1166: bool = &*v1165 != "";
                        if v1166 {
                            let b_v1175: Rc<str> = if v1156 {
                                let v1167: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Fire"); } LIT.with(|lit| lit.clone()) };
                                v1167
                            } else {
                                let v1168: bool = "energyfield" == &*name;
                                if v1168 {
                                    let v1169: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Energy"); } LIT.with(|lit| lit.clone()) };
                                    v1169
                                } else {
                                    let v1170: bool = "poisonfield" == &*name;
                                    if v1170 {
                                        let v1171: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Earth"); } LIT.with(|lit| lit.clone()) };
                                        v1171
                                    } else {
                                        let v1172: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                        v1172
                                    }
                                }
                            };
                            let a_v1177: Rc<str> = string_concat(&["field ", &*b_v1175, " "]);
                            let v1178: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" length = "); } LIT.with(|lit| lit.clone()) };
                            let backend_v1179: Option<usize> = backend_v8.find(&*v1178);
                            let x_v1180: Option<usize> = method3(backend_v1179);
                            let mut v1181: Option<i32> = x_v1180.map(|x| v29(x));
                            let mut v1183: i32 = v1181.unwrap_or(-1i32);
                            let v1184: bool = v1183 >= 0i32;
                            let b_v1657: Rc<str> = if v1184 {
                                let backend_v1185: Option<usize> = backend_v8.find(&*v1178);
                                let x_v1186: Option<usize> = method3(backend_v1185);
                                let mut v1187: Option<i32> = x_v1186.map(|x| v29(x));
                                let at_v1189: i32 = v1187.unwrap_or(-1i32);
                                let v1190: bool = at_v1189 < 0i32;
                                let backend_v1225: Rc<str> = if v1190 {
                                    let v1191: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                    v1191
                                } else {
                                    let backend_v1192: i32 = at_v1189.wrapping_add(10i32);
                                    let v1193: i32 = (backend_v8.clone().len() as i32);
                                    let backend_v1194: i32 = v1193.wrapping_sub(backend_v1192);
                                    let x_v1195: usize = ((backend_v1192) as usize);
                                    let backend_v1196: i32 = backend_v1192.wrapping_add(backend_v1194);
                                    let x_v1197: usize = ((backend_v1196) as usize);
                                    let backend_v1198: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v1195..x_v1197]);
                                    let v1199: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                    let v1200: bool = backend_v1198.starts_with(&*v1199);
                                    if v1200 {
                                        let v1201: i32 = (backend_v1198.clone().len() as i32);
                                        let backend_v1202: i32 = v1201.wrapping_sub(1i32);
                                        let x_v1203: usize = ((1i32) as usize);
                                        let backend_v1204: i32 = 1i32.wrapping_add(backend_v1202);
                                        let x_v1205: usize = ((backend_v1204) as usize);
                                        let tail_v1206: Rc<str> = Rc::<str>::from(&(backend_v1198)[x_v1203..x_v1205]);
                                        let backend_v1207: Option<usize> = tail_v1206.find(&*v1199);
                                        let x_v1208: Option<usize> = method3(backend_v1207);
                                        let mut v1209: Option<i32> = x_v1208.map(|x| v29(x));
                                        let close_v1211: i32 = v1209.unwrap_or(-1i32);
                                        let v1212: bool = close_v1211 < 0i32;
                                        if v1212 {
                                            let v1213: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                            v1213
                                        } else {
                                            let x_v1214: usize = ((0i32) as usize);
                                            let x_v1215: usize = ((close_v1211) as usize);
                                            let v1216: Rc<str> = Rc::<str>::from(&(tail_v1206)[x_v1214..x_v1215]);
                                            v1216
                                        }
                                    } else {
                                        let i_v1218: i32 = 0i32;
                                        let backend_v1219: i32 = value_end_from_12(backend_v1198.clone(), i_v1218);
                                        let x_v1220: usize = ((0i32) as usize);
                                        let x_v1221: usize = ((backend_v1219) as usize);
                                        let backend_v1222: Rc<str> = Rc::<str>::from(&(backend_v1198)[x_v1220..x_v1221]);
                                        let v1223: Rc<str> = Rc::<str>::from((backend_v1222).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                        v1223
                                    }
                                };
                                let t_v1226: Rc<str> = Rc::<str>::from((backend_v1225).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                let v1227: bool = t_v1226.starts_with(&*v70);
                                let backend_v1241: i32 = if v1227 {
                                    let v1228: i32 = (t_v1226.clone().len() as i32);
                                    let backend_v1229: i32 = v1228.wrapping_sub(1i32);
                                    let x_v1230: usize = ((1i32) as usize);
                                    let backend_v1231: i32 = 1i32.wrapping_add(backend_v1229);
                                    let x_v1232: usize = ((backend_v1231) as usize);
                                    let body_v1233: Rc<str> = Rc::<str>::from(&(t_v1226)[x_v1230..x_v1232]);
                                    let i_v1234: i32 = 0i32;
                                    let acc_v1235: i32 = 0i32;
                                    let v1236: i32 = digits_from_7(body_v1233, i_v1234, acc_v1235);
                                    let v1237: i32 = v1236.wrapping_neg();
                                    v1237
                                } else {
                                    let i_v1238: i32 = 0i32;
                                    let acc_v1239: i32 = 0i32;
                                    digits_from_7(t_v1226, i_v1238, acc_v1239)
                                };
                                let v1242: bool = backend_v1241 < 0i32;
                                let b_v1248: Rc<str> = if v1242 {
                                    let backend_v1243: i32 = backend_v1241.wrapping_neg();
                                    let b_v1244: Rc<str> = Rc::<str>::from((backend_v1243).to_string());
                                    let v1246: Rc<str> = string_concat(&["(0 - ", &*b_v1244, ")"]);
                                    v1246
                                } else {
                                    let v1247: Rc<str> = Rc::<str>::from((backend_v1241).to_string());
                                    v1247
                                };
                                let len_v1250: Rc<str> = string_concat(&["(tiles ", &*b_v1248, ")"]);
                                let v1251: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" spread = "); } LIT.with(|lit| lit.clone()) };
                                let backend_v1252: Option<usize> = backend_v8.find(&*v1251);
                                let x_v1253: Option<usize> = method3(backend_v1252);
                                let mut v1254: Option<i32> = x_v1253.map(|x| v29(x));
                                let at_v1256: i32 = v1254.unwrap_or(-1i32);
                                let v1257: bool = at_v1256 < 0i32;
                                let backend_v1292: Rc<str> = if v1257 {
                                    let v1258: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                    v1258
                                } else {
                                    let backend_v1259: i32 = at_v1256.wrapping_add(10i32);
                                    let v1260: i32 = (backend_v8.clone().len() as i32);
                                    let backend_v1261: i32 = v1260.wrapping_sub(backend_v1259);
                                    let x_v1262: usize = ((backend_v1259) as usize);
                                    let backend_v1263: i32 = backend_v1259.wrapping_add(backend_v1261);
                                    let x_v1264: usize = ((backend_v1263) as usize);
                                    let backend_v1265: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v1262..x_v1264]);
                                    let v1266: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                    let v1267: bool = backend_v1265.starts_with(&*v1266);
                                    if v1267 {
                                        let v1268: i32 = (backend_v1265.clone().len() as i32);
                                        let backend_v1269: i32 = v1268.wrapping_sub(1i32);
                                        let x_v1270: usize = ((1i32) as usize);
                                        let backend_v1271: i32 = 1i32.wrapping_add(backend_v1269);
                                        let x_v1272: usize = ((backend_v1271) as usize);
                                        let tail_v1273: Rc<str> = Rc::<str>::from(&(backend_v1265)[x_v1270..x_v1272]);
                                        let backend_v1274: Option<usize> = tail_v1273.find(&*v1266);
                                        let x_v1275: Option<usize> = method3(backend_v1274);
                                        let mut v1276: Option<i32> = x_v1275.map(|x| v29(x));
                                        let close_v1278: i32 = v1276.unwrap_or(-1i32);
                                        let v1279: bool = close_v1278 < 0i32;
                                        if v1279 {
                                            let v1280: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                            v1280
                                        } else {
                                            let x_v1281: usize = ((0i32) as usize);
                                            let x_v1282: usize = ((close_v1278) as usize);
                                            let v1283: Rc<str> = Rc::<str>::from(&(tail_v1273)[x_v1281..x_v1282]);
                                            v1283
                                        }
                                    } else {
                                        let i_v1285: i32 = 0i32;
                                        let backend_v1286: i32 = value_end_from_12(backend_v1265.clone(), i_v1285);
                                        let x_v1287: usize = ((0i32) as usize);
                                        let x_v1288: usize = ((backend_v1286) as usize);
                                        let backend_v1289: Rc<str> = Rc::<str>::from(&(backend_v1265)[x_v1287..x_v1288]);
                                        let v1290: Rc<str> = Rc::<str>::from((backend_v1289).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                        v1290
                                    }
                                };
                                let t_v1293: Rc<str> = Rc::<str>::from((backend_v1292).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                let v1294: bool = t_v1293.starts_with(&*v70);
                                let v1308: i32 = if v1294 {
                                    let v1295: i32 = (t_v1293.clone().len() as i32);
                                    let backend_v1296: i32 = v1295.wrapping_sub(1i32);
                                    let x_v1297: usize = ((1i32) as usize);
                                    let backend_v1298: i32 = 1i32.wrapping_add(backend_v1296);
                                    let x_v1299: usize = ((backend_v1298) as usize);
                                    let body_v1300: Rc<str> = Rc::<str>::from(&(t_v1293)[x_v1297..x_v1299]);
                                    let i_v1301: i32 = 0i32;
                                    let acc_v1302: i32 = 0i32;
                                    let v1303: i32 = digits_from_7(body_v1300, i_v1301, acc_v1302);
                                    let v1304: i32 = v1303.wrapping_neg();
                                    v1304
                                } else {
                                    let i_v1305: i32 = 0i32;
                                    let acc_v1306: i32 = 0i32;
                                    digits_from_7(t_v1293, i_v1305, acc_v1306)
                                };
                                let v1309: bool = v1308 == 0i32;
                                if v1309 {
                                    let v1311: Rc<str> = string_concat(&["(beam ", &*len_v1250, ")"]);
                                    v1311
                                } else {
                                    let a_v1313: Rc<str> = string_concat(&["(wave ", &*len_v1250, " "]);
                                    let backend_v1314: Option<usize> = backend_v8.find(&*v1251);
                                    let x_v1315: Option<usize> = method3(backend_v1314);
                                    let mut v1316: Option<i32> = x_v1315.map(|x| v29(x));
                                    let at_v1318: i32 = v1316.unwrap_or(-1i32);
                                    let v1319: bool = at_v1318 < 0i32;
                                    let backend_v1354: Rc<str> = if v1319 {
                                        let v1320: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                        v1320
                                    } else {
                                        let backend_v1321: i32 = at_v1318.wrapping_add(10i32);
                                        let v1322: i32 = (backend_v8.clone().len() as i32);
                                        let backend_v1323: i32 = v1322.wrapping_sub(backend_v1321);
                                        let x_v1324: usize = ((backend_v1321) as usize);
                                        let backend_v1325: i32 = backend_v1321.wrapping_add(backend_v1323);
                                        let x_v1326: usize = ((backend_v1325) as usize);
                                        let backend_v1327: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v1324..x_v1326]);
                                        let v1328: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                        let v1329: bool = backend_v1327.starts_with(&*v1328);
                                        if v1329 {
                                            let v1330: i32 = (backend_v1327.clone().len() as i32);
                                            let backend_v1331: i32 = v1330.wrapping_sub(1i32);
                                            let x_v1332: usize = ((1i32) as usize);
                                            let backend_v1333: i32 = 1i32.wrapping_add(backend_v1331);
                                            let x_v1334: usize = ((backend_v1333) as usize);
                                            let tail_v1335: Rc<str> = Rc::<str>::from(&(backend_v1327)[x_v1332..x_v1334]);
                                            let backend_v1336: Option<usize> = tail_v1335.find(&*v1328);
                                            let x_v1337: Option<usize> = method3(backend_v1336);
                                            let mut v1338: Option<i32> = x_v1337.map(|x| v29(x));
                                            let close_v1340: i32 = v1338.unwrap_or(-1i32);
                                            let v1341: bool = close_v1340 < 0i32;
                                            if v1341 {
                                                let v1342: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                v1342
                                            } else {
                                                let x_v1343: usize = ((0i32) as usize);
                                                let x_v1344: usize = ((close_v1340) as usize);
                                                let v1345: Rc<str> = Rc::<str>::from(&(tail_v1335)[x_v1343..x_v1344]);
                                                v1345
                                            }
                                        } else {
                                            let i_v1347: i32 = 0i32;
                                            let backend_v1348: i32 = value_end_from_12(backend_v1327.clone(), i_v1347);
                                            let x_v1349: usize = ((0i32) as usize);
                                            let x_v1350: usize = ((backend_v1348) as usize);
                                            let backend_v1351: Rc<str> = Rc::<str>::from(&(backend_v1327)[x_v1349..x_v1350]);
                                            let v1352: Rc<str> = Rc::<str>::from((backend_v1351).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                            v1352
                                        }
                                    };
                                    let t_v1355: Rc<str> = Rc::<str>::from((backend_v1354).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                    let v1356: bool = t_v1355.starts_with(&*v70);
                                    let backend_v1370: i32 = if v1356 {
                                        let v1357: i32 = (t_v1355.clone().len() as i32);
                                        let backend_v1358: i32 = v1357.wrapping_sub(1i32);
                                        let x_v1359: usize = ((1i32) as usize);
                                        let backend_v1360: i32 = 1i32.wrapping_add(backend_v1358);
                                        let x_v1361: usize = ((backend_v1360) as usize);
                                        let body_v1362: Rc<str> = Rc::<str>::from(&(t_v1355)[x_v1359..x_v1361]);
                                        let i_v1363: i32 = 0i32;
                                        let acc_v1364: i32 = 0i32;
                                        let v1365: i32 = digits_from_7(body_v1362, i_v1363, acc_v1364);
                                        let v1366: i32 = v1365.wrapping_neg();
                                        v1366
                                    } else {
                                        let i_v1367: i32 = 0i32;
                                        let acc_v1368: i32 = 0i32;
                                        digits_from_7(t_v1355, i_v1367, acc_v1368)
                                    };
                                    let v1371: bool = backend_v1370 < 0i32;
                                    let b_v1377: Rc<str> = if v1371 {
                                        let backend_v1372: i32 = backend_v1370.wrapping_neg();
                                        let b_v1373: Rc<str> = Rc::<str>::from((backend_v1372).to_string());
                                        let v1375: Rc<str> = string_concat(&["(0 - ", &*b_v1373, ")"]);
                                        v1375
                                    } else {
                                        let v1376: Rc<str> = Rc::<str>::from((backend_v1370).to_string());
                                        v1376
                                    };
                                    let v1379: Rc<str> = string_concat(&[&*a_v1313, &*b_v1377, ")"]);
                                    v1379
                                }
                            } else {
                                let v1381: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" radius = "); } LIT.with(|lit| lit.clone()) };
                                let backend_v1382: Option<usize> = backend_v8.find(&*v1381);
                                let x_v1383: Option<usize> = method3(backend_v1382);
                                let mut v1384: Option<i32> = x_v1383.map(|x| v29(x));
                                let mut v1386: i32 = v1384.unwrap_or(-1i32);
                                let v1387: bool = v1386 >= 0i32;
                                if v1387 {
                                    let backend_v1388: Option<usize> = backend_v8.find(&*v1381);
                                    let x_v1389: Option<usize> = method3(backend_v1388);
                                    let mut v1390: Option<i32> = x_v1389.map(|x| v29(x));
                                    let at_v1392: i32 = v1390.unwrap_or(-1i32);
                                    let v1393: bool = at_v1392 < 0i32;
                                    let backend_v1428: Rc<str> = if v1393 {
                                        let v1394: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                        v1394
                                    } else {
                                        let backend_v1395: i32 = at_v1392.wrapping_add(10i32);
                                        let v1396: i32 = (backend_v8.clone().len() as i32);
                                        let backend_v1397: i32 = v1396.wrapping_sub(backend_v1395);
                                        let x_v1398: usize = ((backend_v1395) as usize);
                                        let backend_v1399: i32 = backend_v1395.wrapping_add(backend_v1397);
                                        let x_v1400: usize = ((backend_v1399) as usize);
                                        let backend_v1401: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v1398..x_v1400]);
                                        let v1402: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                        let v1403: bool = backend_v1401.starts_with(&*v1402);
                                        if v1403 {
                                            let v1404: i32 = (backend_v1401.clone().len() as i32);
                                            let backend_v1405: i32 = v1404.wrapping_sub(1i32);
                                            let x_v1406: usize = ((1i32) as usize);
                                            let backend_v1407: i32 = 1i32.wrapping_add(backend_v1405);
                                            let x_v1408: usize = ((backend_v1407) as usize);
                                            let tail_v1409: Rc<str> = Rc::<str>::from(&(backend_v1401)[x_v1406..x_v1408]);
                                            let backend_v1410: Option<usize> = tail_v1409.find(&*v1402);
                                            let x_v1411: Option<usize> = method3(backend_v1410);
                                            let mut v1412: Option<i32> = x_v1411.map(|x| v29(x));
                                            let close_v1414: i32 = v1412.unwrap_or(-1i32);
                                            let v1415: bool = close_v1414 < 0i32;
                                            if v1415 {
                                                let v1416: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                v1416
                                            } else {
                                                let x_v1417: usize = ((0i32) as usize);
                                                let x_v1418: usize = ((close_v1414) as usize);
                                                let v1419: Rc<str> = Rc::<str>::from(&(tail_v1409)[x_v1417..x_v1418]);
                                                v1419
                                            }
                                        } else {
                                            let i_v1421: i32 = 0i32;
                                            let backend_v1422: i32 = value_end_from_12(backend_v1401.clone(), i_v1421);
                                            let x_v1423: usize = ((0i32) as usize);
                                            let x_v1424: usize = ((backend_v1422) as usize);
                                            let backend_v1425: Rc<str> = Rc::<str>::from(&(backend_v1401)[x_v1423..x_v1424]);
                                            let v1426: Rc<str> = Rc::<str>::from((backend_v1425).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                            v1426
                                        }
                                    };
                                    let t_v1429: Rc<str> = Rc::<str>::from((backend_v1428).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                    let v1430: bool = t_v1429.starts_with(&*v70);
                                    let backend_v1444: i32 = if v1430 {
                                        let v1431: i32 = (t_v1429.clone().len() as i32);
                                        let backend_v1432: i32 = v1431.wrapping_sub(1i32);
                                        let x_v1433: usize = ((1i32) as usize);
                                        let backend_v1434: i32 = 1i32.wrapping_add(backend_v1432);
                                        let x_v1435: usize = ((backend_v1434) as usize);
                                        let body_v1436: Rc<str> = Rc::<str>::from(&(t_v1429)[x_v1433..x_v1435]);
                                        let i_v1437: i32 = 0i32;
                                        let acc_v1438: i32 = 0i32;
                                        let v1439: i32 = digits_from_7(body_v1436, i_v1437, acc_v1438);
                                        let v1440: i32 = v1439.wrapping_neg();
                                        v1440
                                    } else {
                                        let i_v1441: i32 = 0i32;
                                        let acc_v1442: i32 = 0i32;
                                        digits_from_7(t_v1429, i_v1441, acc_v1442)
                                    };
                                    let v1445: bool = backend_v1444 < 0i32;
                                    let b_v1451: Rc<str> = if v1445 {
                                        let backend_v1446: i32 = backend_v1444.wrapping_neg();
                                        let b_v1447: Rc<str> = Rc::<str>::from((backend_v1446).to_string());
                                        let v1449: Rc<str> = string_concat(&["(0 - ", &*b_v1447, ")"]);
                                        v1449
                                    } else {
                                        let v1450: Rc<str> = Rc::<str>::from((backend_v1444).to_string());
                                        v1450
                                    };
                                    let radius_v1453: Rc<str> = string_concat(&["(tiles ", &*b_v1451, ")"]);
                                    let v1454: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" target = "); } LIT.with(|lit| lit.clone()) };
                                    let backend_v1455: Option<usize> = backend_v8.find(&*v1454);
                                    let x_v1456: Option<usize> = method3(backend_v1455);
                                    let mut v1457: Option<i32> = x_v1456.map(|x| v29(x));
                                    let at_v1459: i32 = v1457.unwrap_or(-1i32);
                                    let v1460: bool = at_v1459 < 0i32;
                                    let v1495: Rc<str> = if v1460 {
                                        let v1461: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                        v1461
                                    } else {
                                        let backend_v1462: i32 = at_v1459.wrapping_add(10i32);
                                        let v1463: i32 = (backend_v8.clone().len() as i32);
                                        let backend_v1464: i32 = v1463.wrapping_sub(backend_v1462);
                                        let x_v1465: usize = ((backend_v1462) as usize);
                                        let backend_v1466: i32 = backend_v1462.wrapping_add(backend_v1464);
                                        let x_v1467: usize = ((backend_v1466) as usize);
                                        let backend_v1468: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v1465..x_v1467]);
                                        let v1469: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                        let v1470: bool = backend_v1468.starts_with(&*v1469);
                                        if v1470 {
                                            let v1471: i32 = (backend_v1468.clone().len() as i32);
                                            let backend_v1472: i32 = v1471.wrapping_sub(1i32);
                                            let x_v1473: usize = ((1i32) as usize);
                                            let backend_v1474: i32 = 1i32.wrapping_add(backend_v1472);
                                            let x_v1475: usize = ((backend_v1474) as usize);
                                            let tail_v1476: Rc<str> = Rc::<str>::from(&(backend_v1468)[x_v1473..x_v1475]);
                                            let backend_v1477: Option<usize> = tail_v1476.find(&*v1469);
                                            let x_v1478: Option<usize> = method3(backend_v1477);
                                            let mut v1479: Option<i32> = x_v1478.map(|x| v29(x));
                                            let close_v1481: i32 = v1479.unwrap_or(-1i32);
                                            let v1482: bool = close_v1481 < 0i32;
                                            if v1482 {
                                                let v1483: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                v1483
                                            } else {
                                                let x_v1484: usize = ((0i32) as usize);
                                                let x_v1485: usize = ((close_v1481) as usize);
                                                let v1486: Rc<str> = Rc::<str>::from(&(tail_v1476)[x_v1484..x_v1485]);
                                                v1486
                                            }
                                        } else {
                                            let i_v1488: i32 = 0i32;
                                            let backend_v1489: i32 = value_end_from_12(backend_v1468.clone(), i_v1488);
                                            let x_v1490: usize = ((0i32) as usize);
                                            let x_v1491: usize = ((backend_v1489) as usize);
                                            let backend_v1492: Rc<str> = Rc::<str>::from(&(backend_v1468)[x_v1490..x_v1491]);
                                            let v1493: Rc<str> = Rc::<str>::from((backend_v1492).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                            v1493
                                        }
                                    };
                                    let mut v1496: bool = &*v1495 == "true";
                                    let mut v1504: bool = if v1496 {
                                        true
                                    } else {
                                        let v1497: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" range = "); } LIT.with(|lit| lit.clone()) };
                                        let backend_v1498: Option<usize> = backend_v8.find(&*v1497);
                                        let x_v1499: Option<usize> = method3(backend_v1498);
                                        let mut v1500: Option<i32> = x_v1499.map(|x| v29(x));
                                        let v1502: i32 = v1500.unwrap_or(-1i32);
                                        let v1503: bool = v1502 >= 0i32;
                                        v1503
                                    };
                                    if v1504 {
                                        let v1505: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" range = "); } LIT.with(|lit| lit.clone()) };
                                        let backend_v1506: Option<usize> = backend_v8.find(&*v1505);
                                        let x_v1507: Option<usize> = method3(backend_v1506);
                                        let mut v1508: Option<i32> = x_v1507.map(|x| v29(x));
                                        let at_v1510: i32 = v1508.unwrap_or(-1i32);
                                        let v1511: bool = at_v1510 < 0i32;
                                        let backend_v1546: Rc<str> = if v1511 {
                                            let v1512: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                            v1512
                                        } else {
                                            let backend_v1513: i32 = at_v1510.wrapping_add(9i32);
                                            let v1514: i32 = (backend_v8.clone().len() as i32);
                                            let backend_v1515: i32 = v1514.wrapping_sub(backend_v1513);
                                            let x_v1516: usize = ((backend_v1513) as usize);
                                            let backend_v1517: i32 = backend_v1513.wrapping_add(backend_v1515);
                                            let x_v1518: usize = ((backend_v1517) as usize);
                                            let backend_v1519: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v1516..x_v1518]);
                                            let v1520: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                            let v1521: bool = backend_v1519.starts_with(&*v1520);
                                            if v1521 {
                                                let v1522: i32 = (backend_v1519.clone().len() as i32);
                                                let backend_v1523: i32 = v1522.wrapping_sub(1i32);
                                                let x_v1524: usize = ((1i32) as usize);
                                                let backend_v1525: i32 = 1i32.wrapping_add(backend_v1523);
                                                let x_v1526: usize = ((backend_v1525) as usize);
                                                let tail_v1527: Rc<str> = Rc::<str>::from(&(backend_v1519)[x_v1524..x_v1526]);
                                                let backend_v1528: Option<usize> = tail_v1527.find(&*v1520);
                                                let x_v1529: Option<usize> = method3(backend_v1528);
                                                let mut v1530: Option<i32> = x_v1529.map(|x| v29(x));
                                                let close_v1532: i32 = v1530.unwrap_or(-1i32);
                                                let v1533: bool = close_v1532 < 0i32;
                                                if v1533 {
                                                    let v1534: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                    v1534
                                                } else {
                                                    let x_v1535: usize = ((0i32) as usize);
                                                    let x_v1536: usize = ((close_v1532) as usize);
                                                    let v1537: Rc<str> = Rc::<str>::from(&(tail_v1527)[x_v1535..x_v1536]);
                                                    v1537
                                                }
                                            } else {
                                                let i_v1539: i32 = 0i32;
                                                let backend_v1540: i32 = value_end_from_12(backend_v1519.clone(), i_v1539);
                                                let x_v1541: usize = ((0i32) as usize);
                                                let x_v1542: usize = ((backend_v1540) as usize);
                                                let backend_v1543: Rc<str> = Rc::<str>::from(&(backend_v1519)[x_v1541..x_v1542]);
                                                let v1544: Rc<str> = Rc::<str>::from((backend_v1543).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                                v1544
                                            }
                                        };
                                        let t_v1547: Rc<str> = Rc::<str>::from((backend_v1546).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                        let v1548: bool = t_v1547.starts_with(&*v70);
                                        let backend_v1562: i32 = if v1548 {
                                            let v1549: i32 = (t_v1547.clone().len() as i32);
                                            let backend_v1550: i32 = v1549.wrapping_sub(1i32);
                                            let x_v1551: usize = ((1i32) as usize);
                                            let backend_v1552: i32 = 1i32.wrapping_add(backend_v1550);
                                            let x_v1553: usize = ((backend_v1552) as usize);
                                            let body_v1554: Rc<str> = Rc::<str>::from(&(t_v1547)[x_v1551..x_v1553]);
                                            let i_v1555: i32 = 0i32;
                                            let acc_v1556: i32 = 0i32;
                                            let v1557: i32 = digits_from_7(body_v1554, i_v1555, acc_v1556);
                                            let v1558: i32 = v1557.wrapping_neg();
                                            v1558
                                        } else {
                                            let i_v1559: i32 = 0i32;
                                            let acc_v1560: i32 = 0i32;
                                            digits_from_7(t_v1547, i_v1559, acc_v1560)
                                        };
                                        let v1563: bool = backend_v1562 < 0i32;
                                        let b_v1569: Rc<str> = if v1563 {
                                            let backend_v1564: i32 = backend_v1562.wrapping_neg();
                                            let b_v1565: Rc<str> = Rc::<str>::from((backend_v1564).to_string());
                                            let v1567: Rc<str> = string_concat(&["(0 - ", &*b_v1565, ")"]);
                                            v1567
                                        } else {
                                            let v1568: Rc<str> = Rc::<str>::from((backend_v1562).to_string());
                                            v1568
                                        };
                                        let v1575: Rc<str> = string_concat(&["(burst (tiles ", &*b_v1569, ") ", &*radius_v1453, ")"]);
                                        v1575
                                    } else {
                                        let v1577: Rc<str> = string_concat(&["(ring ", &*radius_v1453, ")"]);
                                        v1577
                                    }
                                } else {
                                    let v1579: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" range = "); } LIT.with(|lit| lit.clone()) };
                                    let backend_v1580: Option<usize> = backend_v8.find(&*v1579);
                                    let x_v1581: Option<usize> = method3(backend_v1580);
                                    let mut v1582: Option<i32> = x_v1581.map(|x| v29(x));
                                    let mut v1584: i32 = v1582.unwrap_or(-1i32);
                                    let v1585: bool = v1584 >= 0i32;
                                    if v1585 {
                                        let backend_v1586: Option<usize> = backend_v8.find(&*v1579);
                                        let x_v1587: Option<usize> = method3(backend_v1586);
                                        let mut v1588: Option<i32> = x_v1587.map(|x| v29(x));
                                        let at_v1590: i32 = v1588.unwrap_or(-1i32);
                                        let v1591: bool = at_v1590 < 0i32;
                                        let backend_v1626: Rc<str> = if v1591 {
                                            let v1592: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                            v1592
                                        } else {
                                            let backend_v1593: i32 = at_v1590.wrapping_add(9i32);
                                            let v1594: i32 = (backend_v8.clone().len() as i32);
                                            let backend_v1595: i32 = v1594.wrapping_sub(backend_v1593);
                                            let x_v1596: usize = ((backend_v1593) as usize);
                                            let backend_v1597: i32 = backend_v1593.wrapping_add(backend_v1595);
                                            let x_v1598: usize = ((backend_v1597) as usize);
                                            let backend_v1599: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v1596..x_v1598]);
                                            let v1600: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                            let v1601: bool = backend_v1599.starts_with(&*v1600);
                                            if v1601 {
                                                let v1602: i32 = (backend_v1599.clone().len() as i32);
                                                let backend_v1603: i32 = v1602.wrapping_sub(1i32);
                                                let x_v1604: usize = ((1i32) as usize);
                                                let backend_v1605: i32 = 1i32.wrapping_add(backend_v1603);
                                                let x_v1606: usize = ((backend_v1605) as usize);
                                                let tail_v1607: Rc<str> = Rc::<str>::from(&(backend_v1599)[x_v1604..x_v1606]);
                                                let backend_v1608: Option<usize> = tail_v1607.find(&*v1600);
                                                let x_v1609: Option<usize> = method3(backend_v1608);
                                                let mut v1610: Option<i32> = x_v1609.map(|x| v29(x));
                                                let close_v1612: i32 = v1610.unwrap_or(-1i32);
                                                let v1613: bool = close_v1612 < 0i32;
                                                if v1613 {
                                                    let v1614: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                    v1614
                                                } else {
                                                    let x_v1615: usize = ((0i32) as usize);
                                                    let x_v1616: usize = ((close_v1612) as usize);
                                                    let v1617: Rc<str> = Rc::<str>::from(&(tail_v1607)[x_v1615..x_v1616]);
                                                    v1617
                                                }
                                            } else {
                                                let i_v1619: i32 = 0i32;
                                                let backend_v1620: i32 = value_end_from_12(backend_v1599.clone(), i_v1619);
                                                let x_v1621: usize = ((0i32) as usize);
                                                let x_v1622: usize = ((backend_v1620) as usize);
                                                let backend_v1623: Rc<str> = Rc::<str>::from(&(backend_v1599)[x_v1621..x_v1622]);
                                                let v1624: Rc<str> = Rc::<str>::from((backend_v1623).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                                v1624
                                            }
                                        };
                                        let t_v1627: Rc<str> = Rc::<str>::from((backend_v1626).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                        let v1628: bool = t_v1627.starts_with(&*v70);
                                        let backend_v1642: i32 = if v1628 {
                                            let v1629: i32 = (t_v1627.clone().len() as i32);
                                            let backend_v1630: i32 = v1629.wrapping_sub(1i32);
                                            let x_v1631: usize = ((1i32) as usize);
                                            let backend_v1632: i32 = 1i32.wrapping_add(backend_v1630);
                                            let x_v1633: usize = ((backend_v1632) as usize);
                                            let body_v1634: Rc<str> = Rc::<str>::from(&(t_v1627)[x_v1631..x_v1633]);
                                            let i_v1635: i32 = 0i32;
                                            let acc_v1636: i32 = 0i32;
                                            let v1637: i32 = digits_from_7(body_v1634, i_v1635, acc_v1636);
                                            let v1638: i32 = v1637.wrapping_neg();
                                            v1638
                                        } else {
                                            let i_v1639: i32 = 0i32;
                                            let acc_v1640: i32 = 0i32;
                                            digits_from_7(t_v1627, i_v1639, acc_v1640)
                                        };
                                        let v1643: bool = backend_v1642 < 0i32;
                                        let b_v1649: Rc<str> = if v1643 {
                                            let backend_v1644: i32 = backend_v1642.wrapping_neg();
                                            let b_v1645: Rc<str> = Rc::<str>::from((backend_v1644).to_string());
                                            let v1647: Rc<str> = string_concat(&["(0 - ", &*b_v1645, ")"]);
                                            v1647
                                        } else {
                                            let v1648: Rc<str> = Rc::<str>::from((backend_v1642).to_string());
                                            v1648
                                        };
                                        let v1653: Rc<str> = string_concat(&["(missile (tiles ", &*b_v1649, "))"]);
                                        v1653
                                    } else {
                                        let v1654: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Melee"); } LIT.with(|lit| lit.clone()) };
                                        v1654
                                    }
                                }
                            };
                            let v1658: Rc<str> = string_concat(&[&*a_v1177, &*b_v1657]);
                            v1658
                        } else {
                            let backend_v1659: Option<usize> = backend_v8.find(&*search_v162);
                            let x_v1660: Option<usize> = method3(backend_v1659);
                            let mut v1661: Option<i32> = x_v1660.map(|x| v29(x));
                            let at_v1663: i32 = v1661.unwrap_or(-1i32);
                            let v1664: bool = at_v1663 < 0i32;
                            let v1699: Rc<str> = if v1664 {
                                let v1665: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                v1665
                            } else {
                                let backend_v1666: i32 = at_v1663.wrapping_add(8i32);
                                let v1667: i32 = (backend_v8.clone().len() as i32);
                                let backend_v1668: i32 = v1667.wrapping_sub(backend_v1666);
                                let x_v1669: usize = ((backend_v1666) as usize);
                                let backend_v1670: i32 = backend_v1666.wrapping_add(backend_v1668);
                                let x_v1671: usize = ((backend_v1670) as usize);
                                let backend_v1672: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v1669..x_v1671]);
                                let v1673: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                let v1674: bool = backend_v1672.starts_with(&*v1673);
                                if v1674 {
                                    let v1675: i32 = (backend_v1672.clone().len() as i32);
                                    let backend_v1676: i32 = v1675.wrapping_sub(1i32);
                                    let x_v1677: usize = ((1i32) as usize);
                                    let backend_v1678: i32 = 1i32.wrapping_add(backend_v1676);
                                    let x_v1679: usize = ((backend_v1678) as usize);
                                    let tail_v1680: Rc<str> = Rc::<str>::from(&(backend_v1672)[x_v1677..x_v1679]);
                                    let backend_v1681: Option<usize> = tail_v1680.find(&*v1673);
                                    let x_v1682: Option<usize> = method3(backend_v1681);
                                    let mut v1683: Option<i32> = x_v1682.map(|x| v29(x));
                                    let close_v1685: i32 = v1683.unwrap_or(-1i32);
                                    let v1686: bool = close_v1685 < 0i32;
                                    if v1686 {
                                        let v1687: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                        v1687
                                    } else {
                                        let x_v1688: usize = ((0i32) as usize);
                                        let x_v1689: usize = ((close_v1685) as usize);
                                        let v1690: Rc<str> = Rc::<str>::from(&(tail_v1680)[x_v1688..x_v1689]);
                                        v1690
                                    }
                                } else {
                                    let i_v1692: i32 = 0i32;
                                    let backend_v1693: i32 = value_end_from_12(backend_v1672.clone(), i_v1692);
                                    let x_v1694: usize = ((0i32) as usize);
                                    let x_v1695: usize = ((backend_v1693) as usize);
                                    let backend_v1696: Rc<str> = Rc::<str>::from(&(backend_v1672)[x_v1694..x_v1695]);
                                    let v1697: Rc<str> = Rc::<str>::from((backend_v1696).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                    v1697
                                }
                            };
                            let mut v1700: bool = &*v1699 == "speed";
                            let mut v1760: bool = if v1700 {
                                let search_v1701: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" speedChange = "); } LIT.with(|lit| lit.clone()) };
                                let backend_v1702: Option<usize> = backend_v8.find(&*search_v1701);
                                let x_v1703: Option<usize> = method3(backend_v1702);
                                let mut v1704: Option<i32> = x_v1703.map(|x| v29(x));
                                let at_v1706: i32 = v1704.unwrap_or(-1i32);
                                let v1707: bool = at_v1706 < 0i32;
                                let backend_v1742: Rc<str> = if v1707 {
                                    let v1708: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                    v1708
                                } else {
                                    let backend_v1709: i32 = at_v1706.wrapping_add(15i32);
                                    let v1710: i32 = (backend_v8.clone().len() as i32);
                                    let backend_v1711: i32 = v1710.wrapping_sub(backend_v1709);
                                    let x_v1712: usize = ((backend_v1709) as usize);
                                    let backend_v1713: i32 = backend_v1709.wrapping_add(backend_v1711);
                                    let x_v1714: usize = ((backend_v1713) as usize);
                                    let backend_v1715: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v1712..x_v1714]);
                                    let v1716: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                    let v1717: bool = backend_v1715.starts_with(&*v1716);
                                    if v1717 {
                                        let v1718: i32 = (backend_v1715.clone().len() as i32);
                                        let backend_v1719: i32 = v1718.wrapping_sub(1i32);
                                        let x_v1720: usize = ((1i32) as usize);
                                        let backend_v1721: i32 = 1i32.wrapping_add(backend_v1719);
                                        let x_v1722: usize = ((backend_v1721) as usize);
                                        let tail_v1723: Rc<str> = Rc::<str>::from(&(backend_v1715)[x_v1720..x_v1722]);
                                        let backend_v1724: Option<usize> = tail_v1723.find(&*v1716);
                                        let x_v1725: Option<usize> = method3(backend_v1724);
                                        let mut v1726: Option<i32> = x_v1725.map(|x| v29(x));
                                        let close_v1728: i32 = v1726.unwrap_or(-1i32);
                                        let v1729: bool = close_v1728 < 0i32;
                                        if v1729 {
                                            let v1730: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                            v1730
                                        } else {
                                            let x_v1731: usize = ((0i32) as usize);
                                            let x_v1732: usize = ((close_v1728) as usize);
                                            let v1733: Rc<str> = Rc::<str>::from(&(tail_v1723)[x_v1731..x_v1732]);
                                            v1733
                                        }
                                    } else {
                                        let i_v1735: i32 = 0i32;
                                        let backend_v1736: i32 = value_end_from_12(backend_v1715.clone(), i_v1735);
                                        let x_v1737: usize = ((0i32) as usize);
                                        let x_v1738: usize = ((backend_v1736) as usize);
                                        let backend_v1739: Rc<str> = Rc::<str>::from(&(backend_v1715)[x_v1737..x_v1738]);
                                        let v1740: Rc<str> = Rc::<str>::from((backend_v1739).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                        v1740
                                    }
                                };
                                let t_v1743: Rc<str> = Rc::<str>::from((backend_v1742).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                let v1744: bool = t_v1743.starts_with(&*v70);
                                let v1758: i32 = if v1744 {
                                    let v1745: i32 = (t_v1743.clone().len() as i32);
                                    let backend_v1746: i32 = v1745.wrapping_sub(1i32);
                                    let x_v1747: usize = ((1i32) as usize);
                                    let backend_v1748: i32 = 1i32.wrapping_add(backend_v1746);
                                    let x_v1749: usize = ((backend_v1748) as usize);
                                    let body_v1750: Rc<str> = Rc::<str>::from(&(t_v1743)[x_v1747..x_v1749]);
                                    let i_v1751: i32 = 0i32;
                                    let acc_v1752: i32 = 0i32;
                                    let v1753: i32 = digits_from_7(body_v1750, i_v1751, acc_v1752);
                                    let v1754: i32 = v1753.wrapping_neg();
                                    v1754
                                } else {
                                    let i_v1755: i32 = 0i32;
                                    let acc_v1756: i32 = 0i32;
                                    digits_from_7(t_v1743, i_v1755, acc_v1756)
                                };
                                let v1759: bool = v1758 < 0i32;
                                v1759
                            } else {
                                false
                            };
                            if v1760 {
                                let v1761: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" speedChange = "); } LIT.with(|lit| lit.clone()) };
                                let backend_v1762: Option<usize> = backend_v8.find(&*v1761);
                                let x_v1763: Option<usize> = method3(backend_v1762);
                                let mut v1764: Option<i32> = x_v1763.map(|x| v29(x));
                                let at_v1766: i32 = v1764.unwrap_or(-1i32);
                                let v1767: bool = at_v1766 < 0i32;
                                let backend_v1802: Rc<str> = if v1767 {
                                    let v1768: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                    v1768
                                } else {
                                    let backend_v1769: i32 = at_v1766.wrapping_add(15i32);
                                    let v1770: i32 = (backend_v8.clone().len() as i32);
                                    let backend_v1771: i32 = v1770.wrapping_sub(backend_v1769);
                                    let x_v1772: usize = ((backend_v1769) as usize);
                                    let backend_v1773: i32 = backend_v1769.wrapping_add(backend_v1771);
                                    let x_v1774: usize = ((backend_v1773) as usize);
                                    let backend_v1775: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v1772..x_v1774]);
                                    let v1776: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                    let v1777: bool = backend_v1775.starts_with(&*v1776);
                                    if v1777 {
                                        let v1778: i32 = (backend_v1775.clone().len() as i32);
                                        let backend_v1779: i32 = v1778.wrapping_sub(1i32);
                                        let x_v1780: usize = ((1i32) as usize);
                                        let backend_v1781: i32 = 1i32.wrapping_add(backend_v1779);
                                        let x_v1782: usize = ((backend_v1781) as usize);
                                        let tail_v1783: Rc<str> = Rc::<str>::from(&(backend_v1775)[x_v1780..x_v1782]);
                                        let backend_v1784: Option<usize> = tail_v1783.find(&*v1776);
                                        let x_v1785: Option<usize> = method3(backend_v1784);
                                        let mut v1786: Option<i32> = x_v1785.map(|x| v29(x));
                                        let close_v1788: i32 = v1786.unwrap_or(-1i32);
                                        let v1789: bool = close_v1788 < 0i32;
                                        if v1789 {
                                            let v1790: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                            v1790
                                        } else {
                                            let x_v1791: usize = ((0i32) as usize);
                                            let x_v1792: usize = ((close_v1788) as usize);
                                            let v1793: Rc<str> = Rc::<str>::from(&(tail_v1783)[x_v1791..x_v1792]);
                                            v1793
                                        }
                                    } else {
                                        let i_v1795: i32 = 0i32;
                                        let backend_v1796: i32 = value_end_from_12(backend_v1775.clone(), i_v1795);
                                        let x_v1797: usize = ((0i32) as usize);
                                        let x_v1798: usize = ((backend_v1796) as usize);
                                        let backend_v1799: Rc<str> = Rc::<str>::from(&(backend_v1775)[x_v1797..x_v1798]);
                                        let v1800: Rc<str> = Rc::<str>::from((backend_v1799).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                        v1800
                                    }
                                };
                                let t_v1803: Rc<str> = Rc::<str>::from((backend_v1802).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                let v1804: bool = t_v1803.starts_with(&*v70);
                                let backend_v1818: i32 = if v1804 {
                                    let v1805: i32 = (t_v1803.clone().len() as i32);
                                    let backend_v1806: i32 = v1805.wrapping_sub(1i32);
                                    let x_v1807: usize = ((1i32) as usize);
                                    let backend_v1808: i32 = 1i32.wrapping_add(backend_v1806);
                                    let x_v1809: usize = ((backend_v1808) as usize);
                                    let body_v1810: Rc<str> = Rc::<str>::from(&(t_v1803)[x_v1807..x_v1809]);
                                    let i_v1811: i32 = 0i32;
                                    let acc_v1812: i32 = 0i32;
                                    let v1813: i32 = digits_from_7(body_v1810, i_v1811, acc_v1812);
                                    let v1814: i32 = v1813.wrapping_neg();
                                    v1814
                                } else {
                                    let i_v1815: i32 = 0i32;
                                    let acc_v1816: i32 = 0i32;
                                    digits_from_7(t_v1803, i_v1815, acc_v1816)
                                };
                                let v1819: bool = backend_v1818 < 0i32;
                                let b_v1825: Rc<str> = if v1819 {
                                    let backend_v1820: i32 = backend_v1818.wrapping_neg();
                                    let b_v1821: Rc<str> = Rc::<str>::from((backend_v1820).to_string());
                                    let v1823: Rc<str> = string_concat(&["(0 - ", &*b_v1821, ")"]);
                                    v1823
                                } else {
                                    let v1824: Rc<str> = Rc::<str>::from((backend_v1818).to_string());
                                    v1824
                                };
                                let a_v1827: Rc<str> = string_concat(&["slow ", &*b_v1825, " "]);
                                let search_v1828: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" duration = "); } LIT.with(|lit| lit.clone()) };
                                let backend_v1829: Option<usize> = backend_v8.find(&*search_v1828);
                                let x_v1830: Option<usize> = method3(backend_v1829);
                                let mut v1831: Option<i32> = x_v1830.map(|x| v29(x));
                                let at_v1833: i32 = v1831.unwrap_or(-1i32);
                                let v1834: bool = at_v1833 < 0i32;
                                let backend_v1869: Rc<str> = if v1834 {
                                    let v1835: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                    v1835
                                } else {
                                    let backend_v1836: i32 = at_v1833.wrapping_add(12i32);
                                    let v1837: i32 = (backend_v8.clone().len() as i32);
                                    let backend_v1838: i32 = v1837.wrapping_sub(backend_v1836);
                                    let x_v1839: usize = ((backend_v1836) as usize);
                                    let backend_v1840: i32 = backend_v1836.wrapping_add(backend_v1838);
                                    let x_v1841: usize = ((backend_v1840) as usize);
                                    let backend_v1842: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v1839..x_v1841]);
                                    let v1843: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                    let v1844: bool = backend_v1842.starts_with(&*v1843);
                                    if v1844 {
                                        let v1845: i32 = (backend_v1842.clone().len() as i32);
                                        let backend_v1846: i32 = v1845.wrapping_sub(1i32);
                                        let x_v1847: usize = ((1i32) as usize);
                                        let backend_v1848: i32 = 1i32.wrapping_add(backend_v1846);
                                        let x_v1849: usize = ((backend_v1848) as usize);
                                        let tail_v1850: Rc<str> = Rc::<str>::from(&(backend_v1842)[x_v1847..x_v1849]);
                                        let backend_v1851: Option<usize> = tail_v1850.find(&*v1843);
                                        let x_v1852: Option<usize> = method3(backend_v1851);
                                        let mut v1853: Option<i32> = x_v1852.map(|x| v29(x));
                                        let close_v1855: i32 = v1853.unwrap_or(-1i32);
                                        let v1856: bool = close_v1855 < 0i32;
                                        if v1856 {
                                            let v1857: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                            v1857
                                        } else {
                                            let x_v1858: usize = ((0i32) as usize);
                                            let x_v1859: usize = ((close_v1855) as usize);
                                            let v1860: Rc<str> = Rc::<str>::from(&(tail_v1850)[x_v1858..x_v1859]);
                                            v1860
                                        }
                                    } else {
                                        let i_v1862: i32 = 0i32;
                                        let backend_v1863: i32 = value_end_from_12(backend_v1842.clone(), i_v1862);
                                        let x_v1864: usize = ((0i32) as usize);
                                        let x_v1865: usize = ((backend_v1863) as usize);
                                        let backend_v1866: Rc<str> = Rc::<str>::from(&(backend_v1842)[x_v1864..x_v1865]);
                                        let v1867: Rc<str> = Rc::<str>::from((backend_v1866).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                        v1867
                                    }
                                };
                                let t_v1870: Rc<str> = Rc::<str>::from((backend_v1869).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                let v1871: bool = t_v1870.starts_with(&*v70);
                                let backend_v1885: i32 = if v1871 {
                                    let v1872: i32 = (t_v1870.clone().len() as i32);
                                    let backend_v1873: i32 = v1872.wrapping_sub(1i32);
                                    let x_v1874: usize = ((1i32) as usize);
                                    let backend_v1875: i32 = 1i32.wrapping_add(backend_v1873);
                                    let x_v1876: usize = ((backend_v1875) as usize);
                                    let body_v1877: Rc<str> = Rc::<str>::from(&(t_v1870)[x_v1874..x_v1876]);
                                    let i_v1878: i32 = 0i32;
                                    let acc_v1879: i32 = 0i32;
                                    let v1880: i32 = digits_from_7(body_v1877, i_v1878, acc_v1879);
                                    let v1881: i32 = v1880.wrapping_neg();
                                    v1881
                                } else {
                                    let i_v1882: i32 = 0i32;
                                    let acc_v1883: i32 = 0i32;
                                    digits_from_7(t_v1870, i_v1882, acc_v1883)
                                };
                                let v1886: bool = backend_v1885 < 0i32;
                                let b_v1892: Rc<str> = if v1886 {
                                    let backend_v1887: i32 = backend_v1885.wrapping_neg();
                                    let b_v1888: Rc<str> = Rc::<str>::from((backend_v1887).to_string());
                                    let v1890: Rc<str> = string_concat(&["(0 - ", &*b_v1888, ")"]);
                                    v1890
                                } else {
                                    let v1891: Rc<str> = Rc::<str>::from((backend_v1885).to_string());
                                    v1891
                                };
                                let a_v1896: Rc<str> = string_concat(&[&*a_v1827, "(every_ms ", &*b_v1892, ") "]);
                                let v1897: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" length = "); } LIT.with(|lit| lit.clone()) };
                                let backend_v1898: Option<usize> = backend_v8.find(&*v1897);
                                let x_v1899: Option<usize> = method3(backend_v1898);
                                let mut v1900: Option<i32> = x_v1899.map(|x| v29(x));
                                let mut v1902: i32 = v1900.unwrap_or(-1i32);
                                let v1903: bool = v1902 >= 0i32;
                                let b_v2376: Rc<str> = if v1903 {
                                    let backend_v1904: Option<usize> = backend_v8.find(&*v1897);
                                    let x_v1905: Option<usize> = method3(backend_v1904);
                                    let mut v1906: Option<i32> = x_v1905.map(|x| v29(x));
                                    let at_v1908: i32 = v1906.unwrap_or(-1i32);
                                    let v1909: bool = at_v1908 < 0i32;
                                    let backend_v1944: Rc<str> = if v1909 {
                                        let v1910: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                        v1910
                                    } else {
                                        let backend_v1911: i32 = at_v1908.wrapping_add(10i32);
                                        let v1912: i32 = (backend_v8.clone().len() as i32);
                                        let backend_v1913: i32 = v1912.wrapping_sub(backend_v1911);
                                        let x_v1914: usize = ((backend_v1911) as usize);
                                        let backend_v1915: i32 = backend_v1911.wrapping_add(backend_v1913);
                                        let x_v1916: usize = ((backend_v1915) as usize);
                                        let backend_v1917: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v1914..x_v1916]);
                                        let v1918: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                        let v1919: bool = backend_v1917.starts_with(&*v1918);
                                        if v1919 {
                                            let v1920: i32 = (backend_v1917.clone().len() as i32);
                                            let backend_v1921: i32 = v1920.wrapping_sub(1i32);
                                            let x_v1922: usize = ((1i32) as usize);
                                            let backend_v1923: i32 = 1i32.wrapping_add(backend_v1921);
                                            let x_v1924: usize = ((backend_v1923) as usize);
                                            let tail_v1925: Rc<str> = Rc::<str>::from(&(backend_v1917)[x_v1922..x_v1924]);
                                            let backend_v1926: Option<usize> = tail_v1925.find(&*v1918);
                                            let x_v1927: Option<usize> = method3(backend_v1926);
                                            let mut v1928: Option<i32> = x_v1927.map(|x| v29(x));
                                            let close_v1930: i32 = v1928.unwrap_or(-1i32);
                                            let v1931: bool = close_v1930 < 0i32;
                                            if v1931 {
                                                let v1932: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                v1932
                                            } else {
                                                let x_v1933: usize = ((0i32) as usize);
                                                let x_v1934: usize = ((close_v1930) as usize);
                                                let v1935: Rc<str> = Rc::<str>::from(&(tail_v1925)[x_v1933..x_v1934]);
                                                v1935
                                            }
                                        } else {
                                            let i_v1937: i32 = 0i32;
                                            let backend_v1938: i32 = value_end_from_12(backend_v1917.clone(), i_v1937);
                                            let x_v1939: usize = ((0i32) as usize);
                                            let x_v1940: usize = ((backend_v1938) as usize);
                                            let backend_v1941: Rc<str> = Rc::<str>::from(&(backend_v1917)[x_v1939..x_v1940]);
                                            let v1942: Rc<str> = Rc::<str>::from((backend_v1941).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                            v1942
                                        }
                                    };
                                    let t_v1945: Rc<str> = Rc::<str>::from((backend_v1944).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                    let v1946: bool = t_v1945.starts_with(&*v70);
                                    let backend_v1960: i32 = if v1946 {
                                        let v1947: i32 = (t_v1945.clone().len() as i32);
                                        let backend_v1948: i32 = v1947.wrapping_sub(1i32);
                                        let x_v1949: usize = ((1i32) as usize);
                                        let backend_v1950: i32 = 1i32.wrapping_add(backend_v1948);
                                        let x_v1951: usize = ((backend_v1950) as usize);
                                        let body_v1952: Rc<str> = Rc::<str>::from(&(t_v1945)[x_v1949..x_v1951]);
                                        let i_v1953: i32 = 0i32;
                                        let acc_v1954: i32 = 0i32;
                                        let v1955: i32 = digits_from_7(body_v1952, i_v1953, acc_v1954);
                                        let v1956: i32 = v1955.wrapping_neg();
                                        v1956
                                    } else {
                                        let i_v1957: i32 = 0i32;
                                        let acc_v1958: i32 = 0i32;
                                        digits_from_7(t_v1945, i_v1957, acc_v1958)
                                    };
                                    let v1961: bool = backend_v1960 < 0i32;
                                    let b_v1967: Rc<str> = if v1961 {
                                        let backend_v1962: i32 = backend_v1960.wrapping_neg();
                                        let b_v1963: Rc<str> = Rc::<str>::from((backend_v1962).to_string());
                                        let v1965: Rc<str> = string_concat(&["(0 - ", &*b_v1963, ")"]);
                                        v1965
                                    } else {
                                        let v1966: Rc<str> = Rc::<str>::from((backend_v1960).to_string());
                                        v1966
                                    };
                                    let len_v1969: Rc<str> = string_concat(&["(tiles ", &*b_v1967, ")"]);
                                    let v1970: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" spread = "); } LIT.with(|lit| lit.clone()) };
                                    let backend_v1971: Option<usize> = backend_v8.find(&*v1970);
                                    let x_v1972: Option<usize> = method3(backend_v1971);
                                    let mut v1973: Option<i32> = x_v1972.map(|x| v29(x));
                                    let at_v1975: i32 = v1973.unwrap_or(-1i32);
                                    let v1976: bool = at_v1975 < 0i32;
                                    let backend_v2011: Rc<str> = if v1976 {
                                        let v1977: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                        v1977
                                    } else {
                                        let backend_v1978: i32 = at_v1975.wrapping_add(10i32);
                                        let v1979: i32 = (backend_v8.clone().len() as i32);
                                        let backend_v1980: i32 = v1979.wrapping_sub(backend_v1978);
                                        let x_v1981: usize = ((backend_v1978) as usize);
                                        let backend_v1982: i32 = backend_v1978.wrapping_add(backend_v1980);
                                        let x_v1983: usize = ((backend_v1982) as usize);
                                        let backend_v1984: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v1981..x_v1983]);
                                        let v1985: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                        let v1986: bool = backend_v1984.starts_with(&*v1985);
                                        if v1986 {
                                            let v1987: i32 = (backend_v1984.clone().len() as i32);
                                            let backend_v1988: i32 = v1987.wrapping_sub(1i32);
                                            let x_v1989: usize = ((1i32) as usize);
                                            let backend_v1990: i32 = 1i32.wrapping_add(backend_v1988);
                                            let x_v1991: usize = ((backend_v1990) as usize);
                                            let tail_v1992: Rc<str> = Rc::<str>::from(&(backend_v1984)[x_v1989..x_v1991]);
                                            let backend_v1993: Option<usize> = tail_v1992.find(&*v1985);
                                            let x_v1994: Option<usize> = method3(backend_v1993);
                                            let mut v1995: Option<i32> = x_v1994.map(|x| v29(x));
                                            let close_v1997: i32 = v1995.unwrap_or(-1i32);
                                            let v1998: bool = close_v1997 < 0i32;
                                            if v1998 {
                                                let v1999: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                v1999
                                            } else {
                                                let x_v2000: usize = ((0i32) as usize);
                                                let x_v2001: usize = ((close_v1997) as usize);
                                                let v2002: Rc<str> = Rc::<str>::from(&(tail_v1992)[x_v2000..x_v2001]);
                                                v2002
                                            }
                                        } else {
                                            let i_v2004: i32 = 0i32;
                                            let backend_v2005: i32 = value_end_from_12(backend_v1984.clone(), i_v2004);
                                            let x_v2006: usize = ((0i32) as usize);
                                            let x_v2007: usize = ((backend_v2005) as usize);
                                            let backend_v2008: Rc<str> = Rc::<str>::from(&(backend_v1984)[x_v2006..x_v2007]);
                                            let v2009: Rc<str> = Rc::<str>::from((backend_v2008).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                            v2009
                                        }
                                    };
                                    let t_v2012: Rc<str> = Rc::<str>::from((backend_v2011).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                    let v2013: bool = t_v2012.starts_with(&*v70);
                                    let v2027: i32 = if v2013 {
                                        let v2014: i32 = (t_v2012.clone().len() as i32);
                                        let backend_v2015: i32 = v2014.wrapping_sub(1i32);
                                        let x_v2016: usize = ((1i32) as usize);
                                        let backend_v2017: i32 = 1i32.wrapping_add(backend_v2015);
                                        let x_v2018: usize = ((backend_v2017) as usize);
                                        let body_v2019: Rc<str> = Rc::<str>::from(&(t_v2012)[x_v2016..x_v2018]);
                                        let i_v2020: i32 = 0i32;
                                        let acc_v2021: i32 = 0i32;
                                        let v2022: i32 = digits_from_7(body_v2019, i_v2020, acc_v2021);
                                        let v2023: i32 = v2022.wrapping_neg();
                                        v2023
                                    } else {
                                        let i_v2024: i32 = 0i32;
                                        let acc_v2025: i32 = 0i32;
                                        digits_from_7(t_v2012, i_v2024, acc_v2025)
                                    };
                                    let v2028: bool = v2027 == 0i32;
                                    if v2028 {
                                        let v2030: Rc<str> = string_concat(&["(beam ", &*len_v1969, ")"]);
                                        v2030
                                    } else {
                                        let a_v2032: Rc<str> = string_concat(&["(wave ", &*len_v1969, " "]);
                                        let backend_v2033: Option<usize> = backend_v8.find(&*v1970);
                                        let x_v2034: Option<usize> = method3(backend_v2033);
                                        let mut v2035: Option<i32> = x_v2034.map(|x| v29(x));
                                        let at_v2037: i32 = v2035.unwrap_or(-1i32);
                                        let v2038: bool = at_v2037 < 0i32;
                                        let backend_v2073: Rc<str> = if v2038 {
                                            let v2039: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                            v2039
                                        } else {
                                            let backend_v2040: i32 = at_v2037.wrapping_add(10i32);
                                            let v2041: i32 = (backend_v8.clone().len() as i32);
                                            let backend_v2042: i32 = v2041.wrapping_sub(backend_v2040);
                                            let x_v2043: usize = ((backend_v2040) as usize);
                                            let backend_v2044: i32 = backend_v2040.wrapping_add(backend_v2042);
                                            let x_v2045: usize = ((backend_v2044) as usize);
                                            let backend_v2046: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v2043..x_v2045]);
                                            let v2047: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                            let v2048: bool = backend_v2046.starts_with(&*v2047);
                                            if v2048 {
                                                let v2049: i32 = (backend_v2046.clone().len() as i32);
                                                let backend_v2050: i32 = v2049.wrapping_sub(1i32);
                                                let x_v2051: usize = ((1i32) as usize);
                                                let backend_v2052: i32 = 1i32.wrapping_add(backend_v2050);
                                                let x_v2053: usize = ((backend_v2052) as usize);
                                                let tail_v2054: Rc<str> = Rc::<str>::from(&(backend_v2046)[x_v2051..x_v2053]);
                                                let backend_v2055: Option<usize> = tail_v2054.find(&*v2047);
                                                let x_v2056: Option<usize> = method3(backend_v2055);
                                                let mut v2057: Option<i32> = x_v2056.map(|x| v29(x));
                                                let close_v2059: i32 = v2057.unwrap_or(-1i32);
                                                let v2060: bool = close_v2059 < 0i32;
                                                if v2060 {
                                                    let v2061: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                    v2061
                                                } else {
                                                    let x_v2062: usize = ((0i32) as usize);
                                                    let x_v2063: usize = ((close_v2059) as usize);
                                                    let v2064: Rc<str> = Rc::<str>::from(&(tail_v2054)[x_v2062..x_v2063]);
                                                    v2064
                                                }
                                            } else {
                                                let i_v2066: i32 = 0i32;
                                                let backend_v2067: i32 = value_end_from_12(backend_v2046.clone(), i_v2066);
                                                let x_v2068: usize = ((0i32) as usize);
                                                let x_v2069: usize = ((backend_v2067) as usize);
                                                let backend_v2070: Rc<str> = Rc::<str>::from(&(backend_v2046)[x_v2068..x_v2069]);
                                                let v2071: Rc<str> = Rc::<str>::from((backend_v2070).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                                v2071
                                            }
                                        };
                                        let t_v2074: Rc<str> = Rc::<str>::from((backend_v2073).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                        let v2075: bool = t_v2074.starts_with(&*v70);
                                        let backend_v2089: i32 = if v2075 {
                                            let v2076: i32 = (t_v2074.clone().len() as i32);
                                            let backend_v2077: i32 = v2076.wrapping_sub(1i32);
                                            let x_v2078: usize = ((1i32) as usize);
                                            let backend_v2079: i32 = 1i32.wrapping_add(backend_v2077);
                                            let x_v2080: usize = ((backend_v2079) as usize);
                                            let body_v2081: Rc<str> = Rc::<str>::from(&(t_v2074)[x_v2078..x_v2080]);
                                            let i_v2082: i32 = 0i32;
                                            let acc_v2083: i32 = 0i32;
                                            let v2084: i32 = digits_from_7(body_v2081, i_v2082, acc_v2083);
                                            let v2085: i32 = v2084.wrapping_neg();
                                            v2085
                                        } else {
                                            let i_v2086: i32 = 0i32;
                                            let acc_v2087: i32 = 0i32;
                                            digits_from_7(t_v2074, i_v2086, acc_v2087)
                                        };
                                        let v2090: bool = backend_v2089 < 0i32;
                                        let b_v2096: Rc<str> = if v2090 {
                                            let backend_v2091: i32 = backend_v2089.wrapping_neg();
                                            let b_v2092: Rc<str> = Rc::<str>::from((backend_v2091).to_string());
                                            let v2094: Rc<str> = string_concat(&["(0 - ", &*b_v2092, ")"]);
                                            v2094
                                        } else {
                                            let v2095: Rc<str> = Rc::<str>::from((backend_v2089).to_string());
                                            v2095
                                        };
                                        let v2098: Rc<str> = string_concat(&[&*a_v2032, &*b_v2096, ")"]);
                                        v2098
                                    }
                                } else {
                                    let v2100: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" radius = "); } LIT.with(|lit| lit.clone()) };
                                    let backend_v2101: Option<usize> = backend_v8.find(&*v2100);
                                    let x_v2102: Option<usize> = method3(backend_v2101);
                                    let mut v2103: Option<i32> = x_v2102.map(|x| v29(x));
                                    let mut v2105: i32 = v2103.unwrap_or(-1i32);
                                    let v2106: bool = v2105 >= 0i32;
                                    if v2106 {
                                        let backend_v2107: Option<usize> = backend_v8.find(&*v2100);
                                        let x_v2108: Option<usize> = method3(backend_v2107);
                                        let mut v2109: Option<i32> = x_v2108.map(|x| v29(x));
                                        let at_v2111: i32 = v2109.unwrap_or(-1i32);
                                        let v2112: bool = at_v2111 < 0i32;
                                        let backend_v2147: Rc<str> = if v2112 {
                                            let v2113: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                            v2113
                                        } else {
                                            let backend_v2114: i32 = at_v2111.wrapping_add(10i32);
                                            let v2115: i32 = (backend_v8.clone().len() as i32);
                                            let backend_v2116: i32 = v2115.wrapping_sub(backend_v2114);
                                            let x_v2117: usize = ((backend_v2114) as usize);
                                            let backend_v2118: i32 = backend_v2114.wrapping_add(backend_v2116);
                                            let x_v2119: usize = ((backend_v2118) as usize);
                                            let backend_v2120: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v2117..x_v2119]);
                                            let v2121: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                            let v2122: bool = backend_v2120.starts_with(&*v2121);
                                            if v2122 {
                                                let v2123: i32 = (backend_v2120.clone().len() as i32);
                                                let backend_v2124: i32 = v2123.wrapping_sub(1i32);
                                                let x_v2125: usize = ((1i32) as usize);
                                                let backend_v2126: i32 = 1i32.wrapping_add(backend_v2124);
                                                let x_v2127: usize = ((backend_v2126) as usize);
                                                let tail_v2128: Rc<str> = Rc::<str>::from(&(backend_v2120)[x_v2125..x_v2127]);
                                                let backend_v2129: Option<usize> = tail_v2128.find(&*v2121);
                                                let x_v2130: Option<usize> = method3(backend_v2129);
                                                let mut v2131: Option<i32> = x_v2130.map(|x| v29(x));
                                                let close_v2133: i32 = v2131.unwrap_or(-1i32);
                                                let v2134: bool = close_v2133 < 0i32;
                                                if v2134 {
                                                    let v2135: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                    v2135
                                                } else {
                                                    let x_v2136: usize = ((0i32) as usize);
                                                    let x_v2137: usize = ((close_v2133) as usize);
                                                    let v2138: Rc<str> = Rc::<str>::from(&(tail_v2128)[x_v2136..x_v2137]);
                                                    v2138
                                                }
                                            } else {
                                                let i_v2140: i32 = 0i32;
                                                let backend_v2141: i32 = value_end_from_12(backend_v2120.clone(), i_v2140);
                                                let x_v2142: usize = ((0i32) as usize);
                                                let x_v2143: usize = ((backend_v2141) as usize);
                                                let backend_v2144: Rc<str> = Rc::<str>::from(&(backend_v2120)[x_v2142..x_v2143]);
                                                let v2145: Rc<str> = Rc::<str>::from((backend_v2144).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                                v2145
                                            }
                                        };
                                        let t_v2148: Rc<str> = Rc::<str>::from((backend_v2147).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                        let v2149: bool = t_v2148.starts_with(&*v70);
                                        let backend_v2163: i32 = if v2149 {
                                            let v2150: i32 = (t_v2148.clone().len() as i32);
                                            let backend_v2151: i32 = v2150.wrapping_sub(1i32);
                                            let x_v2152: usize = ((1i32) as usize);
                                            let backend_v2153: i32 = 1i32.wrapping_add(backend_v2151);
                                            let x_v2154: usize = ((backend_v2153) as usize);
                                            let body_v2155: Rc<str> = Rc::<str>::from(&(t_v2148)[x_v2152..x_v2154]);
                                            let i_v2156: i32 = 0i32;
                                            let acc_v2157: i32 = 0i32;
                                            let v2158: i32 = digits_from_7(body_v2155, i_v2156, acc_v2157);
                                            let v2159: i32 = v2158.wrapping_neg();
                                            v2159
                                        } else {
                                            let i_v2160: i32 = 0i32;
                                            let acc_v2161: i32 = 0i32;
                                            digits_from_7(t_v2148, i_v2160, acc_v2161)
                                        };
                                        let v2164: bool = backend_v2163 < 0i32;
                                        let b_v2170: Rc<str> = if v2164 {
                                            let backend_v2165: i32 = backend_v2163.wrapping_neg();
                                            let b_v2166: Rc<str> = Rc::<str>::from((backend_v2165).to_string());
                                            let v2168: Rc<str> = string_concat(&["(0 - ", &*b_v2166, ")"]);
                                            v2168
                                        } else {
                                            let v2169: Rc<str> = Rc::<str>::from((backend_v2163).to_string());
                                            v2169
                                        };
                                        let radius_v2172: Rc<str> = string_concat(&["(tiles ", &*b_v2170, ")"]);
                                        let v2173: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" target = "); } LIT.with(|lit| lit.clone()) };
                                        let backend_v2174: Option<usize> = backend_v8.find(&*v2173);
                                        let x_v2175: Option<usize> = method3(backend_v2174);
                                        let mut v2176: Option<i32> = x_v2175.map(|x| v29(x));
                                        let at_v2178: i32 = v2176.unwrap_or(-1i32);
                                        let v2179: bool = at_v2178 < 0i32;
                                        let v2214: Rc<str> = if v2179 {
                                            let v2180: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                            v2180
                                        } else {
                                            let backend_v2181: i32 = at_v2178.wrapping_add(10i32);
                                            let v2182: i32 = (backend_v8.clone().len() as i32);
                                            let backend_v2183: i32 = v2182.wrapping_sub(backend_v2181);
                                            let x_v2184: usize = ((backend_v2181) as usize);
                                            let backend_v2185: i32 = backend_v2181.wrapping_add(backend_v2183);
                                            let x_v2186: usize = ((backend_v2185) as usize);
                                            let backend_v2187: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v2184..x_v2186]);
                                            let v2188: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                            let v2189: bool = backend_v2187.starts_with(&*v2188);
                                            if v2189 {
                                                let v2190: i32 = (backend_v2187.clone().len() as i32);
                                                let backend_v2191: i32 = v2190.wrapping_sub(1i32);
                                                let x_v2192: usize = ((1i32) as usize);
                                                let backend_v2193: i32 = 1i32.wrapping_add(backend_v2191);
                                                let x_v2194: usize = ((backend_v2193) as usize);
                                                let tail_v2195: Rc<str> = Rc::<str>::from(&(backend_v2187)[x_v2192..x_v2194]);
                                                let backend_v2196: Option<usize> = tail_v2195.find(&*v2188);
                                                let x_v2197: Option<usize> = method3(backend_v2196);
                                                let mut v2198: Option<i32> = x_v2197.map(|x| v29(x));
                                                let close_v2200: i32 = v2198.unwrap_or(-1i32);
                                                let v2201: bool = close_v2200 < 0i32;
                                                if v2201 {
                                                    let v2202: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                    v2202
                                                } else {
                                                    let x_v2203: usize = ((0i32) as usize);
                                                    let x_v2204: usize = ((close_v2200) as usize);
                                                    let v2205: Rc<str> = Rc::<str>::from(&(tail_v2195)[x_v2203..x_v2204]);
                                                    v2205
                                                }
                                            } else {
                                                let i_v2207: i32 = 0i32;
                                                let backend_v2208: i32 = value_end_from_12(backend_v2187.clone(), i_v2207);
                                                let x_v2209: usize = ((0i32) as usize);
                                                let x_v2210: usize = ((backend_v2208) as usize);
                                                let backend_v2211: Rc<str> = Rc::<str>::from(&(backend_v2187)[x_v2209..x_v2210]);
                                                let v2212: Rc<str> = Rc::<str>::from((backend_v2211).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                                v2212
                                            }
                                        };
                                        let mut v2215: bool = &*v2214 == "true";
                                        let mut v2223: bool = if v2215 {
                                            true
                                        } else {
                                            let v2216: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" range = "); } LIT.with(|lit| lit.clone()) };
                                            let backend_v2217: Option<usize> = backend_v8.find(&*v2216);
                                            let x_v2218: Option<usize> = method3(backend_v2217);
                                            let mut v2219: Option<i32> = x_v2218.map(|x| v29(x));
                                            let v2221: i32 = v2219.unwrap_or(-1i32);
                                            let v2222: bool = v2221 >= 0i32;
                                            v2222
                                        };
                                        if v2223 {
                                            let v2224: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" range = "); } LIT.with(|lit| lit.clone()) };
                                            let backend_v2225: Option<usize> = backend_v8.find(&*v2224);
                                            let x_v2226: Option<usize> = method3(backend_v2225);
                                            let mut v2227: Option<i32> = x_v2226.map(|x| v29(x));
                                            let at_v2229: i32 = v2227.unwrap_or(-1i32);
                                            let v2230: bool = at_v2229 < 0i32;
                                            let backend_v2265: Rc<str> = if v2230 {
                                                let v2231: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                v2231
                                            } else {
                                                let backend_v2232: i32 = at_v2229.wrapping_add(9i32);
                                                let v2233: i32 = (backend_v8.clone().len() as i32);
                                                let backend_v2234: i32 = v2233.wrapping_sub(backend_v2232);
                                                let x_v2235: usize = ((backend_v2232) as usize);
                                                let backend_v2236: i32 = backend_v2232.wrapping_add(backend_v2234);
                                                let x_v2237: usize = ((backend_v2236) as usize);
                                                let backend_v2238: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v2235..x_v2237]);
                                                let v2239: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                                let v2240: bool = backend_v2238.starts_with(&*v2239);
                                                if v2240 {
                                                    let v2241: i32 = (backend_v2238.clone().len() as i32);
                                                    let backend_v2242: i32 = v2241.wrapping_sub(1i32);
                                                    let x_v2243: usize = ((1i32) as usize);
                                                    let backend_v2244: i32 = 1i32.wrapping_add(backend_v2242);
                                                    let x_v2245: usize = ((backend_v2244) as usize);
                                                    let tail_v2246: Rc<str> = Rc::<str>::from(&(backend_v2238)[x_v2243..x_v2245]);
                                                    let backend_v2247: Option<usize> = tail_v2246.find(&*v2239);
                                                    let x_v2248: Option<usize> = method3(backend_v2247);
                                                    let mut v2249: Option<i32> = x_v2248.map(|x| v29(x));
                                                    let close_v2251: i32 = v2249.unwrap_or(-1i32);
                                                    let v2252: bool = close_v2251 < 0i32;
                                                    if v2252 {
                                                        let v2253: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                        v2253
                                                    } else {
                                                        let x_v2254: usize = ((0i32) as usize);
                                                        let x_v2255: usize = ((close_v2251) as usize);
                                                        let v2256: Rc<str> = Rc::<str>::from(&(tail_v2246)[x_v2254..x_v2255]);
                                                        v2256
                                                    }
                                                } else {
                                                    let i_v2258: i32 = 0i32;
                                                    let backend_v2259: i32 = value_end_from_12(backend_v2238.clone(), i_v2258);
                                                    let x_v2260: usize = ((0i32) as usize);
                                                    let x_v2261: usize = ((backend_v2259) as usize);
                                                    let backend_v2262: Rc<str> = Rc::<str>::from(&(backend_v2238)[x_v2260..x_v2261]);
                                                    let v2263: Rc<str> = Rc::<str>::from((backend_v2262).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                                    v2263
                                                }
                                            };
                                            let t_v2266: Rc<str> = Rc::<str>::from((backend_v2265).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                            let v2267: bool = t_v2266.starts_with(&*v70);
                                            let backend_v2281: i32 = if v2267 {
                                                let v2268: i32 = (t_v2266.clone().len() as i32);
                                                let backend_v2269: i32 = v2268.wrapping_sub(1i32);
                                                let x_v2270: usize = ((1i32) as usize);
                                                let backend_v2271: i32 = 1i32.wrapping_add(backend_v2269);
                                                let x_v2272: usize = ((backend_v2271) as usize);
                                                let body_v2273: Rc<str> = Rc::<str>::from(&(t_v2266)[x_v2270..x_v2272]);
                                                let i_v2274: i32 = 0i32;
                                                let acc_v2275: i32 = 0i32;
                                                let v2276: i32 = digits_from_7(body_v2273, i_v2274, acc_v2275);
                                                let v2277: i32 = v2276.wrapping_neg();
                                                v2277
                                            } else {
                                                let i_v2278: i32 = 0i32;
                                                let acc_v2279: i32 = 0i32;
                                                digits_from_7(t_v2266, i_v2278, acc_v2279)
                                            };
                                            let v2282: bool = backend_v2281 < 0i32;
                                            let b_v2288: Rc<str> = if v2282 {
                                                let backend_v2283: i32 = backend_v2281.wrapping_neg();
                                                let b_v2284: Rc<str> = Rc::<str>::from((backend_v2283).to_string());
                                                let v2286: Rc<str> = string_concat(&["(0 - ", &*b_v2284, ")"]);
                                                v2286
                                            } else {
                                                let v2287: Rc<str> = Rc::<str>::from((backend_v2281).to_string());
                                                v2287
                                            };
                                            let v2294: Rc<str> = string_concat(&["(burst (tiles ", &*b_v2288, ") ", &*radius_v2172, ")"]);
                                            v2294
                                        } else {
                                            let v2296: Rc<str> = string_concat(&["(ring ", &*radius_v2172, ")"]);
                                            v2296
                                        }
                                    } else {
                                        let v2298: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" range = "); } LIT.with(|lit| lit.clone()) };
                                        let backend_v2299: Option<usize> = backend_v8.find(&*v2298);
                                        let x_v2300: Option<usize> = method3(backend_v2299);
                                        let mut v2301: Option<i32> = x_v2300.map(|x| v29(x));
                                        let mut v2303: i32 = v2301.unwrap_or(-1i32);
                                        let v2304: bool = v2303 >= 0i32;
                                        if v2304 {
                                            let backend_v2305: Option<usize> = backend_v8.find(&*v2298);
                                            let x_v2306: Option<usize> = method3(backend_v2305);
                                            let mut v2307: Option<i32> = x_v2306.map(|x| v29(x));
                                            let at_v2309: i32 = v2307.unwrap_or(-1i32);
                                            let v2310: bool = at_v2309 < 0i32;
                                            let backend_v2345: Rc<str> = if v2310 {
                                                let v2311: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                v2311
                                            } else {
                                                let backend_v2312: i32 = at_v2309.wrapping_add(9i32);
                                                let v2313: i32 = (backend_v8.clone().len() as i32);
                                                let backend_v2314: i32 = v2313.wrapping_sub(backend_v2312);
                                                let x_v2315: usize = ((backend_v2312) as usize);
                                                let backend_v2316: i32 = backend_v2312.wrapping_add(backend_v2314);
                                                let x_v2317: usize = ((backend_v2316) as usize);
                                                let backend_v2318: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v2315..x_v2317]);
                                                let v2319: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                                let v2320: bool = backend_v2318.starts_with(&*v2319);
                                                if v2320 {
                                                    let v2321: i32 = (backend_v2318.clone().len() as i32);
                                                    let backend_v2322: i32 = v2321.wrapping_sub(1i32);
                                                    let x_v2323: usize = ((1i32) as usize);
                                                    let backend_v2324: i32 = 1i32.wrapping_add(backend_v2322);
                                                    let x_v2325: usize = ((backend_v2324) as usize);
                                                    let tail_v2326: Rc<str> = Rc::<str>::from(&(backend_v2318)[x_v2323..x_v2325]);
                                                    let backend_v2327: Option<usize> = tail_v2326.find(&*v2319);
                                                    let x_v2328: Option<usize> = method3(backend_v2327);
                                                    let mut v2329: Option<i32> = x_v2328.map(|x| v29(x));
                                                    let close_v2331: i32 = v2329.unwrap_or(-1i32);
                                                    let v2332: bool = close_v2331 < 0i32;
                                                    if v2332 {
                                                        let v2333: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                        v2333
                                                    } else {
                                                        let x_v2334: usize = ((0i32) as usize);
                                                        let x_v2335: usize = ((close_v2331) as usize);
                                                        let v2336: Rc<str> = Rc::<str>::from(&(tail_v2326)[x_v2334..x_v2335]);
                                                        v2336
                                                    }
                                                } else {
                                                    let i_v2338: i32 = 0i32;
                                                    let backend_v2339: i32 = value_end_from_12(backend_v2318.clone(), i_v2338);
                                                    let x_v2340: usize = ((0i32) as usize);
                                                    let x_v2341: usize = ((backend_v2339) as usize);
                                                    let backend_v2342: Rc<str> = Rc::<str>::from(&(backend_v2318)[x_v2340..x_v2341]);
                                                    let v2343: Rc<str> = Rc::<str>::from((backend_v2342).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                                    v2343
                                                }
                                            };
                                            let t_v2346: Rc<str> = Rc::<str>::from((backend_v2345).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                            let v2347: bool = t_v2346.starts_with(&*v70);
                                            let backend_v2361: i32 = if v2347 {
                                                let v2348: i32 = (t_v2346.clone().len() as i32);
                                                let backend_v2349: i32 = v2348.wrapping_sub(1i32);
                                                let x_v2350: usize = ((1i32) as usize);
                                                let backend_v2351: i32 = 1i32.wrapping_add(backend_v2349);
                                                let x_v2352: usize = ((backend_v2351) as usize);
                                                let body_v2353: Rc<str> = Rc::<str>::from(&(t_v2346)[x_v2350..x_v2352]);
                                                let i_v2354: i32 = 0i32;
                                                let acc_v2355: i32 = 0i32;
                                                let v2356: i32 = digits_from_7(body_v2353, i_v2354, acc_v2355);
                                                let v2357: i32 = v2356.wrapping_neg();
                                                v2357
                                            } else {
                                                let i_v2358: i32 = 0i32;
                                                let acc_v2359: i32 = 0i32;
                                                digits_from_7(t_v2346, i_v2358, acc_v2359)
                                            };
                                            let v2362: bool = backend_v2361 < 0i32;
                                            let b_v2368: Rc<str> = if v2362 {
                                                let backend_v2363: i32 = backend_v2361.wrapping_neg();
                                                let b_v2364: Rc<str> = Rc::<str>::from((backend_v2363).to_string());
                                                let v2366: Rc<str> = string_concat(&["(0 - ", &*b_v2364, ")"]);
                                                v2366
                                            } else {
                                                let v2367: Rc<str> = Rc::<str>::from((backend_v2361).to_string());
                                                v2367
                                            };
                                            let v2372: Rc<str> = string_concat(&["(missile (tiles ", &*b_v2368, "))"]);
                                            v2372
                                        } else {
                                            let v2373: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Melee"); } LIT.with(|lit| lit.clone()) };
                                            v2373
                                        }
                                    }
                                };
                                let v2377: Rc<str> = string_concat(&[&*a_v1896, &*b_v2376]);
                                v2377
                            } else {
                                let v2379: Rc<str> = string_concat(&["unsupported_move \"", &*name, "\""]);
                                v2379
                            }
                        }
                    }
                };
                let mut v2385: Rc<str> = string_concat(&[&*a_v161, &*b_v2383, ")"]);
                v2385
            }
            US0::US0_Defense => {
                let mut v2386: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" interval = "); } LIT.with(|lit| lit.clone()) };
                let backend_v2387: Option<usize> = backend_v8.find(&*v2386);
                let x_v2388: Option<usize> = method3(backend_v2387);
                let mut v2389: Rc<dyn Fn((usize)) -> i32> = closure0();
                let mut v2390: Option<i32> = x_v2388.map(|x| v2389(x));
                let at_v2392: i32 = v2390.unwrap_or(-1i32);
                let v2393: bool = at_v2392 < 0i32;
                let backend_v2428: Rc<str> = if v2393 {
                    let v2394: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                    v2394
                } else {
                    let backend_v2395: i32 = at_v2392.wrapping_add(12i32);
                    let v2396: i32 = (backend_v8.clone().len() as i32);
                    let backend_v2397: i32 = v2396.wrapping_sub(backend_v2395);
                    let x_v2398: usize = ((backend_v2395) as usize);
                    let backend_v2399: i32 = backend_v2395.wrapping_add(backend_v2397);
                    let x_v2400: usize = ((backend_v2399) as usize);
                    let backend_v2401: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v2398..x_v2400]);
                    let v2402: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                    let v2403: bool = backend_v2401.starts_with(&*v2402);
                    if v2403 {
                        let v2404: i32 = (backend_v2401.clone().len() as i32);
                        let backend_v2405: i32 = v2404.wrapping_sub(1i32);
                        let x_v2406: usize = ((1i32) as usize);
                        let backend_v2407: i32 = 1i32.wrapping_add(backend_v2405);
                        let x_v2408: usize = ((backend_v2407) as usize);
                        let tail_v2409: Rc<str> = Rc::<str>::from(&(backend_v2401)[x_v2406..x_v2408]);
                        let backend_v2410: Option<usize> = tail_v2409.find(&*v2402);
                        let x_v2411: Option<usize> = method3(backend_v2410);
                        let mut v2412: Option<i32> = x_v2411.map(|x| v2389(x));
                        let close_v2414: i32 = v2412.unwrap_or(-1i32);
                        let v2415: bool = close_v2414 < 0i32;
                        if v2415 {
                            let v2416: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                            v2416
                        } else {
                            let x_v2417: usize = ((0i32) as usize);
                            let x_v2418: usize = ((close_v2414) as usize);
                            let v2419: Rc<str> = Rc::<str>::from(&(tail_v2409)[x_v2417..x_v2418]);
                            v2419
                        }
                    } else {
                        let i_v2421: i32 = 0i32;
                        let backend_v2422: i32 = value_end_from_12(backend_v2401.clone(), i_v2421);
                        let x_v2423: usize = ((0i32) as usize);
                        let x_v2424: usize = ((backend_v2422) as usize);
                        let backend_v2425: Rc<str> = Rc::<str>::from(&(backend_v2401)[x_v2423..x_v2424]);
                        let v2426: Rc<str> = Rc::<str>::from((backend_v2425).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                        v2426
                    }
                };
                let t_v2429: Rc<str> = Rc::<str>::from((backend_v2428).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                let v2430: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
                let v2431: bool = t_v2429.starts_with(&*v2430);
                let backend_v2445: i32 = if v2431 {
                    let v2432: i32 = (t_v2429.clone().len() as i32);
                    let backend_v2433: i32 = v2432.wrapping_sub(1i32);
                    let x_v2434: usize = ((1i32) as usize);
                    let backend_v2435: i32 = 1i32.wrapping_add(backend_v2433);
                    let x_v2436: usize = ((backend_v2435) as usize);
                    let body_v2437: Rc<str> = Rc::<str>::from(&(t_v2429)[x_v2434..x_v2436]);
                    let i_v2438: i32 = 0i32;
                    let acc_v2439: i32 = 0i32;
                    let v2440: i32 = digits_from_7(body_v2437, i_v2438, acc_v2439);
                    let v2441: i32 = v2440.wrapping_neg();
                    v2441
                } else {
                    let i_v2442: i32 = 0i32;
                    let acc_v2443: i32 = 0i32;
                    digits_from_7(t_v2429, i_v2442, acc_v2443)
                };
                let v2446: bool = backend_v2445 < 0i32;
                let a_v2452: Rc<str> = if v2446 {
                    let backend_v2447: i32 = backend_v2445.wrapping_neg();
                    let b_v2448: Rc<str> = Rc::<str>::from((backend_v2447).to_string());
                    let v2450: Rc<str> = string_concat(&["(0 - ", &*b_v2448, ")"]);
                    v2450
                } else {
                    let v2451: Rc<str> = Rc::<str>::from((backend_v2445).to_string());
                    v2451
                };
                let a_v2453: Rc<str> = string_concat(&[&*a_v2452, " "]);
                let v2454: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" chance = "); } LIT.with(|lit| lit.clone()) };
                let backend_v2455: Option<usize> = backend_v8.find(&*v2454);
                let x_v2456: Option<usize> = method3(backend_v2455);
                let mut v2457: Option<i32> = x_v2456.map(|x| v2389(x));
                let at_v2459: i32 = v2457.unwrap_or(-1i32);
                let v2460: bool = at_v2459 < 0i32;
                let backend_v2495: Rc<str> = if v2460 {
                    let v2461: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                    v2461
                } else {
                    let backend_v2462: i32 = at_v2459.wrapping_add(10i32);
                    let v2463: i32 = (backend_v8.clone().len() as i32);
                    let backend_v2464: i32 = v2463.wrapping_sub(backend_v2462);
                    let x_v2465: usize = ((backend_v2462) as usize);
                    let backend_v2466: i32 = backend_v2462.wrapping_add(backend_v2464);
                    let x_v2467: usize = ((backend_v2466) as usize);
                    let backend_v2468: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v2465..x_v2467]);
                    let v2469: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                    let v2470: bool = backend_v2468.starts_with(&*v2469);
                    if v2470 {
                        let v2471: i32 = (backend_v2468.clone().len() as i32);
                        let backend_v2472: i32 = v2471.wrapping_sub(1i32);
                        let x_v2473: usize = ((1i32) as usize);
                        let backend_v2474: i32 = 1i32.wrapping_add(backend_v2472);
                        let x_v2475: usize = ((backend_v2474) as usize);
                        let tail_v2476: Rc<str> = Rc::<str>::from(&(backend_v2468)[x_v2473..x_v2475]);
                        let backend_v2477: Option<usize> = tail_v2476.find(&*v2469);
                        let x_v2478: Option<usize> = method3(backend_v2477);
                        let mut v2479: Option<i32> = x_v2478.map(|x| v2389(x));
                        let close_v2481: i32 = v2479.unwrap_or(-1i32);
                        let v2482: bool = close_v2481 < 0i32;
                        if v2482 {
                            let v2483: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                            v2483
                        } else {
                            let x_v2484: usize = ((0i32) as usize);
                            let x_v2485: usize = ((close_v2481) as usize);
                            let v2486: Rc<str> = Rc::<str>::from(&(tail_v2476)[x_v2484..x_v2485]);
                            v2486
                        }
                    } else {
                        let i_v2488: i32 = 0i32;
                        let backend_v2489: i32 = value_end_from_12(backend_v2468.clone(), i_v2488);
                        let x_v2490: usize = ((0i32) as usize);
                        let x_v2491: usize = ((backend_v2489) as usize);
                        let backend_v2492: Rc<str> = Rc::<str>::from(&(backend_v2468)[x_v2490..x_v2491]);
                        let v2493: Rc<str> = Rc::<str>::from((backend_v2492).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                        v2493
                    }
                };
                let t_v2496: Rc<str> = Rc::<str>::from((backend_v2495).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                let v2497: bool = t_v2496.starts_with(&*v2430);
                let backend_v2511: i32 = if v2497 {
                    let v2498: i32 = (t_v2496.clone().len() as i32);
                    let backend_v2499: i32 = v2498.wrapping_sub(1i32);
                    let x_v2500: usize = ((1i32) as usize);
                    let backend_v2501: i32 = 1i32.wrapping_add(backend_v2499);
                    let x_v2502: usize = ((backend_v2501) as usize);
                    let body_v2503: Rc<str> = Rc::<str>::from(&(t_v2496)[x_v2500..x_v2502]);
                    let i_v2504: i32 = 0i32;
                    let acc_v2505: i32 = 0i32;
                    let v2506: i32 = digits_from_7(body_v2503, i_v2504, acc_v2505);
                    let v2507: i32 = v2506.wrapping_neg();
                    v2507
                } else {
                    let i_v2508: i32 = 0i32;
                    let acc_v2509: i32 = 0i32;
                    digits_from_7(t_v2496, i_v2508, acc_v2509)
                };
                let v2512: bool = backend_v2511 < 0i32;
                let b_v2518: Rc<str> = if v2512 {
                    let backend_v2513: i32 = backend_v2511.wrapping_neg();
                    let b_v2514: Rc<str> = Rc::<str>::from((backend_v2513).to_string());
                    let v2516: Rc<str> = string_concat(&["(0 - ", &*b_v2514, ")"]);
                    v2516
                } else {
                    let v2517: Rc<str> = Rc::<str>::from((backend_v2511).to_string());
                    v2517
                };
                let a_v2521: Rc<str> = string_concat(&["defense_at ", &*a_v2453, &*b_v2518, " ("]);
                let v2522: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" name = "); } LIT.with(|lit| lit.clone()) };
                let backend_v2523: Option<usize> = backend_v8.find(&*v2522);
                let x_v2524: Option<usize> = method3(backend_v2523);
                let mut v2525: Option<i32> = x_v2524.map(|x| v2389(x));
                let at_v2527: i32 = v2525.unwrap_or(-1i32);
                let v2528: bool = at_v2527 < 0i32;
                let v2563: Rc<str> = if v2528 {
                    let v2529: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                    v2529
                } else {
                    let backend_v2530: i32 = at_v2527.wrapping_add(8i32);
                    let v2531: i32 = (backend_v8.clone().len() as i32);
                    let backend_v2532: i32 = v2531.wrapping_sub(backend_v2530);
                    let x_v2533: usize = ((backend_v2530) as usize);
                    let backend_v2534: i32 = backend_v2530.wrapping_add(backend_v2532);
                    let x_v2535: usize = ((backend_v2534) as usize);
                    let backend_v2536: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v2533..x_v2535]);
                    let v2537: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                    let v2538: bool = backend_v2536.starts_with(&*v2537);
                    if v2538 {
                        let v2539: i32 = (backend_v2536.clone().len() as i32);
                        let backend_v2540: i32 = v2539.wrapping_sub(1i32);
                        let x_v2541: usize = ((1i32) as usize);
                        let backend_v2542: i32 = 1i32.wrapping_add(backend_v2540);
                        let x_v2543: usize = ((backend_v2542) as usize);
                        let tail_v2544: Rc<str> = Rc::<str>::from(&(backend_v2536)[x_v2541..x_v2543]);
                        let backend_v2545: Option<usize> = tail_v2544.find(&*v2537);
                        let x_v2546: Option<usize> = method3(backend_v2545);
                        let mut v2547: Option<i32> = x_v2546.map(|x| v2389(x));
                        let close_v2549: i32 = v2547.unwrap_or(-1i32);
                        let v2550: bool = close_v2549 < 0i32;
                        if v2550 {
                            let v2551: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                            v2551
                        } else {
                            let x_v2552: usize = ((0i32) as usize);
                            let x_v2553: usize = ((close_v2549) as usize);
                            let v2554: Rc<str> = Rc::<str>::from(&(tail_v2544)[x_v2552..x_v2553]);
                            v2554
                        }
                    } else {
                        let i_v2556: i32 = 0i32;
                        let backend_v2557: i32 = value_end_from_12(backend_v2536.clone(), i_v2556);
                        let x_v2558: usize = ((0i32) as usize);
                        let x_v2559: usize = ((backend_v2557) as usize);
                        let backend_v2560: Rc<str> = Rc::<str>::from(&(backend_v2536)[x_v2558..x_v2559]);
                        let v2561: Rc<str> = Rc::<str>::from((backend_v2560).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                        v2561
                    }
                };
                let mut v2564: bool = &*v2563 == "combat";
                let mut v2608: bool = if v2564 {
                    let v2565: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" type = "); } LIT.with(|lit| lit.clone()) };
                    let backend_v2566: Option<usize> = backend_v8.find(&*v2565);
                    let x_v2567: Option<usize> = method3(backend_v2566);
                    let mut v2568: Option<i32> = x_v2567.map(|x| v2389(x));
                    let at_v2570: i32 = v2568.unwrap_or(-1i32);
                    let v2571: bool = at_v2570 < 0i32;
                    let v2606: Rc<str> = if v2571 {
                        let v2572: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                        v2572
                    } else {
                        let backend_v2573: i32 = at_v2570.wrapping_add(8i32);
                        let v2574: i32 = (backend_v8.clone().len() as i32);
                        let backend_v2575: i32 = v2574.wrapping_sub(backend_v2573);
                        let x_v2576: usize = ((backend_v2573) as usize);
                        let backend_v2577: i32 = backend_v2573.wrapping_add(backend_v2575);
                        let x_v2578: usize = ((backend_v2577) as usize);
                        let backend_v2579: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v2576..x_v2578]);
                        let v2580: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                        let v2581: bool = backend_v2579.starts_with(&*v2580);
                        if v2581 {
                            let v2582: i32 = (backend_v2579.clone().len() as i32);
                            let backend_v2583: i32 = v2582.wrapping_sub(1i32);
                            let x_v2584: usize = ((1i32) as usize);
                            let backend_v2585: i32 = 1i32.wrapping_add(backend_v2583);
                            let x_v2586: usize = ((backend_v2585) as usize);
                            let tail_v2587: Rc<str> = Rc::<str>::from(&(backend_v2579)[x_v2584..x_v2586]);
                            let backend_v2588: Option<usize> = tail_v2587.find(&*v2580);
                            let x_v2589: Option<usize> = method3(backend_v2588);
                            let mut v2590: Option<i32> = x_v2589.map(|x| v2389(x));
                            let close_v2592: i32 = v2590.unwrap_or(-1i32);
                            let v2593: bool = close_v2592 < 0i32;
                            if v2593 {
                                let v2594: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                v2594
                            } else {
                                let x_v2595: usize = ((0i32) as usize);
                                let x_v2596: usize = ((close_v2592) as usize);
                                let v2597: Rc<str> = Rc::<str>::from(&(tail_v2587)[x_v2595..x_v2596]);
                                v2597
                            }
                        } else {
                            let i_v2599: i32 = 0i32;
                            let backend_v2600: i32 = value_end_from_12(backend_v2579.clone(), i_v2599);
                            let x_v2601: usize = ((0i32) as usize);
                            let x_v2602: usize = ((backend_v2600) as usize);
                            let backend_v2603: Rc<str> = Rc::<str>::from(&(backend_v2579)[x_v2601..x_v2602]);
                            let v2604: Rc<str> = Rc::<str>::from((backend_v2603).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                            v2604
                        }
                    };
                    let v2607: bool = &*v2606 == "COMBAT_HEALING";
                    v2607
                } else {
                    false
                };
                let b_v3095: Rc<str> = if v2608 {
                    let v2609: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" minDamage = "); } LIT.with(|lit| lit.clone()) };
                    let backend_v2610: Option<usize> = backend_v8.find(&*v2609);
                    let x_v2611: Option<usize> = method3(backend_v2610);
                    let mut v2612: Option<i32> = x_v2611.map(|x| v2389(x));
                    let at_v2614: i32 = v2612.unwrap_or(-1i32);
                    let v2615: bool = at_v2614 < 0i32;
                    let backend_v2650: Rc<str> = if v2615 {
                        let v2616: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                        v2616
                    } else {
                        let backend_v2617: i32 = at_v2614.wrapping_add(13i32);
                        let v2618: i32 = (backend_v8.clone().len() as i32);
                        let backend_v2619: i32 = v2618.wrapping_sub(backend_v2617);
                        let x_v2620: usize = ((backend_v2617) as usize);
                        let backend_v2621: i32 = backend_v2617.wrapping_add(backend_v2619);
                        let x_v2622: usize = ((backend_v2621) as usize);
                        let backend_v2623: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v2620..x_v2622]);
                        let v2624: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                        let v2625: bool = backend_v2623.starts_with(&*v2624);
                        if v2625 {
                            let v2626: i32 = (backend_v2623.clone().len() as i32);
                            let backend_v2627: i32 = v2626.wrapping_sub(1i32);
                            let x_v2628: usize = ((1i32) as usize);
                            let backend_v2629: i32 = 1i32.wrapping_add(backend_v2627);
                            let x_v2630: usize = ((backend_v2629) as usize);
                            let tail_v2631: Rc<str> = Rc::<str>::from(&(backend_v2623)[x_v2628..x_v2630]);
                            let backend_v2632: Option<usize> = tail_v2631.find(&*v2624);
                            let x_v2633: Option<usize> = method3(backend_v2632);
                            let mut v2634: Option<i32> = x_v2633.map(|x| v2389(x));
                            let close_v2636: i32 = v2634.unwrap_or(-1i32);
                            let v2637: bool = close_v2636 < 0i32;
                            if v2637 {
                                let v2638: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                v2638
                            } else {
                                let x_v2639: usize = ((0i32) as usize);
                                let x_v2640: usize = ((close_v2636) as usize);
                                let v2641: Rc<str> = Rc::<str>::from(&(tail_v2631)[x_v2639..x_v2640]);
                                v2641
                            }
                        } else {
                            let i_v2643: i32 = 0i32;
                            let backend_v2644: i32 = value_end_from_12(backend_v2623.clone(), i_v2643);
                            let x_v2645: usize = ((0i32) as usize);
                            let x_v2646: usize = ((backend_v2644) as usize);
                            let backend_v2647: Rc<str> = Rc::<str>::from(&(backend_v2623)[x_v2645..x_v2646]);
                            let v2648: Rc<str> = Rc::<str>::from((backend_v2647).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                            v2648
                        }
                    };
                    let t_v2651: Rc<str> = Rc::<str>::from((backend_v2650).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                    let v2652: bool = t_v2651.starts_with(&*v2430);
                    let backend_v2666: i32 = if v2652 {
                        let v2653: i32 = (t_v2651.clone().len() as i32);
                        let backend_v2654: i32 = v2653.wrapping_sub(1i32);
                        let x_v2655: usize = ((1i32) as usize);
                        let backend_v2656: i32 = 1i32.wrapping_add(backend_v2654);
                        let x_v2657: usize = ((backend_v2656) as usize);
                        let body_v2658: Rc<str> = Rc::<str>::from(&(t_v2651)[x_v2655..x_v2657]);
                        let i_v2659: i32 = 0i32;
                        let acc_v2660: i32 = 0i32;
                        let v2661: i32 = digits_from_7(body_v2658, i_v2659, acc_v2660);
                        let v2662: i32 = v2661.wrapping_neg();
                        v2662
                    } else {
                        let i_v2663: i32 = 0i32;
                        let acc_v2664: i32 = 0i32;
                        digits_from_7(t_v2651, i_v2663, acc_v2664)
                    };
                    let v2667: bool = backend_v2666 < 0i32;
                    let b_v2673: Rc<str> = if v2667 {
                        let backend_v2668: i32 = backend_v2666.wrapping_neg();
                        let b_v2669: Rc<str> = Rc::<str>::from((backend_v2668).to_string());
                        let v2671: Rc<str> = string_concat(&["(0 - ", &*b_v2669, ")"]);
                        v2671
                    } else {
                        let v2672: Rc<str> = Rc::<str>::from((backend_v2666).to_string());
                        v2672
                    };
                    let a_v2675: Rc<str> = string_concat(&["(hits ", &*b_v2673, " "]);
                    let v2676: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" maxDamage = "); } LIT.with(|lit| lit.clone()) };
                    let backend_v2677: Option<usize> = backend_v8.find(&*v2676);
                    let x_v2678: Option<usize> = method3(backend_v2677);
                    let mut v2679: Option<i32> = x_v2678.map(|x| v2389(x));
                    let at_v2681: i32 = v2679.unwrap_or(-1i32);
                    let v2682: bool = at_v2681 < 0i32;
                    let backend_v2717: Rc<str> = if v2682 {
                        let v2683: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                        v2683
                    } else {
                        let backend_v2684: i32 = at_v2681.wrapping_add(13i32);
                        let v2685: i32 = (backend_v8.clone().len() as i32);
                        let backend_v2686: i32 = v2685.wrapping_sub(backend_v2684);
                        let x_v2687: usize = ((backend_v2684) as usize);
                        let backend_v2688: i32 = backend_v2684.wrapping_add(backend_v2686);
                        let x_v2689: usize = ((backend_v2688) as usize);
                        let backend_v2690: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v2687..x_v2689]);
                        let v2691: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                        let v2692: bool = backend_v2690.starts_with(&*v2691);
                        if v2692 {
                            let v2693: i32 = (backend_v2690.clone().len() as i32);
                            let backend_v2694: i32 = v2693.wrapping_sub(1i32);
                            let x_v2695: usize = ((1i32) as usize);
                            let backend_v2696: i32 = 1i32.wrapping_add(backend_v2694);
                            let x_v2697: usize = ((backend_v2696) as usize);
                            let tail_v2698: Rc<str> = Rc::<str>::from(&(backend_v2690)[x_v2695..x_v2697]);
                            let backend_v2699: Option<usize> = tail_v2698.find(&*v2691);
                            let x_v2700: Option<usize> = method3(backend_v2699);
                            let mut v2701: Option<i32> = x_v2700.map(|x| v2389(x));
                            let close_v2703: i32 = v2701.unwrap_or(-1i32);
                            let v2704: bool = close_v2703 < 0i32;
                            if v2704 {
                                let v2705: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                v2705
                            } else {
                                let x_v2706: usize = ((0i32) as usize);
                                let x_v2707: usize = ((close_v2703) as usize);
                                let v2708: Rc<str> = Rc::<str>::from(&(tail_v2698)[x_v2706..x_v2707]);
                                v2708
                            }
                        } else {
                            let i_v2710: i32 = 0i32;
                            let backend_v2711: i32 = value_end_from_12(backend_v2690.clone(), i_v2710);
                            let x_v2712: usize = ((0i32) as usize);
                            let x_v2713: usize = ((backend_v2711) as usize);
                            let backend_v2714: Rc<str> = Rc::<str>::from(&(backend_v2690)[x_v2712..x_v2713]);
                            let v2715: Rc<str> = Rc::<str>::from((backend_v2714).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                            v2715
                        }
                    };
                    let t_v2718: Rc<str> = Rc::<str>::from((backend_v2717).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                    let v2719: bool = t_v2718.starts_with(&*v2430);
                    let backend_v2733: i32 = if v2719 {
                        let v2720: i32 = (t_v2718.clone().len() as i32);
                        let backend_v2721: i32 = v2720.wrapping_sub(1i32);
                        let x_v2722: usize = ((1i32) as usize);
                        let backend_v2723: i32 = 1i32.wrapping_add(backend_v2721);
                        let x_v2724: usize = ((backend_v2723) as usize);
                        let body_v2725: Rc<str> = Rc::<str>::from(&(t_v2718)[x_v2722..x_v2724]);
                        let i_v2726: i32 = 0i32;
                        let acc_v2727: i32 = 0i32;
                        let v2728: i32 = digits_from_7(body_v2725, i_v2726, acc_v2727);
                        let v2729: i32 = v2728.wrapping_neg();
                        v2729
                    } else {
                        let i_v2730: i32 = 0i32;
                        let acc_v2731: i32 = 0i32;
                        digits_from_7(t_v2718, i_v2730, acc_v2731)
                    };
                    let v2734: bool = backend_v2733 < 0i32;
                    let b_v2740: Rc<str> = if v2734 {
                        let backend_v2735: i32 = backend_v2733.wrapping_neg();
                        let b_v2736: Rc<str> = Rc::<str>::from((backend_v2735).to_string());
                        let v2738: Rc<str> = string_concat(&["(0 - ", &*b_v2736, ")"]);
                        v2738
                    } else {
                        let v2739: Rc<str> = Rc::<str>::from((backend_v2733).to_string());
                        v2739
                    };
                    let v2743: Rc<str> = string_concat(&["heal ", &*a_v2675, &*b_v2740, ")"]);
                    v2743
                } else {
                    let backend_v2744: Option<usize> = backend_v8.find(&*v2522);
                    let x_v2745: Option<usize> = method3(backend_v2744);
                    let mut v2746: Option<i32> = x_v2745.map(|x| v2389(x));
                    let at_v2748: i32 = v2746.unwrap_or(-1i32);
                    let v2749: bool = at_v2748 < 0i32;
                    let b_v2784: Rc<str> = if v2749 {
                        let v2750: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                        v2750
                    } else {
                        let backend_v2751: i32 = at_v2748.wrapping_add(8i32);
                        let v2752: i32 = (backend_v8.clone().len() as i32);
                        let backend_v2753: i32 = v2752.wrapping_sub(backend_v2751);
                        let x_v2754: usize = ((backend_v2751) as usize);
                        let backend_v2755: i32 = backend_v2751.wrapping_add(backend_v2753);
                        let x_v2756: usize = ((backend_v2755) as usize);
                        let backend_v2757: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v2754..x_v2756]);
                        let v2758: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                        let v2759: bool = backend_v2757.starts_with(&*v2758);
                        if v2759 {
                            let v2760: i32 = (backend_v2757.clone().len() as i32);
                            let backend_v2761: i32 = v2760.wrapping_sub(1i32);
                            let x_v2762: usize = ((1i32) as usize);
                            let backend_v2763: i32 = 1i32.wrapping_add(backend_v2761);
                            let x_v2764: usize = ((backend_v2763) as usize);
                            let tail_v2765: Rc<str> = Rc::<str>::from(&(backend_v2757)[x_v2762..x_v2764]);
                            let backend_v2766: Option<usize> = tail_v2765.find(&*v2758);
                            let x_v2767: Option<usize> = method3(backend_v2766);
                            let mut v2768: Option<i32> = x_v2767.map(|x| v2389(x));
                            let close_v2770: i32 = v2768.unwrap_or(-1i32);
                            let v2771: bool = close_v2770 < 0i32;
                            if v2771 {
                                let v2772: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                v2772
                            } else {
                                let x_v2773: usize = ((0i32) as usize);
                                let x_v2774: usize = ((close_v2770) as usize);
                                let v2775: Rc<str> = Rc::<str>::from(&(tail_v2765)[x_v2773..x_v2774]);
                                v2775
                            }
                        } else {
                            let i_v2777: i32 = 0i32;
                            let backend_v2778: i32 = value_end_from_12(backend_v2757.clone(), i_v2777);
                            let x_v2779: usize = ((0i32) as usize);
                            let x_v2780: usize = ((backend_v2778) as usize);
                            let backend_v2781: Rc<str> = Rc::<str>::from(&(backend_v2757)[x_v2779..x_v2780]);
                            let v2782: Rc<str> = Rc::<str>::from((backend_v2781).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                            v2782
                        }
                    };
                    let backend_v2785: Option<usize> = backend_v8.find(&*v2522);
                    let x_v2786: Option<usize> = method3(backend_v2785);
                    let mut v2787: Option<i32> = x_v2786.map(|x| v2389(x));
                    let at_v2789: i32 = v2787.unwrap_or(-1i32);
                    let v2790: bool = at_v2789 < 0i32;
                    let v2825: Rc<str> = if v2790 {
                        let v2791: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                        v2791
                    } else {
                        let backend_v2792: i32 = at_v2789.wrapping_add(8i32);
                        let v2793: i32 = (backend_v8.clone().len() as i32);
                        let backend_v2794: i32 = v2793.wrapping_sub(backend_v2792);
                        let x_v2795: usize = ((backend_v2792) as usize);
                        let backend_v2796: i32 = backend_v2792.wrapping_add(backend_v2794);
                        let x_v2797: usize = ((backend_v2796) as usize);
                        let backend_v2798: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v2795..x_v2797]);
                        let v2799: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                        let v2800: bool = backend_v2798.starts_with(&*v2799);
                        if v2800 {
                            let v2801: i32 = (backend_v2798.clone().len() as i32);
                            let backend_v2802: i32 = v2801.wrapping_sub(1i32);
                            let x_v2803: usize = ((1i32) as usize);
                            let backend_v2804: i32 = 1i32.wrapping_add(backend_v2802);
                            let x_v2805: usize = ((backend_v2804) as usize);
                            let tail_v2806: Rc<str> = Rc::<str>::from(&(backend_v2798)[x_v2803..x_v2805]);
                            let backend_v2807: Option<usize> = tail_v2806.find(&*v2799);
                            let x_v2808: Option<usize> = method3(backend_v2807);
                            let mut v2809: Option<i32> = x_v2808.map(|x| v2389(x));
                            let close_v2811: i32 = v2809.unwrap_or(-1i32);
                            let v2812: bool = close_v2811 < 0i32;
                            if v2812 {
                                let v2813: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                v2813
                            } else {
                                let x_v2814: usize = ((0i32) as usize);
                                let x_v2815: usize = ((close_v2811) as usize);
                                let v2816: Rc<str> = Rc::<str>::from(&(tail_v2806)[x_v2814..x_v2815]);
                                v2816
                            }
                        } else {
                            let i_v2818: i32 = 0i32;
                            let backend_v2819: i32 = value_end_from_12(backend_v2798.clone(), i_v2818);
                            let x_v2820: usize = ((0i32) as usize);
                            let x_v2821: usize = ((backend_v2819) as usize);
                            let backend_v2822: Rc<str> = Rc::<str>::from(&(backend_v2798)[x_v2820..x_v2821]);
                            let v2823: Rc<str> = Rc::<str>::from((backend_v2822).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                            v2823
                        }
                    };
                    let mut v2826: bool = &*v2825 == "speed";
                    let mut v2886: bool = if v2826 {
                        let v2827: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" speedChange = "); } LIT.with(|lit| lit.clone()) };
                        let backend_v2828: Option<usize> = backend_v8.find(&*v2827);
                        let x_v2829: Option<usize> = method3(backend_v2828);
                        let mut v2830: Option<i32> = x_v2829.map(|x| v2389(x));
                        let at_v2832: i32 = v2830.unwrap_or(-1i32);
                        let v2833: bool = at_v2832 < 0i32;
                        let backend_v2868: Rc<str> = if v2833 {
                            let v2834: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                            v2834
                        } else {
                            let backend_v2835: i32 = at_v2832.wrapping_add(15i32);
                            let v2836: i32 = (backend_v8.clone().len() as i32);
                            let backend_v2837: i32 = v2836.wrapping_sub(backend_v2835);
                            let x_v2838: usize = ((backend_v2835) as usize);
                            let backend_v2839: i32 = backend_v2835.wrapping_add(backend_v2837);
                            let x_v2840: usize = ((backend_v2839) as usize);
                            let backend_v2841: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v2838..x_v2840]);
                            let v2842: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                            let v2843: bool = backend_v2841.starts_with(&*v2842);
                            if v2843 {
                                let v2844: i32 = (backend_v2841.clone().len() as i32);
                                let backend_v2845: i32 = v2844.wrapping_sub(1i32);
                                let x_v2846: usize = ((1i32) as usize);
                                let backend_v2847: i32 = 1i32.wrapping_add(backend_v2845);
                                let x_v2848: usize = ((backend_v2847) as usize);
                                let tail_v2849: Rc<str> = Rc::<str>::from(&(backend_v2841)[x_v2846..x_v2848]);
                                let backend_v2850: Option<usize> = tail_v2849.find(&*v2842);
                                let x_v2851: Option<usize> = method3(backend_v2850);
                                let mut v2852: Option<i32> = x_v2851.map(|x| v2389(x));
                                let close_v2854: i32 = v2852.unwrap_or(-1i32);
                                let v2855: bool = close_v2854 < 0i32;
                                if v2855 {
                                    let v2856: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                    v2856
                                } else {
                                    let x_v2857: usize = ((0i32) as usize);
                                    let x_v2858: usize = ((close_v2854) as usize);
                                    let v2859: Rc<str> = Rc::<str>::from(&(tail_v2849)[x_v2857..x_v2858]);
                                    v2859
                                }
                            } else {
                                let i_v2861: i32 = 0i32;
                                let backend_v2862: i32 = value_end_from_12(backend_v2841.clone(), i_v2861);
                                let x_v2863: usize = ((0i32) as usize);
                                let x_v2864: usize = ((backend_v2862) as usize);
                                let backend_v2865: Rc<str> = Rc::<str>::from(&(backend_v2841)[x_v2863..x_v2864]);
                                let v2866: Rc<str> = Rc::<str>::from((backend_v2865).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                v2866
                            }
                        };
                        let t_v2869: Rc<str> = Rc::<str>::from((backend_v2868).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                        let v2870: bool = t_v2869.starts_with(&*v2430);
                        let v2884: i32 = if v2870 {
                            let v2871: i32 = (t_v2869.clone().len() as i32);
                            let backend_v2872: i32 = v2871.wrapping_sub(1i32);
                            let x_v2873: usize = ((1i32) as usize);
                            let backend_v2874: i32 = 1i32.wrapping_add(backend_v2872);
                            let x_v2875: usize = ((backend_v2874) as usize);
                            let body_v2876: Rc<str> = Rc::<str>::from(&(t_v2869)[x_v2873..x_v2875]);
                            let i_v2877: i32 = 0i32;
                            let acc_v2878: i32 = 0i32;
                            let v2879: i32 = digits_from_7(body_v2876, i_v2877, acc_v2878);
                            let v2880: i32 = v2879.wrapping_neg();
                            v2880
                        } else {
                            let i_v2881: i32 = 0i32;
                            let acc_v2882: i32 = 0i32;
                            digits_from_7(t_v2869, i_v2881, acc_v2882)
                        };
                        let v2885: bool = v2884 > 0i32;
                        v2885
                    } else {
                        false
                    };
                    if v2886 {
                        let v2887: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" speedChange = "); } LIT.with(|lit| lit.clone()) };
                        let backend_v2888: Option<usize> = backend_v8.find(&*v2887);
                        let x_v2889: Option<usize> = method3(backend_v2888);
                        let mut v2890: Option<i32> = x_v2889.map(|x| v2389(x));
                        let at_v2892: i32 = v2890.unwrap_or(-1i32);
                        let v2893: bool = at_v2892 < 0i32;
                        let backend_v2928: Rc<str> = if v2893 {
                            let v2894: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                            v2894
                        } else {
                            let backend_v2895: i32 = at_v2892.wrapping_add(15i32);
                            let v2896: i32 = (backend_v8.clone().len() as i32);
                            let backend_v2897: i32 = v2896.wrapping_sub(backend_v2895);
                            let x_v2898: usize = ((backend_v2895) as usize);
                            let backend_v2899: i32 = backend_v2895.wrapping_add(backend_v2897);
                            let x_v2900: usize = ((backend_v2899) as usize);
                            let backend_v2901: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v2898..x_v2900]);
                            let v2902: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                            let v2903: bool = backend_v2901.starts_with(&*v2902);
                            if v2903 {
                                let v2904: i32 = (backend_v2901.clone().len() as i32);
                                let backend_v2905: i32 = v2904.wrapping_sub(1i32);
                                let x_v2906: usize = ((1i32) as usize);
                                let backend_v2907: i32 = 1i32.wrapping_add(backend_v2905);
                                let x_v2908: usize = ((backend_v2907) as usize);
                                let tail_v2909: Rc<str> = Rc::<str>::from(&(backend_v2901)[x_v2906..x_v2908]);
                                let backend_v2910: Option<usize> = tail_v2909.find(&*v2902);
                                let x_v2911: Option<usize> = method3(backend_v2910);
                                let mut v2912: Option<i32> = x_v2911.map(|x| v2389(x));
                                let close_v2914: i32 = v2912.unwrap_or(-1i32);
                                let v2915: bool = close_v2914 < 0i32;
                                if v2915 {
                                    let v2916: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                    v2916
                                } else {
                                    let x_v2917: usize = ((0i32) as usize);
                                    let x_v2918: usize = ((close_v2914) as usize);
                                    let v2919: Rc<str> = Rc::<str>::from(&(tail_v2909)[x_v2917..x_v2918]);
                                    v2919
                                }
                            } else {
                                let i_v2921: i32 = 0i32;
                                let backend_v2922: i32 = value_end_from_12(backend_v2901.clone(), i_v2921);
                                let x_v2923: usize = ((0i32) as usize);
                                let x_v2924: usize = ((backend_v2922) as usize);
                                let backend_v2925: Rc<str> = Rc::<str>::from(&(backend_v2901)[x_v2923..x_v2924]);
                                let v2926: Rc<str> = Rc::<str>::from((backend_v2925).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                v2926
                            }
                        };
                        let t_v2929: Rc<str> = Rc::<str>::from((backend_v2928).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                        let v2930: bool = t_v2929.starts_with(&*v2430);
                        let backend_v2944: i32 = if v2930 {
                            let v2931: i32 = (t_v2929.clone().len() as i32);
                            let backend_v2932: i32 = v2931.wrapping_sub(1i32);
                            let x_v2933: usize = ((1i32) as usize);
                            let backend_v2934: i32 = 1i32.wrapping_add(backend_v2932);
                            let x_v2935: usize = ((backend_v2934) as usize);
                            let body_v2936: Rc<str> = Rc::<str>::from(&(t_v2929)[x_v2933..x_v2935]);
                            let i_v2937: i32 = 0i32;
                            let acc_v2938: i32 = 0i32;
                            let v2939: i32 = digits_from_7(body_v2936, i_v2937, acc_v2938);
                            let v2940: i32 = v2939.wrapping_neg();
                            v2940
                        } else {
                            let i_v2941: i32 = 0i32;
                            let acc_v2942: i32 = 0i32;
                            digits_from_7(t_v2929, i_v2941, acc_v2942)
                        };
                        let v2945: bool = backend_v2944 < 0i32;
                        let b_v2951: Rc<str> = if v2945 {
                            let backend_v2946: i32 = backend_v2944.wrapping_neg();
                            let b_v2947: Rc<str> = Rc::<str>::from((backend_v2946).to_string());
                            let v2949: Rc<str> = string_concat(&["(0 - ", &*b_v2947, ")"]);
                            v2949
                        } else {
                            let v2950: Rc<str> = Rc::<str>::from((backend_v2944).to_string());
                            v2950
                        };
                        let a_v2953: Rc<str> = string_concat(&["haste ", &*b_v2951, " "]);
                        let v2954: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" duration = "); } LIT.with(|lit| lit.clone()) };
                        let backend_v2955: Option<usize> = backend_v8.find(&*v2954);
                        let x_v2956: Option<usize> = method3(backend_v2955);
                        let mut v2957: Option<i32> = x_v2956.map(|x| v2389(x));
                        let at_v2959: i32 = v2957.unwrap_or(-1i32);
                        let v2960: bool = at_v2959 < 0i32;
                        let backend_v2995: Rc<str> = if v2960 {
                            let v2961: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                            v2961
                        } else {
                            let backend_v2962: i32 = at_v2959.wrapping_add(12i32);
                            let v2963: i32 = (backend_v8.clone().len() as i32);
                            let backend_v2964: i32 = v2963.wrapping_sub(backend_v2962);
                            let x_v2965: usize = ((backend_v2962) as usize);
                            let backend_v2966: i32 = backend_v2962.wrapping_add(backend_v2964);
                            let x_v2967: usize = ((backend_v2966) as usize);
                            let backend_v2968: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v2965..x_v2967]);
                            let v2969: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                            let v2970: bool = backend_v2968.starts_with(&*v2969);
                            if v2970 {
                                let v2971: i32 = (backend_v2968.clone().len() as i32);
                                let backend_v2972: i32 = v2971.wrapping_sub(1i32);
                                let x_v2973: usize = ((1i32) as usize);
                                let backend_v2974: i32 = 1i32.wrapping_add(backend_v2972);
                                let x_v2975: usize = ((backend_v2974) as usize);
                                let tail_v2976: Rc<str> = Rc::<str>::from(&(backend_v2968)[x_v2973..x_v2975]);
                                let backend_v2977: Option<usize> = tail_v2976.find(&*v2969);
                                let x_v2978: Option<usize> = method3(backend_v2977);
                                let mut v2979: Option<i32> = x_v2978.map(|x| v2389(x));
                                let close_v2981: i32 = v2979.unwrap_or(-1i32);
                                let v2982: bool = close_v2981 < 0i32;
                                if v2982 {
                                    let v2983: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                    v2983
                                } else {
                                    let x_v2984: usize = ((0i32) as usize);
                                    let x_v2985: usize = ((close_v2981) as usize);
                                    let v2986: Rc<str> = Rc::<str>::from(&(tail_v2976)[x_v2984..x_v2985]);
                                    v2986
                                }
                            } else {
                                let i_v2988: i32 = 0i32;
                                let backend_v2989: i32 = value_end_from_12(backend_v2968.clone(), i_v2988);
                                let x_v2990: usize = ((0i32) as usize);
                                let x_v2991: usize = ((backend_v2989) as usize);
                                let backend_v2992: Rc<str> = Rc::<str>::from(&(backend_v2968)[x_v2990..x_v2991]);
                                let v2993: Rc<str> = Rc::<str>::from((backend_v2992).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                v2993
                            }
                        };
                        let t_v2996: Rc<str> = Rc::<str>::from((backend_v2995).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                        let v2997: bool = t_v2996.starts_with(&*v2430);
                        let backend_v3011: i32 = if v2997 {
                            let v2998: i32 = (t_v2996.clone().len() as i32);
                            let backend_v2999: i32 = v2998.wrapping_sub(1i32);
                            let x_v3000: usize = ((1i32) as usize);
                            let backend_v3001: i32 = 1i32.wrapping_add(backend_v2999);
                            let x_v3002: usize = ((backend_v3001) as usize);
                            let body_v3003: Rc<str> = Rc::<str>::from(&(t_v2996)[x_v3000..x_v3002]);
                            let i_v3004: i32 = 0i32;
                            let acc_v3005: i32 = 0i32;
                            let v3006: i32 = digits_from_7(body_v3003, i_v3004, acc_v3005);
                            let v3007: i32 = v3006.wrapping_neg();
                            v3007
                        } else {
                            let i_v3008: i32 = 0i32;
                            let acc_v3009: i32 = 0i32;
                            digits_from_7(t_v2996, i_v3008, acc_v3009)
                        };
                        let v3012: bool = backend_v3011 < 0i32;
                        let b_v3018: Rc<str> = if v3012 {
                            let backend_v3013: i32 = backend_v3011.wrapping_neg();
                            let b_v3014: Rc<str> = Rc::<str>::from((backend_v3013).to_string());
                            let v3016: Rc<str> = string_concat(&["(0 - ", &*b_v3014, ")"]);
                            v3016
                        } else {
                            let v3017: Rc<str> = Rc::<str>::from((backend_v3011).to_string());
                            v3017
                        };
                        let v3021: Rc<str> = string_concat(&[&*a_v2953, "(every_ms ", &*b_v3018, ")"]);
                        v3021
                    } else {
                        let mut v3022: bool = &*b_v2784 == "invisible";
                        if v3022 {
                            let v3023: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" duration = "); } LIT.with(|lit| lit.clone()) };
                            let backend_v3024: Option<usize> = backend_v8.find(&*v3023);
                            let x_v3025: Option<usize> = method3(backend_v3024);
                            let mut v3026: Option<i32> = x_v3025.map(|x| v2389(x));
                            let at_v3028: i32 = v3026.unwrap_or(-1i32);
                            let v3029: bool = at_v3028 < 0i32;
                            let backend_v3064: Rc<str> = if v3029 {
                                let v3030: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                v3030
                            } else {
                                let backend_v3031: i32 = at_v3028.wrapping_add(12i32);
                                let v3032: i32 = (backend_v8.clone().len() as i32);
                                let backend_v3033: i32 = v3032.wrapping_sub(backend_v3031);
                                let x_v3034: usize = ((backend_v3031) as usize);
                                let backend_v3035: i32 = backend_v3031.wrapping_add(backend_v3033);
                                let x_v3036: usize = ((backend_v3035) as usize);
                                let backend_v3037: Rc<str> = Rc::<str>::from(&(backend_v8)[x_v3034..x_v3036]);
                                let v3038: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                let v3039: bool = backend_v3037.starts_with(&*v3038);
                                if v3039 {
                                    let v3040: i32 = (backend_v3037.clone().len() as i32);
                                    let backend_v3041: i32 = v3040.wrapping_sub(1i32);
                                    let x_v3042: usize = ((1i32) as usize);
                                    let backend_v3043: i32 = 1i32.wrapping_add(backend_v3041);
                                    let x_v3044: usize = ((backend_v3043) as usize);
                                    let tail_v3045: Rc<str> = Rc::<str>::from(&(backend_v3037)[x_v3042..x_v3044]);
                                    let backend_v3046: Option<usize> = tail_v3045.find(&*v3038);
                                    let x_v3047: Option<usize> = method3(backend_v3046);
                                    let mut v3048: Option<i32> = x_v3047.map(|x| v2389(x));
                                    let close_v3050: i32 = v3048.unwrap_or(-1i32);
                                    let v3051: bool = close_v3050 < 0i32;
                                    if v3051 {
                                        let v3052: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                        v3052
                                    } else {
                                        let x_v3053: usize = ((0i32) as usize);
                                        let x_v3054: usize = ((close_v3050) as usize);
                                        let v3055: Rc<str> = Rc::<str>::from(&(tail_v3045)[x_v3053..x_v3054]);
                                        v3055
                                    }
                                } else {
                                    let i_v3057: i32 = 0i32;
                                    let backend_v3058: i32 = value_end_from_12(backend_v3037.clone(), i_v3057);
                                    let x_v3059: usize = ((0i32) as usize);
                                    let x_v3060: usize = ((backend_v3058) as usize);
                                    let backend_v3061: Rc<str> = Rc::<str>::from(&(backend_v3037)[x_v3059..x_v3060]);
                                    let v3062: Rc<str> = Rc::<str>::from((backend_v3061).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                    v3062
                                }
                            };
                            let t_v3065: Rc<str> = Rc::<str>::from((backend_v3064).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                            let v3066: bool = t_v3065.starts_with(&*v2430);
                            let backend_v3080: i32 = if v3066 {
                                let v3067: i32 = (t_v3065.clone().len() as i32);
                                let backend_v3068: i32 = v3067.wrapping_sub(1i32);
                                let x_v3069: usize = ((1i32) as usize);
                                let backend_v3070: i32 = 1i32.wrapping_add(backend_v3068);
                                let x_v3071: usize = ((backend_v3070) as usize);
                                let body_v3072: Rc<str> = Rc::<str>::from(&(t_v3065)[x_v3069..x_v3071]);
                                let i_v3073: i32 = 0i32;
                                let acc_v3074: i32 = 0i32;
                                let v3075: i32 = digits_from_7(body_v3072, i_v3073, acc_v3074);
                                let v3076: i32 = v3075.wrapping_neg();
                                v3076
                            } else {
                                let i_v3077: i32 = 0i32;
                                let acc_v3078: i32 = 0i32;
                                digits_from_7(t_v3065, i_v3077, acc_v3078)
                            };
                            let v3081: bool = backend_v3080 < 0i32;
                            let b_v3087: Rc<str> = if v3081 {
                                let backend_v3082: i32 = backend_v3080.wrapping_neg();
                                let b_v3083: Rc<str> = Rc::<str>::from((backend_v3082).to_string());
                                let v3085: Rc<str> = string_concat(&["(0 - ", &*b_v3083, ")"]);
                                v3085
                            } else {
                                let v3086: Rc<str> = Rc::<str>::from((backend_v3080).to_string());
                                v3086
                            };
                            let v3090: Rc<str> = string_concat(&["invisible (every_ms ", &*b_v3087, ")"]);
                            v3090
                        } else {
                            let v3092: Rc<str> = string_concat(&["unsupported_move \"", &*b_v2784, "\""]);
                            v3092
                        }
                    }
                };
                let v3097: Rc<str> = string_concat(&[&*a_v2521, &*b_v3095, ")"]);
                v3097
            }
        };
        let j_v3101: i32 = j_v4.wrapping_add(1i32);
        let b_v3102: Rc<str> = defs_upto_10(lines, a_v1, k_v2, i_v3, j_v3101, c);
        let v3103: Rc<str> = string_concat(&[&*a_v25, &*b_v3099, &*b_v3102]);
        v3103
    }
}
fn names_upto_13(mut a_v0: Rc<str>, mut k: US0, mut backend: i32, mut c: i32) -> Rc<str> {
    let mut v4: bool = backend > c;
    if v4 {
        let mut v5: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
        v5
    } else {
        let a_v6: Rc<str> = string_concat(&[&*a_v0, "_"]);
        let b_v10: Rc<str> = match &k {
            US0::US0_Attack => {
                let mut v7: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("attack"); } LIT.with(|lit| lit.clone()) };
                v7
            }
            US0::US0_Defense => {
                let v8: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("defense"); } LIT.with(|lit| lit.clone()) };
                v8
            }
        };
        let b_v13: Rc<str> = Rc::<str>::from((backend).to_string());
        let a_v15: Rc<str> = string_concat(&[&*a_v6, &*b_v10, "_", &*b_v13, " ()"]);
        let mut v16: bool = backend < c;
        let b_v19: Rc<str> = if v16 {
            let mut v17: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("; "); } LIT.with(|lit| lit.clone()) };
            v17
        } else {
            let v18: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
            v18
        };
        let mut j: i32 = backend.wrapping_add(1i32);
        let b_v22: Rc<str> = names_upto_13(a_v0, k, j, c);
        let v23: Rc<str> = string_concat(&[&*a_v15, &*b_v19, &*b_v22]);
        v23
    }
}
fn count_items_14(mut backend_v0: Rc<str>, mut v1: i32) -> i32 {
    loop {
        let mut v2: bool = &*backend_v0 == "";
        if v2 {
            return v1;
        } else {
            let mut search: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("; "); } LIT.with(|lit| lit.clone()) };
            let backend_v4: Option<usize> = backend_v0.find(&*search);
            let x_v5: Option<usize> = method3(backend_v4);
            let mut v6: Rc<dyn Fn((usize)) -> i32> = closure0();
            let mut v7: Option<i32> = x_v5.map(|x| v6(x));
            let mut v9: i32 = v7.unwrap_or(-1i32);
            let mut v10: bool = v9 < 0i32;
            let mut rest: Rc<str> = if v10 {
                let mut v11: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                v11
            } else {
                let backend_v12: Option<usize> = backend_v0.find(&*search);
                let x_v13: Option<usize> = method3(backend_v12);
                let mut v14: Option<i32> = x_v13.map(|x| v6(x));
                let mut v16: i32 = v14.unwrap_or(-1i32);
                let backend_v17: i32 = v16.wrapping_add(2i32);
                let v18: i32 = (backend_v0.clone().len() as i32);
                let backend_v19: i32 = v18.wrapping_sub(backend_v17);
                let x_v20: usize = ((backend_v17) as usize);
                let backend_v21: i32 = backend_v17.wrapping_add(backend_v19);
                let x_v22: usize = ((backend_v21) as usize);
                let v23: Rc<str> = Rc::<str>::from(&(backend_v0)[x_v20..x_v22]);
                v23
            };
            let mut c: i32 = v1.wrapping_add(1i32);
            (backend_v0, v1) = (rest, c);
            continue;
        }
    }
}
fn drop_items_16(mut backend_v0: Rc<str>, mut v1: i32) -> Rc<str> {
    loop {
        let mut v2: bool = v1 == 0i32;
        if v2 {
            return backend_v0;
        } else {
            let v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("; "); } LIT.with(|lit| lit.clone()) };
            let backend_v4: Option<usize> = backend_v0.find(&*v3);
            let x_v5: Option<usize> = method3(backend_v4);
            let mut v6: Rc<dyn Fn((usize)) -> i32> = closure0();
            let mut v7: Option<i32> = x_v5.map(|x| v6(x));
            let mut v9: i32 = v7.unwrap_or(-1i32);
            let mut v10: bool = v9 < 0i32;
            let mut rest: Rc<str> = if v10 {
                let mut v11: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                v11
            } else {
                let backend_v12: Option<usize> = backend_v0.find(&*v3);
                let x_v13: Option<usize> = method3(backend_v12);
                let mut v14: Option<i32> = x_v13.map(|x| v6(x));
                let mut v16: i32 = v14.unwrap_or(-1i32);
                let backend_v17: i32 = v16.wrapping_add(2i32);
                let v18: i32 = (backend_v0.clone().len() as i32);
                let backend_v19: i32 = v18.wrapping_sub(backend_v17);
                let x_v20: usize = ((backend_v17) as usize);
                let backend_v21: i32 = backend_v17.wrapping_add(backend_v19);
                let x_v22: usize = ((backend_v21) as usize);
                let v23: Rc<str> = Rc::<str>::from(&(backend_v0)[x_v20..x_v22]);
                v23
            };
            let mut k: i32 = v1.wrapping_sub(1i32);
            (backend_v0, v1) = (rest, k);
            continue;
        }
    }
}
fn chunk_of_17(mut backend_v0: Rc<str>, mut v1: i32) -> Rc<str> {
    let mut v2: bool = v1 == 0i32;
    let mut v4: bool = if v2 {
        true
    } else {
        let v3: bool = &*backend_v0 == "";
        v3
    };
    if v4 {
        let mut v5: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
        v5
    } else {
        let mut v6: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("; "); } LIT.with(|lit| lit.clone()) };
        let backend_v7: Option<usize> = backend_v0.find(&*v6);
        let x_v8: Option<usize> = method3(backend_v7);
        let mut v9: Rc<dyn Fn((usize)) -> i32> = closure0();
        let mut v10: Option<i32> = x_v8.map(|x| v9(x));
        let v12: i32 = v10.unwrap_or(-1i32);
        let mut v13: bool = v12 < 0i32;
        let a_v22: Rc<str> = if v13 {
            backend_v0.clone()
        } else {
            let backend_v14: Option<usize> = backend_v0.find(&*v6);
            let x_v15: Option<usize> = method3(backend_v14);
            let mut v16: Option<i32> = x_v15.map(|x| v9(x));
            let backend_v18: i32 = v16.unwrap_or(-1i32);
            let x_v19: usize = ((0i32) as usize);
            let x_v20: usize = ((backend_v18) as usize);
            let v21: Rc<str> = Rc::<str>::from(&(backend_v0)[x_v19..x_v20]);
            v21
        };
        let backend_v23: Option<usize> = backend_v0.find(&*v6);
        let x_v24: Option<usize> = method3(backend_v23);
        let mut v25: Option<i32> = x_v24.map(|x| v9(x));
        let mut v27: i32 = v25.unwrap_or(-1i32);
        let mut v28: bool = v27 < 0i32;
        let mut rest: Rc<str> = if v28 {
            let mut v29: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
            v29
        } else {
            let backend_v30: Option<usize> = backend_v0.find(&*v6);
            let x_v31: Option<usize> = method3(backend_v30);
            let mut v32: Option<i32> = x_v31.map(|x| v9(x));
            let v34: i32 = v32.unwrap_or(-1i32);
            let backend_v35: i32 = v34.wrapping_add(2i32);
            let v36: i32 = (backend_v0.clone().len() as i32);
            let backend_v37: i32 = v36.wrapping_sub(backend_v35);
            let x_v38: usize = ((backend_v35) as usize);
            let backend_v39: i32 = backend_v35.wrapping_add(backend_v37);
            let x_v40: usize = ((backend_v39) as usize);
            let v41: Rc<str> = Rc::<str>::from(&(backend_v0)[x_v38..x_v40]);
            v41
        };
        let mut k: i32 = v1.wrapping_sub(1i32);
        let mut b: Rc<str> = chunk_of_17(rest, k);
        let v45: bool = &*b == "";
        if v45 {
            a_v22
        } else {
            let v46: bool = &*a_v22 == "";
            if v46 {
                b
            } else {
                let mut v48: Rc<str> = string_concat(&[&*a_v22, "; ", &*b]);
                v48
            }
        }
    }
}
fn parts_upto_15(mut a_v0: Rc<str>, mut b_v1: Rc<str>, mut s: &Rc<str>, mut rest_v3: Rc<str>, mut backend: i32, mut n: i32) -> Rc<str> {
    let mut v6: bool = backend > n;
    if v6 {
        let mut v7: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
        v7
    } else {
        let b_v9: Rc<str> = Rc::<str>::from((backend).to_string());
        let mut v16: i32 = backend.wrapping_sub(1i32);
        let k_v17: i32 = v16.wrapping_mul(4i32);
        let rest_v18: Rc<str> = drop_items_16(rest_v3.clone(), k_v17);
        let k_v19: i32 = 4i32;
        let b_v20: Rc<str> = chunk_of_17(rest_v18, k_v19);
        let a_v22: Rc<str> = string_concat(&["\n\n:= ", &*a_v0, "_part_", &*b_v9, " () : ", &*b_v1, " = ;[ ", &*b_v20, " ]"]);
        let mut p: i32 = backend.wrapping_add(1i32);
        let b_v24: Rc<str> = parts_upto_15(a_v0, b_v1, s, rest_v3, p, n);
        let mut v25: Rc<str> = string_concat(&[&*a_v22, &*b_v24]);
        v25
    }
}
fn appended_18(mut a_v0: Rc<str>, mut s_v1: &Rc<str>, mut s_v2: &Rc<str>, mut backend: i32, mut n: i32) -> Rc<str> {
    let mut v5: bool = backend >= n;
    if v5 {
        let b_v7: Rc<str> = Rc::<str>::from((backend).to_string());
        let mut v9: Rc<str> = string_concat(&[&*a_v0, "_part_", &*b_v7, " ()"]);
        v9
    } else {
        let b_v11: Rc<str> = Rc::<str>::from((backend).to_string());
        let a_v14: Rc<str> = string_concat(&["append (", &*a_v0, "_part_", &*b_v11, " ()) ("]);
        let mut p: i32 = backend.wrapping_add(1i32);
        let b_v16: Rc<str> = appended_18(a_v0, s_v1, s_v2, p, n);
        let v18: Rc<str> = string_concat(&[&*a_v14, &*b_v16, ")"]);
        v18
    }
}
fn joined_from_19(mut lines: &Rc<RefCell<Vec<Rc<str>>>>, mut render: Rc<dyn Fn(Rc<str>) -> Rc<str>>, mut v2: i32, mut a_v3: Rc<str>) -> Rc<str> {
    loop {
        let mut v4: i32 = (lines.borrow().len() as i32);
        let mut v5: bool = v2 < v4;
        let mut v14: bool = if v5 {
            let backend_v6: Rc<str> = lines.borrow()[v2 as usize].clone();
            let mut v7: Rc<str> = Rc::<str>::from((backend_v6).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            let v8: bool = &*v7 == "}";
            let v12: bool = if v8 {
                let mut v9: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\t"); } LIT.with(|lit| lit.clone()) };
                let mut v10: bool = backend_v6.starts_with(&*v9);
                let mut v11: bool = v10 == false;
                v11
            } else {
                false
            };
            let mut v13: bool = v12 == false;
            v13
        } else {
            false
        };
        let mut v15: bool = v14 == false;
        if v15 {
            return a_v3;
        } else {
            let mut i: i32 = v2.wrapping_add(1i32);
            let backend_v17: Rc<str> = lines.borrow()[v2 as usize].clone();
            let backend_v18: Rc<str> = Rc::<str>::from((backend_v17).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            let v19: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("{"); } LIT.with(|lit| lit.clone()) };
            let mut v20: bool = backend_v18.starts_with(&*v19);
            let mut b: Rc<str> = if v20 {
                let v21: Rc<str> = lines.borrow()[v2 as usize].clone();
                render(v21)
            } else {
                let v23: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                v23
            };
            let mut v25: bool = &*b == "";
            let mut acc: Rc<str> = if v25 {
                a_v3
            } else {
                let mut v26: bool = &*a_v3 == "";
                if v26 {
                    b
                } else {
                    let mut v28: Rc<str> = string_concat(&[&*a_v3, "; ", &*b]);
                    v28
                }
            };
            (v2, a_v3) = (i, acc);
            continue;
        }
    }
}
fn closure1() -> Rc<dyn Fn((usize)) -> i32> {
    thread_local!{ static CLOSURE: Rc<dyn Fn((usize)) -> i32> = Rc::new(move |mut v0: (usize)| -> i32 {
        let mut v1: usize = (v0);
        let mut v2: i32 = ((v1) as i32);
        v2
    }); } CLOSURE.with(|closure| closure.clone())
}
fn best_sell_from_21(mut shops: &Rc<RefCell<Vec<Rc<str>>>>, mut id: i32, mut v2: i32, mut v3: i32) -> i32 {
    loop {
        let mut v4: i32 = (shops.borrow().len() as i32);
        let mut v5: bool = v2 >= v4;
        if v5 {
            return v3;
        } else {
            let backend_v6: Rc<str> = shops.borrow()[v2 as usize].clone();
            let search_v7: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" clientId = "); } LIT.with(|lit| lit.clone()) };
            let backend_v8: Option<usize> = backend_v6.find(&*search_v7);
            let x_v9: Option<usize> = method3(backend_v8);
            let mut v10: Rc<dyn Fn((usize)) -> i32> = closure0();
            let mut v11: Option<i32> = x_v9.map(|x| v10(x));
            let mut v13: i32 = v11.unwrap_or(-1i32);
            let mut v14: bool = v13 >= 0i32;
            let v74: bool = if v14 {
                let backend_v15: Option<usize> = backend_v6.find(&*search_v7);
                let x_v16: Option<usize> = method3(backend_v15);
                let mut v17: Option<i32> = x_v16.map(|x| v10(x));
                let at_v19: i32 = v17.unwrap_or(-1i32);
                let mut v20: bool = at_v19 < 0i32;
                let backend_v55: Rc<str> = if v20 {
                    let v21: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                    v21
                } else {
                    let backend_v22: i32 = at_v19.wrapping_add(12i32);
                    let v23: i32 = (backend_v6.clone().len() as i32);
                    let backend_v24: i32 = v23.wrapping_sub(backend_v22);
                    let x_v25: usize = ((backend_v22) as usize);
                    let backend_v26: i32 = backend_v22.wrapping_add(backend_v24);
                    let x_v27: usize = ((backend_v26) as usize);
                    let backend_v28: Rc<str> = Rc::<str>::from(&(backend_v6)[x_v25..x_v27]);
                    let mut v29: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                    let mut v30: bool = backend_v28.starts_with(&*v29);
                    if v30 {
                        let v31: i32 = (backend_v28.clone().len() as i32);
                        let backend_v32: i32 = v31.wrapping_sub(1i32);
                        let x_v33: usize = ((1i32) as usize);
                        let backend_v34: i32 = 1i32.wrapping_add(backend_v32);
                        let x_v35: usize = ((backend_v34) as usize);
                        let tail_v36: Rc<str> = Rc::<str>::from(&(backend_v28)[x_v33..x_v35]);
                        let backend_v37: Option<usize> = tail_v36.find(&*v29);
                        let x_v38: Option<usize> = method3(backend_v37);
                        let mut v39: Option<i32> = x_v38.map(|x| v10(x));
                        let close_v41: i32 = v39.unwrap_or(-1i32);
                        let mut v42: bool = close_v41 < 0i32;
                        if v42 {
                            let v43: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                            v43
                        } else {
                            let x_v44: usize = ((0i32) as usize);
                            let x_v45: usize = ((close_v41) as usize);
                            let v46: Rc<str> = Rc::<str>::from(&(tail_v36)[x_v44..x_v45]);
                            v46
                        }
                    } else {
                        let i_v48: i32 = 0i32;
                        let backend_v49: i32 = value_end_from_12(backend_v28.clone(), i_v48);
                        let x_v50: usize = ((0i32) as usize);
                        let x_v51: usize = ((backend_v49) as usize);
                        let backend_v52: Rc<str> = Rc::<str>::from(&(backend_v28)[x_v50..x_v51]);
                        let v53: Rc<str> = Rc::<str>::from((backend_v52).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                        v53
                    }
                };
                let t_v56: Rc<str> = Rc::<str>::from((backend_v55).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                let mut v57: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
                let v58: bool = t_v56.starts_with(&*v57);
                let v72: i32 = if v58 {
                    let v59: i32 = (t_v56.clone().len() as i32);
                    let backend_v60: i32 = v59.wrapping_sub(1i32);
                    let x_v61: usize = ((1i32) as usize);
                    let backend_v62: i32 = 1i32.wrapping_add(backend_v60);
                    let x_v63: usize = ((backend_v62) as usize);
                    let body_v64: Rc<str> = Rc::<str>::from(&(t_v56)[x_v61..x_v63]);
                    let i_v65: i32 = 0i32;
                    let acc_v66: i32 = 0i32;
                    let v67: i32 = digits_from_7(body_v64, i_v65, acc_v66);
                    let v68: i32 = v67.wrapping_neg();
                    v68
                } else {
                    let i_v69: i32 = 0i32;
                    let acc_v70: i32 = 0i32;
                    digits_from_7(t_v56, i_v69, acc_v70)
                };
                let v73: bool = v72 == id;
                v73
            } else {
                false
            };
            let mut v82: bool = if v74 {
                let search_v75: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" sell = "); } LIT.with(|lit| lit.clone()) };
                let backend_v76: Option<usize> = backend_v6.find(&*search_v75);
                let x_v77: Option<usize> = method3(backend_v76);
                let mut v78: Option<i32> = x_v77.map(|x| v10(x));
                let v80: i32 = v78.unwrap_or(-1i32);
                let v81: bool = v80 >= 0i32;
                v81
            } else {
                false
            };
            let mut sell: i32 = if v82 {
                let v83: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" sell = "); } LIT.with(|lit| lit.clone()) };
                let backend_v84: Option<usize> = backend_v6.find(&*v83);
                let x_v85: Option<usize> = method3(backend_v84);
                let mut v86: Option<i32> = x_v85.map(|x| v10(x));
                let at_v88: i32 = v86.unwrap_or(-1i32);
                let v89: bool = at_v88 < 0i32;
                let backend_v124: Rc<str> = if v89 {
                    let v90: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                    v90
                } else {
                    let backend_v91: i32 = at_v88.wrapping_add(8i32);
                    let mut v92: i32 = (backend_v6.clone().len() as i32);
                    let backend_v93: i32 = v92.wrapping_sub(backend_v91);
                    let x_v94: usize = ((backend_v91) as usize);
                    let backend_v95: i32 = backend_v91.wrapping_add(backend_v93);
                    let x_v96: usize = ((backend_v95) as usize);
                    let backend_v97: Rc<str> = Rc::<str>::from(&(backend_v6)[x_v94..x_v96]);
                    let v98: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                    let v99: bool = backend_v97.starts_with(&*v98);
                    if v99 {
                        let v100: i32 = (backend_v97.clone().len() as i32);
                        let backend_v101: i32 = v100.wrapping_sub(1i32);
                        let x_v102: usize = ((1i32) as usize);
                        let backend_v103: i32 = 1i32.wrapping_add(backend_v101);
                        let x_v104: usize = ((backend_v103) as usize);
                        let tail_v105: Rc<str> = Rc::<str>::from(&(backend_v97)[x_v102..x_v104]);
                        let backend_v106: Option<usize> = tail_v105.find(&*v98);
                        let x_v107: Option<usize> = method3(backend_v106);
                        let mut v108: Option<i32> = x_v107.map(|x| v10(x));
                        let close_v110: i32 = v108.unwrap_or(-1i32);
                        let v111: bool = close_v110 < 0i32;
                        if v111 {
                            let v112: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                            v112
                        } else {
                            let x_v113: usize = ((0i32) as usize);
                            let x_v114: usize = ((close_v110) as usize);
                            let mut v115: Rc<str> = Rc::<str>::from(&(tail_v105)[x_v113..x_v114]);
                            v115
                        }
                    } else {
                        let i_v117: i32 = 0i32;
                        let backend_v118: i32 = value_end_from_12(backend_v97.clone(), i_v117);
                        let x_v119: usize = ((0i32) as usize);
                        let x_v120: usize = ((backend_v118) as usize);
                        let backend_v121: Rc<str> = Rc::<str>::from(&(backend_v97)[x_v119..x_v120]);
                        let v122: Rc<str> = Rc::<str>::from((backend_v121).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                        v122
                    }
                };
                let t_v125: Rc<str> = Rc::<str>::from((backend_v124).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                let v126: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
                let v127: bool = t_v125.starts_with(&*v126);
                if v127 {
                    let v128: i32 = (t_v125.clone().len() as i32);
                    let backend_v129: i32 = v128.wrapping_sub(1i32);
                    let x_v130: usize = ((1i32) as usize);
                    let backend_v131: i32 = 1i32.wrapping_add(backend_v129);
                    let x_v132: usize = ((backend_v131) as usize);
                    let body_v133: Rc<str> = Rc::<str>::from(&(t_v125)[x_v130..x_v132]);
                    let i_v134: i32 = 0i32;
                    let acc_v135: i32 = 0i32;
                    let mut v136: i32 = digits_from_7(body_v133, i_v134, acc_v135);
                    let v137: i32 = v136.wrapping_neg();
                    v137
                } else {
                    let i_v138: i32 = 0i32;
                    let acc_v139: i32 = 0i32;
                    digits_from_7(t_v125, i_v138, acc_v139)
                }
            } else {
                0i32
            };
            let i_v143: i32 = v2.wrapping_add(1i32);
            let v144: bool = sell > v3;
            let mut best: i32 = if v144 {
                sell
            } else {
                v3
            };
            (v2, v3) = (i_v143, best);
            continue;
        }
    }
}
fn loot_defs_upto_20(mut lines: &Rc<RefCell<Vec<Rc<str>>>>, mut backend_v1: Rc<str>, mut shops: &Rc<RefCell<Vec<Rc<str>>>>, mut a_v3: Rc<str>, mut i_v4: i32, mut j_v5: i32, mut c: i32) -> Rc<str> {
    let mut v7: bool = j_v5 > c;
    if v7 {
        let v8: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
        v8
    } else {
        let backend_v9: Rc<str> = nth_entry_11(lines, i_v4, j_v5);
        let search_v10: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" id = "); } LIT.with(|lit| lit.clone()) };
        let backend_v11: Option<usize> = backend_v9.find(&*search_v10);
        let x_v12: Option<usize> = method3(backend_v11);
        let mut v13: Rc<dyn Fn((usize)) -> i32> = closure0();
        let mut v14: Option<i32> = x_v12.map(|x| v13(x));
        let mut v16: i32 = v14.unwrap_or(-1i32);
        let mut v17: bool = v16 >= 0i32;
        let mut id: i32 = if v17 {
            let backend_v18: Option<usize> = backend_v9.find(&*search_v10);
            let x_v19: Option<usize> = method3(backend_v18);
            let mut v20: Option<i32> = x_v19.map(|x| v13(x));
            let at_v22: i32 = v20.unwrap_or(-1i32);
            let v23: bool = at_v22 < 0i32;
            let backend_v58: Rc<str> = if v23 {
                let v24: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                v24
            } else {
                let backend_v25: i32 = at_v22.wrapping_add(6i32);
                let mut v26: i32 = (backend_v9.clone().len() as i32);
                let backend_v27: i32 = v26.wrapping_sub(backend_v25);
                let x_v28: usize = ((backend_v25) as usize);
                let backend_v29: i32 = backend_v25.wrapping_add(backend_v27);
                let x_v30: usize = ((backend_v29) as usize);
                let backend_v31: Rc<str> = Rc::<str>::from(&(backend_v9)[x_v28..x_v30]);
                let mut v32: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                let mut v33: bool = backend_v31.starts_with(&*v32);
                if v33 {
                    let v34: i32 = (backend_v31.clone().len() as i32);
                    let backend_v35: i32 = v34.wrapping_sub(1i32);
                    let x_v36: usize = ((1i32) as usize);
                    let backend_v37: i32 = 1i32.wrapping_add(backend_v35);
                    let x_v38: usize = ((backend_v37) as usize);
                    let tail_v39: Rc<str> = Rc::<str>::from(&(backend_v31)[x_v36..x_v38]);
                    let backend_v40: Option<usize> = tail_v39.find(&*v32);
                    let x_v41: Option<usize> = method3(backend_v40);
                    let mut v42: Option<i32> = x_v41.map(|x| v13(x));
                    let close_v44: i32 = v42.unwrap_or(-1i32);
                    let v45: bool = close_v44 < 0i32;
                    if v45 {
                        let v46: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                        v46
                    } else {
                        let x_v47: usize = ((0i32) as usize);
                        let x_v48: usize = ((close_v44) as usize);
                        let mut v49: Rc<str> = Rc::<str>::from(&(tail_v39)[x_v47..x_v48]);
                        v49
                    }
                } else {
                    let i_v51: i32 = 0i32;
                    let backend_v52: i32 = value_end_from_12(backend_v31.clone(), i_v51);
                    let x_v53: usize = ((0i32) as usize);
                    let x_v54: usize = ((backend_v52) as usize);
                    let backend_v55: Rc<str> = Rc::<str>::from(&(backend_v31)[x_v53..x_v54]);
                    let v56: Rc<str> = Rc::<str>::from((backend_v55).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                    v56
                }
            };
            let t_v59: Rc<str> = Rc::<str>::from((backend_v58).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            let v60: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
            let v61: bool = t_v59.starts_with(&*v60);
            if v61 {
                let v62: i32 = (t_v59.clone().len() as i32);
                let backend_v63: i32 = v62.wrapping_sub(1i32);
                let x_v64: usize = ((1i32) as usize);
                let backend_v65: i32 = 1i32.wrapping_add(backend_v63);
                let x_v66: usize = ((backend_v65) as usize);
                let body_v67: Rc<str> = Rc::<str>::from(&(t_v59)[x_v64..x_v66]);
                let i_v68: i32 = 0i32;
                let acc_v69: i32 = 0i32;
                let v70: i32 = digits_from_7(body_v67, i_v68, acc_v69);
                let mut v71: i32 = v70.wrapping_neg();
                v71
            } else {
                let i_v72: i32 = 0i32;
                let acc_v73: i32 = 0i32;
                digits_from_7(t_v59, i_v72, acc_v73)
            }
        } else {
            let v76: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" name = "); } LIT.with(|lit| lit.clone()) };
            let backend_v77: Option<usize> = backend_v9.find(&*v76);
            let x_v78: Option<usize> = method3(backend_v77);
            let mut v79: Option<i32> = x_v78.map(|x| v13(x));
            let at_v81: i32 = v79.unwrap_or(-1i32);
            let mut v82: bool = at_v81 < 0i32;
            let backend_v117: Rc<str> = if v82 {
                let v83: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                v83
            } else {
                let backend_v84: i32 = at_v81.wrapping_add(8i32);
                let v85: i32 = (backend_v9.clone().len() as i32);
                let backend_v86: i32 = v85.wrapping_sub(backend_v84);
                let x_v87: usize = ((backend_v84) as usize);
                let backend_v88: i32 = backend_v84.wrapping_add(backend_v86);
                let x_v89: usize = ((backend_v88) as usize);
                let backend_v90: Rc<str> = Rc::<str>::from(&(backend_v9)[x_v87..x_v89]);
                let v91: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                let mut v92: bool = backend_v90.starts_with(&*v91);
                if v92 {
                    let mut v93: i32 = (backend_v90.clone().len() as i32);
                    let backend_v94: i32 = v93.wrapping_sub(1i32);
                    let x_v95: usize = ((1i32) as usize);
                    let backend_v96: i32 = 1i32.wrapping_add(backend_v94);
                    let x_v97: usize = ((backend_v96) as usize);
                    let tail_v98: Rc<str> = Rc::<str>::from(&(backend_v90)[x_v95..x_v97]);
                    let backend_v99: Option<usize> = tail_v98.find(&*v91);
                    let x_v100: Option<usize> = method3(backend_v99);
                    let mut v101: Option<i32> = x_v100.map(|x| v13(x));
                    let close_v103: i32 = v101.unwrap_or(-1i32);
                    let mut v104: bool = close_v103 < 0i32;
                    if v104 {
                        let v105: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                        v105
                    } else {
                        let x_v106: usize = ((0i32) as usize);
                        let x_v107: usize = ((close_v103) as usize);
                        let mut v108: Rc<str> = Rc::<str>::from(&(tail_v98)[x_v106..x_v107]);
                        v108
                    }
                } else {
                    let i_v110: i32 = 0i32;
                    let backend_v111: i32 = value_end_from_12(backend_v90.clone(), i_v110);
                    let x_v112: usize = ((0i32) as usize);
                    let x_v113: usize = ((backend_v111) as usize);
                    let backend_v114: Rc<str> = Rc::<str>::from(&(backend_v90)[x_v112..x_v113]);
                    let mut v115: Rc<str> = Rc::<str>::from((backend_v114).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                    v115
                }
            };
            let b_v118: Rc<str> = Rc::<str>::from(backend_v117.to_lowercase());
            let backend_v120: Rc<str> = string_concat(&["name=\"", &*b_v118, "\""]);
            let backend_v121: Option<usize> = backend_v1.find(&*backend_v120);
            let x_v122: Option<usize> = method3(backend_v121);
            let mut v123: Option<i32> = x_v122.map(|x| v13(x));
            let at_v125: i32 = v123.unwrap_or(-1i32);
            let v126: bool = at_v125 < 0i32;
            if v126 {
                -1i32
            } else {
                let v127: bool = at_v125 < 400i32;
                let mut from: i32 = if v127 {
                    0i32
                } else {
                    let v128: i32 = at_v125.wrapping_sub(400i32);
                    v128
                };
                let backend_v130: i32 = at_v125.wrapping_sub(from);
                let x_v131: usize = ((from) as usize);
                let backend_v132: i32 = from.wrapping_add(backend_v130);
                let x_v133: usize = ((backend_v132) as usize);
                let mut head_v134: Rc<str> = Rc::<str>::from(&(backend_v1)[x_v131..x_v133]);
                let x_v135: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("<item "); } LIT.with(|lit| lit.clone()) };
                let backend_v136: Option<usize> = head_v134.rfind(&*x_v135);
                let x_v137: Option<usize> = method3(backend_v136);
                let mut v138: Rc<dyn Fn((usize)) -> i32> = closure1();
                let mut v139: Option<i32> = x_v137.map(|x| v138(x));
                let backend_v141: i32 = v139.unwrap_or(-1i32);
                let v142: i32 = (head_v134.clone().len() as i32);
                let backend_v143: i32 = v142.wrapping_sub(backend_v141);
                let x_v144: usize = ((backend_v141) as usize);
                let backend_v145: i32 = backend_v141.wrapping_add(backend_v143);
                let x_v146: usize = ((backend_v145) as usize);
                let mut tag: Rc<str> = Rc::<str>::from(&(head_v134)[x_v144..x_v146]);
                let search_v148: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" fromid=\""); } LIT.with(|lit| lit.clone()) };
                let backend_v149: Option<usize> = tag.find(&*search_v148);
                let x_v150: Option<usize> = method3(backend_v149);
                let mut v151: Option<i32> = x_v150.map(|x| v13(x));
                let mut v153: i32 = v151.unwrap_or(-1i32);
                let mut v154: bool = v153 >= 0i32;
                if v154 {
                    let backend_v155: Option<usize> = tag.find(&*search_v148);
                    let x_v156: Option<usize> = method3(backend_v155);
                    let mut v157: Option<i32> = x_v156.map(|x| v13(x));
                    let v159: i32 = v157.unwrap_or(-1i32);
                    let backend_v160: i32 = v159.wrapping_add(9i32);
                    let mut v161: i32 = (tag.clone().len() as i32);
                    let backend_v162: i32 = v161.wrapping_sub(backend_v160);
                    let x_v163: usize = ((backend_v160) as usize);
                    let backend_v164: i32 = backend_v160.wrapping_add(backend_v162);
                    let x_v165: usize = ((backend_v164) as usize);
                    let rest_v166: Rc<str> = Rc::<str>::from(&(tag)[x_v163..x_v165]);
                    let v167: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                    let backend_v168: Option<usize> = rest_v166.find(&*v167);
                    let x_v169: Option<usize> = method3(backend_v168);
                    let mut v170: Option<i32> = x_v169.map(|x| v13(x));
                    let backend_v172: i32 = v170.unwrap_or(-1i32);
                    let x_v173: usize = ((0i32) as usize);
                    let x_v174: usize = ((backend_v172) as usize);
                    let backend_v175: Rc<str> = Rc::<str>::from(&(rest_v166)[x_v173..x_v174]);
                    let t_v176: Rc<str> = Rc::<str>::from((backend_v175).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                    let v177: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
                    let v178: bool = t_v176.starts_with(&*v177);
                    if v178 {
                        let v179: i32 = (t_v176.clone().len() as i32);
                        let backend_v180: i32 = v179.wrapping_sub(1i32);
                        let x_v181: usize = ((1i32) as usize);
                        let backend_v182: i32 = 1i32.wrapping_add(backend_v180);
                        let x_v183: usize = ((backend_v182) as usize);
                        let body_v184: Rc<str> = Rc::<str>::from(&(t_v176)[x_v181..x_v183]);
                        let i_v185: i32 = 0i32;
                        let acc_v186: i32 = 0i32;
                        let mut v187: i32 = digits_from_7(body_v184, i_v185, acc_v186);
                        let v188: i32 = v187.wrapping_neg();
                        v188
                    } else {
                        let i_v189: i32 = 0i32;
                        let acc_v190: i32 = 0i32;
                        digits_from_7(t_v176, i_v189, acc_v190)
                    }
                } else {
                    let search_v193: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" id=\""); } LIT.with(|lit| lit.clone()) };
                    let backend_v194: Option<usize> = tag.find(&*search_v193);
                    let x_v195: Option<usize> = method3(backend_v194);
                    let mut v196: Option<i32> = x_v195.map(|x| v13(x));
                    let v198: i32 = v196.unwrap_or(-1i32);
                    let backend_v199: i32 = v198.wrapping_add(5i32);
                    let v200: i32 = (tag.clone().len() as i32);
                    let backend_v201: i32 = v200.wrapping_sub(backend_v199);
                    let x_v202: usize = ((backend_v199) as usize);
                    let backend_v203: i32 = backend_v199.wrapping_add(backend_v201);
                    let x_v204: usize = ((backend_v203) as usize);
                    let rest_v205: Rc<str> = Rc::<str>::from(&(tag)[x_v202..x_v204]);
                    let v206: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                    let backend_v207: Option<usize> = rest_v205.find(&*v206);
                    let x_v208: Option<usize> = method3(backend_v207);
                    let mut v209: Option<i32> = x_v208.map(|x| v13(x));
                    let backend_v211: i32 = v209.unwrap_or(-1i32);
                    let x_v212: usize = ((0i32) as usize);
                    let x_v213: usize = ((backend_v211) as usize);
                    let backend_v214: Rc<str> = Rc::<str>::from(&(rest_v205)[x_v212..x_v213]);
                    let t_v215: Rc<str> = Rc::<str>::from((backend_v214).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                    let v216: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
                    let v217: bool = t_v215.starts_with(&*v216);
                    if v217 {
                        let v218: i32 = (t_v215.clone().len() as i32);
                        let backend_v219: i32 = v218.wrapping_sub(1i32);
                        let x_v220: usize = ((1i32) as usize);
                        let backend_v221: i32 = 1i32.wrapping_add(backend_v219);
                        let x_v222: usize = ((backend_v221) as usize);
                        let body_v223: Rc<str> = Rc::<str>::from(&(t_v215)[x_v220..x_v222]);
                        let i_v224: i32 = 0i32;
                        let acc_v225: i32 = 0i32;
                        let mut v226: i32 = digits_from_7(body_v223, i_v224, acc_v225);
                        let v227: i32 = v226.wrapping_neg();
                        v227
                    } else {
                        let i_v228: i32 = 0i32;
                        let acc_v229: i32 = 0i32;
                        digits_from_7(t_v215, i_v228, acc_v229)
                    }
                }
            }
        };
        let v235: bool = id < 0i32;
        let mut e: Rc<str> = if v235 {
            let v236: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
            v236
        } else {
            let b_v237: Rc<str> = Rc::<str>::from((id).to_string());
            let a_v239: Rc<str> = string_concat(&["{ item = ", &*b_v237, "; chance = units::amount_of "]);
            let v240: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" chance = "); } LIT.with(|lit| lit.clone()) };
            let backend_v241: Option<usize> = backend_v9.find(&*v240);
            let x_v242: Option<usize> = method3(backend_v241);
            let mut v243: Option<i32> = x_v242.map(|x| v13(x));
            let at_v245: i32 = v243.unwrap_or(-1i32);
            let v246: bool = at_v245 < 0i32;
            let backend_v281: Rc<str> = if v246 {
                let v247: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                v247
            } else {
                let backend_v248: i32 = at_v245.wrapping_add(10i32);
                let v249: i32 = (backend_v9.clone().len() as i32);
                let backend_v250: i32 = v249.wrapping_sub(backend_v248);
                let x_v251: usize = ((backend_v248) as usize);
                let backend_v252: i32 = backend_v248.wrapping_add(backend_v250);
                let x_v253: usize = ((backend_v252) as usize);
                let backend_v254: Rc<str> = Rc::<str>::from(&(backend_v9)[x_v251..x_v253]);
                let v255: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                let v256: bool = backend_v254.starts_with(&*v255);
                if v256 {
                    let v257: i32 = (backend_v254.clone().len() as i32);
                    let backend_v258: i32 = v257.wrapping_sub(1i32);
                    let x_v259: usize = ((1i32) as usize);
                    let backend_v260: i32 = 1i32.wrapping_add(backend_v258);
                    let x_v261: usize = ((backend_v260) as usize);
                    let tail_v262: Rc<str> = Rc::<str>::from(&(backend_v254)[x_v259..x_v261]);
                    let backend_v263: Option<usize> = tail_v262.find(&*v255);
                    let x_v264: Option<usize> = method3(backend_v263);
                    let mut v265: Option<i32> = x_v264.map(|x| v13(x));
                    let close_v267: i32 = v265.unwrap_or(-1i32);
                    let v268: bool = close_v267 < 0i32;
                    if v268 {
                        let v269: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                        v269
                    } else {
                        let x_v270: usize = ((0i32) as usize);
                        let x_v271: usize = ((close_v267) as usize);
                        let v272: Rc<str> = Rc::<str>::from(&(tail_v262)[x_v270..x_v271]);
                        v272
                    }
                } else {
                    let i_v274: i32 = 0i32;
                    let backend_v275: i32 = value_end_from_12(backend_v254.clone(), i_v274);
                    let x_v276: usize = ((0i32) as usize);
                    let x_v277: usize = ((backend_v275) as usize);
                    let backend_v278: Rc<str> = Rc::<str>::from(&(backend_v254)[x_v276..x_v277]);
                    let v279: Rc<str> = Rc::<str>::from((backend_v278).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                    v279
                }
            };
            let t_v282: Rc<str> = Rc::<str>::from((backend_v281).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            let v283: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
            let v284: bool = t_v282.starts_with(&*v283);
            let backend_v298: i32 = if v284 {
                let v285: i32 = (t_v282.clone().len() as i32);
                let backend_v286: i32 = v285.wrapping_sub(1i32);
                let x_v287: usize = ((1i32) as usize);
                let backend_v288: i32 = 1i32.wrapping_add(backend_v286);
                let x_v289: usize = ((backend_v288) as usize);
                let body_v290: Rc<str> = Rc::<str>::from(&(t_v282)[x_v287..x_v289]);
                let i_v291: i32 = 0i32;
                let acc_v292: i32 = 0i32;
                let mut v293: i32 = digits_from_7(body_v290, i_v291, acc_v292);
                let v294: i32 = v293.wrapping_neg();
                v294
            } else {
                let i_v295: i32 = 0i32;
                let acc_v296: i32 = 0i32;
                digits_from_7(t_v282, i_v295, acc_v296)
            };
            let v299: bool = backend_v298 < 0i32;
            let b_v305: Rc<str> = if v299 {
                let backend_v300: i32 = backend_v298.wrapping_neg();
                let b_v301: Rc<str> = Rc::<str>::from((backend_v300).to_string());
                let v303: Rc<str> = string_concat(&["(0 - ", &*b_v301, ")"]);
                v303
            } else {
                let v304: Rc<str> = Rc::<str>::from((backend_v298).to_string());
                v304
            };
            let a_v307: Rc<str> = string_concat(&[&*a_v239, &*b_v305, "; most = "]);
            let search_v308: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" maxCount = "); } LIT.with(|lit| lit.clone()) };
            let backend_v309: Option<usize> = backend_v9.find(&*search_v308);
            let x_v310: Option<usize> = method3(backend_v309);
            let mut v311: Option<i32> = x_v310.map(|x| v13(x));
            let v313: i32 = v311.unwrap_or(-1i32);
            let mut v314: bool = v313 >= 0i32;
            let backend_v372: i32 = if v314 {
                let backend_v315: Option<usize> = backend_v9.find(&*search_v308);
                let x_v316: Option<usize> = method3(backend_v315);
                let mut v317: Option<i32> = x_v316.map(|x| v13(x));
                let at_v319: i32 = v317.unwrap_or(-1i32);
                let mut v320: bool = at_v319 < 0i32;
                let backend_v355: Rc<str> = if v320 {
                    let v321: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                    v321
                } else {
                    let backend_v322: i32 = at_v319.wrapping_add(12i32);
                    let v323: i32 = (backend_v9.clone().len() as i32);
                    let backend_v324: i32 = v323.wrapping_sub(backend_v322);
                    let x_v325: usize = ((backend_v322) as usize);
                    let backend_v326: i32 = backend_v322.wrapping_add(backend_v324);
                    let x_v327: usize = ((backend_v326) as usize);
                    let backend_v328: Rc<str> = Rc::<str>::from(&(backend_v9)[x_v325..x_v327]);
                    let v329: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                    let v330: bool = backend_v328.starts_with(&*v329);
                    if v330 {
                        let v331: i32 = (backend_v328.clone().len() as i32);
                        let backend_v332: i32 = v331.wrapping_sub(1i32);
                        let x_v333: usize = ((1i32) as usize);
                        let backend_v334: i32 = 1i32.wrapping_add(backend_v332);
                        let x_v335: usize = ((backend_v334) as usize);
                        let tail_v336: Rc<str> = Rc::<str>::from(&(backend_v328)[x_v333..x_v335]);
                        let backend_v337: Option<usize> = tail_v336.find(&*v329);
                        let x_v338: Option<usize> = method3(backend_v337);
                        let mut v339: Option<i32> = x_v338.map(|x| v13(x));
                        let close_v341: i32 = v339.unwrap_or(-1i32);
                        let mut v342: bool = close_v341 < 0i32;
                        if v342 {
                            let mut v343: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                            v343
                        } else {
                            let x_v344: usize = ((0i32) as usize);
                            let x_v345: usize = ((close_v341) as usize);
                            let v346: Rc<str> = Rc::<str>::from(&(tail_v336)[x_v344..x_v345]);
                            v346
                        }
                    } else {
                        let i_v348: i32 = 0i32;
                        let backend_v349: i32 = value_end_from_12(backend_v328.clone(), i_v348);
                        let x_v350: usize = ((0i32) as usize);
                        let x_v351: usize = ((backend_v349) as usize);
                        let backend_v352: Rc<str> = Rc::<str>::from(&(backend_v328)[x_v350..x_v351]);
                        let v353: Rc<str> = Rc::<str>::from((backend_v352).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                        v353
                    }
                };
                let t_v356: Rc<str> = Rc::<str>::from((backend_v355).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                let v357: bool = t_v356.starts_with(&*v283);
                if v357 {
                    let v358: i32 = (t_v356.clone().len() as i32);
                    let backend_v359: i32 = v358.wrapping_sub(1i32);
                    let x_v360: usize = ((1i32) as usize);
                    let backend_v361: i32 = 1i32.wrapping_add(backend_v359);
                    let x_v362: usize = ((backend_v361) as usize);
                    let body_v363: Rc<str> = Rc::<str>::from(&(t_v356)[x_v360..x_v362]);
                    let i_v364: i32 = 0i32;
                    let acc_v365: i32 = 0i32;
                    let v366: i32 = digits_from_7(body_v363, i_v364, acc_v365);
                    let v367: i32 = v366.wrapping_neg();
                    v367
                } else {
                    let i_v368: i32 = 0i32;
                    let acc_v369: i32 = 0i32;
                    digits_from_7(t_v356, i_v368, acc_v369)
                }
            } else {
                1i32
            };
            let v373: bool = backend_v372 < 0i32;
            let b_v379: Rc<str> = if v373 {
                let backend_v374: i32 = backend_v372.wrapping_neg();
                let b_v375: Rc<str> = Rc::<str>::from((backend_v374).to_string());
                let v377: Rc<str> = string_concat(&["(0 - ", &*b_v375, ")"]);
                v377
            } else {
                let v378: Rc<str> = Rc::<str>::from((backend_v372).to_string());
                v378
            };
            let a_v381: Rc<str> = string_concat(&[&*a_v307, &*b_v379, "; value = "]);
            let mut v382: bool = id == 3031i32;
            let mut coin: Rc<str> = if v382 {
                let v383: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("coins::GoldCoin"); } LIT.with(|lit| lit.clone()) };
                v383
            } else {
                let v384: bool = id == 3035i32;
                if v384 {
                    let v385: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("coins::PlatinumCoin"); } LIT.with(|lit| lit.clone()) };
                    v385
                } else {
                    let mut v386: bool = id == 3043i32;
                    if v386 {
                        let v387: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("coins::CrystalCoin"); } LIT.with(|lit| lit.clone()) };
                        v387
                    } else {
                        let v388: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                        v388
                    }
                }
            };
            let v392: bool = &*coin != "";
            let b_v408: Rc<str> = if v392 {
                let v393: Rc<str> = string_concat(&["Coin ", &*coin]);
                v393
            } else {
                let i_v394: i32 = 0i32;
                let mut best: i32 = 0i32;
                let mut sell: i32 = best_sell_from_21(shops, id, i_v394, best);
                let v397: bool = sell > 0i32;
                if v397 {
                    let v398: bool = sell < 0i32;
                    let b_v404: Rc<str> = if v398 {
                        let backend_v399: i32 = sell.wrapping_neg();
                        let b_v400: Rc<str> = Rc::<str>::from((backend_v399).to_string());
                        let v402: Rc<str> = string_concat(&["(0 - ", &*b_v400, ")"]);
                        v402
                    } else {
                        let v403: Rc<str> = Rc::<str>::from((sell).to_string());
                        v403
                    };
                    let v405: Rc<str> = string_concat(&["ShopSell ", &*b_v404]);
                    v405
                } else {
                    let v406: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("NoBuyer"); } LIT.with(|lit| lit.clone()) };
                    v406
                }
            };
            let v410: Rc<str> = string_concat(&[&*a_v381, &*b_v408, " }"]);
            v410
        };
        let v412: bool = &*e == "";
        let a_v420: Rc<str> = if v412 {
            let v413: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
            v413
        } else {
            let b_v415: Rc<str> = Rc::<str>::from((j_v5).to_string());
            let v419: Rc<str> = string_concat(&["\n\n:= ", &*a_v3, "_loot_", &*b_v415, " () : drop = ", &*e]);
            v419
        };
        let j_v421: i32 = j_v5.wrapping_add(1i32);
        let b_v422: Rc<str> = loot_defs_upto_20(lines, backend_v1, shops, a_v3, i_v4, j_v421, c);
        let v423: Rc<str> = string_concat(&[&*a_v420, &*b_v422]);
        v423
    }
}
fn loot_names_upto_22(mut lines: &Rc<RefCell<Vec<Rc<str>>>>, mut backend_v1: Rc<str>, mut shops: &Rc<RefCell<Vec<Rc<str>>>>, mut f: Rc<str>, mut i_v4: i32, mut j_v5: i32, mut c: i32, mut a_v7: Rc<str>) -> Rc<str> {
    loop {
        let v8: bool = j_v5 > c;
        if v8 {
            return a_v7;
        } else {
            let backend_v9: Rc<str> = nth_entry_11(lines, i_v4, j_v5);
            let mut v10: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" id = "); } LIT.with(|lit| lit.clone()) };
            let backend_v11: Option<usize> = backend_v9.find(&*v10);
            let x_v12: Option<usize> = method3(backend_v11);
            let mut v13: Rc<dyn Fn((usize)) -> i32> = closure0();
            let mut v14: Option<i32> = x_v12.map(|x| v13(x));
            let mut v16: i32 = v14.unwrap_or(-1i32);
            let mut v17: bool = v16 >= 0i32;
            let mut id: i32 = if v17 {
                let backend_v18: Option<usize> = backend_v9.find(&*v10);
                let x_v19: Option<usize> = method3(backend_v18);
                let mut v20: Option<i32> = x_v19.map(|x| v13(x));
                let at_v22: i32 = v20.unwrap_or(-1i32);
                let v23: bool = at_v22 < 0i32;
                let backend_v58: Rc<str> = if v23 {
                    let v24: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                    v24
                } else {
                    let backend_v25: i32 = at_v22.wrapping_add(6i32);
                    let mut v26: i32 = (backend_v9.clone().len() as i32);
                    let backend_v27: i32 = v26.wrapping_sub(backend_v25);
                    let x_v28: usize = ((backend_v25) as usize);
                    let backend_v29: i32 = backend_v25.wrapping_add(backend_v27);
                    let x_v30: usize = ((backend_v29) as usize);
                    let backend_v31: Rc<str> = Rc::<str>::from(&(backend_v9)[x_v28..x_v30]);
                    let mut v32: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                    let mut v33: bool = backend_v31.starts_with(&*v32);
                    if v33 {
                        let v34: i32 = (backend_v31.clone().len() as i32);
                        let backend_v35: i32 = v34.wrapping_sub(1i32);
                        let x_v36: usize = ((1i32) as usize);
                        let backend_v37: i32 = 1i32.wrapping_add(backend_v35);
                        let x_v38: usize = ((backend_v37) as usize);
                        let tail_v39: Rc<str> = Rc::<str>::from(&(backend_v31)[x_v36..x_v38]);
                        let backend_v40: Option<usize> = tail_v39.find(&*v32);
                        let x_v41: Option<usize> = method3(backend_v40);
                        let mut v42: Option<i32> = x_v41.map(|x| v13(x));
                        let close_v44: i32 = v42.unwrap_or(-1i32);
                        let v45: bool = close_v44 < 0i32;
                        if v45 {
                            let v46: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                            v46
                        } else {
                            let x_v47: usize = ((0i32) as usize);
                            let x_v48: usize = ((close_v44) as usize);
                            let mut v49: Rc<str> = Rc::<str>::from(&(tail_v39)[x_v47..x_v48]);
                            v49
                        }
                    } else {
                        let i_v51: i32 = 0i32;
                        let backend_v52: i32 = value_end_from_12(backend_v31.clone(), i_v51);
                        let x_v53: usize = ((0i32) as usize);
                        let x_v54: usize = ((backend_v52) as usize);
                        let backend_v55: Rc<str> = Rc::<str>::from(&(backend_v31)[x_v53..x_v54]);
                        let v56: Rc<str> = Rc::<str>::from((backend_v55).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                        v56
                    }
                };
                let t_v59: Rc<str> = Rc::<str>::from((backend_v58).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                let v60: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
                let v61: bool = t_v59.starts_with(&*v60);
                if v61 {
                    let v62: i32 = (t_v59.clone().len() as i32);
                    let backend_v63: i32 = v62.wrapping_sub(1i32);
                    let x_v64: usize = ((1i32) as usize);
                    let backend_v65: i32 = 1i32.wrapping_add(backend_v63);
                    let x_v66: usize = ((backend_v65) as usize);
                    let body_v67: Rc<str> = Rc::<str>::from(&(t_v59)[x_v64..x_v66]);
                    let i_v68: i32 = 0i32;
                    let acc_v69: i32 = 0i32;
                    let v70: i32 = digits_from_7(body_v67, i_v68, acc_v69);
                    let mut v71: i32 = v70.wrapping_neg();
                    v71
                } else {
                    let i_v72: i32 = 0i32;
                    let acc_v73: i32 = 0i32;
                    digits_from_7(t_v59, i_v72, acc_v73)
                }
            } else {
                let v76: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" name = "); } LIT.with(|lit| lit.clone()) };
                let backend_v77: Option<usize> = backend_v9.find(&*v76);
                let x_v78: Option<usize> = method3(backend_v77);
                let mut v79: Option<i32> = x_v78.map(|x| v13(x));
                let at_v81: i32 = v79.unwrap_or(-1i32);
                let mut v82: bool = at_v81 < 0i32;
                let backend_v117: Rc<str> = if v82 {
                    let v83: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                    v83
                } else {
                    let backend_v84: i32 = at_v81.wrapping_add(8i32);
                    let v85: i32 = (backend_v9.clone().len() as i32);
                    let backend_v86: i32 = v85.wrapping_sub(backend_v84);
                    let x_v87: usize = ((backend_v84) as usize);
                    let backend_v88: i32 = backend_v84.wrapping_add(backend_v86);
                    let x_v89: usize = ((backend_v88) as usize);
                    let backend_v90: Rc<str> = Rc::<str>::from(&(backend_v9)[x_v87..x_v89]);
                    let v91: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                    let mut v92: bool = backend_v90.starts_with(&*v91);
                    if v92 {
                        let mut v93: i32 = (backend_v90.clone().len() as i32);
                        let backend_v94: i32 = v93.wrapping_sub(1i32);
                        let x_v95: usize = ((1i32) as usize);
                        let backend_v96: i32 = 1i32.wrapping_add(backend_v94);
                        let x_v97: usize = ((backend_v96) as usize);
                        let tail_v98: Rc<str> = Rc::<str>::from(&(backend_v90)[x_v95..x_v97]);
                        let backend_v99: Option<usize> = tail_v98.find(&*v91);
                        let x_v100: Option<usize> = method3(backend_v99);
                        let mut v101: Option<i32> = x_v100.map(|x| v13(x));
                        let close_v103: i32 = v101.unwrap_or(-1i32);
                        let mut v104: bool = close_v103 < 0i32;
                        if v104 {
                            let v105: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                            v105
                        } else {
                            let x_v106: usize = ((0i32) as usize);
                            let x_v107: usize = ((close_v103) as usize);
                            let mut v108: Rc<str> = Rc::<str>::from(&(tail_v98)[x_v106..x_v107]);
                            v108
                        }
                    } else {
                        let i_v110: i32 = 0i32;
                        let backend_v111: i32 = value_end_from_12(backend_v90.clone(), i_v110);
                        let x_v112: usize = ((0i32) as usize);
                        let x_v113: usize = ((backend_v111) as usize);
                        let backend_v114: Rc<str> = Rc::<str>::from(&(backend_v90)[x_v112..x_v113]);
                        let mut v115: Rc<str> = Rc::<str>::from((backend_v114).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                        v115
                    }
                };
                let b_v118: Rc<str> = Rc::<str>::from(backend_v117.to_lowercase());
                let backend_v120: Rc<str> = string_concat(&["name=\"", &*b_v118, "\""]);
                let backend_v121: Option<usize> = backend_v1.find(&*backend_v120);
                let x_v122: Option<usize> = method3(backend_v121);
                let mut v123: Option<i32> = x_v122.map(|x| v13(x));
                let at_v125: i32 = v123.unwrap_or(-1i32);
                let v126: bool = at_v125 < 0i32;
                if v126 {
                    -1i32
                } else {
                    let v127: bool = at_v125 < 400i32;
                    let mut from: i32 = if v127 {
                        0i32
                    } else {
                        let v128: i32 = at_v125.wrapping_sub(400i32);
                        v128
                    };
                    let backend_v130: i32 = at_v125.wrapping_sub(from);
                    let x_v131: usize = ((from) as usize);
                    let backend_v132: i32 = from.wrapping_add(backend_v130);
                    let x_v133: usize = ((backend_v132) as usize);
                    let mut head: Rc<str> = Rc::<str>::from(&(backend_v1)[x_v131..x_v133]);
                    let x_v135: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("<item "); } LIT.with(|lit| lit.clone()) };
                    let backend_v136: Option<usize> = head.rfind(&*x_v135);
                    let x_v137: Option<usize> = method3(backend_v136);
                    let mut v138: Rc<dyn Fn((usize)) -> i32> = closure1();
                    let mut v139: Option<i32> = x_v137.map(|x| v138(x));
                    let backend_v141: i32 = v139.unwrap_or(-1i32);
                    let v142: i32 = (head.clone().len() as i32);
                    let backend_v143: i32 = v142.wrapping_sub(backend_v141);
                    let x_v144: usize = ((backend_v141) as usize);
                    let backend_v145: i32 = backend_v141.wrapping_add(backend_v143);
                    let x_v146: usize = ((backend_v145) as usize);
                    let mut tag: Rc<str> = Rc::<str>::from(&(head)[x_v144..x_v146]);
                    let v148: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" fromid=\""); } LIT.with(|lit| lit.clone()) };
                    let backend_v149: Option<usize> = tag.find(&*v148);
                    let x_v150: Option<usize> = method3(backend_v149);
                    let mut v151: Option<i32> = x_v150.map(|x| v13(x));
                    let mut v153: i32 = v151.unwrap_or(-1i32);
                    let mut v154: bool = v153 >= 0i32;
                    if v154 {
                        let backend_v155: Option<usize> = tag.find(&*v148);
                        let x_v156: Option<usize> = method3(backend_v155);
                        let mut v157: Option<i32> = x_v156.map(|x| v13(x));
                        let v159: i32 = v157.unwrap_or(-1i32);
                        let backend_v160: i32 = v159.wrapping_add(9i32);
                        let mut v161: i32 = (tag.clone().len() as i32);
                        let backend_v162: i32 = v161.wrapping_sub(backend_v160);
                        let x_v163: usize = ((backend_v160) as usize);
                        let backend_v164: i32 = backend_v160.wrapping_add(backend_v162);
                        let x_v165: usize = ((backend_v164) as usize);
                        let rest_v166: Rc<str> = Rc::<str>::from(&(tag)[x_v163..x_v165]);
                        let v167: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                        let backend_v168: Option<usize> = rest_v166.find(&*v167);
                        let x_v169: Option<usize> = method3(backend_v168);
                        let mut v170: Option<i32> = x_v169.map(|x| v13(x));
                        let backend_v172: i32 = v170.unwrap_or(-1i32);
                        let x_v173: usize = ((0i32) as usize);
                        let x_v174: usize = ((backend_v172) as usize);
                        let backend_v175: Rc<str> = Rc::<str>::from(&(rest_v166)[x_v173..x_v174]);
                        let t_v176: Rc<str> = Rc::<str>::from((backend_v175).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                        let v177: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
                        let v178: bool = t_v176.starts_with(&*v177);
                        if v178 {
                            let v179: i32 = (t_v176.clone().len() as i32);
                            let backend_v180: i32 = v179.wrapping_sub(1i32);
                            let x_v181: usize = ((1i32) as usize);
                            let backend_v182: i32 = 1i32.wrapping_add(backend_v180);
                            let x_v183: usize = ((backend_v182) as usize);
                            let body_v184: Rc<str> = Rc::<str>::from(&(t_v176)[x_v181..x_v183]);
                            let i_v185: i32 = 0i32;
                            let acc_v186: i32 = 0i32;
                            let mut v187: i32 = digits_from_7(body_v184, i_v185, acc_v186);
                            let v188: i32 = v187.wrapping_neg();
                            v188
                        } else {
                            let i_v189: i32 = 0i32;
                            let acc_v190: i32 = 0i32;
                            digits_from_7(t_v176, i_v189, acc_v190)
                        }
                    } else {
                        let v193: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" id=\""); } LIT.with(|lit| lit.clone()) };
                        let backend_v194: Option<usize> = tag.find(&*v193);
                        let x_v195: Option<usize> = method3(backend_v194);
                        let mut v196: Option<i32> = x_v195.map(|x| v13(x));
                        let v198: i32 = v196.unwrap_or(-1i32);
                        let backend_v199: i32 = v198.wrapping_add(5i32);
                        let v200: i32 = (tag.clone().len() as i32);
                        let backend_v201: i32 = v200.wrapping_sub(backend_v199);
                        let x_v202: usize = ((backend_v199) as usize);
                        let backend_v203: i32 = backend_v199.wrapping_add(backend_v201);
                        let x_v204: usize = ((backend_v203) as usize);
                        let rest_v205: Rc<str> = Rc::<str>::from(&(tag)[x_v202..x_v204]);
                        let v206: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                        let backend_v207: Option<usize> = rest_v205.find(&*v206);
                        let x_v208: Option<usize> = method3(backend_v207);
                        let mut v209: Option<i32> = x_v208.map(|x| v13(x));
                        let backend_v211: i32 = v209.unwrap_or(-1i32);
                        let x_v212: usize = ((0i32) as usize);
                        let x_v213: usize = ((backend_v211) as usize);
                        let backend_v214: Rc<str> = Rc::<str>::from(&(rest_v205)[x_v212..x_v213]);
                        let t_v215: Rc<str> = Rc::<str>::from((backend_v214).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                        let v216: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
                        let v217: bool = t_v215.starts_with(&*v216);
                        if v217 {
                            let v218: i32 = (t_v215.clone().len() as i32);
                            let backend_v219: i32 = v218.wrapping_sub(1i32);
                            let x_v220: usize = ((1i32) as usize);
                            let backend_v221: i32 = 1i32.wrapping_add(backend_v219);
                            let x_v222: usize = ((backend_v221) as usize);
                            let body_v223: Rc<str> = Rc::<str>::from(&(t_v215)[x_v220..x_v222]);
                            let i_v224: i32 = 0i32;
                            let acc_v225: i32 = 0i32;
                            let mut v226: i32 = digits_from_7(body_v223, i_v224, acc_v225);
                            let v227: i32 = v226.wrapping_neg();
                            v227
                        } else {
                            let i_v228: i32 = 0i32;
                            let acc_v229: i32 = 0i32;
                            digits_from_7(t_v215, i_v228, acc_v229)
                        }
                    }
                }
            };
            let v235: bool = id < 0i32;
            let mut e: Rc<str> = if v235 {
                let v236: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                v236
            } else {
                let b_v237: Rc<str> = Rc::<str>::from((id).to_string());
                let a_v239: Rc<str> = string_concat(&["{ item = ", &*b_v237, "; chance = units::amount_of "]);
                let v240: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" chance = "); } LIT.with(|lit| lit.clone()) };
                let backend_v241: Option<usize> = backend_v9.find(&*v240);
                let x_v242: Option<usize> = method3(backend_v241);
                let mut v243: Option<i32> = x_v242.map(|x| v13(x));
                let at_v245: i32 = v243.unwrap_or(-1i32);
                let v246: bool = at_v245 < 0i32;
                let backend_v281: Rc<str> = if v246 {
                    let v247: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                    v247
                } else {
                    let backend_v248: i32 = at_v245.wrapping_add(10i32);
                    let v249: i32 = (backend_v9.clone().len() as i32);
                    let backend_v250: i32 = v249.wrapping_sub(backend_v248);
                    let x_v251: usize = ((backend_v248) as usize);
                    let backend_v252: i32 = backend_v248.wrapping_add(backend_v250);
                    let x_v253: usize = ((backend_v252) as usize);
                    let backend_v254: Rc<str> = Rc::<str>::from(&(backend_v9)[x_v251..x_v253]);
                    let v255: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                    let v256: bool = backend_v254.starts_with(&*v255);
                    if v256 {
                        let v257: i32 = (backend_v254.clone().len() as i32);
                        let backend_v258: i32 = v257.wrapping_sub(1i32);
                        let x_v259: usize = ((1i32) as usize);
                        let backend_v260: i32 = 1i32.wrapping_add(backend_v258);
                        let x_v261: usize = ((backend_v260) as usize);
                        let tail_v262: Rc<str> = Rc::<str>::from(&(backend_v254)[x_v259..x_v261]);
                        let backend_v263: Option<usize> = tail_v262.find(&*v255);
                        let x_v264: Option<usize> = method3(backend_v263);
                        let mut v265: Option<i32> = x_v264.map(|x| v13(x));
                        let close_v267: i32 = v265.unwrap_or(-1i32);
                        let v268: bool = close_v267 < 0i32;
                        if v268 {
                            let v269: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                            v269
                        } else {
                            let x_v270: usize = ((0i32) as usize);
                            let x_v271: usize = ((close_v267) as usize);
                            let v272: Rc<str> = Rc::<str>::from(&(tail_v262)[x_v270..x_v271]);
                            v272
                        }
                    } else {
                        let i_v274: i32 = 0i32;
                        let backend_v275: i32 = value_end_from_12(backend_v254.clone(), i_v274);
                        let x_v276: usize = ((0i32) as usize);
                        let x_v277: usize = ((backend_v275) as usize);
                        let backend_v278: Rc<str> = Rc::<str>::from(&(backend_v254)[x_v276..x_v277]);
                        let v279: Rc<str> = Rc::<str>::from((backend_v278).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                        v279
                    }
                };
                let t_v282: Rc<str> = Rc::<str>::from((backend_v281).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                let v283: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
                let v284: bool = t_v282.starts_with(&*v283);
                let backend_v298: i32 = if v284 {
                    let v285: i32 = (t_v282.clone().len() as i32);
                    let backend_v286: i32 = v285.wrapping_sub(1i32);
                    let x_v287: usize = ((1i32) as usize);
                    let backend_v288: i32 = 1i32.wrapping_add(backend_v286);
                    let x_v289: usize = ((backend_v288) as usize);
                    let body_v290: Rc<str> = Rc::<str>::from(&(t_v282)[x_v287..x_v289]);
                    let i_v291: i32 = 0i32;
                    let acc_v292: i32 = 0i32;
                    let mut v293: i32 = digits_from_7(body_v290, i_v291, acc_v292);
                    let v294: i32 = v293.wrapping_neg();
                    v294
                } else {
                    let i_v295: i32 = 0i32;
                    let acc_v296: i32 = 0i32;
                    digits_from_7(t_v282, i_v295, acc_v296)
                };
                let v299: bool = backend_v298 < 0i32;
                let b_v305: Rc<str> = if v299 {
                    let backend_v300: i32 = backend_v298.wrapping_neg();
                    let b_v301: Rc<str> = Rc::<str>::from((backend_v300).to_string());
                    let v303: Rc<str> = string_concat(&["(0 - ", &*b_v301, ")"]);
                    v303
                } else {
                    let v304: Rc<str> = Rc::<str>::from((backend_v298).to_string());
                    v304
                };
                let a_v307: Rc<str> = string_concat(&[&*a_v239, &*b_v305, "; most = "]);
                let v308: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" maxCount = "); } LIT.with(|lit| lit.clone()) };
                let backend_v309: Option<usize> = backend_v9.find(&*v308);
                let x_v310: Option<usize> = method3(backend_v309);
                let mut v311: Option<i32> = x_v310.map(|x| v13(x));
                let v313: i32 = v311.unwrap_or(-1i32);
                let mut v314: bool = v313 >= 0i32;
                let backend_v372: i32 = if v314 {
                    let backend_v315: Option<usize> = backend_v9.find(&*v308);
                    let x_v316: Option<usize> = method3(backend_v315);
                    let mut v317: Option<i32> = x_v316.map(|x| v13(x));
                    let at_v319: i32 = v317.unwrap_or(-1i32);
                    let mut v320: bool = at_v319 < 0i32;
                    let backend_v355: Rc<str> = if v320 {
                        let v321: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                        v321
                    } else {
                        let backend_v322: i32 = at_v319.wrapping_add(12i32);
                        let v323: i32 = (backend_v9.clone().len() as i32);
                        let backend_v324: i32 = v323.wrapping_sub(backend_v322);
                        let x_v325: usize = ((backend_v322) as usize);
                        let backend_v326: i32 = backend_v322.wrapping_add(backend_v324);
                        let x_v327: usize = ((backend_v326) as usize);
                        let backend_v328: Rc<str> = Rc::<str>::from(&(backend_v9)[x_v325..x_v327]);
                        let v329: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                        let v330: bool = backend_v328.starts_with(&*v329);
                        if v330 {
                            let v331: i32 = (backend_v328.clone().len() as i32);
                            let backend_v332: i32 = v331.wrapping_sub(1i32);
                            let x_v333: usize = ((1i32) as usize);
                            let backend_v334: i32 = 1i32.wrapping_add(backend_v332);
                            let x_v335: usize = ((backend_v334) as usize);
                            let tail_v336: Rc<str> = Rc::<str>::from(&(backend_v328)[x_v333..x_v335]);
                            let backend_v337: Option<usize> = tail_v336.find(&*v329);
                            let x_v338: Option<usize> = method3(backend_v337);
                            let mut v339: Option<i32> = x_v338.map(|x| v13(x));
                            let close_v341: i32 = v339.unwrap_or(-1i32);
                            let mut v342: bool = close_v341 < 0i32;
                            if v342 {
                                let mut v343: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                v343
                            } else {
                                let x_v344: usize = ((0i32) as usize);
                                let x_v345: usize = ((close_v341) as usize);
                                let v346: Rc<str> = Rc::<str>::from(&(tail_v336)[x_v344..x_v345]);
                                v346
                            }
                        } else {
                            let i_v348: i32 = 0i32;
                            let backend_v349: i32 = value_end_from_12(backend_v328.clone(), i_v348);
                            let x_v350: usize = ((0i32) as usize);
                            let x_v351: usize = ((backend_v349) as usize);
                            let backend_v352: Rc<str> = Rc::<str>::from(&(backend_v328)[x_v350..x_v351]);
                            let v353: Rc<str> = Rc::<str>::from((backend_v352).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                            v353
                        }
                    };
                    let t_v356: Rc<str> = Rc::<str>::from((backend_v355).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                    let v357: bool = t_v356.starts_with(&*v283);
                    if v357 {
                        let v358: i32 = (t_v356.clone().len() as i32);
                        let backend_v359: i32 = v358.wrapping_sub(1i32);
                        let x_v360: usize = ((1i32) as usize);
                        let backend_v361: i32 = 1i32.wrapping_add(backend_v359);
                        let x_v362: usize = ((backend_v361) as usize);
                        let body_v363: Rc<str> = Rc::<str>::from(&(t_v356)[x_v360..x_v362]);
                        let i_v364: i32 = 0i32;
                        let acc_v365: i32 = 0i32;
                        let v366: i32 = digits_from_7(body_v363, i_v364, acc_v365);
                        let v367: i32 = v366.wrapping_neg();
                        v367
                    } else {
                        let i_v368: i32 = 0i32;
                        let acc_v369: i32 = 0i32;
                        digits_from_7(t_v356, i_v368, acc_v369)
                    }
                } else {
                    1i32
                };
                let v373: bool = backend_v372 < 0i32;
                let b_v379: Rc<str> = if v373 {
                    let backend_v374: i32 = backend_v372.wrapping_neg();
                    let b_v375: Rc<str> = Rc::<str>::from((backend_v374).to_string());
                    let v377: Rc<str> = string_concat(&["(0 - ", &*b_v375, ")"]);
                    v377
                } else {
                    let v378: Rc<str> = Rc::<str>::from((backend_v372).to_string());
                    v378
                };
                let a_v381: Rc<str> = string_concat(&[&*a_v307, &*b_v379, "; value = "]);
                let mut v382: bool = id == 3031i32;
                let mut coin: Rc<str> = if v382 {
                    let v383: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("coins::GoldCoin"); } LIT.with(|lit| lit.clone()) };
                    v383
                } else {
                    let v384: bool = id == 3035i32;
                    if v384 {
                        let v385: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("coins::PlatinumCoin"); } LIT.with(|lit| lit.clone()) };
                        v385
                    } else {
                        let mut v386: bool = id == 3043i32;
                        if v386 {
                            let v387: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("coins::CrystalCoin"); } LIT.with(|lit| lit.clone()) };
                            v387
                        } else {
                            let v388: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                            v388
                        }
                    }
                };
                let v392: bool = &*coin != "";
                let b_v408: Rc<str> = if v392 {
                    let v393: Rc<str> = string_concat(&["Coin ", &*coin]);
                    v393
                } else {
                    let i_v394: i32 = 0i32;
                    let mut best: i32 = 0i32;
                    let mut sell: i32 = best_sell_from_21(shops, id, i_v394, best);
                    let v397: bool = sell > 0i32;
                    if v397 {
                        let v398: bool = sell < 0i32;
                        let b_v404: Rc<str> = if v398 {
                            let backend_v399: i32 = sell.wrapping_neg();
                            let b_v400: Rc<str> = Rc::<str>::from((backend_v399).to_string());
                            let v402: Rc<str> = string_concat(&["(0 - ", &*b_v400, ")"]);
                            v402
                        } else {
                            let v403: Rc<str> = Rc::<str>::from((sell).to_string());
                            v403
                        };
                        let v405: Rc<str> = string_concat(&["ShopSell ", &*b_v404]);
                        v405
                    } else {
                        let v406: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("NoBuyer"); } LIT.with(|lit| lit.clone()) };
                        v406
                    }
                };
                let v410: Rc<str> = string_concat(&[&*a_v381, &*b_v408, " }"]);
                v410
            };
            let j_v412: i32 = j_v5.wrapping_add(1i32);
            let v413: bool = &*e == "";
            let acc_v424: Rc<str> = if v413 {
                a_v7
            } else {
                let b_v415: Rc<str> = Rc::<str>::from((j_v5).to_string());
                let b_v417: Rc<str> = string_concat(&[&*f, "_loot_", &*b_v415, " ()"]);
                let v418: bool = &*b_v417 == "";
                if v418 {
                    a_v7
                } else {
                    let v419: bool = &*a_v7 == "";
                    if v419 {
                        b_v417
                    } else {
                        let v421: Rc<str> = string_concat(&[&*a_v7, "; ", &*b_v417]);
                        v421
                    }
                }
            };
            (j_v5, a_v7) = (j_v412, acc_v424);
            continue;
        }
    }
}
fn sums_from_23(mut lines: &Rc<RefCell<Vec<Rc<str>>>>, mut src_v1: Rc<str>, mut src_v2: &Rc<RefCell<Vec<Rc<str>>>>, mut v3: i32, mut v4: i64, mut v5: i64, mut v6: i64) -> (i64, i64, i64) {
    loop {
        let mut v7: i32 = (lines.borrow().len() as i32);
        let v8: bool = v3 < v7;
        let mut v17: bool = if v8 {
            let backend_v9: Rc<str> = lines.borrow()[v3 as usize].clone();
            let mut v10: Rc<str> = Rc::<str>::from((backend_v9).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            let mut v11: bool = &*v10 == "}";
            let mut v15: bool = if v11 {
                let v12: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\t"); } LIT.with(|lit| lit.clone()) };
                let mut v13: bool = backend_v9.starts_with(&*v12);
                let mut v14: bool = v13 == false;
                v14
            } else {
                false
            };
            let mut v16: bool = v15 == false;
            v16
        } else {
            false
        };
        let v18: bool = v17 == false;
        if v18 {
            return (v4, v5, v6);
        } else {
            let i_v19: i32 = v3.wrapping_add(1i32);
            let backend_v20: Rc<str> = lines.borrow()[v3 as usize].clone();
            let backend_v21: Rc<str> = Rc::<str>::from((backend_v20).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            let mut v22: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("{"); } LIT.with(|lit| lit.clone()) };
            let v23: bool = backend_v21.starts_with(&*v22);
            let (mut acc_v398, mut acc_v399, mut acc_v400): (i64, i64, i64) = if v23 {
                let backend_v24: Rc<str> = lines.borrow()[v3 as usize].clone();
                let mut v25: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" id = "); } LIT.with(|lit| lit.clone()) };
                let backend_v26: Option<usize> = backend_v24.find(&*v25);
                let x_v27: Option<usize> = method3(backend_v26);
                let mut v28: Rc<dyn Fn((usize)) -> i32> = closure0();
                let mut v29: Option<i32> = x_v27.map(|x| v28(x));
                let v31: i32 = v29.unwrap_or(-1i32);
                let mut v32: bool = v31 >= 0i32;
                let mut id: i32 = if v32 {
                    let backend_v33: Option<usize> = backend_v24.find(&*v25);
                    let x_v34: Option<usize> = method3(backend_v33);
                    let mut v35: Option<i32> = x_v34.map(|x| v28(x));
                    let at_v37: i32 = v35.unwrap_or(-1i32);
                    let v38: bool = at_v37 < 0i32;
                    let backend_v73: Rc<str> = if v38 {
                        let mut v39: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                        v39
                    } else {
                        let backend_v40: i32 = at_v37.wrapping_add(6i32);
                        let v41: i32 = (backend_v24.clone().len() as i32);
                        let backend_v42: i32 = v41.wrapping_sub(backend_v40);
                        let x_v43: usize = ((backend_v40) as usize);
                        let backend_v44: i32 = backend_v40.wrapping_add(backend_v42);
                        let x_v45: usize = ((backend_v44) as usize);
                        let backend_v46: Rc<str> = Rc::<str>::from(&(backend_v24)[x_v43..x_v45]);
                        let v47: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                        let mut v48: bool = backend_v46.starts_with(&*v47);
                        if v48 {
                            let mut v49: i32 = (backend_v46.clone().len() as i32);
                            let backend_v50: i32 = v49.wrapping_sub(1i32);
                            let x_v51: usize = ((1i32) as usize);
                            let backend_v52: i32 = 1i32.wrapping_add(backend_v50);
                            let x_v53: usize = ((backend_v52) as usize);
                            let tail_v54: Rc<str> = Rc::<str>::from(&(backend_v46)[x_v51..x_v53]);
                            let backend_v55: Option<usize> = tail_v54.find(&*v47);
                            let x_v56: Option<usize> = method3(backend_v55);
                            let mut v57: Option<i32> = x_v56.map(|x| v28(x));
                            let close_v59: i32 = v57.unwrap_or(-1i32);
                            let v60: bool = close_v59 < 0i32;
                            if v60 {
                                let v61: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                v61
                            } else {
                                let x_v62: usize = ((0i32) as usize);
                                let x_v63: usize = ((close_v59) as usize);
                                let v64: Rc<str> = Rc::<str>::from(&(tail_v54)[x_v62..x_v63]);
                                v64
                            }
                        } else {
                            let i_v66: i32 = 0i32;
                            let backend_v67: i32 = value_end_from_12(backend_v46.clone(), i_v66);
                            let x_v68: usize = ((0i32) as usize);
                            let x_v69: usize = ((backend_v67) as usize);
                            let backend_v70: Rc<str> = Rc::<str>::from(&(backend_v46)[x_v68..x_v69]);
                            let mut v71: Rc<str> = Rc::<str>::from((backend_v70).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                            v71
                        }
                    };
                    let t_v74: Rc<str> = Rc::<str>::from((backend_v73).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                    let v75: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
                    let v76: bool = t_v74.starts_with(&*v75);
                    if v76 {
                        let v77: i32 = (t_v74.clone().len() as i32);
                        let backend_v78: i32 = v77.wrapping_sub(1i32);
                        let x_v79: usize = ((1i32) as usize);
                        let backend_v80: i32 = 1i32.wrapping_add(backend_v78);
                        let x_v81: usize = ((backend_v80) as usize);
                        let body_v82: Rc<str> = Rc::<str>::from(&(t_v74)[x_v79..x_v81]);
                        let i_v83: i32 = 0i32;
                        let acc_v84: i32 = 0i32;
                        let v85: i32 = digits_from_7(body_v82, i_v83, acc_v84);
                        let mut v86: i32 = v85.wrapping_neg();
                        v86
                    } else {
                        let i_v87: i32 = 0i32;
                        let acc_v88: i32 = 0i32;
                        digits_from_7(t_v74, i_v87, acc_v88)
                    }
                } else {
                    let v91: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" name = "); } LIT.with(|lit| lit.clone()) };
                    let backend_v92: Option<usize> = backend_v24.find(&*v91);
                    let x_v93: Option<usize> = method3(backend_v92);
                    let mut v94: Option<i32> = x_v93.map(|x| v28(x));
                    let at_v96: i32 = v94.unwrap_or(-1i32);
                    let mut v97: bool = at_v96 < 0i32;
                    let backend_v132: Rc<str> = if v97 {
                        let v98: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                        v98
                    } else {
                        let backend_v99: i32 = at_v96.wrapping_add(8i32);
                        let v100: i32 = (backend_v24.clone().len() as i32);
                        let backend_v101: i32 = v100.wrapping_sub(backend_v99);
                        let x_v102: usize = ((backend_v99) as usize);
                        let backend_v103: i32 = backend_v99.wrapping_add(backend_v101);
                        let x_v104: usize = ((backend_v103) as usize);
                        let backend_v105: Rc<str> = Rc::<str>::from(&(backend_v24)[x_v102..x_v104]);
                        let v106: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                        let v107: bool = backend_v105.starts_with(&*v106);
                        if v107 {
                            let mut v108: i32 = (backend_v105.clone().len() as i32);
                            let backend_v109: i32 = v108.wrapping_sub(1i32);
                            let x_v110: usize = ((1i32) as usize);
                            let backend_v111: i32 = 1i32.wrapping_add(backend_v109);
                            let x_v112: usize = ((backend_v111) as usize);
                            let tail_v113: Rc<str> = Rc::<str>::from(&(backend_v105)[x_v110..x_v112]);
                            let backend_v114: Option<usize> = tail_v113.find(&*v106);
                            let x_v115: Option<usize> = method3(backend_v114);
                            let mut v116: Option<i32> = x_v115.map(|x| v28(x));
                            let close_v118: i32 = v116.unwrap_or(-1i32);
                            let mut v119: bool = close_v118 < 0i32;
                            if v119 {
                                let v120: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                v120
                            } else {
                                let x_v121: usize = ((0i32) as usize);
                                let x_v122: usize = ((close_v118) as usize);
                                let mut v123: Rc<str> = Rc::<str>::from(&(tail_v113)[x_v121..x_v122]);
                                v123
                            }
                        } else {
                            let i_v125: i32 = 0i32;
                            let backend_v126: i32 = value_end_from_12(backend_v105.clone(), i_v125);
                            let x_v127: usize = ((0i32) as usize);
                            let x_v128: usize = ((backend_v126) as usize);
                            let backend_v129: Rc<str> = Rc::<str>::from(&(backend_v105)[x_v127..x_v128]);
                            let v130: Rc<str> = Rc::<str>::from((backend_v129).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                            v130
                        }
                    };
                    let mut b: Rc<str> = Rc::<str>::from(backend_v132.to_lowercase());
                    let backend_v135: Rc<str> = string_concat(&["name=\"", &*b, "\""]);
                    let backend_v136: Option<usize> = src_v1.find(&*backend_v135);
                    let x_v137: Option<usize> = method3(backend_v136);
                    let mut v138: Option<i32> = x_v137.map(|x| v28(x));
                    let at_v140: i32 = v138.unwrap_or(-1i32);
                    let v141: bool = at_v140 < 0i32;
                    if v141 {
                        -1i32
                    } else {
                        let v142: bool = at_v140 < 400i32;
                        let mut from: i32 = if v142 {
                            0i32
                        } else {
                            let v143: i32 = at_v140.wrapping_sub(400i32);
                            v143
                        };
                        let backend_v145: i32 = at_v140.wrapping_sub(from);
                        let x_v146: usize = ((from) as usize);
                        let backend_v147: i32 = from.wrapping_add(backend_v145);
                        let x_v148: usize = ((backend_v147) as usize);
                        let mut head: Rc<str> = Rc::<str>::from(&(src_v1)[x_v146..x_v148]);
                        let x_v150: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("<item "); } LIT.with(|lit| lit.clone()) };
                        let backend_v151: Option<usize> = head.rfind(&*x_v150);
                        let x_v152: Option<usize> = method3(backend_v151);
                        let mut v153: Rc<dyn Fn((usize)) -> i32> = closure1();
                        let mut v154: Option<i32> = x_v152.map(|x| v153(x));
                        let backend_v156: i32 = v154.unwrap_or(-1i32);
                        let mut v157: i32 = (head.clone().len() as i32);
                        let backend_v158: i32 = v157.wrapping_sub(backend_v156);
                        let x_v159: usize = ((backend_v156) as usize);
                        let backend_v160: i32 = backend_v156.wrapping_add(backend_v158);
                        let x_v161: usize = ((backend_v160) as usize);
                        let mut tag: Rc<str> = Rc::<str>::from(&(head)[x_v159..x_v161]);
                        let v163: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" fromid=\""); } LIT.with(|lit| lit.clone()) };
                        let backend_v164: Option<usize> = tag.find(&*v163);
                        let x_v165: Option<usize> = method3(backend_v164);
                        let mut v166: Option<i32> = x_v165.map(|x| v28(x));
                        let mut v168: i32 = v166.unwrap_or(-1i32);
                        let v169: bool = v168 >= 0i32;
                        if v169 {
                            let backend_v170: Option<usize> = tag.find(&*v163);
                            let x_v171: Option<usize> = method3(backend_v170);
                            let mut v172: Option<i32> = x_v171.map(|x| v28(x));
                            let v174: i32 = v172.unwrap_or(-1i32);
                            let backend_v175: i32 = v174.wrapping_add(9i32);
                            let v176: i32 = (tag.clone().len() as i32);
                            let backend_v177: i32 = v176.wrapping_sub(backend_v175);
                            let x_v178: usize = ((backend_v175) as usize);
                            let backend_v179: i32 = backend_v175.wrapping_add(backend_v177);
                            let x_v180: usize = ((backend_v179) as usize);
                            let rest_v181: Rc<str> = Rc::<str>::from(&(tag)[x_v178..x_v180]);
                            let v182: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                            let backend_v183: Option<usize> = rest_v181.find(&*v182);
                            let x_v184: Option<usize> = method3(backend_v183);
                            let mut v185: Option<i32> = x_v184.map(|x| v28(x));
                            let backend_v187: i32 = v185.unwrap_or(-1i32);
                            let x_v188: usize = ((0i32) as usize);
                            let x_v189: usize = ((backend_v187) as usize);
                            let backend_v190: Rc<str> = Rc::<str>::from(&(rest_v181)[x_v188..x_v189]);
                            let t_v191: Rc<str> = Rc::<str>::from((backend_v190).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                            let v192: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
                            let v193: bool = t_v191.starts_with(&*v192);
                            if v193 {
                                let v194: i32 = (t_v191.clone().len() as i32);
                                let backend_v195: i32 = v194.wrapping_sub(1i32);
                                let x_v196: usize = ((1i32) as usize);
                                let backend_v197: i32 = 1i32.wrapping_add(backend_v195);
                                let x_v198: usize = ((backend_v197) as usize);
                                let body_v199: Rc<str> = Rc::<str>::from(&(t_v191)[x_v196..x_v198]);
                                let i_v200: i32 = 0i32;
                                let acc_v201: i32 = 0i32;
                                let v202: i32 = digits_from_7(body_v199, i_v200, acc_v201);
                                let v203: i32 = v202.wrapping_neg();
                                v203
                            } else {
                                let i_v204: i32 = 0i32;
                                let acc_v205: i32 = 0i32;
                                digits_from_7(t_v191, i_v204, acc_v205)
                            }
                        } else {
                            let mut v208: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" id=\""); } LIT.with(|lit| lit.clone()) };
                            let backend_v209: Option<usize> = tag.find(&*v208);
                            let x_v210: Option<usize> = method3(backend_v209);
                            let mut v211: Option<i32> = x_v210.map(|x| v28(x));
                            let v213: i32 = v211.unwrap_or(-1i32);
                            let backend_v214: i32 = v213.wrapping_add(5i32);
                            let v215: i32 = (tag.clone().len() as i32);
                            let backend_v216: i32 = v215.wrapping_sub(backend_v214);
                            let x_v217: usize = ((backend_v214) as usize);
                            let backend_v218: i32 = backend_v214.wrapping_add(backend_v216);
                            let x_v219: usize = ((backend_v218) as usize);
                            let rest_v220: Rc<str> = Rc::<str>::from(&(tag)[x_v217..x_v219]);
                            let v221: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                            let backend_v222: Option<usize> = rest_v220.find(&*v221);
                            let x_v223: Option<usize> = method3(backend_v222);
                            let mut v224: Option<i32> = x_v223.map(|x| v28(x));
                            let backend_v226: i32 = v224.unwrap_or(-1i32);
                            let x_v227: usize = ((0i32) as usize);
                            let x_v228: usize = ((backend_v226) as usize);
                            let backend_v229: Rc<str> = Rc::<str>::from(&(rest_v220)[x_v227..x_v228]);
                            let t_v230: Rc<str> = Rc::<str>::from((backend_v229).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                            let v231: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
                            let v232: bool = t_v230.starts_with(&*v231);
                            if v232 {
                                let v233: i32 = (t_v230.clone().len() as i32);
                                let backend_v234: i32 = v233.wrapping_sub(1i32);
                                let x_v235: usize = ((1i32) as usize);
                                let backend_v236: i32 = 1i32.wrapping_add(backend_v234);
                                let x_v237: usize = ((backend_v236) as usize);
                                let body_v238: Rc<str> = Rc::<str>::from(&(t_v230)[x_v235..x_v237]);
                                let i_v239: i32 = 0i32;
                                let acc_v240: i32 = 0i32;
                                let v241: i32 = digits_from_7(body_v238, i_v239, acc_v240);
                                let v242: i32 = v241.wrapping_neg();
                                v242
                            } else {
                                let i_v243: i32 = 0i32;
                                let acc_v244: i32 = 0i32;
                                digits_from_7(t_v230, i_v243, acc_v244)
                            }
                        }
                    }
                };
                let v250: bool = id < 0i32;
                let (mut v395, mut v396, mut v397): (i64, i64, i64) = if v250 {
                    (v4, v5, v6)
                } else {
                    let v251: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" chance = "); } LIT.with(|lit| lit.clone()) };
                    let backend_v252: Option<usize> = backend_v24.find(&*v251);
                    let x_v253: Option<usize> = method3(backend_v252);
                    let mut v254: Option<i32> = x_v253.map(|x| v28(x));
                    let at_v256: i32 = v254.unwrap_or(-1i32);
                    let v257: bool = at_v256 < 0i32;
                    let backend_v292: Rc<str> = if v257 {
                        let v258: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                        v258
                    } else {
                        let backend_v259: i32 = at_v256.wrapping_add(10i32);
                        let v260: i32 = (backend_v24.clone().len() as i32);
                        let backend_v261: i32 = v260.wrapping_sub(backend_v259);
                        let x_v262: usize = ((backend_v259) as usize);
                        let backend_v263: i32 = backend_v259.wrapping_add(backend_v261);
                        let x_v264: usize = ((backend_v263) as usize);
                        let backend_v265: Rc<str> = Rc::<str>::from(&(backend_v24)[x_v262..x_v264]);
                        let v266: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                        let v267: bool = backend_v265.starts_with(&*v266);
                        if v267 {
                            let v268: i32 = (backend_v265.clone().len() as i32);
                            let backend_v269: i32 = v268.wrapping_sub(1i32);
                            let x_v270: usize = ((1i32) as usize);
                            let backend_v271: i32 = 1i32.wrapping_add(backend_v269);
                            let x_v272: usize = ((backend_v271) as usize);
                            let tail_v273: Rc<str> = Rc::<str>::from(&(backend_v265)[x_v270..x_v272]);
                            let backend_v274: Option<usize> = tail_v273.find(&*v266);
                            let x_v275: Option<usize> = method3(backend_v274);
                            let mut v276: Option<i32> = x_v275.map(|x| v28(x));
                            let close_v278: i32 = v276.unwrap_or(-1i32);
                            let v279: bool = close_v278 < 0i32;
                            if v279 {
                                let v280: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                v280
                            } else {
                                let x_v281: usize = ((0i32) as usize);
                                let x_v282: usize = ((close_v278) as usize);
                                let v283: Rc<str> = Rc::<str>::from(&(tail_v273)[x_v281..x_v282]);
                                v283
                            }
                        } else {
                            let i_v285: i32 = 0i32;
                            let backend_v286: i32 = value_end_from_12(backend_v265.clone(), i_v285);
                            let x_v287: usize = ((0i32) as usize);
                            let x_v288: usize = ((backend_v286) as usize);
                            let backend_v289: Rc<str> = Rc::<str>::from(&(backend_v265)[x_v287..x_v288]);
                            let v290: Rc<str> = Rc::<str>::from((backend_v289).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                            v290
                        }
                    };
                    let t_v293: Rc<str> = Rc::<str>::from((backend_v292).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                    let v294: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
                    let v295: bool = t_v293.starts_with(&*v294);
                    let v309: i32 = if v295 {
                        let v296: i32 = (t_v293.clone().len() as i32);
                        let backend_v297: i32 = v296.wrapping_sub(1i32);
                        let x_v298: usize = ((1i32) as usize);
                        let backend_v299: i32 = 1i32.wrapping_add(backend_v297);
                        let x_v300: usize = ((backend_v299) as usize);
                        let body_v301: Rc<str> = Rc::<str>::from(&(t_v293)[x_v298..x_v300]);
                        let i_v302: i32 = 0i32;
                        let acc_v303: i32 = 0i32;
                        let v304: i32 = digits_from_7(body_v301, i_v302, acc_v303);
                        let v305: i32 = v304.wrapping_neg();
                        v305
                    } else {
                        let i_v306: i32 = 0i32;
                        let acc_v307: i32 = 0i32;
                        digits_from_7(t_v293, i_v306, acc_v307)
                    };
                    let v310: i64 = (v309 as i64);
                    let mut v311: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" maxCount = "); } LIT.with(|lit| lit.clone()) };
                    let backend_v312: Option<usize> = backend_v24.find(&*v311);
                    let x_v313: Option<usize> = method3(backend_v312);
                    let mut v314: Option<i32> = x_v313.map(|x| v28(x));
                    let v316: i32 = v314.unwrap_or(-1i32);
                    let mut v317: bool = v316 >= 0i32;
                    let v375: i32 = if v317 {
                        let backend_v318: Option<usize> = backend_v24.find(&*v311);
                        let x_v319: Option<usize> = method3(backend_v318);
                        let mut v320: Option<i32> = x_v319.map(|x| v28(x));
                        let at_v322: i32 = v320.unwrap_or(-1i32);
                        let v323: bool = at_v322 < 0i32;
                        let backend_v358: Rc<str> = if v323 {
                            let v324: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                            v324
                        } else {
                            let backend_v325: i32 = at_v322.wrapping_add(12i32);
                            let v326: i32 = (backend_v24.clone().len() as i32);
                            let backend_v327: i32 = v326.wrapping_sub(backend_v325);
                            let x_v328: usize = ((backend_v325) as usize);
                            let backend_v329: i32 = backend_v325.wrapping_add(backend_v327);
                            let x_v330: usize = ((backend_v329) as usize);
                            let backend_v331: Rc<str> = Rc::<str>::from(&(backend_v24)[x_v328..x_v330]);
                            let v332: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                            let v333: bool = backend_v331.starts_with(&*v332);
                            if v333 {
                                let v334: i32 = (backend_v331.clone().len() as i32);
                                let backend_v335: i32 = v334.wrapping_sub(1i32);
                                let x_v336: usize = ((1i32) as usize);
                                let backend_v337: i32 = 1i32.wrapping_add(backend_v335);
                                let x_v338: usize = ((backend_v337) as usize);
                                let tail_v339: Rc<str> = Rc::<str>::from(&(backend_v331)[x_v336..x_v338]);
                                let backend_v340: Option<usize> = tail_v339.find(&*v332);
                                let x_v341: Option<usize> = method3(backend_v340);
                                let mut v342: Option<i32> = x_v341.map(|x| v28(x));
                                let close_v344: i32 = v342.unwrap_or(-1i32);
                                let v345: bool = close_v344 < 0i32;
                                if v345 {
                                    let v346: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                    v346
                                } else {
                                    let x_v347: usize = ((0i32) as usize);
                                    let x_v348: usize = ((close_v344) as usize);
                                    let v349: Rc<str> = Rc::<str>::from(&(tail_v339)[x_v347..x_v348]);
                                    v349
                                }
                            } else {
                                let i_v351: i32 = 0i32;
                                let backend_v352: i32 = value_end_from_12(backend_v331.clone(), i_v351);
                                let x_v353: usize = ((0i32) as usize);
                                let x_v354: usize = ((backend_v352) as usize);
                                let backend_v355: Rc<str> = Rc::<str>::from(&(backend_v331)[x_v353..x_v354]);
                                let v356: Rc<str> = Rc::<str>::from((backend_v355).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                v356
                            }
                        };
                        let t_v359: Rc<str> = Rc::<str>::from((backend_v358).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                        let v360: bool = t_v359.starts_with(&*v294);
                        if v360 {
                            let mut v361: i32 = (t_v359.clone().len() as i32);
                            let backend_v362: i32 = v361.wrapping_sub(1i32);
                            let x_v363: usize = ((1i32) as usize);
                            let backend_v364: i32 = 1i32.wrapping_add(backend_v362);
                            let x_v365: usize = ((backend_v364) as usize);
                            let body_v366: Rc<str> = Rc::<str>::from(&(t_v359)[x_v363..x_v365]);
                            let i_v367: i32 = 0i32;
                            let acc_v368: i32 = 0i32;
                            let v369: i32 = digits_from_7(body_v366, i_v367, acc_v368);
                            let v370: i32 = v369.wrapping_neg();
                            v370
                        } else {
                            let i_v371: i32 = 0i32;
                            let acc_v372: i32 = 0i32;
                            digits_from_7(t_v359, i_v371, acc_v372)
                        }
                    } else {
                        1i32
                    };
                    let v376: i32 = v375.wrapping_add(1i32);
                    let v377: i64 = (v376 as i64);
                    let mut scaled: i64 = v310.wrapping_mul(v377);
                    let v379: bool = id == 3031i32;
                    let mut gold: i32 = if v379 {
                        1i32
                    } else {
                        let v380: bool = id == 3035i32;
                        if v380 {
                            100i32
                        } else {
                            let v381: bool = id == 3043i32;
                            if v381 {
                                10000i32
                            } else {
                                let i_v382: i32 = 0i32;
                                let mut best: i32 = 0i32;
                                best_sell_from_21(src_v2, id, i_v382, best)
                            }
                        }
                    };
                    let v388: i64 = (gold as i64);
                    let v389: i64 = scaled.wrapping_mul(v388);
                    let v390: i64 = v4.wrapping_add(v389);
                    let v391: bool = gold == 0i32;
                    let v392: i64 = if v391 {
                        scaled
                    } else {
                        0i64
                    };
                    let v393: i64 = v5.wrapping_add(v392);
                    let v394: i64 = v6.wrapping_add(scaled);
                    (v390, v393, v394)
                };
                (v395, v396, v397)
            } else {
                (v4, v5, v6)
            };
            (v3, v4, v5, v6) = (i_v19, acc_v398, acc_v399, acc_v400);
            continue;
        }
    }
}
fn words_from_24(mut backend_v0: Rc<str>, mut a_v1: Rc<str>) -> Rc<str> {
    loop {
        let mut search: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" "); } LIT.with(|lit| lit.clone()) };
        let backend_v3: Option<usize> = backend_v0.find(&*search);
        let x_v4: Option<usize> = method3(backend_v3);
        let mut v5: Rc<dyn Fn((usize)) -> i32> = closure0();
        let mut v6: Option<i32> = x_v4.map(|x| v5(x));
        let at_v8: i32 = v6.unwrap_or(-1i32);
        let mut v9: bool = at_v8 < 0i32;
        if v9 {
            let mut v10: i32 = (backend_v0.clone().len() as i32);
            let mut v11: bool = v10 == 0i32;
            let b_v23: Rc<str> = if v11 {
                let v12: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                v12
            } else {
                let x_v13: usize = ((0i32) as usize);
                let x_v14: usize = ((1i32) as usize);
                let backend_v15: Rc<str> = Rc::<str>::from(&(backend_v0)[x_v13..x_v14]);
                let a_v16: Rc<str> = Rc::<str>::from(backend_v15.to_uppercase());
                let backend_v17: i32 = v10.wrapping_sub(1i32);
                let x_v18: usize = ((1i32) as usize);
                let backend_v19: i32 = 1i32.wrapping_add(backend_v17);
                let x_v20: usize = ((backend_v19) as usize);
                let b_v21: Rc<str> = Rc::<str>::from(&(backend_v0)[x_v18..x_v20]);
                let mut v22: Rc<str> = string_concat(&[&*a_v16, &*b_v21]);
                v22
            };
            let v24: Rc<str> = string_concat(&[&*a_v1, &*b_v23]);
            return v24;
        } else {
            let backend_v25: i32 = at_v8.wrapping_add(1i32);
            let mut v26: i32 = (backend_v0.clone().len() as i32);
            let backend_v27: i32 = v26.wrapping_sub(backend_v25);
            let x_v28: usize = ((backend_v25) as usize);
            let backend_v29: i32 = backend_v25.wrapping_add(backend_v27);
            let x_v30: usize = ((backend_v29) as usize);
            let mut rest: Rc<str> = Rc::<str>::from(&(backend_v0)[x_v28..x_v30]);
            let x_v32: usize = ((0i32) as usize);
            let x_v33: usize = ((at_v8) as usize);
            let backend_v34: Rc<str> = Rc::<str>::from(&(backend_v0)[x_v32..x_v33]);
            let mut v35: i32 = (backend_v34.clone().len() as i32);
            let v36: bool = v35 == 0i32;
            let b_v48: Rc<str> = if v36 {
                let mut v37: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                v37
            } else {
                let x_v38: usize = ((0i32) as usize);
                let x_v39: usize = ((1i32) as usize);
                let backend_v40: Rc<str> = Rc::<str>::from(&(backend_v34)[x_v38..x_v39]);
                let a_v41: Rc<str> = Rc::<str>::from(backend_v40.to_uppercase());
                let backend_v42: i32 = v35.wrapping_sub(1i32);
                let x_v43: usize = ((1i32) as usize);
                let backend_v44: i32 = 1i32.wrapping_add(backend_v42);
                let x_v45: usize = ((backend_v44) as usize);
                let b_v46: Rc<str> = Rc::<str>::from(&(backend_v34)[x_v43..x_v45]);
                let v47: Rc<str> = string_concat(&[&*a_v41, &*b_v46]);
                v47
            };
            let acc_v49: Rc<str> = string_concat(&[&*a_v1, &*b_v48]);
            (backend_v0, a_v1) = (rest, acc_v49);
            continue;
        }
    }
}
fn odd_from_25(mut lines: &Rc<RefCell<Vec<Rc<str>>>>, mut k: US0, mut v2: i32, mut v3: i32) -> i32 {
    loop {
        let mut v4: i32 = (lines.borrow().len() as i32);
        let mut v5: bool = v2 < v4;
        let mut v14: bool = if v5 {
            let backend_v6: Rc<str> = lines.borrow()[v2 as usize].clone();
            let mut v7: Rc<str> = Rc::<str>::from((backend_v6).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            let v8: bool = &*v7 == "}";
            let v12: bool = if v8 {
                let mut v9: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\t"); } LIT.with(|lit| lit.clone()) };
                let mut v10: bool = backend_v6.starts_with(&*v9);
                let mut v11: bool = v10 == false;
                v11
            } else {
                false
            };
            let mut v13: bool = v12 == false;
            v13
        } else {
            false
        };
        let mut v15: bool = v14 == false;
        if v15 {
            return v3;
        } else {
            let i_v16: i32 = v2.wrapping_add(1i32);
            let backend_v17: Rc<str> = lines.borrow()[v2 as usize].clone();
            let backend_v18: Rc<str> = Rc::<str>::from((backend_v17).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            let v19: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("{"); } LIT.with(|lit| lit.clone()) };
            let mut v20: bool = backend_v18.starts_with(&*v19);
            let v3105: i32 = if v20 {
                let backend_v21: Rc<str> = lines.borrow()[v2 as usize].clone();
                let backend_v3095: Rc<str> = match &k {
                    US0::US0_Attack => {
                        let mut v22: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" interval = "); } LIT.with(|lit| lit.clone()) };
                        let backend_v23: Option<usize> = backend_v21.find(&*v22);
                        let x_v24: Option<usize> = method3(backend_v23);
                        let mut v25: Rc<dyn Fn((usize)) -> i32> = closure0();
                        let mut v26: Option<i32> = x_v24.map(|x| v25(x));
                        let at_v28: i32 = v26.unwrap_or(-1i32);
                        let mut v29: bool = at_v28 < 0i32;
                        let backend_v64: Rc<str> = if v29 {
                            let mut v30: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                            v30
                        } else {
                            let backend_v31: i32 = at_v28.wrapping_add(12i32);
                            let mut v32: i32 = (backend_v21.clone().len() as i32);
                            let backend_v33: i32 = v32.wrapping_sub(backend_v31);
                            let x_v34: usize = ((backend_v31) as usize);
                            let backend_v35: i32 = backend_v31.wrapping_add(backend_v33);
                            let x_v36: usize = ((backend_v35) as usize);
                            let backend_v37: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v34..x_v36]);
                            let v38: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                            let mut v39: bool = backend_v37.starts_with(&*v38);
                            if v39 {
                                let v40: i32 = (backend_v37.clone().len() as i32);
                                let backend_v41: i32 = v40.wrapping_sub(1i32);
                                let x_v42: usize = ((1i32) as usize);
                                let backend_v43: i32 = 1i32.wrapping_add(backend_v41);
                                let x_v44: usize = ((backend_v43) as usize);
                                let tail_v45: Rc<str> = Rc::<str>::from(&(backend_v37)[x_v42..x_v44]);
                                let backend_v46: Option<usize> = tail_v45.find(&*v38);
                                let x_v47: Option<usize> = method3(backend_v46);
                                let mut v48: Option<i32> = x_v47.map(|x| v25(x));
                                let close_v50: i32 = v48.unwrap_or(-1i32);
                                let v51: bool = close_v50 < 0i32;
                                if v51 {
                                    let mut v52: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                    v52
                                } else {
                                    let x_v53: usize = ((0i32) as usize);
                                    let x_v54: usize = ((close_v50) as usize);
                                    let mut v55: Rc<str> = Rc::<str>::from(&(tail_v45)[x_v53..x_v54]);
                                    v55
                                }
                            } else {
                                let i_v57: i32 = 0i32;
                                let backend_v58: i32 = value_end_from_12(backend_v37.clone(), i_v57);
                                let x_v59: usize = ((0i32) as usize);
                                let x_v60: usize = ((backend_v58) as usize);
                                let backend_v61: Rc<str> = Rc::<str>::from(&(backend_v37)[x_v59..x_v60]);
                                let v62: Rc<str> = Rc::<str>::from((backend_v61).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                v62
                            }
                        };
                        let t_v65: Rc<str> = Rc::<str>::from((backend_v64).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                        let v66: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
                        let v67: bool = t_v65.starts_with(&*v66);
                        let backend_v81: i32 = if v67 {
                            let v68: i32 = (t_v65.clone().len() as i32);
                            let backend_v69: i32 = v68.wrapping_sub(1i32);
                            let x_v70: usize = ((1i32) as usize);
                            let backend_v71: i32 = 1i32.wrapping_add(backend_v69);
                            let x_v72: usize = ((backend_v71) as usize);
                            let body_v73: Rc<str> = Rc::<str>::from(&(t_v65)[x_v70..x_v72]);
                            let i_v74: i32 = 0i32;
                            let acc_v75: i32 = 0i32;
                            let v76: i32 = digits_from_7(body_v73, i_v74, acc_v75);
                            let v77: i32 = v76.wrapping_neg();
                            v77
                        } else {
                            let i_v78: i32 = 0i32;
                            let acc_v79: i32 = 0i32;
                            digits_from_7(t_v65, i_v78, acc_v79)
                        };
                        let mut v82: bool = backend_v81 < 0i32;
                        let a_v88: Rc<str> = if v82 {
                            let backend_v83: i32 = backend_v81.wrapping_neg();
                            let b_v84: Rc<str> = Rc::<str>::from((backend_v83).to_string());
                            let mut v86: Rc<str> = string_concat(&["(0 - ", &*b_v84, ")"]);
                            v86
                        } else {
                            let v87: Rc<str> = Rc::<str>::from((backend_v81).to_string());
                            v87
                        };
                        let a_v89: Rc<str> = string_concat(&[&*a_v88, " "]);
                        let v90: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" chance = "); } LIT.with(|lit| lit.clone()) };
                        let backend_v91: Option<usize> = backend_v21.find(&*v90);
                        let x_v92: Option<usize> = method3(backend_v91);
                        let mut v93: Option<i32> = x_v92.map(|x| v25(x));
                        let at_v95: i32 = v93.unwrap_or(-1i32);
                        let v96: bool = at_v95 < 0i32;
                        let backend_v131: Rc<str> = if v96 {
                            let mut v97: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                            v97
                        } else {
                            let backend_v98: i32 = at_v95.wrapping_add(10i32);
                            let v99: i32 = (backend_v21.clone().len() as i32);
                            let backend_v100: i32 = v99.wrapping_sub(backend_v98);
                            let x_v101: usize = ((backend_v98) as usize);
                            let backend_v102: i32 = backend_v98.wrapping_add(backend_v100);
                            let x_v103: usize = ((backend_v102) as usize);
                            let backend_v104: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v101..x_v103]);
                            let v105: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                            let v106: bool = backend_v104.starts_with(&*v105);
                            if v106 {
                                let v107: i32 = (backend_v104.clone().len() as i32);
                                let backend_v108: i32 = v107.wrapping_sub(1i32);
                                let x_v109: usize = ((1i32) as usize);
                                let backend_v110: i32 = 1i32.wrapping_add(backend_v108);
                                let x_v111: usize = ((backend_v110) as usize);
                                let tail_v112: Rc<str> = Rc::<str>::from(&(backend_v104)[x_v109..x_v111]);
                                let backend_v113: Option<usize> = tail_v112.find(&*v105);
                                let x_v114: Option<usize> = method3(backend_v113);
                                let mut v115: Option<i32> = x_v114.map(|x| v25(x));
                                let close_v117: i32 = v115.unwrap_or(-1i32);
                                let v118: bool = close_v117 < 0i32;
                                if v118 {
                                    let mut v119: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                    v119
                                } else {
                                    let x_v120: usize = ((0i32) as usize);
                                    let x_v121: usize = ((close_v117) as usize);
                                    let v122: Rc<str> = Rc::<str>::from(&(tail_v112)[x_v120..x_v121]);
                                    v122
                                }
                            } else {
                                let i_v124: i32 = 0i32;
                                let backend_v125: i32 = value_end_from_12(backend_v104.clone(), i_v124);
                                let x_v126: usize = ((0i32) as usize);
                                let x_v127: usize = ((backend_v125) as usize);
                                let backend_v128: Rc<str> = Rc::<str>::from(&(backend_v104)[x_v126..x_v127]);
                                let v129: Rc<str> = Rc::<str>::from((backend_v128).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                v129
                            }
                        };
                        let t_v132: Rc<str> = Rc::<str>::from((backend_v131).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                        let v133: bool = t_v132.starts_with(&*v66);
                        let backend_v147: i32 = if v133 {
                            let v134: i32 = (t_v132.clone().len() as i32);
                            let backend_v135: i32 = v134.wrapping_sub(1i32);
                            let x_v136: usize = ((1i32) as usize);
                            let backend_v137: i32 = 1i32.wrapping_add(backend_v135);
                            let x_v138: usize = ((backend_v137) as usize);
                            let body_v139: Rc<str> = Rc::<str>::from(&(t_v132)[x_v136..x_v138]);
                            let i_v140: i32 = 0i32;
                            let acc_v141: i32 = 0i32;
                            let v142: i32 = digits_from_7(body_v139, i_v140, acc_v141);
                            let v143: i32 = v142.wrapping_neg();
                            v143
                        } else {
                            let i_v144: i32 = 0i32;
                            let acc_v145: i32 = 0i32;
                            digits_from_7(t_v132, i_v144, acc_v145)
                        };
                        let v148: bool = backend_v147 < 0i32;
                        let b_v154: Rc<str> = if v148 {
                            let backend_v149: i32 = backend_v147.wrapping_neg();
                            let b_v150: Rc<str> = Rc::<str>::from((backend_v149).to_string());
                            let mut v152: Rc<str> = string_concat(&["(0 - ", &*b_v150, ")"]);
                            v152
                        } else {
                            let mut v153: Rc<str> = Rc::<str>::from((backend_v147).to_string());
                            v153
                        };
                        let a_v157: Rc<str> = string_concat(&["offense_at ", &*a_v89, &*b_v154, " ("]);
                        let v158: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" name = "); } LIT.with(|lit| lit.clone()) };
                        let backend_v159: Option<usize> = backend_v21.find(&*v158);
                        let x_v160: Option<usize> = method3(backend_v159);
                        let mut v161: Option<i32> = x_v160.map(|x| v25(x));
                        let at_v163: i32 = v161.unwrap_or(-1i32);
                        let mut v164: bool = at_v163 < 0i32;
                        let mut name: Rc<str> = if v164 {
                            let mut v165: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                            v165
                        } else {
                            let backend_v166: i32 = at_v163.wrapping_add(8i32);
                            let v167: i32 = (backend_v21.clone().len() as i32);
                            let backend_v168: i32 = v167.wrapping_sub(backend_v166);
                            let x_v169: usize = ((backend_v166) as usize);
                            let backend_v170: i32 = backend_v166.wrapping_add(backend_v168);
                            let x_v171: usize = ((backend_v170) as usize);
                            let backend_v172: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v169..x_v171]);
                            let v173: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                            let v174: bool = backend_v172.starts_with(&*v173);
                            if v174 {
                                let v175: i32 = (backend_v172.clone().len() as i32);
                                let backend_v176: i32 = v175.wrapping_sub(1i32);
                                let x_v177: usize = ((1i32) as usize);
                                let backend_v178: i32 = 1i32.wrapping_add(backend_v176);
                                let x_v179: usize = ((backend_v178) as usize);
                                let tail_v180: Rc<str> = Rc::<str>::from(&(backend_v172)[x_v177..x_v179]);
                                let backend_v181: Option<usize> = tail_v180.find(&*v173);
                                let x_v182: Option<usize> = method3(backend_v181);
                                let mut v183: Option<i32> = x_v182.map(|x| v25(x));
                                let close_v185: i32 = v183.unwrap_or(-1i32);
                                let mut v186: bool = close_v185 < 0i32;
                                if v186 {
                                    let mut v187: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                    v187
                                } else {
                                    let x_v188: usize = ((0i32) as usize);
                                    let x_v189: usize = ((close_v185) as usize);
                                    let v190: Rc<str> = Rc::<str>::from(&(tail_v180)[x_v188..x_v189]);
                                    v190
                                }
                            } else {
                                let i_v192: i32 = 0i32;
                                let backend_v193: i32 = value_end_from_12(backend_v172.clone(), i_v192);
                                let x_v194: usize = ((0i32) as usize);
                                let x_v195: usize = ((backend_v193) as usize);
                                let backend_v196: Rc<str> = Rc::<str>::from(&(backend_v172)[x_v194..x_v195]);
                                let v197: Rc<str> = Rc::<str>::from((backend_v196).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                v197
                            }
                        };
                        let v200: bool = &*name == "melee";
                        let b_v2379: Rc<str> = if v200 {
                            let v201: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" minDamage = "); } LIT.with(|lit| lit.clone()) };
                            let backend_v202: Option<usize> = backend_v21.find(&*v201);
                            let x_v203: Option<usize> = method3(backend_v202);
                            let mut v204: Option<i32> = x_v203.map(|x| v25(x));
                            let at_v206: i32 = v204.unwrap_or(-1i32);
                            let v207: bool = at_v206 < 0i32;
                            let backend_v242: Rc<str> = if v207 {
                                let mut v208: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                v208
                            } else {
                                let backend_v209: i32 = at_v206.wrapping_add(13i32);
                                let v210: i32 = (backend_v21.clone().len() as i32);
                                let backend_v211: i32 = v210.wrapping_sub(backend_v209);
                                let x_v212: usize = ((backend_v209) as usize);
                                let backend_v213: i32 = backend_v209.wrapping_add(backend_v211);
                                let x_v214: usize = ((backend_v213) as usize);
                                let backend_v215: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v212..x_v214]);
                                let v216: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                let v217: bool = backend_v215.starts_with(&*v216);
                                if v217 {
                                    let v218: i32 = (backend_v215.clone().len() as i32);
                                    let backend_v219: i32 = v218.wrapping_sub(1i32);
                                    let x_v220: usize = ((1i32) as usize);
                                    let backend_v221: i32 = 1i32.wrapping_add(backend_v219);
                                    let x_v222: usize = ((backend_v221) as usize);
                                    let tail_v223: Rc<str> = Rc::<str>::from(&(backend_v215)[x_v220..x_v222]);
                                    let backend_v224: Option<usize> = tail_v223.find(&*v216);
                                    let x_v225: Option<usize> = method3(backend_v224);
                                    let mut v226: Option<i32> = x_v225.map(|x| v25(x));
                                    let close_v228: i32 = v226.unwrap_or(-1i32);
                                    let v229: bool = close_v228 < 0i32;
                                    if v229 {
                                        let mut v230: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                        v230
                                    } else {
                                        let x_v231: usize = ((0i32) as usize);
                                        let x_v232: usize = ((close_v228) as usize);
                                        let v233: Rc<str> = Rc::<str>::from(&(tail_v223)[x_v231..x_v232]);
                                        v233
                                    }
                                } else {
                                    let i_v235: i32 = 0i32;
                                    let backend_v236: i32 = value_end_from_12(backend_v215.clone(), i_v235);
                                    let x_v237: usize = ((0i32) as usize);
                                    let x_v238: usize = ((backend_v236) as usize);
                                    let backend_v239: Rc<str> = Rc::<str>::from(&(backend_v215)[x_v237..x_v238]);
                                    let v240: Rc<str> = Rc::<str>::from((backend_v239).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                    v240
                                }
                            };
                            let t_v243: Rc<str> = Rc::<str>::from((backend_v242).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                            let v244: bool = t_v243.starts_with(&*v66);
                            let backend_v258: i32 = if v244 {
                                let v245: i32 = (t_v243.clone().len() as i32);
                                let backend_v246: i32 = v245.wrapping_sub(1i32);
                                let x_v247: usize = ((1i32) as usize);
                                let backend_v248: i32 = 1i32.wrapping_add(backend_v246);
                                let x_v249: usize = ((backend_v248) as usize);
                                let body_v250: Rc<str> = Rc::<str>::from(&(t_v243)[x_v247..x_v249]);
                                let i_v251: i32 = 0i32;
                                let acc_v252: i32 = 0i32;
                                let v253: i32 = digits_from_7(body_v250, i_v251, acc_v252);
                                let mut v254: i32 = v253.wrapping_neg();
                                v254
                            } else {
                                let i_v255: i32 = 0i32;
                                let acc_v256: i32 = 0i32;
                                digits_from_7(t_v243, i_v255, acc_v256)
                            };
                            let v259: bool = backend_v258 < 0i32;
                            let b_v265: Rc<str> = if v259 {
                                let backend_v260: i32 = backend_v258.wrapping_neg();
                                let b_v261: Rc<str> = Rc::<str>::from((backend_v260).to_string());
                                let v263: Rc<str> = string_concat(&["(0 - ", &*b_v261, ")"]);
                                v263
                            } else {
                                let v264: Rc<str> = Rc::<str>::from((backend_v258).to_string());
                                v264
                            };
                            let a_v267: Rc<str> = string_concat(&["(hits ", &*b_v265, " "]);
                            let v268: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" maxDamage = "); } LIT.with(|lit| lit.clone()) };
                            let backend_v269: Option<usize> = backend_v21.find(&*v268);
                            let x_v270: Option<usize> = method3(backend_v269);
                            let mut v271: Option<i32> = x_v270.map(|x| v25(x));
                            let at_v273: i32 = v271.unwrap_or(-1i32);
                            let v274: bool = at_v273 < 0i32;
                            let backend_v309: Rc<str> = if v274 {
                                let mut v275: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                v275
                            } else {
                                let backend_v276: i32 = at_v273.wrapping_add(13i32);
                                let v277: i32 = (backend_v21.clone().len() as i32);
                                let backend_v278: i32 = v277.wrapping_sub(backend_v276);
                                let x_v279: usize = ((backend_v276) as usize);
                                let backend_v280: i32 = backend_v276.wrapping_add(backend_v278);
                                let x_v281: usize = ((backend_v280) as usize);
                                let backend_v282: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v279..x_v281]);
                                let v283: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                let v284: bool = backend_v282.starts_with(&*v283);
                                if v284 {
                                    let v285: i32 = (backend_v282.clone().len() as i32);
                                    let backend_v286: i32 = v285.wrapping_sub(1i32);
                                    let x_v287: usize = ((1i32) as usize);
                                    let backend_v288: i32 = 1i32.wrapping_add(backend_v286);
                                    let x_v289: usize = ((backend_v288) as usize);
                                    let tail_v290: Rc<str> = Rc::<str>::from(&(backend_v282)[x_v287..x_v289]);
                                    let backend_v291: Option<usize> = tail_v290.find(&*v283);
                                    let x_v292: Option<usize> = method3(backend_v291);
                                    let mut v293: Option<i32> = x_v292.map(|x| v25(x));
                                    let close_v295: i32 = v293.unwrap_or(-1i32);
                                    let v296: bool = close_v295 < 0i32;
                                    if v296 {
                                        let mut v297: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                        v297
                                    } else {
                                        let x_v298: usize = ((0i32) as usize);
                                        let x_v299: usize = ((close_v295) as usize);
                                        let v300: Rc<str> = Rc::<str>::from(&(tail_v290)[x_v298..x_v299]);
                                        v300
                                    }
                                } else {
                                    let i_v302: i32 = 0i32;
                                    let backend_v303: i32 = value_end_from_12(backend_v282.clone(), i_v302);
                                    let x_v304: usize = ((0i32) as usize);
                                    let x_v305: usize = ((backend_v303) as usize);
                                    let backend_v306: Rc<str> = Rc::<str>::from(&(backend_v282)[x_v304..x_v305]);
                                    let v307: Rc<str> = Rc::<str>::from((backend_v306).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                    v307
                                }
                            };
                            let t_v310: Rc<str> = Rc::<str>::from((backend_v309).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                            let mut v311: bool = t_v310.starts_with(&*v66);
                            let backend_v325: i32 = if v311 {
                                let v312: i32 = (t_v310.clone().len() as i32);
                                let backend_v313: i32 = v312.wrapping_sub(1i32);
                                let x_v314: usize = ((1i32) as usize);
                                let backend_v315: i32 = 1i32.wrapping_add(backend_v313);
                                let x_v316: usize = ((backend_v315) as usize);
                                let body_v317: Rc<str> = Rc::<str>::from(&(t_v310)[x_v314..x_v316]);
                                let i_v318: i32 = 0i32;
                                let acc_v319: i32 = 0i32;
                                let mut v320: i32 = digits_from_7(body_v317, i_v318, acc_v319);
                                let v321: i32 = v320.wrapping_neg();
                                v321
                            } else {
                                let i_v322: i32 = 0i32;
                                let acc_v323: i32 = 0i32;
                                digits_from_7(t_v310, i_v322, acc_v323)
                            };
                            let v326: bool = backend_v325 < 0i32;
                            let b_v332: Rc<str> = if v326 {
                                let backend_v327: i32 = backend_v325.wrapping_neg();
                                let b_v328: Rc<str> = Rc::<str>::from((backend_v327).to_string());
                                let v330: Rc<str> = string_concat(&["(0 - ", &*b_v328, ")"]);
                                v330
                            } else {
                                let v331: Rc<str> = Rc::<str>::from((backend_v325).to_string());
                                v331
                            };
                            let v336: Rc<str> = string_concat(&["strike Physical ", &*a_v267, &*b_v332, ") Melee"]);
                            v336
                        } else {
                            let backend_v337: Option<usize> = backend_v21.find(&*v158);
                            let x_v338: Option<usize> = method3(backend_v337);
                            let mut v339: Option<i32> = x_v338.map(|x| v25(x));
                            let at_v341: i32 = v339.unwrap_or(-1i32);
                            let mut v342: bool = at_v341 < 0i32;
                            let v377: Rc<str> = if v342 {
                                let mut v343: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                v343
                            } else {
                                let backend_v344: i32 = at_v341.wrapping_add(8i32);
                                let v345: i32 = (backend_v21.clone().len() as i32);
                                let backend_v346: i32 = v345.wrapping_sub(backend_v344);
                                let x_v347: usize = ((backend_v344) as usize);
                                let backend_v348: i32 = backend_v344.wrapping_add(backend_v346);
                                let x_v349: usize = ((backend_v348) as usize);
                                let backend_v350: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v347..x_v349]);
                                let v351: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                let v352: bool = backend_v350.starts_with(&*v351);
                                if v352 {
                                    let v353: i32 = (backend_v350.clone().len() as i32);
                                    let backend_v354: i32 = v353.wrapping_sub(1i32);
                                    let x_v355: usize = ((1i32) as usize);
                                    let backend_v356: i32 = 1i32.wrapping_add(backend_v354);
                                    let x_v357: usize = ((backend_v356) as usize);
                                    let tail_v358: Rc<str> = Rc::<str>::from(&(backend_v350)[x_v355..x_v357]);
                                    let backend_v359: Option<usize> = tail_v358.find(&*v351);
                                    let x_v360: Option<usize> = method3(backend_v359);
                                    let mut v361: Option<i32> = x_v360.map(|x| v25(x));
                                    let close_v363: i32 = v361.unwrap_or(-1i32);
                                    let v364: bool = close_v363 < 0i32;
                                    if v364 {
                                        let mut v365: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                        v365
                                    } else {
                                        let x_v366: usize = ((0i32) as usize);
                                        let x_v367: usize = ((close_v363) as usize);
                                        let v368: Rc<str> = Rc::<str>::from(&(tail_v358)[x_v366..x_v367]);
                                        v368
                                    }
                                } else {
                                    let i_v370: i32 = 0i32;
                                    let backend_v371: i32 = value_end_from_12(backend_v350.clone(), i_v370);
                                    let x_v372: usize = ((0i32) as usize);
                                    let x_v373: usize = ((backend_v371) as usize);
                                    let backend_v374: Rc<str> = Rc::<str>::from(&(backend_v350)[x_v372..x_v373]);
                                    let v375: Rc<str> = Rc::<str>::from((backend_v374).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                    v375
                                }
                            };
                            let v378: bool = &*v377 == "combat";
                            let v456: bool = if v378 {
                                let v379: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" type = "); } LIT.with(|lit| lit.clone()) };
                                let backend_v380: Option<usize> = backend_v21.find(&*v379);
                                let x_v381: Option<usize> = method3(backend_v380);
                                let mut v382: Option<i32> = x_v381.map(|x| v25(x));
                                let at_v384: i32 = v382.unwrap_or(-1i32);
                                let v385: bool = at_v384 < 0i32;
                                let v420: Rc<str> = if v385 {
                                    let mut v386: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                    v386
                                } else {
                                    let backend_v387: i32 = at_v384.wrapping_add(8i32);
                                    let v388: i32 = (backend_v21.clone().len() as i32);
                                    let backend_v389: i32 = v388.wrapping_sub(backend_v387);
                                    let x_v390: usize = ((backend_v387) as usize);
                                    let backend_v391: i32 = backend_v387.wrapping_add(backend_v389);
                                    let x_v392: usize = ((backend_v391) as usize);
                                    let backend_v393: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v390..x_v392]);
                                    let v394: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                    let v395: bool = backend_v393.starts_with(&*v394);
                                    if v395 {
                                        let v396: i32 = (backend_v393.clone().len() as i32);
                                        let backend_v397: i32 = v396.wrapping_sub(1i32);
                                        let x_v398: usize = ((1i32) as usize);
                                        let backend_v399: i32 = 1i32.wrapping_add(backend_v397);
                                        let x_v400: usize = ((backend_v399) as usize);
                                        let tail_v401: Rc<str> = Rc::<str>::from(&(backend_v393)[x_v398..x_v400]);
                                        let backend_v402: Option<usize> = tail_v401.find(&*v394);
                                        let x_v403: Option<usize> = method3(backend_v402);
                                        let mut v404: Option<i32> = x_v403.map(|x| v25(x));
                                        let close_v406: i32 = v404.unwrap_or(-1i32);
                                        let v407: bool = close_v406 < 0i32;
                                        if v407 {
                                            let mut v408: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                            v408
                                        } else {
                                            let x_v409: usize = ((0i32) as usize);
                                            let x_v410: usize = ((close_v406) as usize);
                                            let v411: Rc<str> = Rc::<str>::from(&(tail_v401)[x_v409..x_v410]);
                                            v411
                                        }
                                    } else {
                                        let i_v413: i32 = 0i32;
                                        let backend_v414: i32 = value_end_from_12(backend_v393.clone(), i_v413);
                                        let x_v415: usize = ((0i32) as usize);
                                        let x_v416: usize = ((backend_v414) as usize);
                                        let backend_v417: Rc<str> = Rc::<str>::from(&(backend_v393)[x_v415..x_v416]);
                                        let v418: Rc<str> = Rc::<str>::from((backend_v417).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                        v418
                                    }
                                };
                                let v421: bool = "COMBAT_PHYSICALDAMAGE" == &*v420;
                                let d_v436: Rc<str> = if v421 {
                                    let v422: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Physical"); } LIT.with(|lit| lit.clone()) };
                                    v422
                                } else {
                                    let v423: bool = "COMBAT_FIREDAMAGE" == &*v420;
                                    if v423 {
                                        let v424: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Fire"); } LIT.with(|lit| lit.clone()) };
                                        v424
                                    } else {
                                        let v425: bool = "COMBAT_ENERGYDAMAGE" == &*v420;
                                        if v425 {
                                            let v426: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Energy"); } LIT.with(|lit| lit.clone()) };
                                            v426
                                        } else {
                                            let v427: bool = "COMBAT_EARTHDAMAGE" == &*v420;
                                            if v427 {
                                                let v428: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Earth"); } LIT.with(|lit| lit.clone()) };
                                                v428
                                            } else {
                                                let v429: bool = "COMBAT_ICEDAMAGE" == &*v420;
                                                if v429 {
                                                    let v430: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Ice"); } LIT.with(|lit| lit.clone()) };
                                                    v430
                                                } else {
                                                    let v431: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                    v431
                                                }
                                            }
                                        }
                                    }
                                };
                                let v437: bool = &*d_v436 != "";
                                let v454: Rc<str> = if v437 {
                                    d_v436
                                } else {
                                    let v438: bool = "COMBAT_HOLYDAMAGE" == &*v420;
                                    if v438 {
                                        let v439: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Holy"); } LIT.with(|lit| lit.clone()) };
                                        v439
                                    } else {
                                        let v440: bool = "COMBAT_DEATHDAMAGE" == &*v420;
                                        if v440 {
                                            let v441: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Death"); } LIT.with(|lit| lit.clone()) };
                                            v441
                                        } else {
                                            let v442: bool = "COMBAT_DROWNDAMAGE" == &*v420;
                                            if v442 {
                                                let v443: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Drown"); } LIT.with(|lit| lit.clone()) };
                                                v443
                                            } else {
                                                let v444: bool = "COMBAT_LIFEDRAIN" == &*v420;
                                                if v444 {
                                                    let v445: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("LifeDrain"); } LIT.with(|lit| lit.clone()) };
                                                    v445
                                                } else {
                                                    let v446: bool = "COMBAT_MANADRAIN" == &*v420;
                                                    if v446 {
                                                        let v447: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("ManaDrain"); } LIT.with(|lit| lit.clone()) };
                                                        v447
                                                    } else {
                                                        let v448: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                        v448
                                                    }
                                                }
                                            }
                                        }
                                    }
                                };
                                let v455: bool = &*v454 != "";
                                v455
                            } else {
                                false
                            };
                            if v456 {
                                let v457: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" type = "); } LIT.with(|lit| lit.clone()) };
                                let backend_v458: Option<usize> = backend_v21.find(&*v457);
                                let x_v459: Option<usize> = method3(backend_v458);
                                let mut v460: Option<i32> = x_v459.map(|x| v25(x));
                                let at_v462: i32 = v460.unwrap_or(-1i32);
                                let v463: bool = at_v462 < 0i32;
                                let v498: Rc<str> = if v463 {
                                    let mut v464: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                    v464
                                } else {
                                    let backend_v465: i32 = at_v462.wrapping_add(8i32);
                                    let v466: i32 = (backend_v21.clone().len() as i32);
                                    let backend_v467: i32 = v466.wrapping_sub(backend_v465);
                                    let x_v468: usize = ((backend_v465) as usize);
                                    let backend_v469: i32 = backend_v465.wrapping_add(backend_v467);
                                    let x_v470: usize = ((backend_v469) as usize);
                                    let backend_v471: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v468..x_v470]);
                                    let v472: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                    let v473: bool = backend_v471.starts_with(&*v472);
                                    if v473 {
                                        let v474: i32 = (backend_v471.clone().len() as i32);
                                        let backend_v475: i32 = v474.wrapping_sub(1i32);
                                        let x_v476: usize = ((1i32) as usize);
                                        let backend_v477: i32 = 1i32.wrapping_add(backend_v475);
                                        let x_v478: usize = ((backend_v477) as usize);
                                        let tail_v479: Rc<str> = Rc::<str>::from(&(backend_v471)[x_v476..x_v478]);
                                        let backend_v480: Option<usize> = tail_v479.find(&*v472);
                                        let x_v481: Option<usize> = method3(backend_v480);
                                        let mut v482: Option<i32> = x_v481.map(|x| v25(x));
                                        let close_v484: i32 = v482.unwrap_or(-1i32);
                                        let v485: bool = close_v484 < 0i32;
                                        if v485 {
                                            let mut v486: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                            v486
                                        } else {
                                            let x_v487: usize = ((0i32) as usize);
                                            let x_v488: usize = ((close_v484) as usize);
                                            let v489: Rc<str> = Rc::<str>::from(&(tail_v479)[x_v487..x_v488]);
                                            v489
                                        }
                                    } else {
                                        let i_v491: i32 = 0i32;
                                        let backend_v492: i32 = value_end_from_12(backend_v471.clone(), i_v491);
                                        let x_v493: usize = ((0i32) as usize);
                                        let x_v494: usize = ((backend_v492) as usize);
                                        let backend_v495: Rc<str> = Rc::<str>::from(&(backend_v471)[x_v493..x_v494]);
                                        let v496: Rc<str> = Rc::<str>::from((backend_v495).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                        v496
                                    }
                                };
                                let v499: bool = "COMBAT_PHYSICALDAMAGE" == &*v498;
                                let d_v514: Rc<str> = if v499 {
                                    let v500: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Physical"); } LIT.with(|lit| lit.clone()) };
                                    v500
                                } else {
                                    let v501: bool = "COMBAT_FIREDAMAGE" == &*v498;
                                    if v501 {
                                        let v502: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Fire"); } LIT.with(|lit| lit.clone()) };
                                        v502
                                    } else {
                                        let v503: bool = "COMBAT_ENERGYDAMAGE" == &*v498;
                                        if v503 {
                                            let v504: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Energy"); } LIT.with(|lit| lit.clone()) };
                                            v504
                                        } else {
                                            let v505: bool = "COMBAT_EARTHDAMAGE" == &*v498;
                                            if v505 {
                                                let v506: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Earth"); } LIT.with(|lit| lit.clone()) };
                                                v506
                                            } else {
                                                let v507: bool = "COMBAT_ICEDAMAGE" == &*v498;
                                                if v507 {
                                                    let v508: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Ice"); } LIT.with(|lit| lit.clone()) };
                                                    v508
                                                } else {
                                                    let v509: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                    v509
                                                }
                                            }
                                        }
                                    }
                                };
                                let v515: bool = &*d_v514 != "";
                                let b_v532: Rc<str> = if v515 {
                                    d_v514
                                } else {
                                    let v516: bool = "COMBAT_HOLYDAMAGE" == &*v498;
                                    if v516 {
                                        let v517: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Holy"); } LIT.with(|lit| lit.clone()) };
                                        v517
                                    } else {
                                        let v518: bool = "COMBAT_DEATHDAMAGE" == &*v498;
                                        if v518 {
                                            let v519: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Death"); } LIT.with(|lit| lit.clone()) };
                                            v519
                                        } else {
                                            let v520: bool = "COMBAT_DROWNDAMAGE" == &*v498;
                                            if v520 {
                                                let v521: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Drown"); } LIT.with(|lit| lit.clone()) };
                                                v521
                                            } else {
                                                let v522: bool = "COMBAT_LIFEDRAIN" == &*v498;
                                                if v522 {
                                                    let v523: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("LifeDrain"); } LIT.with(|lit| lit.clone()) };
                                                    v523
                                                } else {
                                                    let v524: bool = "COMBAT_MANADRAIN" == &*v498;
                                                    if v524 {
                                                        let v525: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("ManaDrain"); } LIT.with(|lit| lit.clone()) };
                                                        v525
                                                    } else {
                                                        let v526: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                        v526
                                                    }
                                                }
                                            }
                                        }
                                    }
                                };
                                let a_v534: Rc<str> = string_concat(&["strike ", &*b_v532, " "]);
                                let v535: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" minDamage = "); } LIT.with(|lit| lit.clone()) };
                                let backend_v536: Option<usize> = backend_v21.find(&*v535);
                                let x_v537: Option<usize> = method3(backend_v536);
                                let mut v538: Option<i32> = x_v537.map(|x| v25(x));
                                let at_v540: i32 = v538.unwrap_or(-1i32);
                                let v541: bool = at_v540 < 0i32;
                                let backend_v576: Rc<str> = if v541 {
                                    let mut v542: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                    v542
                                } else {
                                    let backend_v543: i32 = at_v540.wrapping_add(13i32);
                                    let v544: i32 = (backend_v21.clone().len() as i32);
                                    let backend_v545: i32 = v544.wrapping_sub(backend_v543);
                                    let x_v546: usize = ((backend_v543) as usize);
                                    let backend_v547: i32 = backend_v543.wrapping_add(backend_v545);
                                    let x_v548: usize = ((backend_v547) as usize);
                                    let backend_v549: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v546..x_v548]);
                                    let v550: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                    let v551: bool = backend_v549.starts_with(&*v550);
                                    if v551 {
                                        let v552: i32 = (backend_v549.clone().len() as i32);
                                        let backend_v553: i32 = v552.wrapping_sub(1i32);
                                        let x_v554: usize = ((1i32) as usize);
                                        let backend_v555: i32 = 1i32.wrapping_add(backend_v553);
                                        let x_v556: usize = ((backend_v555) as usize);
                                        let tail_v557: Rc<str> = Rc::<str>::from(&(backend_v549)[x_v554..x_v556]);
                                        let backend_v558: Option<usize> = tail_v557.find(&*v550);
                                        let x_v559: Option<usize> = method3(backend_v558);
                                        let mut v560: Option<i32> = x_v559.map(|x| v25(x));
                                        let close_v562: i32 = v560.unwrap_or(-1i32);
                                        let v563: bool = close_v562 < 0i32;
                                        if v563 {
                                            let mut v564: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                            v564
                                        } else {
                                            let x_v565: usize = ((0i32) as usize);
                                            let x_v566: usize = ((close_v562) as usize);
                                            let v567: Rc<str> = Rc::<str>::from(&(tail_v557)[x_v565..x_v566]);
                                            v567
                                        }
                                    } else {
                                        let i_v569: i32 = 0i32;
                                        let backend_v570: i32 = value_end_from_12(backend_v549.clone(), i_v569);
                                        let x_v571: usize = ((0i32) as usize);
                                        let x_v572: usize = ((backend_v570) as usize);
                                        let backend_v573: Rc<str> = Rc::<str>::from(&(backend_v549)[x_v571..x_v572]);
                                        let v574: Rc<str> = Rc::<str>::from((backend_v573).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                        v574
                                    }
                                };
                                let t_v577: Rc<str> = Rc::<str>::from((backend_v576).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                let v578: bool = t_v577.starts_with(&*v66);
                                let backend_v592: i32 = if v578 {
                                    let v579: i32 = (t_v577.clone().len() as i32);
                                    let backend_v580: i32 = v579.wrapping_sub(1i32);
                                    let x_v581: usize = ((1i32) as usize);
                                    let backend_v582: i32 = 1i32.wrapping_add(backend_v580);
                                    let x_v583: usize = ((backend_v582) as usize);
                                    let body_v584: Rc<str> = Rc::<str>::from(&(t_v577)[x_v581..x_v583]);
                                    let i_v585: i32 = 0i32;
                                    let acc_v586: i32 = 0i32;
                                    let v587: i32 = digits_from_7(body_v584, i_v585, acc_v586);
                                    let v588: i32 = v587.wrapping_neg();
                                    v588
                                } else {
                                    let i_v589: i32 = 0i32;
                                    let acc_v590: i32 = 0i32;
                                    digits_from_7(t_v577, i_v589, acc_v590)
                                };
                                let v593: bool = backend_v592 < 0i32;
                                let b_v599: Rc<str> = if v593 {
                                    let backend_v594: i32 = backend_v592.wrapping_neg();
                                    let b_v595: Rc<str> = Rc::<str>::from((backend_v594).to_string());
                                    let v597: Rc<str> = string_concat(&["(0 - ", &*b_v595, ")"]);
                                    v597
                                } else {
                                    let v598: Rc<str> = Rc::<str>::from((backend_v592).to_string());
                                    v598
                                };
                                let a_v601: Rc<str> = string_concat(&["(hits ", &*b_v599, " "]);
                                let v602: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" maxDamage = "); } LIT.with(|lit| lit.clone()) };
                                let backend_v603: Option<usize> = backend_v21.find(&*v602);
                                let x_v604: Option<usize> = method3(backend_v603);
                                let mut v605: Option<i32> = x_v604.map(|x| v25(x));
                                let at_v607: i32 = v605.unwrap_or(-1i32);
                                let v608: bool = at_v607 < 0i32;
                                let backend_v643: Rc<str> = if v608 {
                                    let mut v609: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                    v609
                                } else {
                                    let backend_v610: i32 = at_v607.wrapping_add(13i32);
                                    let v611: i32 = (backend_v21.clone().len() as i32);
                                    let backend_v612: i32 = v611.wrapping_sub(backend_v610);
                                    let x_v613: usize = ((backend_v610) as usize);
                                    let backend_v614: i32 = backend_v610.wrapping_add(backend_v612);
                                    let x_v615: usize = ((backend_v614) as usize);
                                    let backend_v616: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v613..x_v615]);
                                    let v617: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                    let v618: bool = backend_v616.starts_with(&*v617);
                                    if v618 {
                                        let v619: i32 = (backend_v616.clone().len() as i32);
                                        let backend_v620: i32 = v619.wrapping_sub(1i32);
                                        let x_v621: usize = ((1i32) as usize);
                                        let backend_v622: i32 = 1i32.wrapping_add(backend_v620);
                                        let x_v623: usize = ((backend_v622) as usize);
                                        let tail_v624: Rc<str> = Rc::<str>::from(&(backend_v616)[x_v621..x_v623]);
                                        let backend_v625: Option<usize> = tail_v624.find(&*v617);
                                        let x_v626: Option<usize> = method3(backend_v625);
                                        let mut v627: Option<i32> = x_v626.map(|x| v25(x));
                                        let close_v629: i32 = v627.unwrap_or(-1i32);
                                        let v630: bool = close_v629 < 0i32;
                                        if v630 {
                                            let mut v631: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                            v631
                                        } else {
                                            let x_v632: usize = ((0i32) as usize);
                                            let x_v633: usize = ((close_v629) as usize);
                                            let v634: Rc<str> = Rc::<str>::from(&(tail_v624)[x_v632..x_v633]);
                                            v634
                                        }
                                    } else {
                                        let i_v636: i32 = 0i32;
                                        let backend_v637: i32 = value_end_from_12(backend_v616.clone(), i_v636);
                                        let x_v638: usize = ((0i32) as usize);
                                        let x_v639: usize = ((backend_v637) as usize);
                                        let backend_v640: Rc<str> = Rc::<str>::from(&(backend_v616)[x_v638..x_v639]);
                                        let v641: Rc<str> = Rc::<str>::from((backend_v640).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                        v641
                                    }
                                };
                                let t_v644: Rc<str> = Rc::<str>::from((backend_v643).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                let v645: bool = t_v644.starts_with(&*v66);
                                let backend_v659: i32 = if v645 {
                                    let v646: i32 = (t_v644.clone().len() as i32);
                                    let backend_v647: i32 = v646.wrapping_sub(1i32);
                                    let x_v648: usize = ((1i32) as usize);
                                    let backend_v649: i32 = 1i32.wrapping_add(backend_v647);
                                    let x_v650: usize = ((backend_v649) as usize);
                                    let body_v651: Rc<str> = Rc::<str>::from(&(t_v644)[x_v648..x_v650]);
                                    let i_v652: i32 = 0i32;
                                    let acc_v653: i32 = 0i32;
                                    let v654: i32 = digits_from_7(body_v651, i_v652, acc_v653);
                                    let v655: i32 = v654.wrapping_neg();
                                    v655
                                } else {
                                    let i_v656: i32 = 0i32;
                                    let acc_v657: i32 = 0i32;
                                    digits_from_7(t_v644, i_v656, acc_v657)
                                };
                                let v660: bool = backend_v659 < 0i32;
                                let b_v666: Rc<str> = if v660 {
                                    let backend_v661: i32 = backend_v659.wrapping_neg();
                                    let b_v662: Rc<str> = Rc::<str>::from((backend_v661).to_string());
                                    let v664: Rc<str> = string_concat(&["(0 - ", &*b_v662, ")"]);
                                    v664
                                } else {
                                    let v665: Rc<str> = Rc::<str>::from((backend_v659).to_string());
                                    v665
                                };
                                let a_v670: Rc<str> = string_concat(&[&*a_v534, &*a_v601, &*b_v666, ") "]);
                                let v671: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" length = "); } LIT.with(|lit| lit.clone()) };
                                let backend_v672: Option<usize> = backend_v21.find(&*v671);
                                let x_v673: Option<usize> = method3(backend_v672);
                                let mut v674: Option<i32> = x_v673.map(|x| v25(x));
                                let v676: i32 = v674.unwrap_or(-1i32);
                                let v677: bool = v676 >= 0i32;
                                let b_v1150: Rc<str> = if v677 {
                                    let backend_v678: Option<usize> = backend_v21.find(&*v671);
                                    let x_v679: Option<usize> = method3(backend_v678);
                                    let mut v680: Option<i32> = x_v679.map(|x| v25(x));
                                    let at_v682: i32 = v680.unwrap_or(-1i32);
                                    let v683: bool = at_v682 < 0i32;
                                    let backend_v718: Rc<str> = if v683 {
                                        let mut v684: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                        v684
                                    } else {
                                        let backend_v685: i32 = at_v682.wrapping_add(10i32);
                                        let v686: i32 = (backend_v21.clone().len() as i32);
                                        let backend_v687: i32 = v686.wrapping_sub(backend_v685);
                                        let x_v688: usize = ((backend_v685) as usize);
                                        let backend_v689: i32 = backend_v685.wrapping_add(backend_v687);
                                        let x_v690: usize = ((backend_v689) as usize);
                                        let backend_v691: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v688..x_v690]);
                                        let v692: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                        let v693: bool = backend_v691.starts_with(&*v692);
                                        if v693 {
                                            let v694: i32 = (backend_v691.clone().len() as i32);
                                            let backend_v695: i32 = v694.wrapping_sub(1i32);
                                            let x_v696: usize = ((1i32) as usize);
                                            let backend_v697: i32 = 1i32.wrapping_add(backend_v695);
                                            let x_v698: usize = ((backend_v697) as usize);
                                            let tail_v699: Rc<str> = Rc::<str>::from(&(backend_v691)[x_v696..x_v698]);
                                            let backend_v700: Option<usize> = tail_v699.find(&*v692);
                                            let x_v701: Option<usize> = method3(backend_v700);
                                            let mut v702: Option<i32> = x_v701.map(|x| v25(x));
                                            let close_v704: i32 = v702.unwrap_or(-1i32);
                                            let v705: bool = close_v704 < 0i32;
                                            if v705 {
                                                let mut v706: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                v706
                                            } else {
                                                let x_v707: usize = ((0i32) as usize);
                                                let x_v708: usize = ((close_v704) as usize);
                                                let v709: Rc<str> = Rc::<str>::from(&(tail_v699)[x_v707..x_v708]);
                                                v709
                                            }
                                        } else {
                                            let i_v711: i32 = 0i32;
                                            let backend_v712: i32 = value_end_from_12(backend_v691.clone(), i_v711);
                                            let x_v713: usize = ((0i32) as usize);
                                            let x_v714: usize = ((backend_v712) as usize);
                                            let backend_v715: Rc<str> = Rc::<str>::from(&(backend_v691)[x_v713..x_v714]);
                                            let v716: Rc<str> = Rc::<str>::from((backend_v715).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                            v716
                                        }
                                    };
                                    let t_v719: Rc<str> = Rc::<str>::from((backend_v718).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                    let v720: bool = t_v719.starts_with(&*v66);
                                    let backend_v734: i32 = if v720 {
                                        let v721: i32 = (t_v719.clone().len() as i32);
                                        let backend_v722: i32 = v721.wrapping_sub(1i32);
                                        let x_v723: usize = ((1i32) as usize);
                                        let backend_v724: i32 = 1i32.wrapping_add(backend_v722);
                                        let x_v725: usize = ((backend_v724) as usize);
                                        let body_v726: Rc<str> = Rc::<str>::from(&(t_v719)[x_v723..x_v725]);
                                        let i_v727: i32 = 0i32;
                                        let acc_v728: i32 = 0i32;
                                        let v729: i32 = digits_from_7(body_v726, i_v727, acc_v728);
                                        let v730: i32 = v729.wrapping_neg();
                                        v730
                                    } else {
                                        let i_v731: i32 = 0i32;
                                        let acc_v732: i32 = 0i32;
                                        digits_from_7(t_v719, i_v731, acc_v732)
                                    };
                                    let v735: bool = backend_v734 < 0i32;
                                    let b_v741: Rc<str> = if v735 {
                                        let backend_v736: i32 = backend_v734.wrapping_neg();
                                        let b_v737: Rc<str> = Rc::<str>::from((backend_v736).to_string());
                                        let v739: Rc<str> = string_concat(&["(0 - ", &*b_v737, ")"]);
                                        v739
                                    } else {
                                        let v740: Rc<str> = Rc::<str>::from((backend_v734).to_string());
                                        v740
                                    };
                                    let len_v743: Rc<str> = string_concat(&["(tiles ", &*b_v741, ")"]);
                                    let v744: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" spread = "); } LIT.with(|lit| lit.clone()) };
                                    let backend_v745: Option<usize> = backend_v21.find(&*v744);
                                    let x_v746: Option<usize> = method3(backend_v745);
                                    let mut v747: Option<i32> = x_v746.map(|x| v25(x));
                                    let at_v749: i32 = v747.unwrap_or(-1i32);
                                    let v750: bool = at_v749 < 0i32;
                                    let backend_v785: Rc<str> = if v750 {
                                        let mut v751: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                        v751
                                    } else {
                                        let backend_v752: i32 = at_v749.wrapping_add(10i32);
                                        let v753: i32 = (backend_v21.clone().len() as i32);
                                        let backend_v754: i32 = v753.wrapping_sub(backend_v752);
                                        let x_v755: usize = ((backend_v752) as usize);
                                        let backend_v756: i32 = backend_v752.wrapping_add(backend_v754);
                                        let x_v757: usize = ((backend_v756) as usize);
                                        let backend_v758: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v755..x_v757]);
                                        let v759: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                        let v760: bool = backend_v758.starts_with(&*v759);
                                        if v760 {
                                            let v761: i32 = (backend_v758.clone().len() as i32);
                                            let backend_v762: i32 = v761.wrapping_sub(1i32);
                                            let x_v763: usize = ((1i32) as usize);
                                            let backend_v764: i32 = 1i32.wrapping_add(backend_v762);
                                            let x_v765: usize = ((backend_v764) as usize);
                                            let tail_v766: Rc<str> = Rc::<str>::from(&(backend_v758)[x_v763..x_v765]);
                                            let backend_v767: Option<usize> = tail_v766.find(&*v759);
                                            let x_v768: Option<usize> = method3(backend_v767);
                                            let mut v769: Option<i32> = x_v768.map(|x| v25(x));
                                            let close_v771: i32 = v769.unwrap_or(-1i32);
                                            let v772: bool = close_v771 < 0i32;
                                            if v772 {
                                                let mut v773: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                v773
                                            } else {
                                                let x_v774: usize = ((0i32) as usize);
                                                let x_v775: usize = ((close_v771) as usize);
                                                let v776: Rc<str> = Rc::<str>::from(&(tail_v766)[x_v774..x_v775]);
                                                v776
                                            }
                                        } else {
                                            let i_v778: i32 = 0i32;
                                            let backend_v779: i32 = value_end_from_12(backend_v758.clone(), i_v778);
                                            let x_v780: usize = ((0i32) as usize);
                                            let x_v781: usize = ((backend_v779) as usize);
                                            let backend_v782: Rc<str> = Rc::<str>::from(&(backend_v758)[x_v780..x_v781]);
                                            let v783: Rc<str> = Rc::<str>::from((backend_v782).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                            v783
                                        }
                                    };
                                    let t_v786: Rc<str> = Rc::<str>::from((backend_v785).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                    let v787: bool = t_v786.starts_with(&*v66);
                                    let v801: i32 = if v787 {
                                        let v788: i32 = (t_v786.clone().len() as i32);
                                        let backend_v789: i32 = v788.wrapping_sub(1i32);
                                        let x_v790: usize = ((1i32) as usize);
                                        let backend_v791: i32 = 1i32.wrapping_add(backend_v789);
                                        let x_v792: usize = ((backend_v791) as usize);
                                        let body_v793: Rc<str> = Rc::<str>::from(&(t_v786)[x_v790..x_v792]);
                                        let i_v794: i32 = 0i32;
                                        let acc_v795: i32 = 0i32;
                                        let v796: i32 = digits_from_7(body_v793, i_v794, acc_v795);
                                        let v797: i32 = v796.wrapping_neg();
                                        v797
                                    } else {
                                        let i_v798: i32 = 0i32;
                                        let acc_v799: i32 = 0i32;
                                        digits_from_7(t_v786, i_v798, acc_v799)
                                    };
                                    let v802: bool = v801 == 0i32;
                                    if v802 {
                                        let v804: Rc<str> = string_concat(&["(beam ", &*len_v743, ")"]);
                                        v804
                                    } else {
                                        let a_v806: Rc<str> = string_concat(&["(wave ", &*len_v743, " "]);
                                        let backend_v807: Option<usize> = backend_v21.find(&*v744);
                                        let x_v808: Option<usize> = method3(backend_v807);
                                        let mut v809: Option<i32> = x_v808.map(|x| v25(x));
                                        let at_v811: i32 = v809.unwrap_or(-1i32);
                                        let v812: bool = at_v811 < 0i32;
                                        let backend_v847: Rc<str> = if v812 {
                                            let mut v813: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                            v813
                                        } else {
                                            let backend_v814: i32 = at_v811.wrapping_add(10i32);
                                            let v815: i32 = (backend_v21.clone().len() as i32);
                                            let backend_v816: i32 = v815.wrapping_sub(backend_v814);
                                            let x_v817: usize = ((backend_v814) as usize);
                                            let backend_v818: i32 = backend_v814.wrapping_add(backend_v816);
                                            let x_v819: usize = ((backend_v818) as usize);
                                            let backend_v820: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v817..x_v819]);
                                            let v821: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                            let v822: bool = backend_v820.starts_with(&*v821);
                                            if v822 {
                                                let v823: i32 = (backend_v820.clone().len() as i32);
                                                let backend_v824: i32 = v823.wrapping_sub(1i32);
                                                let x_v825: usize = ((1i32) as usize);
                                                let backend_v826: i32 = 1i32.wrapping_add(backend_v824);
                                                let x_v827: usize = ((backend_v826) as usize);
                                                let tail_v828: Rc<str> = Rc::<str>::from(&(backend_v820)[x_v825..x_v827]);
                                                let backend_v829: Option<usize> = tail_v828.find(&*v821);
                                                let x_v830: Option<usize> = method3(backend_v829);
                                                let mut v831: Option<i32> = x_v830.map(|x| v25(x));
                                                let close_v833: i32 = v831.unwrap_or(-1i32);
                                                let v834: bool = close_v833 < 0i32;
                                                if v834 {
                                                    let mut v835: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                    v835
                                                } else {
                                                    let x_v836: usize = ((0i32) as usize);
                                                    let x_v837: usize = ((close_v833) as usize);
                                                    let v838: Rc<str> = Rc::<str>::from(&(tail_v828)[x_v836..x_v837]);
                                                    v838
                                                }
                                            } else {
                                                let i_v840: i32 = 0i32;
                                                let backend_v841: i32 = value_end_from_12(backend_v820.clone(), i_v840);
                                                let x_v842: usize = ((0i32) as usize);
                                                let x_v843: usize = ((backend_v841) as usize);
                                                let backend_v844: Rc<str> = Rc::<str>::from(&(backend_v820)[x_v842..x_v843]);
                                                let v845: Rc<str> = Rc::<str>::from((backend_v844).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                                v845
                                            }
                                        };
                                        let t_v848: Rc<str> = Rc::<str>::from((backend_v847).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                        let v849: bool = t_v848.starts_with(&*v66);
                                        let backend_v863: i32 = if v849 {
                                            let v850: i32 = (t_v848.clone().len() as i32);
                                            let backend_v851: i32 = v850.wrapping_sub(1i32);
                                            let x_v852: usize = ((1i32) as usize);
                                            let backend_v853: i32 = 1i32.wrapping_add(backend_v851);
                                            let x_v854: usize = ((backend_v853) as usize);
                                            let body_v855: Rc<str> = Rc::<str>::from(&(t_v848)[x_v852..x_v854]);
                                            let i_v856: i32 = 0i32;
                                            let acc_v857: i32 = 0i32;
                                            let v858: i32 = digits_from_7(body_v855, i_v856, acc_v857);
                                            let v859: i32 = v858.wrapping_neg();
                                            v859
                                        } else {
                                            let i_v860: i32 = 0i32;
                                            let acc_v861: i32 = 0i32;
                                            digits_from_7(t_v848, i_v860, acc_v861)
                                        };
                                        let v864: bool = backend_v863 < 0i32;
                                        let b_v870: Rc<str> = if v864 {
                                            let backend_v865: i32 = backend_v863.wrapping_neg();
                                            let b_v866: Rc<str> = Rc::<str>::from((backend_v865).to_string());
                                            let v868: Rc<str> = string_concat(&["(0 - ", &*b_v866, ")"]);
                                            v868
                                        } else {
                                            let v869: Rc<str> = Rc::<str>::from((backend_v863).to_string());
                                            v869
                                        };
                                        let v872: Rc<str> = string_concat(&[&*a_v806, &*b_v870, ")"]);
                                        v872
                                    }
                                } else {
                                    let v874: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" radius = "); } LIT.with(|lit| lit.clone()) };
                                    let backend_v875: Option<usize> = backend_v21.find(&*v874);
                                    let x_v876: Option<usize> = method3(backend_v875);
                                    let mut v877: Option<i32> = x_v876.map(|x| v25(x));
                                    let v879: i32 = v877.unwrap_or(-1i32);
                                    let v880: bool = v879 >= 0i32;
                                    if v880 {
                                        let backend_v881: Option<usize> = backend_v21.find(&*v874);
                                        let x_v882: Option<usize> = method3(backend_v881);
                                        let mut v883: Option<i32> = x_v882.map(|x| v25(x));
                                        let at_v885: i32 = v883.unwrap_or(-1i32);
                                        let v886: bool = at_v885 < 0i32;
                                        let backend_v921: Rc<str> = if v886 {
                                            let mut v887: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                            v887
                                        } else {
                                            let backend_v888: i32 = at_v885.wrapping_add(10i32);
                                            let v889: i32 = (backend_v21.clone().len() as i32);
                                            let backend_v890: i32 = v889.wrapping_sub(backend_v888);
                                            let x_v891: usize = ((backend_v888) as usize);
                                            let backend_v892: i32 = backend_v888.wrapping_add(backend_v890);
                                            let x_v893: usize = ((backend_v892) as usize);
                                            let backend_v894: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v891..x_v893]);
                                            let v895: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                            let v896: bool = backend_v894.starts_with(&*v895);
                                            if v896 {
                                                let v897: i32 = (backend_v894.clone().len() as i32);
                                                let backend_v898: i32 = v897.wrapping_sub(1i32);
                                                let x_v899: usize = ((1i32) as usize);
                                                let backend_v900: i32 = 1i32.wrapping_add(backend_v898);
                                                let x_v901: usize = ((backend_v900) as usize);
                                                let tail_v902: Rc<str> = Rc::<str>::from(&(backend_v894)[x_v899..x_v901]);
                                                let backend_v903: Option<usize> = tail_v902.find(&*v895);
                                                let x_v904: Option<usize> = method3(backend_v903);
                                                let mut v905: Option<i32> = x_v904.map(|x| v25(x));
                                                let close_v907: i32 = v905.unwrap_or(-1i32);
                                                let v908: bool = close_v907 < 0i32;
                                                if v908 {
                                                    let mut v909: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                    v909
                                                } else {
                                                    let x_v910: usize = ((0i32) as usize);
                                                    let x_v911: usize = ((close_v907) as usize);
                                                    let v912: Rc<str> = Rc::<str>::from(&(tail_v902)[x_v910..x_v911]);
                                                    v912
                                                }
                                            } else {
                                                let i_v914: i32 = 0i32;
                                                let backend_v915: i32 = value_end_from_12(backend_v894.clone(), i_v914);
                                                let x_v916: usize = ((0i32) as usize);
                                                let x_v917: usize = ((backend_v915) as usize);
                                                let backend_v918: Rc<str> = Rc::<str>::from(&(backend_v894)[x_v916..x_v917]);
                                                let v919: Rc<str> = Rc::<str>::from((backend_v918).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                                v919
                                            }
                                        };
                                        let t_v922: Rc<str> = Rc::<str>::from((backend_v921).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                        let v923: bool = t_v922.starts_with(&*v66);
                                        let backend_v937: i32 = if v923 {
                                            let v924: i32 = (t_v922.clone().len() as i32);
                                            let backend_v925: i32 = v924.wrapping_sub(1i32);
                                            let x_v926: usize = ((1i32) as usize);
                                            let backend_v927: i32 = 1i32.wrapping_add(backend_v925);
                                            let x_v928: usize = ((backend_v927) as usize);
                                            let body_v929: Rc<str> = Rc::<str>::from(&(t_v922)[x_v926..x_v928]);
                                            let i_v930: i32 = 0i32;
                                            let acc_v931: i32 = 0i32;
                                            let v932: i32 = digits_from_7(body_v929, i_v930, acc_v931);
                                            let v933: i32 = v932.wrapping_neg();
                                            v933
                                        } else {
                                            let i_v934: i32 = 0i32;
                                            let acc_v935: i32 = 0i32;
                                            digits_from_7(t_v922, i_v934, acc_v935)
                                        };
                                        let v938: bool = backend_v937 < 0i32;
                                        let b_v944: Rc<str> = if v938 {
                                            let backend_v939: i32 = backend_v937.wrapping_neg();
                                            let b_v940: Rc<str> = Rc::<str>::from((backend_v939).to_string());
                                            let v942: Rc<str> = string_concat(&["(0 - ", &*b_v940, ")"]);
                                            v942
                                        } else {
                                            let v943: Rc<str> = Rc::<str>::from((backend_v937).to_string());
                                            v943
                                        };
                                        let radius_v946: Rc<str> = string_concat(&["(tiles ", &*b_v944, ")"]);
                                        let v947: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" target = "); } LIT.with(|lit| lit.clone()) };
                                        let backend_v948: Option<usize> = backend_v21.find(&*v947);
                                        let x_v949: Option<usize> = method3(backend_v948);
                                        let mut v950: Option<i32> = x_v949.map(|x| v25(x));
                                        let at_v952: i32 = v950.unwrap_or(-1i32);
                                        let v953: bool = at_v952 < 0i32;
                                        let v988: Rc<str> = if v953 {
                                            let mut v954: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                            v954
                                        } else {
                                            let backend_v955: i32 = at_v952.wrapping_add(10i32);
                                            let v956: i32 = (backend_v21.clone().len() as i32);
                                            let backend_v957: i32 = v956.wrapping_sub(backend_v955);
                                            let x_v958: usize = ((backend_v955) as usize);
                                            let backend_v959: i32 = backend_v955.wrapping_add(backend_v957);
                                            let x_v960: usize = ((backend_v959) as usize);
                                            let backend_v961: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v958..x_v960]);
                                            let v962: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                            let v963: bool = backend_v961.starts_with(&*v962);
                                            if v963 {
                                                let v964: i32 = (backend_v961.clone().len() as i32);
                                                let backend_v965: i32 = v964.wrapping_sub(1i32);
                                                let x_v966: usize = ((1i32) as usize);
                                                let backend_v967: i32 = 1i32.wrapping_add(backend_v965);
                                                let x_v968: usize = ((backend_v967) as usize);
                                                let tail_v969: Rc<str> = Rc::<str>::from(&(backend_v961)[x_v966..x_v968]);
                                                let backend_v970: Option<usize> = tail_v969.find(&*v962);
                                                let x_v971: Option<usize> = method3(backend_v970);
                                                let mut v972: Option<i32> = x_v971.map(|x| v25(x));
                                                let close_v974: i32 = v972.unwrap_or(-1i32);
                                                let v975: bool = close_v974 < 0i32;
                                                if v975 {
                                                    let mut v976: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                    v976
                                                } else {
                                                    let x_v977: usize = ((0i32) as usize);
                                                    let x_v978: usize = ((close_v974) as usize);
                                                    let v979: Rc<str> = Rc::<str>::from(&(tail_v969)[x_v977..x_v978]);
                                                    v979
                                                }
                                            } else {
                                                let i_v981: i32 = 0i32;
                                                let backend_v982: i32 = value_end_from_12(backend_v961.clone(), i_v981);
                                                let x_v983: usize = ((0i32) as usize);
                                                let x_v984: usize = ((backend_v982) as usize);
                                                let backend_v985: Rc<str> = Rc::<str>::from(&(backend_v961)[x_v983..x_v984]);
                                                let v986: Rc<str> = Rc::<str>::from((backend_v985).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                                v986
                                            }
                                        };
                                        let v989: bool = &*v988 == "true";
                                        let mut v997: bool = if v989 {
                                            true
                                        } else {
                                            let v990: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" range = "); } LIT.with(|lit| lit.clone()) };
                                            let backend_v991: Option<usize> = backend_v21.find(&*v990);
                                            let x_v992: Option<usize> = method3(backend_v991);
                                            let mut v993: Option<i32> = x_v992.map(|x| v25(x));
                                            let v995: i32 = v993.unwrap_or(-1i32);
                                            let v996: bool = v995 >= 0i32;
                                            v996
                                        };
                                        if v997 {
                                            let v998: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" range = "); } LIT.with(|lit| lit.clone()) };
                                            let backend_v999: Option<usize> = backend_v21.find(&*v998);
                                            let x_v1000: Option<usize> = method3(backend_v999);
                                            let mut v1001: Option<i32> = x_v1000.map(|x| v25(x));
                                            let at_v1003: i32 = v1001.unwrap_or(-1i32);
                                            let v1004: bool = at_v1003 < 0i32;
                                            let backend_v1039: Rc<str> = if v1004 {
                                                let mut v1005: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                v1005
                                            } else {
                                                let backend_v1006: i32 = at_v1003.wrapping_add(9i32);
                                                let v1007: i32 = (backend_v21.clone().len() as i32);
                                                let backend_v1008: i32 = v1007.wrapping_sub(backend_v1006);
                                                let x_v1009: usize = ((backend_v1006) as usize);
                                                let backend_v1010: i32 = backend_v1006.wrapping_add(backend_v1008);
                                                let x_v1011: usize = ((backend_v1010) as usize);
                                                let backend_v1012: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v1009..x_v1011]);
                                                let v1013: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                                let v1014: bool = backend_v1012.starts_with(&*v1013);
                                                if v1014 {
                                                    let v1015: i32 = (backend_v1012.clone().len() as i32);
                                                    let backend_v1016: i32 = v1015.wrapping_sub(1i32);
                                                    let x_v1017: usize = ((1i32) as usize);
                                                    let backend_v1018: i32 = 1i32.wrapping_add(backend_v1016);
                                                    let x_v1019: usize = ((backend_v1018) as usize);
                                                    let tail_v1020: Rc<str> = Rc::<str>::from(&(backend_v1012)[x_v1017..x_v1019]);
                                                    let backend_v1021: Option<usize> = tail_v1020.find(&*v1013);
                                                    let x_v1022: Option<usize> = method3(backend_v1021);
                                                    let mut v1023: Option<i32> = x_v1022.map(|x| v25(x));
                                                    let close_v1025: i32 = v1023.unwrap_or(-1i32);
                                                    let v1026: bool = close_v1025 < 0i32;
                                                    if v1026 {
                                                        let mut v1027: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                        v1027
                                                    } else {
                                                        let x_v1028: usize = ((0i32) as usize);
                                                        let x_v1029: usize = ((close_v1025) as usize);
                                                        let v1030: Rc<str> = Rc::<str>::from(&(tail_v1020)[x_v1028..x_v1029]);
                                                        v1030
                                                    }
                                                } else {
                                                    let i_v1032: i32 = 0i32;
                                                    let backend_v1033: i32 = value_end_from_12(backend_v1012.clone(), i_v1032);
                                                    let x_v1034: usize = ((0i32) as usize);
                                                    let x_v1035: usize = ((backend_v1033) as usize);
                                                    let backend_v1036: Rc<str> = Rc::<str>::from(&(backend_v1012)[x_v1034..x_v1035]);
                                                    let v1037: Rc<str> = Rc::<str>::from((backend_v1036).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                                    v1037
                                                }
                                            };
                                            let t_v1040: Rc<str> = Rc::<str>::from((backend_v1039).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                            let v1041: bool = t_v1040.starts_with(&*v66);
                                            let backend_v1055: i32 = if v1041 {
                                                let v1042: i32 = (t_v1040.clone().len() as i32);
                                                let backend_v1043: i32 = v1042.wrapping_sub(1i32);
                                                let x_v1044: usize = ((1i32) as usize);
                                                let backend_v1045: i32 = 1i32.wrapping_add(backend_v1043);
                                                let x_v1046: usize = ((backend_v1045) as usize);
                                                let body_v1047: Rc<str> = Rc::<str>::from(&(t_v1040)[x_v1044..x_v1046]);
                                                let i_v1048: i32 = 0i32;
                                                let acc_v1049: i32 = 0i32;
                                                let v1050: i32 = digits_from_7(body_v1047, i_v1048, acc_v1049);
                                                let v1051: i32 = v1050.wrapping_neg();
                                                v1051
                                            } else {
                                                let i_v1052: i32 = 0i32;
                                                let acc_v1053: i32 = 0i32;
                                                digits_from_7(t_v1040, i_v1052, acc_v1053)
                                            };
                                            let v1056: bool = backend_v1055 < 0i32;
                                            let b_v1062: Rc<str> = if v1056 {
                                                let backend_v1057: i32 = backend_v1055.wrapping_neg();
                                                let b_v1058: Rc<str> = Rc::<str>::from((backend_v1057).to_string());
                                                let v1060: Rc<str> = string_concat(&["(0 - ", &*b_v1058, ")"]);
                                                v1060
                                            } else {
                                                let v1061: Rc<str> = Rc::<str>::from((backend_v1055).to_string());
                                                v1061
                                            };
                                            let v1068: Rc<str> = string_concat(&["(burst (tiles ", &*b_v1062, ") ", &*radius_v946, ")"]);
                                            v1068
                                        } else {
                                            let v1070: Rc<str> = string_concat(&["(ring ", &*radius_v946, ")"]);
                                            v1070
                                        }
                                    } else {
                                        let v1072: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" range = "); } LIT.with(|lit| lit.clone()) };
                                        let backend_v1073: Option<usize> = backend_v21.find(&*v1072);
                                        let x_v1074: Option<usize> = method3(backend_v1073);
                                        let mut v1075: Option<i32> = x_v1074.map(|x| v25(x));
                                        let v1077: i32 = v1075.unwrap_or(-1i32);
                                        let v1078: bool = v1077 >= 0i32;
                                        if v1078 {
                                            let backend_v1079: Option<usize> = backend_v21.find(&*v1072);
                                            let x_v1080: Option<usize> = method3(backend_v1079);
                                            let mut v1081: Option<i32> = x_v1080.map(|x| v25(x));
                                            let at_v1083: i32 = v1081.unwrap_or(-1i32);
                                            let v1084: bool = at_v1083 < 0i32;
                                            let backend_v1119: Rc<str> = if v1084 {
                                                let mut v1085: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                v1085
                                            } else {
                                                let backend_v1086: i32 = at_v1083.wrapping_add(9i32);
                                                let v1087: i32 = (backend_v21.clone().len() as i32);
                                                let backend_v1088: i32 = v1087.wrapping_sub(backend_v1086);
                                                let x_v1089: usize = ((backend_v1086) as usize);
                                                let backend_v1090: i32 = backend_v1086.wrapping_add(backend_v1088);
                                                let x_v1091: usize = ((backend_v1090) as usize);
                                                let backend_v1092: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v1089..x_v1091]);
                                                let v1093: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                                let v1094: bool = backend_v1092.starts_with(&*v1093);
                                                if v1094 {
                                                    let v1095: i32 = (backend_v1092.clone().len() as i32);
                                                    let backend_v1096: i32 = v1095.wrapping_sub(1i32);
                                                    let x_v1097: usize = ((1i32) as usize);
                                                    let backend_v1098: i32 = 1i32.wrapping_add(backend_v1096);
                                                    let x_v1099: usize = ((backend_v1098) as usize);
                                                    let tail_v1100: Rc<str> = Rc::<str>::from(&(backend_v1092)[x_v1097..x_v1099]);
                                                    let backend_v1101: Option<usize> = tail_v1100.find(&*v1093);
                                                    let x_v1102: Option<usize> = method3(backend_v1101);
                                                    let mut v1103: Option<i32> = x_v1102.map(|x| v25(x));
                                                    let close_v1105: i32 = v1103.unwrap_or(-1i32);
                                                    let v1106: bool = close_v1105 < 0i32;
                                                    if v1106 {
                                                        let mut v1107: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                        v1107
                                                    } else {
                                                        let x_v1108: usize = ((0i32) as usize);
                                                        let x_v1109: usize = ((close_v1105) as usize);
                                                        let v1110: Rc<str> = Rc::<str>::from(&(tail_v1100)[x_v1108..x_v1109]);
                                                        v1110
                                                    }
                                                } else {
                                                    let i_v1112: i32 = 0i32;
                                                    let backend_v1113: i32 = value_end_from_12(backend_v1092.clone(), i_v1112);
                                                    let x_v1114: usize = ((0i32) as usize);
                                                    let x_v1115: usize = ((backend_v1113) as usize);
                                                    let backend_v1116: Rc<str> = Rc::<str>::from(&(backend_v1092)[x_v1114..x_v1115]);
                                                    let v1117: Rc<str> = Rc::<str>::from((backend_v1116).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                                    v1117
                                                }
                                            };
                                            let t_v1120: Rc<str> = Rc::<str>::from((backend_v1119).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                            let v1121: bool = t_v1120.starts_with(&*v66);
                                            let backend_v1135: i32 = if v1121 {
                                                let v1122: i32 = (t_v1120.clone().len() as i32);
                                                let backend_v1123: i32 = v1122.wrapping_sub(1i32);
                                                let x_v1124: usize = ((1i32) as usize);
                                                let backend_v1125: i32 = 1i32.wrapping_add(backend_v1123);
                                                let x_v1126: usize = ((backend_v1125) as usize);
                                                let body_v1127: Rc<str> = Rc::<str>::from(&(t_v1120)[x_v1124..x_v1126]);
                                                let i_v1128: i32 = 0i32;
                                                let acc_v1129: i32 = 0i32;
                                                let v1130: i32 = digits_from_7(body_v1127, i_v1128, acc_v1129);
                                                let v1131: i32 = v1130.wrapping_neg();
                                                v1131
                                            } else {
                                                let i_v1132: i32 = 0i32;
                                                let acc_v1133: i32 = 0i32;
                                                digits_from_7(t_v1120, i_v1132, acc_v1133)
                                            };
                                            let v1136: bool = backend_v1135 < 0i32;
                                            let b_v1142: Rc<str> = if v1136 {
                                                let backend_v1137: i32 = backend_v1135.wrapping_neg();
                                                let b_v1138: Rc<str> = Rc::<str>::from((backend_v1137).to_string());
                                                let v1140: Rc<str> = string_concat(&["(0 - ", &*b_v1138, ")"]);
                                                v1140
                                            } else {
                                                let v1141: Rc<str> = Rc::<str>::from((backend_v1135).to_string());
                                                v1141
                                            };
                                            let v1146: Rc<str> = string_concat(&["(missile (tiles ", &*b_v1142, "))"]);
                                            v1146
                                        } else {
                                            let v1147: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Melee"); } LIT.with(|lit| lit.clone()) };
                                            v1147
                                        }
                                    }
                                };
                                let v1151: Rc<str> = string_concat(&[&*a_v670, &*b_v1150]);
                                v1151
                            } else {
                                let v1152: bool = "firefield" == &*name;
                                let v1161: Rc<str> = if v1152 {
                                    let v1153: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Fire"); } LIT.with(|lit| lit.clone()) };
                                    v1153
                                } else {
                                    let v1154: bool = "energyfield" == &*name;
                                    if v1154 {
                                        let v1155: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Energy"); } LIT.with(|lit| lit.clone()) };
                                        v1155
                                    } else {
                                        let v1156: bool = "poisonfield" == &*name;
                                        if v1156 {
                                            let v1157: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Earth"); } LIT.with(|lit| lit.clone()) };
                                            v1157
                                        } else {
                                            let v1158: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                            v1158
                                        }
                                    }
                                };
                                let v1162: bool = &*v1161 != "";
                                if v1162 {
                                    let b_v1171: Rc<str> = if v1152 {
                                        let v1163: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Fire"); } LIT.with(|lit| lit.clone()) };
                                        v1163
                                    } else {
                                        let v1164: bool = "energyfield" == &*name;
                                        if v1164 {
                                            let v1165: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Energy"); } LIT.with(|lit| lit.clone()) };
                                            v1165
                                        } else {
                                            let v1166: bool = "poisonfield" == &*name;
                                            if v1166 {
                                                let v1167: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Earth"); } LIT.with(|lit| lit.clone()) };
                                                v1167
                                            } else {
                                                let v1168: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                v1168
                                            }
                                        }
                                    };
                                    let a_v1173: Rc<str> = string_concat(&["field ", &*b_v1171, " "]);
                                    let v1174: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" length = "); } LIT.with(|lit| lit.clone()) };
                                    let backend_v1175: Option<usize> = backend_v21.find(&*v1174);
                                    let x_v1176: Option<usize> = method3(backend_v1175);
                                    let mut v1177: Option<i32> = x_v1176.map(|x| v25(x));
                                    let v1179: i32 = v1177.unwrap_or(-1i32);
                                    let v1180: bool = v1179 >= 0i32;
                                    let b_v1653: Rc<str> = if v1180 {
                                        let backend_v1181: Option<usize> = backend_v21.find(&*v1174);
                                        let x_v1182: Option<usize> = method3(backend_v1181);
                                        let mut v1183: Option<i32> = x_v1182.map(|x| v25(x));
                                        let at_v1185: i32 = v1183.unwrap_or(-1i32);
                                        let v1186: bool = at_v1185 < 0i32;
                                        let backend_v1221: Rc<str> = if v1186 {
                                            let mut v1187: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                            v1187
                                        } else {
                                            let backend_v1188: i32 = at_v1185.wrapping_add(10i32);
                                            let v1189: i32 = (backend_v21.clone().len() as i32);
                                            let backend_v1190: i32 = v1189.wrapping_sub(backend_v1188);
                                            let x_v1191: usize = ((backend_v1188) as usize);
                                            let backend_v1192: i32 = backend_v1188.wrapping_add(backend_v1190);
                                            let x_v1193: usize = ((backend_v1192) as usize);
                                            let backend_v1194: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v1191..x_v1193]);
                                            let v1195: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                            let v1196: bool = backend_v1194.starts_with(&*v1195);
                                            if v1196 {
                                                let v1197: i32 = (backend_v1194.clone().len() as i32);
                                                let backend_v1198: i32 = v1197.wrapping_sub(1i32);
                                                let x_v1199: usize = ((1i32) as usize);
                                                let backend_v1200: i32 = 1i32.wrapping_add(backend_v1198);
                                                let x_v1201: usize = ((backend_v1200) as usize);
                                                let tail_v1202: Rc<str> = Rc::<str>::from(&(backend_v1194)[x_v1199..x_v1201]);
                                                let backend_v1203: Option<usize> = tail_v1202.find(&*v1195);
                                                let x_v1204: Option<usize> = method3(backend_v1203);
                                                let mut v1205: Option<i32> = x_v1204.map(|x| v25(x));
                                                let close_v1207: i32 = v1205.unwrap_or(-1i32);
                                                let v1208: bool = close_v1207 < 0i32;
                                                if v1208 {
                                                    let mut v1209: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                    v1209
                                                } else {
                                                    let x_v1210: usize = ((0i32) as usize);
                                                    let x_v1211: usize = ((close_v1207) as usize);
                                                    let v1212: Rc<str> = Rc::<str>::from(&(tail_v1202)[x_v1210..x_v1211]);
                                                    v1212
                                                }
                                            } else {
                                                let i_v1214: i32 = 0i32;
                                                let backend_v1215: i32 = value_end_from_12(backend_v1194.clone(), i_v1214);
                                                let x_v1216: usize = ((0i32) as usize);
                                                let x_v1217: usize = ((backend_v1215) as usize);
                                                let backend_v1218: Rc<str> = Rc::<str>::from(&(backend_v1194)[x_v1216..x_v1217]);
                                                let v1219: Rc<str> = Rc::<str>::from((backend_v1218).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                                v1219
                                            }
                                        };
                                        let t_v1222: Rc<str> = Rc::<str>::from((backend_v1221).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                        let v1223: bool = t_v1222.starts_with(&*v66);
                                        let backend_v1237: i32 = if v1223 {
                                            let v1224: i32 = (t_v1222.clone().len() as i32);
                                            let backend_v1225: i32 = v1224.wrapping_sub(1i32);
                                            let x_v1226: usize = ((1i32) as usize);
                                            let backend_v1227: i32 = 1i32.wrapping_add(backend_v1225);
                                            let x_v1228: usize = ((backend_v1227) as usize);
                                            let body_v1229: Rc<str> = Rc::<str>::from(&(t_v1222)[x_v1226..x_v1228]);
                                            let i_v1230: i32 = 0i32;
                                            let acc_v1231: i32 = 0i32;
                                            let v1232: i32 = digits_from_7(body_v1229, i_v1230, acc_v1231);
                                            let v1233: i32 = v1232.wrapping_neg();
                                            v1233
                                        } else {
                                            let i_v1234: i32 = 0i32;
                                            let acc_v1235: i32 = 0i32;
                                            digits_from_7(t_v1222, i_v1234, acc_v1235)
                                        };
                                        let v1238: bool = backend_v1237 < 0i32;
                                        let b_v1244: Rc<str> = if v1238 {
                                            let backend_v1239: i32 = backend_v1237.wrapping_neg();
                                            let b_v1240: Rc<str> = Rc::<str>::from((backend_v1239).to_string());
                                            let v1242: Rc<str> = string_concat(&["(0 - ", &*b_v1240, ")"]);
                                            v1242
                                        } else {
                                            let v1243: Rc<str> = Rc::<str>::from((backend_v1237).to_string());
                                            v1243
                                        };
                                        let len_v1246: Rc<str> = string_concat(&["(tiles ", &*b_v1244, ")"]);
                                        let v1247: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" spread = "); } LIT.with(|lit| lit.clone()) };
                                        let backend_v1248: Option<usize> = backend_v21.find(&*v1247);
                                        let x_v1249: Option<usize> = method3(backend_v1248);
                                        let mut v1250: Option<i32> = x_v1249.map(|x| v25(x));
                                        let at_v1252: i32 = v1250.unwrap_or(-1i32);
                                        let v1253: bool = at_v1252 < 0i32;
                                        let backend_v1288: Rc<str> = if v1253 {
                                            let mut v1254: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                            v1254
                                        } else {
                                            let backend_v1255: i32 = at_v1252.wrapping_add(10i32);
                                            let v1256: i32 = (backend_v21.clone().len() as i32);
                                            let backend_v1257: i32 = v1256.wrapping_sub(backend_v1255);
                                            let x_v1258: usize = ((backend_v1255) as usize);
                                            let backend_v1259: i32 = backend_v1255.wrapping_add(backend_v1257);
                                            let x_v1260: usize = ((backend_v1259) as usize);
                                            let backend_v1261: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v1258..x_v1260]);
                                            let v1262: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                            let v1263: bool = backend_v1261.starts_with(&*v1262);
                                            if v1263 {
                                                let v1264: i32 = (backend_v1261.clone().len() as i32);
                                                let backend_v1265: i32 = v1264.wrapping_sub(1i32);
                                                let x_v1266: usize = ((1i32) as usize);
                                                let backend_v1267: i32 = 1i32.wrapping_add(backend_v1265);
                                                let x_v1268: usize = ((backend_v1267) as usize);
                                                let tail_v1269: Rc<str> = Rc::<str>::from(&(backend_v1261)[x_v1266..x_v1268]);
                                                let backend_v1270: Option<usize> = tail_v1269.find(&*v1262);
                                                let x_v1271: Option<usize> = method3(backend_v1270);
                                                let mut v1272: Option<i32> = x_v1271.map(|x| v25(x));
                                                let close_v1274: i32 = v1272.unwrap_or(-1i32);
                                                let v1275: bool = close_v1274 < 0i32;
                                                if v1275 {
                                                    let mut v1276: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                    v1276
                                                } else {
                                                    let x_v1277: usize = ((0i32) as usize);
                                                    let x_v1278: usize = ((close_v1274) as usize);
                                                    let v1279: Rc<str> = Rc::<str>::from(&(tail_v1269)[x_v1277..x_v1278]);
                                                    v1279
                                                }
                                            } else {
                                                let i_v1281: i32 = 0i32;
                                                let backend_v1282: i32 = value_end_from_12(backend_v1261.clone(), i_v1281);
                                                let x_v1283: usize = ((0i32) as usize);
                                                let x_v1284: usize = ((backend_v1282) as usize);
                                                let backend_v1285: Rc<str> = Rc::<str>::from(&(backend_v1261)[x_v1283..x_v1284]);
                                                let v1286: Rc<str> = Rc::<str>::from((backend_v1285).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                                v1286
                                            }
                                        };
                                        let t_v1289: Rc<str> = Rc::<str>::from((backend_v1288).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                        let v1290: bool = t_v1289.starts_with(&*v66);
                                        let v1304: i32 = if v1290 {
                                            let v1291: i32 = (t_v1289.clone().len() as i32);
                                            let backend_v1292: i32 = v1291.wrapping_sub(1i32);
                                            let x_v1293: usize = ((1i32) as usize);
                                            let backend_v1294: i32 = 1i32.wrapping_add(backend_v1292);
                                            let x_v1295: usize = ((backend_v1294) as usize);
                                            let body_v1296: Rc<str> = Rc::<str>::from(&(t_v1289)[x_v1293..x_v1295]);
                                            let i_v1297: i32 = 0i32;
                                            let acc_v1298: i32 = 0i32;
                                            let v1299: i32 = digits_from_7(body_v1296, i_v1297, acc_v1298);
                                            let v1300: i32 = v1299.wrapping_neg();
                                            v1300
                                        } else {
                                            let i_v1301: i32 = 0i32;
                                            let acc_v1302: i32 = 0i32;
                                            digits_from_7(t_v1289, i_v1301, acc_v1302)
                                        };
                                        let v1305: bool = v1304 == 0i32;
                                        if v1305 {
                                            let v1307: Rc<str> = string_concat(&["(beam ", &*len_v1246, ")"]);
                                            v1307
                                        } else {
                                            let a_v1309: Rc<str> = string_concat(&["(wave ", &*len_v1246, " "]);
                                            let backend_v1310: Option<usize> = backend_v21.find(&*v1247);
                                            let x_v1311: Option<usize> = method3(backend_v1310);
                                            let mut v1312: Option<i32> = x_v1311.map(|x| v25(x));
                                            let at_v1314: i32 = v1312.unwrap_or(-1i32);
                                            let v1315: bool = at_v1314 < 0i32;
                                            let backend_v1350: Rc<str> = if v1315 {
                                                let mut v1316: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                v1316
                                            } else {
                                                let backend_v1317: i32 = at_v1314.wrapping_add(10i32);
                                                let v1318: i32 = (backend_v21.clone().len() as i32);
                                                let backend_v1319: i32 = v1318.wrapping_sub(backend_v1317);
                                                let x_v1320: usize = ((backend_v1317) as usize);
                                                let backend_v1321: i32 = backend_v1317.wrapping_add(backend_v1319);
                                                let x_v1322: usize = ((backend_v1321) as usize);
                                                let backend_v1323: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v1320..x_v1322]);
                                                let v1324: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                                let v1325: bool = backend_v1323.starts_with(&*v1324);
                                                if v1325 {
                                                    let v1326: i32 = (backend_v1323.clone().len() as i32);
                                                    let backend_v1327: i32 = v1326.wrapping_sub(1i32);
                                                    let x_v1328: usize = ((1i32) as usize);
                                                    let backend_v1329: i32 = 1i32.wrapping_add(backend_v1327);
                                                    let x_v1330: usize = ((backend_v1329) as usize);
                                                    let tail_v1331: Rc<str> = Rc::<str>::from(&(backend_v1323)[x_v1328..x_v1330]);
                                                    let backend_v1332: Option<usize> = tail_v1331.find(&*v1324);
                                                    let x_v1333: Option<usize> = method3(backend_v1332);
                                                    let mut v1334: Option<i32> = x_v1333.map(|x| v25(x));
                                                    let close_v1336: i32 = v1334.unwrap_or(-1i32);
                                                    let v1337: bool = close_v1336 < 0i32;
                                                    if v1337 {
                                                        let mut v1338: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                        v1338
                                                    } else {
                                                        let x_v1339: usize = ((0i32) as usize);
                                                        let x_v1340: usize = ((close_v1336) as usize);
                                                        let v1341: Rc<str> = Rc::<str>::from(&(tail_v1331)[x_v1339..x_v1340]);
                                                        v1341
                                                    }
                                                } else {
                                                    let i_v1343: i32 = 0i32;
                                                    let backend_v1344: i32 = value_end_from_12(backend_v1323.clone(), i_v1343);
                                                    let x_v1345: usize = ((0i32) as usize);
                                                    let x_v1346: usize = ((backend_v1344) as usize);
                                                    let backend_v1347: Rc<str> = Rc::<str>::from(&(backend_v1323)[x_v1345..x_v1346]);
                                                    let v1348: Rc<str> = Rc::<str>::from((backend_v1347).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                                    v1348
                                                }
                                            };
                                            let t_v1351: Rc<str> = Rc::<str>::from((backend_v1350).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                            let v1352: bool = t_v1351.starts_with(&*v66);
                                            let backend_v1366: i32 = if v1352 {
                                                let v1353: i32 = (t_v1351.clone().len() as i32);
                                                let backend_v1354: i32 = v1353.wrapping_sub(1i32);
                                                let x_v1355: usize = ((1i32) as usize);
                                                let backend_v1356: i32 = 1i32.wrapping_add(backend_v1354);
                                                let x_v1357: usize = ((backend_v1356) as usize);
                                                let body_v1358: Rc<str> = Rc::<str>::from(&(t_v1351)[x_v1355..x_v1357]);
                                                let i_v1359: i32 = 0i32;
                                                let acc_v1360: i32 = 0i32;
                                                let v1361: i32 = digits_from_7(body_v1358, i_v1359, acc_v1360);
                                                let v1362: i32 = v1361.wrapping_neg();
                                                v1362
                                            } else {
                                                let i_v1363: i32 = 0i32;
                                                let acc_v1364: i32 = 0i32;
                                                digits_from_7(t_v1351, i_v1363, acc_v1364)
                                            };
                                            let v1367: bool = backend_v1366 < 0i32;
                                            let b_v1373: Rc<str> = if v1367 {
                                                let backend_v1368: i32 = backend_v1366.wrapping_neg();
                                                let b_v1369: Rc<str> = Rc::<str>::from((backend_v1368).to_string());
                                                let v1371: Rc<str> = string_concat(&["(0 - ", &*b_v1369, ")"]);
                                                v1371
                                            } else {
                                                let v1372: Rc<str> = Rc::<str>::from((backend_v1366).to_string());
                                                v1372
                                            };
                                            let v1375: Rc<str> = string_concat(&[&*a_v1309, &*b_v1373, ")"]);
                                            v1375
                                        }
                                    } else {
                                        let v1377: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" radius = "); } LIT.with(|lit| lit.clone()) };
                                        let backend_v1378: Option<usize> = backend_v21.find(&*v1377);
                                        let x_v1379: Option<usize> = method3(backend_v1378);
                                        let mut v1380: Option<i32> = x_v1379.map(|x| v25(x));
                                        let v1382: i32 = v1380.unwrap_or(-1i32);
                                        let v1383: bool = v1382 >= 0i32;
                                        if v1383 {
                                            let backend_v1384: Option<usize> = backend_v21.find(&*v1377);
                                            let x_v1385: Option<usize> = method3(backend_v1384);
                                            let mut v1386: Option<i32> = x_v1385.map(|x| v25(x));
                                            let at_v1388: i32 = v1386.unwrap_or(-1i32);
                                            let v1389: bool = at_v1388 < 0i32;
                                            let backend_v1424: Rc<str> = if v1389 {
                                                let mut v1390: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                v1390
                                            } else {
                                                let backend_v1391: i32 = at_v1388.wrapping_add(10i32);
                                                let v1392: i32 = (backend_v21.clone().len() as i32);
                                                let backend_v1393: i32 = v1392.wrapping_sub(backend_v1391);
                                                let x_v1394: usize = ((backend_v1391) as usize);
                                                let backend_v1395: i32 = backend_v1391.wrapping_add(backend_v1393);
                                                let x_v1396: usize = ((backend_v1395) as usize);
                                                let backend_v1397: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v1394..x_v1396]);
                                                let v1398: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                                let v1399: bool = backend_v1397.starts_with(&*v1398);
                                                if v1399 {
                                                    let v1400: i32 = (backend_v1397.clone().len() as i32);
                                                    let backend_v1401: i32 = v1400.wrapping_sub(1i32);
                                                    let x_v1402: usize = ((1i32) as usize);
                                                    let backend_v1403: i32 = 1i32.wrapping_add(backend_v1401);
                                                    let x_v1404: usize = ((backend_v1403) as usize);
                                                    let tail_v1405: Rc<str> = Rc::<str>::from(&(backend_v1397)[x_v1402..x_v1404]);
                                                    let backend_v1406: Option<usize> = tail_v1405.find(&*v1398);
                                                    let x_v1407: Option<usize> = method3(backend_v1406);
                                                    let mut v1408: Option<i32> = x_v1407.map(|x| v25(x));
                                                    let close_v1410: i32 = v1408.unwrap_or(-1i32);
                                                    let v1411: bool = close_v1410 < 0i32;
                                                    if v1411 {
                                                        let mut v1412: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                        v1412
                                                    } else {
                                                        let x_v1413: usize = ((0i32) as usize);
                                                        let x_v1414: usize = ((close_v1410) as usize);
                                                        let v1415: Rc<str> = Rc::<str>::from(&(tail_v1405)[x_v1413..x_v1414]);
                                                        v1415
                                                    }
                                                } else {
                                                    let i_v1417: i32 = 0i32;
                                                    let backend_v1418: i32 = value_end_from_12(backend_v1397.clone(), i_v1417);
                                                    let x_v1419: usize = ((0i32) as usize);
                                                    let x_v1420: usize = ((backend_v1418) as usize);
                                                    let backend_v1421: Rc<str> = Rc::<str>::from(&(backend_v1397)[x_v1419..x_v1420]);
                                                    let v1422: Rc<str> = Rc::<str>::from((backend_v1421).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                                    v1422
                                                }
                                            };
                                            let t_v1425: Rc<str> = Rc::<str>::from((backend_v1424).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                            let v1426: bool = t_v1425.starts_with(&*v66);
                                            let backend_v1440: i32 = if v1426 {
                                                let v1427: i32 = (t_v1425.clone().len() as i32);
                                                let backend_v1428: i32 = v1427.wrapping_sub(1i32);
                                                let x_v1429: usize = ((1i32) as usize);
                                                let backend_v1430: i32 = 1i32.wrapping_add(backend_v1428);
                                                let x_v1431: usize = ((backend_v1430) as usize);
                                                let body_v1432: Rc<str> = Rc::<str>::from(&(t_v1425)[x_v1429..x_v1431]);
                                                let i_v1433: i32 = 0i32;
                                                let acc_v1434: i32 = 0i32;
                                                let v1435: i32 = digits_from_7(body_v1432, i_v1433, acc_v1434);
                                                let v1436: i32 = v1435.wrapping_neg();
                                                v1436
                                            } else {
                                                let i_v1437: i32 = 0i32;
                                                let acc_v1438: i32 = 0i32;
                                                digits_from_7(t_v1425, i_v1437, acc_v1438)
                                            };
                                            let v1441: bool = backend_v1440 < 0i32;
                                            let b_v1447: Rc<str> = if v1441 {
                                                let backend_v1442: i32 = backend_v1440.wrapping_neg();
                                                let b_v1443: Rc<str> = Rc::<str>::from((backend_v1442).to_string());
                                                let v1445: Rc<str> = string_concat(&["(0 - ", &*b_v1443, ")"]);
                                                v1445
                                            } else {
                                                let v1446: Rc<str> = Rc::<str>::from((backend_v1440).to_string());
                                                v1446
                                            };
                                            let radius_v1449: Rc<str> = string_concat(&["(tiles ", &*b_v1447, ")"]);
                                            let v1450: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" target = "); } LIT.with(|lit| lit.clone()) };
                                            let backend_v1451: Option<usize> = backend_v21.find(&*v1450);
                                            let x_v1452: Option<usize> = method3(backend_v1451);
                                            let mut v1453: Option<i32> = x_v1452.map(|x| v25(x));
                                            let at_v1455: i32 = v1453.unwrap_or(-1i32);
                                            let v1456: bool = at_v1455 < 0i32;
                                            let v1491: Rc<str> = if v1456 {
                                                let mut v1457: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                v1457
                                            } else {
                                                let backend_v1458: i32 = at_v1455.wrapping_add(10i32);
                                                let v1459: i32 = (backend_v21.clone().len() as i32);
                                                let backend_v1460: i32 = v1459.wrapping_sub(backend_v1458);
                                                let x_v1461: usize = ((backend_v1458) as usize);
                                                let backend_v1462: i32 = backend_v1458.wrapping_add(backend_v1460);
                                                let x_v1463: usize = ((backend_v1462) as usize);
                                                let backend_v1464: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v1461..x_v1463]);
                                                let v1465: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                                let v1466: bool = backend_v1464.starts_with(&*v1465);
                                                if v1466 {
                                                    let v1467: i32 = (backend_v1464.clone().len() as i32);
                                                    let backend_v1468: i32 = v1467.wrapping_sub(1i32);
                                                    let x_v1469: usize = ((1i32) as usize);
                                                    let backend_v1470: i32 = 1i32.wrapping_add(backend_v1468);
                                                    let x_v1471: usize = ((backend_v1470) as usize);
                                                    let tail_v1472: Rc<str> = Rc::<str>::from(&(backend_v1464)[x_v1469..x_v1471]);
                                                    let backend_v1473: Option<usize> = tail_v1472.find(&*v1465);
                                                    let x_v1474: Option<usize> = method3(backend_v1473);
                                                    let mut v1475: Option<i32> = x_v1474.map(|x| v25(x));
                                                    let close_v1477: i32 = v1475.unwrap_or(-1i32);
                                                    let v1478: bool = close_v1477 < 0i32;
                                                    if v1478 {
                                                        let mut v1479: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                        v1479
                                                    } else {
                                                        let x_v1480: usize = ((0i32) as usize);
                                                        let x_v1481: usize = ((close_v1477) as usize);
                                                        let v1482: Rc<str> = Rc::<str>::from(&(tail_v1472)[x_v1480..x_v1481]);
                                                        v1482
                                                    }
                                                } else {
                                                    let i_v1484: i32 = 0i32;
                                                    let backend_v1485: i32 = value_end_from_12(backend_v1464.clone(), i_v1484);
                                                    let x_v1486: usize = ((0i32) as usize);
                                                    let x_v1487: usize = ((backend_v1485) as usize);
                                                    let backend_v1488: Rc<str> = Rc::<str>::from(&(backend_v1464)[x_v1486..x_v1487]);
                                                    let v1489: Rc<str> = Rc::<str>::from((backend_v1488).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                                    v1489
                                                }
                                            };
                                            let v1492: bool = &*v1491 == "true";
                                            let mut v1500: bool = if v1492 {
                                                true
                                            } else {
                                                let v1493: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" range = "); } LIT.with(|lit| lit.clone()) };
                                                let backend_v1494: Option<usize> = backend_v21.find(&*v1493);
                                                let x_v1495: Option<usize> = method3(backend_v1494);
                                                let mut v1496: Option<i32> = x_v1495.map(|x| v25(x));
                                                let v1498: i32 = v1496.unwrap_or(-1i32);
                                                let v1499: bool = v1498 >= 0i32;
                                                v1499
                                            };
                                            if v1500 {
                                                let v1501: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" range = "); } LIT.with(|lit| lit.clone()) };
                                                let backend_v1502: Option<usize> = backend_v21.find(&*v1501);
                                                let x_v1503: Option<usize> = method3(backend_v1502);
                                                let mut v1504: Option<i32> = x_v1503.map(|x| v25(x));
                                                let at_v1506: i32 = v1504.unwrap_or(-1i32);
                                                let v1507: bool = at_v1506 < 0i32;
                                                let backend_v1542: Rc<str> = if v1507 {
                                                    let mut v1508: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                    v1508
                                                } else {
                                                    let backend_v1509: i32 = at_v1506.wrapping_add(9i32);
                                                    let v1510: i32 = (backend_v21.clone().len() as i32);
                                                    let backend_v1511: i32 = v1510.wrapping_sub(backend_v1509);
                                                    let x_v1512: usize = ((backend_v1509) as usize);
                                                    let backend_v1513: i32 = backend_v1509.wrapping_add(backend_v1511);
                                                    let x_v1514: usize = ((backend_v1513) as usize);
                                                    let backend_v1515: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v1512..x_v1514]);
                                                    let v1516: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                                    let v1517: bool = backend_v1515.starts_with(&*v1516);
                                                    if v1517 {
                                                        let v1518: i32 = (backend_v1515.clone().len() as i32);
                                                        let backend_v1519: i32 = v1518.wrapping_sub(1i32);
                                                        let x_v1520: usize = ((1i32) as usize);
                                                        let backend_v1521: i32 = 1i32.wrapping_add(backend_v1519);
                                                        let x_v1522: usize = ((backend_v1521) as usize);
                                                        let tail_v1523: Rc<str> = Rc::<str>::from(&(backend_v1515)[x_v1520..x_v1522]);
                                                        let backend_v1524: Option<usize> = tail_v1523.find(&*v1516);
                                                        let x_v1525: Option<usize> = method3(backend_v1524);
                                                        let mut v1526: Option<i32> = x_v1525.map(|x| v25(x));
                                                        let close_v1528: i32 = v1526.unwrap_or(-1i32);
                                                        let v1529: bool = close_v1528 < 0i32;
                                                        if v1529 {
                                                            let mut v1530: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                            v1530
                                                        } else {
                                                            let x_v1531: usize = ((0i32) as usize);
                                                            let x_v1532: usize = ((close_v1528) as usize);
                                                            let v1533: Rc<str> = Rc::<str>::from(&(tail_v1523)[x_v1531..x_v1532]);
                                                            v1533
                                                        }
                                                    } else {
                                                        let i_v1535: i32 = 0i32;
                                                        let backend_v1536: i32 = value_end_from_12(backend_v1515.clone(), i_v1535);
                                                        let x_v1537: usize = ((0i32) as usize);
                                                        let x_v1538: usize = ((backend_v1536) as usize);
                                                        let backend_v1539: Rc<str> = Rc::<str>::from(&(backend_v1515)[x_v1537..x_v1538]);
                                                        let v1540: Rc<str> = Rc::<str>::from((backend_v1539).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                                        v1540
                                                    }
                                                };
                                                let t_v1543: Rc<str> = Rc::<str>::from((backend_v1542).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                                let v1544: bool = t_v1543.starts_with(&*v66);
                                                let backend_v1558: i32 = if v1544 {
                                                    let v1545: i32 = (t_v1543.clone().len() as i32);
                                                    let backend_v1546: i32 = v1545.wrapping_sub(1i32);
                                                    let x_v1547: usize = ((1i32) as usize);
                                                    let backend_v1548: i32 = 1i32.wrapping_add(backend_v1546);
                                                    let x_v1549: usize = ((backend_v1548) as usize);
                                                    let body_v1550: Rc<str> = Rc::<str>::from(&(t_v1543)[x_v1547..x_v1549]);
                                                    let i_v1551: i32 = 0i32;
                                                    let acc_v1552: i32 = 0i32;
                                                    let v1553: i32 = digits_from_7(body_v1550, i_v1551, acc_v1552);
                                                    let v1554: i32 = v1553.wrapping_neg();
                                                    v1554
                                                } else {
                                                    let i_v1555: i32 = 0i32;
                                                    let acc_v1556: i32 = 0i32;
                                                    digits_from_7(t_v1543, i_v1555, acc_v1556)
                                                };
                                                let v1559: bool = backend_v1558 < 0i32;
                                                let b_v1565: Rc<str> = if v1559 {
                                                    let backend_v1560: i32 = backend_v1558.wrapping_neg();
                                                    let b_v1561: Rc<str> = Rc::<str>::from((backend_v1560).to_string());
                                                    let v1563: Rc<str> = string_concat(&["(0 - ", &*b_v1561, ")"]);
                                                    v1563
                                                } else {
                                                    let v1564: Rc<str> = Rc::<str>::from((backend_v1558).to_string());
                                                    v1564
                                                };
                                                let v1571: Rc<str> = string_concat(&["(burst (tiles ", &*b_v1565, ") ", &*radius_v1449, ")"]);
                                                v1571
                                            } else {
                                                let v1573: Rc<str> = string_concat(&["(ring ", &*radius_v1449, ")"]);
                                                v1573
                                            }
                                        } else {
                                            let v1575: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" range = "); } LIT.with(|lit| lit.clone()) };
                                            let backend_v1576: Option<usize> = backend_v21.find(&*v1575);
                                            let x_v1577: Option<usize> = method3(backend_v1576);
                                            let mut v1578: Option<i32> = x_v1577.map(|x| v25(x));
                                            let v1580: i32 = v1578.unwrap_or(-1i32);
                                            let v1581: bool = v1580 >= 0i32;
                                            if v1581 {
                                                let backend_v1582: Option<usize> = backend_v21.find(&*v1575);
                                                let x_v1583: Option<usize> = method3(backend_v1582);
                                                let mut v1584: Option<i32> = x_v1583.map(|x| v25(x));
                                                let at_v1586: i32 = v1584.unwrap_or(-1i32);
                                                let v1587: bool = at_v1586 < 0i32;
                                                let backend_v1622: Rc<str> = if v1587 {
                                                    let mut v1588: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                    v1588
                                                } else {
                                                    let backend_v1589: i32 = at_v1586.wrapping_add(9i32);
                                                    let v1590: i32 = (backend_v21.clone().len() as i32);
                                                    let backend_v1591: i32 = v1590.wrapping_sub(backend_v1589);
                                                    let x_v1592: usize = ((backend_v1589) as usize);
                                                    let backend_v1593: i32 = backend_v1589.wrapping_add(backend_v1591);
                                                    let x_v1594: usize = ((backend_v1593) as usize);
                                                    let backend_v1595: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v1592..x_v1594]);
                                                    let v1596: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                                    let v1597: bool = backend_v1595.starts_with(&*v1596);
                                                    if v1597 {
                                                        let v1598: i32 = (backend_v1595.clone().len() as i32);
                                                        let backend_v1599: i32 = v1598.wrapping_sub(1i32);
                                                        let x_v1600: usize = ((1i32) as usize);
                                                        let backend_v1601: i32 = 1i32.wrapping_add(backend_v1599);
                                                        let x_v1602: usize = ((backend_v1601) as usize);
                                                        let tail_v1603: Rc<str> = Rc::<str>::from(&(backend_v1595)[x_v1600..x_v1602]);
                                                        let backend_v1604: Option<usize> = tail_v1603.find(&*v1596);
                                                        let x_v1605: Option<usize> = method3(backend_v1604);
                                                        let mut v1606: Option<i32> = x_v1605.map(|x| v25(x));
                                                        let close_v1608: i32 = v1606.unwrap_or(-1i32);
                                                        let v1609: bool = close_v1608 < 0i32;
                                                        if v1609 {
                                                            let mut v1610: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                            v1610
                                                        } else {
                                                            let x_v1611: usize = ((0i32) as usize);
                                                            let x_v1612: usize = ((close_v1608) as usize);
                                                            let v1613: Rc<str> = Rc::<str>::from(&(tail_v1603)[x_v1611..x_v1612]);
                                                            v1613
                                                        }
                                                    } else {
                                                        let i_v1615: i32 = 0i32;
                                                        let backend_v1616: i32 = value_end_from_12(backend_v1595.clone(), i_v1615);
                                                        let x_v1617: usize = ((0i32) as usize);
                                                        let x_v1618: usize = ((backend_v1616) as usize);
                                                        let backend_v1619: Rc<str> = Rc::<str>::from(&(backend_v1595)[x_v1617..x_v1618]);
                                                        let v1620: Rc<str> = Rc::<str>::from((backend_v1619).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                                        v1620
                                                    }
                                                };
                                                let t_v1623: Rc<str> = Rc::<str>::from((backend_v1622).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                                let v1624: bool = t_v1623.starts_with(&*v66);
                                                let backend_v1638: i32 = if v1624 {
                                                    let v1625: i32 = (t_v1623.clone().len() as i32);
                                                    let backend_v1626: i32 = v1625.wrapping_sub(1i32);
                                                    let x_v1627: usize = ((1i32) as usize);
                                                    let backend_v1628: i32 = 1i32.wrapping_add(backend_v1626);
                                                    let x_v1629: usize = ((backend_v1628) as usize);
                                                    let body_v1630: Rc<str> = Rc::<str>::from(&(t_v1623)[x_v1627..x_v1629]);
                                                    let i_v1631: i32 = 0i32;
                                                    let acc_v1632: i32 = 0i32;
                                                    let v1633: i32 = digits_from_7(body_v1630, i_v1631, acc_v1632);
                                                    let v1634: i32 = v1633.wrapping_neg();
                                                    v1634
                                                } else {
                                                    let i_v1635: i32 = 0i32;
                                                    let acc_v1636: i32 = 0i32;
                                                    digits_from_7(t_v1623, i_v1635, acc_v1636)
                                                };
                                                let v1639: bool = backend_v1638 < 0i32;
                                                let b_v1645: Rc<str> = if v1639 {
                                                    let backend_v1640: i32 = backend_v1638.wrapping_neg();
                                                    let b_v1641: Rc<str> = Rc::<str>::from((backend_v1640).to_string());
                                                    let v1643: Rc<str> = string_concat(&["(0 - ", &*b_v1641, ")"]);
                                                    v1643
                                                } else {
                                                    let v1644: Rc<str> = Rc::<str>::from((backend_v1638).to_string());
                                                    v1644
                                                };
                                                let v1649: Rc<str> = string_concat(&["(missile (tiles ", &*b_v1645, "))"]);
                                                v1649
                                            } else {
                                                let v1650: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Melee"); } LIT.with(|lit| lit.clone()) };
                                                v1650
                                            }
                                        }
                                    };
                                    let v1654: Rc<str> = string_concat(&[&*a_v1173, &*b_v1653]);
                                    v1654
                                } else {
                                    let backend_v1655: Option<usize> = backend_v21.find(&*v158);
                                    let x_v1656: Option<usize> = method3(backend_v1655);
                                    let mut v1657: Option<i32> = x_v1656.map(|x| v25(x));
                                    let at_v1659: i32 = v1657.unwrap_or(-1i32);
                                    let v1660: bool = at_v1659 < 0i32;
                                    let v1695: Rc<str> = if v1660 {
                                        let mut v1661: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                        v1661
                                    } else {
                                        let backend_v1662: i32 = at_v1659.wrapping_add(8i32);
                                        let v1663: i32 = (backend_v21.clone().len() as i32);
                                        let backend_v1664: i32 = v1663.wrapping_sub(backend_v1662);
                                        let x_v1665: usize = ((backend_v1662) as usize);
                                        let backend_v1666: i32 = backend_v1662.wrapping_add(backend_v1664);
                                        let x_v1667: usize = ((backend_v1666) as usize);
                                        let backend_v1668: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v1665..x_v1667]);
                                        let v1669: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                        let v1670: bool = backend_v1668.starts_with(&*v1669);
                                        if v1670 {
                                            let v1671: i32 = (backend_v1668.clone().len() as i32);
                                            let backend_v1672: i32 = v1671.wrapping_sub(1i32);
                                            let x_v1673: usize = ((1i32) as usize);
                                            let backend_v1674: i32 = 1i32.wrapping_add(backend_v1672);
                                            let x_v1675: usize = ((backend_v1674) as usize);
                                            let tail_v1676: Rc<str> = Rc::<str>::from(&(backend_v1668)[x_v1673..x_v1675]);
                                            let backend_v1677: Option<usize> = tail_v1676.find(&*v1669);
                                            let x_v1678: Option<usize> = method3(backend_v1677);
                                            let mut v1679: Option<i32> = x_v1678.map(|x| v25(x));
                                            let close_v1681: i32 = v1679.unwrap_or(-1i32);
                                            let v1682: bool = close_v1681 < 0i32;
                                            if v1682 {
                                                let mut v1683: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                v1683
                                            } else {
                                                let x_v1684: usize = ((0i32) as usize);
                                                let x_v1685: usize = ((close_v1681) as usize);
                                                let v1686: Rc<str> = Rc::<str>::from(&(tail_v1676)[x_v1684..x_v1685]);
                                                v1686
                                            }
                                        } else {
                                            let i_v1688: i32 = 0i32;
                                            let backend_v1689: i32 = value_end_from_12(backend_v1668.clone(), i_v1688);
                                            let x_v1690: usize = ((0i32) as usize);
                                            let x_v1691: usize = ((backend_v1689) as usize);
                                            let backend_v1692: Rc<str> = Rc::<str>::from(&(backend_v1668)[x_v1690..x_v1691]);
                                            let v1693: Rc<str> = Rc::<str>::from((backend_v1692).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                            v1693
                                        }
                                    };
                                    let v1696: bool = &*v1695 == "speed";
                                    let v1756: bool = if v1696 {
                                        let v1697: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" speedChange = "); } LIT.with(|lit| lit.clone()) };
                                        let backend_v1698: Option<usize> = backend_v21.find(&*v1697);
                                        let x_v1699: Option<usize> = method3(backend_v1698);
                                        let mut v1700: Option<i32> = x_v1699.map(|x| v25(x));
                                        let at_v1702: i32 = v1700.unwrap_or(-1i32);
                                        let v1703: bool = at_v1702 < 0i32;
                                        let backend_v1738: Rc<str> = if v1703 {
                                            let mut v1704: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                            v1704
                                        } else {
                                            let backend_v1705: i32 = at_v1702.wrapping_add(15i32);
                                            let v1706: i32 = (backend_v21.clone().len() as i32);
                                            let backend_v1707: i32 = v1706.wrapping_sub(backend_v1705);
                                            let x_v1708: usize = ((backend_v1705) as usize);
                                            let backend_v1709: i32 = backend_v1705.wrapping_add(backend_v1707);
                                            let x_v1710: usize = ((backend_v1709) as usize);
                                            let backend_v1711: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v1708..x_v1710]);
                                            let v1712: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                            let v1713: bool = backend_v1711.starts_with(&*v1712);
                                            if v1713 {
                                                let v1714: i32 = (backend_v1711.clone().len() as i32);
                                                let backend_v1715: i32 = v1714.wrapping_sub(1i32);
                                                let x_v1716: usize = ((1i32) as usize);
                                                let backend_v1717: i32 = 1i32.wrapping_add(backend_v1715);
                                                let x_v1718: usize = ((backend_v1717) as usize);
                                                let tail_v1719: Rc<str> = Rc::<str>::from(&(backend_v1711)[x_v1716..x_v1718]);
                                                let backend_v1720: Option<usize> = tail_v1719.find(&*v1712);
                                                let x_v1721: Option<usize> = method3(backend_v1720);
                                                let mut v1722: Option<i32> = x_v1721.map(|x| v25(x));
                                                let close_v1724: i32 = v1722.unwrap_or(-1i32);
                                                let v1725: bool = close_v1724 < 0i32;
                                                if v1725 {
                                                    let mut v1726: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                    v1726
                                                } else {
                                                    let x_v1727: usize = ((0i32) as usize);
                                                    let x_v1728: usize = ((close_v1724) as usize);
                                                    let v1729: Rc<str> = Rc::<str>::from(&(tail_v1719)[x_v1727..x_v1728]);
                                                    v1729
                                                }
                                            } else {
                                                let i_v1731: i32 = 0i32;
                                                let backend_v1732: i32 = value_end_from_12(backend_v1711.clone(), i_v1731);
                                                let x_v1733: usize = ((0i32) as usize);
                                                let x_v1734: usize = ((backend_v1732) as usize);
                                                let backend_v1735: Rc<str> = Rc::<str>::from(&(backend_v1711)[x_v1733..x_v1734]);
                                                let v1736: Rc<str> = Rc::<str>::from((backend_v1735).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                                v1736
                                            }
                                        };
                                        let t_v1739: Rc<str> = Rc::<str>::from((backend_v1738).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                        let v1740: bool = t_v1739.starts_with(&*v66);
                                        let v1754: i32 = if v1740 {
                                            let v1741: i32 = (t_v1739.clone().len() as i32);
                                            let backend_v1742: i32 = v1741.wrapping_sub(1i32);
                                            let x_v1743: usize = ((1i32) as usize);
                                            let backend_v1744: i32 = 1i32.wrapping_add(backend_v1742);
                                            let x_v1745: usize = ((backend_v1744) as usize);
                                            let body_v1746: Rc<str> = Rc::<str>::from(&(t_v1739)[x_v1743..x_v1745]);
                                            let i_v1747: i32 = 0i32;
                                            let acc_v1748: i32 = 0i32;
                                            let v1749: i32 = digits_from_7(body_v1746, i_v1747, acc_v1748);
                                            let v1750: i32 = v1749.wrapping_neg();
                                            v1750
                                        } else {
                                            let i_v1751: i32 = 0i32;
                                            let acc_v1752: i32 = 0i32;
                                            digits_from_7(t_v1739, i_v1751, acc_v1752)
                                        };
                                        let v1755: bool = v1754 < 0i32;
                                        v1755
                                    } else {
                                        false
                                    };
                                    if v1756 {
                                        let v1757: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" speedChange = "); } LIT.with(|lit| lit.clone()) };
                                        let backend_v1758: Option<usize> = backend_v21.find(&*v1757);
                                        let x_v1759: Option<usize> = method3(backend_v1758);
                                        let mut v1760: Option<i32> = x_v1759.map(|x| v25(x));
                                        let at_v1762: i32 = v1760.unwrap_or(-1i32);
                                        let v1763: bool = at_v1762 < 0i32;
                                        let backend_v1798: Rc<str> = if v1763 {
                                            let mut v1764: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                            v1764
                                        } else {
                                            let backend_v1765: i32 = at_v1762.wrapping_add(15i32);
                                            let v1766: i32 = (backend_v21.clone().len() as i32);
                                            let backend_v1767: i32 = v1766.wrapping_sub(backend_v1765);
                                            let x_v1768: usize = ((backend_v1765) as usize);
                                            let backend_v1769: i32 = backend_v1765.wrapping_add(backend_v1767);
                                            let x_v1770: usize = ((backend_v1769) as usize);
                                            let backend_v1771: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v1768..x_v1770]);
                                            let v1772: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                            let v1773: bool = backend_v1771.starts_with(&*v1772);
                                            if v1773 {
                                                let v1774: i32 = (backend_v1771.clone().len() as i32);
                                                let backend_v1775: i32 = v1774.wrapping_sub(1i32);
                                                let x_v1776: usize = ((1i32) as usize);
                                                let backend_v1777: i32 = 1i32.wrapping_add(backend_v1775);
                                                let x_v1778: usize = ((backend_v1777) as usize);
                                                let tail_v1779: Rc<str> = Rc::<str>::from(&(backend_v1771)[x_v1776..x_v1778]);
                                                let backend_v1780: Option<usize> = tail_v1779.find(&*v1772);
                                                let x_v1781: Option<usize> = method3(backend_v1780);
                                                let mut v1782: Option<i32> = x_v1781.map(|x| v25(x));
                                                let close_v1784: i32 = v1782.unwrap_or(-1i32);
                                                let v1785: bool = close_v1784 < 0i32;
                                                if v1785 {
                                                    let mut v1786: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                    v1786
                                                } else {
                                                    let x_v1787: usize = ((0i32) as usize);
                                                    let x_v1788: usize = ((close_v1784) as usize);
                                                    let v1789: Rc<str> = Rc::<str>::from(&(tail_v1779)[x_v1787..x_v1788]);
                                                    v1789
                                                }
                                            } else {
                                                let i_v1791: i32 = 0i32;
                                                let backend_v1792: i32 = value_end_from_12(backend_v1771.clone(), i_v1791);
                                                let x_v1793: usize = ((0i32) as usize);
                                                let x_v1794: usize = ((backend_v1792) as usize);
                                                let backend_v1795: Rc<str> = Rc::<str>::from(&(backend_v1771)[x_v1793..x_v1794]);
                                                let v1796: Rc<str> = Rc::<str>::from((backend_v1795).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                                v1796
                                            }
                                        };
                                        let t_v1799: Rc<str> = Rc::<str>::from((backend_v1798).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                        let v1800: bool = t_v1799.starts_with(&*v66);
                                        let backend_v1814: i32 = if v1800 {
                                            let v1801: i32 = (t_v1799.clone().len() as i32);
                                            let backend_v1802: i32 = v1801.wrapping_sub(1i32);
                                            let x_v1803: usize = ((1i32) as usize);
                                            let backend_v1804: i32 = 1i32.wrapping_add(backend_v1802);
                                            let x_v1805: usize = ((backend_v1804) as usize);
                                            let body_v1806: Rc<str> = Rc::<str>::from(&(t_v1799)[x_v1803..x_v1805]);
                                            let i_v1807: i32 = 0i32;
                                            let acc_v1808: i32 = 0i32;
                                            let v1809: i32 = digits_from_7(body_v1806, i_v1807, acc_v1808);
                                            let v1810: i32 = v1809.wrapping_neg();
                                            v1810
                                        } else {
                                            let i_v1811: i32 = 0i32;
                                            let acc_v1812: i32 = 0i32;
                                            digits_from_7(t_v1799, i_v1811, acc_v1812)
                                        };
                                        let v1815: bool = backend_v1814 < 0i32;
                                        let b_v1821: Rc<str> = if v1815 {
                                            let backend_v1816: i32 = backend_v1814.wrapping_neg();
                                            let b_v1817: Rc<str> = Rc::<str>::from((backend_v1816).to_string());
                                            let v1819: Rc<str> = string_concat(&["(0 - ", &*b_v1817, ")"]);
                                            v1819
                                        } else {
                                            let v1820: Rc<str> = Rc::<str>::from((backend_v1814).to_string());
                                            v1820
                                        };
                                        let a_v1823: Rc<str> = string_concat(&["slow ", &*b_v1821, " "]);
                                        let v1824: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" duration = "); } LIT.with(|lit| lit.clone()) };
                                        let backend_v1825: Option<usize> = backend_v21.find(&*v1824);
                                        let x_v1826: Option<usize> = method3(backend_v1825);
                                        let mut v1827: Option<i32> = x_v1826.map(|x| v25(x));
                                        let at_v1829: i32 = v1827.unwrap_or(-1i32);
                                        let v1830: bool = at_v1829 < 0i32;
                                        let backend_v1865: Rc<str> = if v1830 {
                                            let mut v1831: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                            v1831
                                        } else {
                                            let backend_v1832: i32 = at_v1829.wrapping_add(12i32);
                                            let v1833: i32 = (backend_v21.clone().len() as i32);
                                            let backend_v1834: i32 = v1833.wrapping_sub(backend_v1832);
                                            let x_v1835: usize = ((backend_v1832) as usize);
                                            let backend_v1836: i32 = backend_v1832.wrapping_add(backend_v1834);
                                            let x_v1837: usize = ((backend_v1836) as usize);
                                            let backend_v1838: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v1835..x_v1837]);
                                            let v1839: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                            let v1840: bool = backend_v1838.starts_with(&*v1839);
                                            if v1840 {
                                                let v1841: i32 = (backend_v1838.clone().len() as i32);
                                                let backend_v1842: i32 = v1841.wrapping_sub(1i32);
                                                let x_v1843: usize = ((1i32) as usize);
                                                let backend_v1844: i32 = 1i32.wrapping_add(backend_v1842);
                                                let x_v1845: usize = ((backend_v1844) as usize);
                                                let tail_v1846: Rc<str> = Rc::<str>::from(&(backend_v1838)[x_v1843..x_v1845]);
                                                let backend_v1847: Option<usize> = tail_v1846.find(&*v1839);
                                                let x_v1848: Option<usize> = method3(backend_v1847);
                                                let mut v1849: Option<i32> = x_v1848.map(|x| v25(x));
                                                let close_v1851: i32 = v1849.unwrap_or(-1i32);
                                                let v1852: bool = close_v1851 < 0i32;
                                                if v1852 {
                                                    let mut v1853: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                    v1853
                                                } else {
                                                    let x_v1854: usize = ((0i32) as usize);
                                                    let x_v1855: usize = ((close_v1851) as usize);
                                                    let v1856: Rc<str> = Rc::<str>::from(&(tail_v1846)[x_v1854..x_v1855]);
                                                    v1856
                                                }
                                            } else {
                                                let i_v1858: i32 = 0i32;
                                                let backend_v1859: i32 = value_end_from_12(backend_v1838.clone(), i_v1858);
                                                let x_v1860: usize = ((0i32) as usize);
                                                let x_v1861: usize = ((backend_v1859) as usize);
                                                let backend_v1862: Rc<str> = Rc::<str>::from(&(backend_v1838)[x_v1860..x_v1861]);
                                                let v1863: Rc<str> = Rc::<str>::from((backend_v1862).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                                v1863
                                            }
                                        };
                                        let t_v1866: Rc<str> = Rc::<str>::from((backend_v1865).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                        let v1867: bool = t_v1866.starts_with(&*v66);
                                        let backend_v1881: i32 = if v1867 {
                                            let v1868: i32 = (t_v1866.clone().len() as i32);
                                            let backend_v1869: i32 = v1868.wrapping_sub(1i32);
                                            let x_v1870: usize = ((1i32) as usize);
                                            let backend_v1871: i32 = 1i32.wrapping_add(backend_v1869);
                                            let x_v1872: usize = ((backend_v1871) as usize);
                                            let body_v1873: Rc<str> = Rc::<str>::from(&(t_v1866)[x_v1870..x_v1872]);
                                            let i_v1874: i32 = 0i32;
                                            let acc_v1875: i32 = 0i32;
                                            let v1876: i32 = digits_from_7(body_v1873, i_v1874, acc_v1875);
                                            let v1877: i32 = v1876.wrapping_neg();
                                            v1877
                                        } else {
                                            let i_v1878: i32 = 0i32;
                                            let acc_v1879: i32 = 0i32;
                                            digits_from_7(t_v1866, i_v1878, acc_v1879)
                                        };
                                        let v1882: bool = backend_v1881 < 0i32;
                                        let b_v1888: Rc<str> = if v1882 {
                                            let backend_v1883: i32 = backend_v1881.wrapping_neg();
                                            let b_v1884: Rc<str> = Rc::<str>::from((backend_v1883).to_string());
                                            let v1886: Rc<str> = string_concat(&["(0 - ", &*b_v1884, ")"]);
                                            v1886
                                        } else {
                                            let v1887: Rc<str> = Rc::<str>::from((backend_v1881).to_string());
                                            v1887
                                        };
                                        let a_v1892: Rc<str> = string_concat(&[&*a_v1823, "(every_ms ", &*b_v1888, ") "]);
                                        let v1893: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" length = "); } LIT.with(|lit| lit.clone()) };
                                        let backend_v1894: Option<usize> = backend_v21.find(&*v1893);
                                        let x_v1895: Option<usize> = method3(backend_v1894);
                                        let mut v1896: Option<i32> = x_v1895.map(|x| v25(x));
                                        let v1898: i32 = v1896.unwrap_or(-1i32);
                                        let v1899: bool = v1898 >= 0i32;
                                        let b_v2372: Rc<str> = if v1899 {
                                            let backend_v1900: Option<usize> = backend_v21.find(&*v1893);
                                            let x_v1901: Option<usize> = method3(backend_v1900);
                                            let mut v1902: Option<i32> = x_v1901.map(|x| v25(x));
                                            let at_v1904: i32 = v1902.unwrap_or(-1i32);
                                            let v1905: bool = at_v1904 < 0i32;
                                            let backend_v1940: Rc<str> = if v1905 {
                                                let mut v1906: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                v1906
                                            } else {
                                                let backend_v1907: i32 = at_v1904.wrapping_add(10i32);
                                                let v1908: i32 = (backend_v21.clone().len() as i32);
                                                let backend_v1909: i32 = v1908.wrapping_sub(backend_v1907);
                                                let x_v1910: usize = ((backend_v1907) as usize);
                                                let backend_v1911: i32 = backend_v1907.wrapping_add(backend_v1909);
                                                let x_v1912: usize = ((backend_v1911) as usize);
                                                let backend_v1913: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v1910..x_v1912]);
                                                let v1914: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                                let v1915: bool = backend_v1913.starts_with(&*v1914);
                                                if v1915 {
                                                    let v1916: i32 = (backend_v1913.clone().len() as i32);
                                                    let backend_v1917: i32 = v1916.wrapping_sub(1i32);
                                                    let x_v1918: usize = ((1i32) as usize);
                                                    let backend_v1919: i32 = 1i32.wrapping_add(backend_v1917);
                                                    let x_v1920: usize = ((backend_v1919) as usize);
                                                    let tail_v1921: Rc<str> = Rc::<str>::from(&(backend_v1913)[x_v1918..x_v1920]);
                                                    let backend_v1922: Option<usize> = tail_v1921.find(&*v1914);
                                                    let x_v1923: Option<usize> = method3(backend_v1922);
                                                    let mut v1924: Option<i32> = x_v1923.map(|x| v25(x));
                                                    let close_v1926: i32 = v1924.unwrap_or(-1i32);
                                                    let v1927: bool = close_v1926 < 0i32;
                                                    if v1927 {
                                                        let mut v1928: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                        v1928
                                                    } else {
                                                        let x_v1929: usize = ((0i32) as usize);
                                                        let x_v1930: usize = ((close_v1926) as usize);
                                                        let v1931: Rc<str> = Rc::<str>::from(&(tail_v1921)[x_v1929..x_v1930]);
                                                        v1931
                                                    }
                                                } else {
                                                    let i_v1933: i32 = 0i32;
                                                    let backend_v1934: i32 = value_end_from_12(backend_v1913.clone(), i_v1933);
                                                    let x_v1935: usize = ((0i32) as usize);
                                                    let x_v1936: usize = ((backend_v1934) as usize);
                                                    let backend_v1937: Rc<str> = Rc::<str>::from(&(backend_v1913)[x_v1935..x_v1936]);
                                                    let v1938: Rc<str> = Rc::<str>::from((backend_v1937).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                                    v1938
                                                }
                                            };
                                            let t_v1941: Rc<str> = Rc::<str>::from((backend_v1940).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                            let v1942: bool = t_v1941.starts_with(&*v66);
                                            let backend_v1956: i32 = if v1942 {
                                                let v1943: i32 = (t_v1941.clone().len() as i32);
                                                let backend_v1944: i32 = v1943.wrapping_sub(1i32);
                                                let x_v1945: usize = ((1i32) as usize);
                                                let backend_v1946: i32 = 1i32.wrapping_add(backend_v1944);
                                                let x_v1947: usize = ((backend_v1946) as usize);
                                                let body_v1948: Rc<str> = Rc::<str>::from(&(t_v1941)[x_v1945..x_v1947]);
                                                let i_v1949: i32 = 0i32;
                                                let acc_v1950: i32 = 0i32;
                                                let v1951: i32 = digits_from_7(body_v1948, i_v1949, acc_v1950);
                                                let v1952: i32 = v1951.wrapping_neg();
                                                v1952
                                            } else {
                                                let i_v1953: i32 = 0i32;
                                                let acc_v1954: i32 = 0i32;
                                                digits_from_7(t_v1941, i_v1953, acc_v1954)
                                            };
                                            let v1957: bool = backend_v1956 < 0i32;
                                            let b_v1963: Rc<str> = if v1957 {
                                                let backend_v1958: i32 = backend_v1956.wrapping_neg();
                                                let b_v1959: Rc<str> = Rc::<str>::from((backend_v1958).to_string());
                                                let v1961: Rc<str> = string_concat(&["(0 - ", &*b_v1959, ")"]);
                                                v1961
                                            } else {
                                                let v1962: Rc<str> = Rc::<str>::from((backend_v1956).to_string());
                                                v1962
                                            };
                                            let len_v1965: Rc<str> = string_concat(&["(tiles ", &*b_v1963, ")"]);
                                            let v1966: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" spread = "); } LIT.with(|lit| lit.clone()) };
                                            let backend_v1967: Option<usize> = backend_v21.find(&*v1966);
                                            let x_v1968: Option<usize> = method3(backend_v1967);
                                            let mut v1969: Option<i32> = x_v1968.map(|x| v25(x));
                                            let at_v1971: i32 = v1969.unwrap_or(-1i32);
                                            let v1972: bool = at_v1971 < 0i32;
                                            let backend_v2007: Rc<str> = if v1972 {
                                                let mut v1973: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                v1973
                                            } else {
                                                let backend_v1974: i32 = at_v1971.wrapping_add(10i32);
                                                let v1975: i32 = (backend_v21.clone().len() as i32);
                                                let backend_v1976: i32 = v1975.wrapping_sub(backend_v1974);
                                                let x_v1977: usize = ((backend_v1974) as usize);
                                                let backend_v1978: i32 = backend_v1974.wrapping_add(backend_v1976);
                                                let x_v1979: usize = ((backend_v1978) as usize);
                                                let backend_v1980: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v1977..x_v1979]);
                                                let v1981: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                                let v1982: bool = backend_v1980.starts_with(&*v1981);
                                                if v1982 {
                                                    let v1983: i32 = (backend_v1980.clone().len() as i32);
                                                    let backend_v1984: i32 = v1983.wrapping_sub(1i32);
                                                    let x_v1985: usize = ((1i32) as usize);
                                                    let backend_v1986: i32 = 1i32.wrapping_add(backend_v1984);
                                                    let x_v1987: usize = ((backend_v1986) as usize);
                                                    let tail_v1988: Rc<str> = Rc::<str>::from(&(backend_v1980)[x_v1985..x_v1987]);
                                                    let backend_v1989: Option<usize> = tail_v1988.find(&*v1981);
                                                    let x_v1990: Option<usize> = method3(backend_v1989);
                                                    let mut v1991: Option<i32> = x_v1990.map(|x| v25(x));
                                                    let close_v1993: i32 = v1991.unwrap_or(-1i32);
                                                    let v1994: bool = close_v1993 < 0i32;
                                                    if v1994 {
                                                        let mut v1995: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                        v1995
                                                    } else {
                                                        let x_v1996: usize = ((0i32) as usize);
                                                        let x_v1997: usize = ((close_v1993) as usize);
                                                        let v1998: Rc<str> = Rc::<str>::from(&(tail_v1988)[x_v1996..x_v1997]);
                                                        v1998
                                                    }
                                                } else {
                                                    let i_v2000: i32 = 0i32;
                                                    let backend_v2001: i32 = value_end_from_12(backend_v1980.clone(), i_v2000);
                                                    let x_v2002: usize = ((0i32) as usize);
                                                    let x_v2003: usize = ((backend_v2001) as usize);
                                                    let backend_v2004: Rc<str> = Rc::<str>::from(&(backend_v1980)[x_v2002..x_v2003]);
                                                    let v2005: Rc<str> = Rc::<str>::from((backend_v2004).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                                    v2005
                                                }
                                            };
                                            let t_v2008: Rc<str> = Rc::<str>::from((backend_v2007).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                            let v2009: bool = t_v2008.starts_with(&*v66);
                                            let v2023: i32 = if v2009 {
                                                let v2010: i32 = (t_v2008.clone().len() as i32);
                                                let backend_v2011: i32 = v2010.wrapping_sub(1i32);
                                                let x_v2012: usize = ((1i32) as usize);
                                                let backend_v2013: i32 = 1i32.wrapping_add(backend_v2011);
                                                let x_v2014: usize = ((backend_v2013) as usize);
                                                let body_v2015: Rc<str> = Rc::<str>::from(&(t_v2008)[x_v2012..x_v2014]);
                                                let i_v2016: i32 = 0i32;
                                                let acc_v2017: i32 = 0i32;
                                                let v2018: i32 = digits_from_7(body_v2015, i_v2016, acc_v2017);
                                                let v2019: i32 = v2018.wrapping_neg();
                                                v2019
                                            } else {
                                                let i_v2020: i32 = 0i32;
                                                let acc_v2021: i32 = 0i32;
                                                digits_from_7(t_v2008, i_v2020, acc_v2021)
                                            };
                                            let v2024: bool = v2023 == 0i32;
                                            if v2024 {
                                                let v2026: Rc<str> = string_concat(&["(beam ", &*len_v1965, ")"]);
                                                v2026
                                            } else {
                                                let a_v2028: Rc<str> = string_concat(&["(wave ", &*len_v1965, " "]);
                                                let backend_v2029: Option<usize> = backend_v21.find(&*v1966);
                                                let x_v2030: Option<usize> = method3(backend_v2029);
                                                let mut v2031: Option<i32> = x_v2030.map(|x| v25(x));
                                                let at_v2033: i32 = v2031.unwrap_or(-1i32);
                                                let v2034: bool = at_v2033 < 0i32;
                                                let backend_v2069: Rc<str> = if v2034 {
                                                    let mut v2035: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                    v2035
                                                } else {
                                                    let backend_v2036: i32 = at_v2033.wrapping_add(10i32);
                                                    let v2037: i32 = (backend_v21.clone().len() as i32);
                                                    let backend_v2038: i32 = v2037.wrapping_sub(backend_v2036);
                                                    let x_v2039: usize = ((backend_v2036) as usize);
                                                    let backend_v2040: i32 = backend_v2036.wrapping_add(backend_v2038);
                                                    let x_v2041: usize = ((backend_v2040) as usize);
                                                    let backend_v2042: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v2039..x_v2041]);
                                                    let v2043: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                                    let v2044: bool = backend_v2042.starts_with(&*v2043);
                                                    if v2044 {
                                                        let v2045: i32 = (backend_v2042.clone().len() as i32);
                                                        let backend_v2046: i32 = v2045.wrapping_sub(1i32);
                                                        let x_v2047: usize = ((1i32) as usize);
                                                        let backend_v2048: i32 = 1i32.wrapping_add(backend_v2046);
                                                        let x_v2049: usize = ((backend_v2048) as usize);
                                                        let tail_v2050: Rc<str> = Rc::<str>::from(&(backend_v2042)[x_v2047..x_v2049]);
                                                        let backend_v2051: Option<usize> = tail_v2050.find(&*v2043);
                                                        let x_v2052: Option<usize> = method3(backend_v2051);
                                                        let mut v2053: Option<i32> = x_v2052.map(|x| v25(x));
                                                        let close_v2055: i32 = v2053.unwrap_or(-1i32);
                                                        let v2056: bool = close_v2055 < 0i32;
                                                        if v2056 {
                                                            let mut v2057: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                            v2057
                                                        } else {
                                                            let x_v2058: usize = ((0i32) as usize);
                                                            let x_v2059: usize = ((close_v2055) as usize);
                                                            let v2060: Rc<str> = Rc::<str>::from(&(tail_v2050)[x_v2058..x_v2059]);
                                                            v2060
                                                        }
                                                    } else {
                                                        let i_v2062: i32 = 0i32;
                                                        let backend_v2063: i32 = value_end_from_12(backend_v2042.clone(), i_v2062);
                                                        let x_v2064: usize = ((0i32) as usize);
                                                        let x_v2065: usize = ((backend_v2063) as usize);
                                                        let backend_v2066: Rc<str> = Rc::<str>::from(&(backend_v2042)[x_v2064..x_v2065]);
                                                        let v2067: Rc<str> = Rc::<str>::from((backend_v2066).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                                        v2067
                                                    }
                                                };
                                                let t_v2070: Rc<str> = Rc::<str>::from((backend_v2069).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                                let v2071: bool = t_v2070.starts_with(&*v66);
                                                let backend_v2085: i32 = if v2071 {
                                                    let v2072: i32 = (t_v2070.clone().len() as i32);
                                                    let backend_v2073: i32 = v2072.wrapping_sub(1i32);
                                                    let x_v2074: usize = ((1i32) as usize);
                                                    let backend_v2075: i32 = 1i32.wrapping_add(backend_v2073);
                                                    let x_v2076: usize = ((backend_v2075) as usize);
                                                    let body_v2077: Rc<str> = Rc::<str>::from(&(t_v2070)[x_v2074..x_v2076]);
                                                    let i_v2078: i32 = 0i32;
                                                    let acc_v2079: i32 = 0i32;
                                                    let v2080: i32 = digits_from_7(body_v2077, i_v2078, acc_v2079);
                                                    let v2081: i32 = v2080.wrapping_neg();
                                                    v2081
                                                } else {
                                                    let i_v2082: i32 = 0i32;
                                                    let acc_v2083: i32 = 0i32;
                                                    digits_from_7(t_v2070, i_v2082, acc_v2083)
                                                };
                                                let v2086: bool = backend_v2085 < 0i32;
                                                let b_v2092: Rc<str> = if v2086 {
                                                    let backend_v2087: i32 = backend_v2085.wrapping_neg();
                                                    let b_v2088: Rc<str> = Rc::<str>::from((backend_v2087).to_string());
                                                    let v2090: Rc<str> = string_concat(&["(0 - ", &*b_v2088, ")"]);
                                                    v2090
                                                } else {
                                                    let v2091: Rc<str> = Rc::<str>::from((backend_v2085).to_string());
                                                    v2091
                                                };
                                                let v2094: Rc<str> = string_concat(&[&*a_v2028, &*b_v2092, ")"]);
                                                v2094
                                            }
                                        } else {
                                            let v2096: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" radius = "); } LIT.with(|lit| lit.clone()) };
                                            let backend_v2097: Option<usize> = backend_v21.find(&*v2096);
                                            let x_v2098: Option<usize> = method3(backend_v2097);
                                            let mut v2099: Option<i32> = x_v2098.map(|x| v25(x));
                                            let v2101: i32 = v2099.unwrap_or(-1i32);
                                            let v2102: bool = v2101 >= 0i32;
                                            if v2102 {
                                                let backend_v2103: Option<usize> = backend_v21.find(&*v2096);
                                                let x_v2104: Option<usize> = method3(backend_v2103);
                                                let mut v2105: Option<i32> = x_v2104.map(|x| v25(x));
                                                let at_v2107: i32 = v2105.unwrap_or(-1i32);
                                                let v2108: bool = at_v2107 < 0i32;
                                                let backend_v2143: Rc<str> = if v2108 {
                                                    let mut v2109: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                    v2109
                                                } else {
                                                    let backend_v2110: i32 = at_v2107.wrapping_add(10i32);
                                                    let v2111: i32 = (backend_v21.clone().len() as i32);
                                                    let backend_v2112: i32 = v2111.wrapping_sub(backend_v2110);
                                                    let x_v2113: usize = ((backend_v2110) as usize);
                                                    let backend_v2114: i32 = backend_v2110.wrapping_add(backend_v2112);
                                                    let x_v2115: usize = ((backend_v2114) as usize);
                                                    let backend_v2116: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v2113..x_v2115]);
                                                    let v2117: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                                    let v2118: bool = backend_v2116.starts_with(&*v2117);
                                                    if v2118 {
                                                        let v2119: i32 = (backend_v2116.clone().len() as i32);
                                                        let backend_v2120: i32 = v2119.wrapping_sub(1i32);
                                                        let x_v2121: usize = ((1i32) as usize);
                                                        let backend_v2122: i32 = 1i32.wrapping_add(backend_v2120);
                                                        let x_v2123: usize = ((backend_v2122) as usize);
                                                        let tail_v2124: Rc<str> = Rc::<str>::from(&(backend_v2116)[x_v2121..x_v2123]);
                                                        let backend_v2125: Option<usize> = tail_v2124.find(&*v2117);
                                                        let x_v2126: Option<usize> = method3(backend_v2125);
                                                        let mut v2127: Option<i32> = x_v2126.map(|x| v25(x));
                                                        let close_v2129: i32 = v2127.unwrap_or(-1i32);
                                                        let v2130: bool = close_v2129 < 0i32;
                                                        if v2130 {
                                                            let mut v2131: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                            v2131
                                                        } else {
                                                            let x_v2132: usize = ((0i32) as usize);
                                                            let x_v2133: usize = ((close_v2129) as usize);
                                                            let v2134: Rc<str> = Rc::<str>::from(&(tail_v2124)[x_v2132..x_v2133]);
                                                            v2134
                                                        }
                                                    } else {
                                                        let i_v2136: i32 = 0i32;
                                                        let backend_v2137: i32 = value_end_from_12(backend_v2116.clone(), i_v2136);
                                                        let x_v2138: usize = ((0i32) as usize);
                                                        let x_v2139: usize = ((backend_v2137) as usize);
                                                        let backend_v2140: Rc<str> = Rc::<str>::from(&(backend_v2116)[x_v2138..x_v2139]);
                                                        let v2141: Rc<str> = Rc::<str>::from((backend_v2140).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                                        v2141
                                                    }
                                                };
                                                let t_v2144: Rc<str> = Rc::<str>::from((backend_v2143).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                                let v2145: bool = t_v2144.starts_with(&*v66);
                                                let backend_v2159: i32 = if v2145 {
                                                    let v2146: i32 = (t_v2144.clone().len() as i32);
                                                    let backend_v2147: i32 = v2146.wrapping_sub(1i32);
                                                    let x_v2148: usize = ((1i32) as usize);
                                                    let backend_v2149: i32 = 1i32.wrapping_add(backend_v2147);
                                                    let x_v2150: usize = ((backend_v2149) as usize);
                                                    let body_v2151: Rc<str> = Rc::<str>::from(&(t_v2144)[x_v2148..x_v2150]);
                                                    let i_v2152: i32 = 0i32;
                                                    let acc_v2153: i32 = 0i32;
                                                    let v2154: i32 = digits_from_7(body_v2151, i_v2152, acc_v2153);
                                                    let v2155: i32 = v2154.wrapping_neg();
                                                    v2155
                                                } else {
                                                    let i_v2156: i32 = 0i32;
                                                    let acc_v2157: i32 = 0i32;
                                                    digits_from_7(t_v2144, i_v2156, acc_v2157)
                                                };
                                                let v2160: bool = backend_v2159 < 0i32;
                                                let b_v2166: Rc<str> = if v2160 {
                                                    let backend_v2161: i32 = backend_v2159.wrapping_neg();
                                                    let b_v2162: Rc<str> = Rc::<str>::from((backend_v2161).to_string());
                                                    let v2164: Rc<str> = string_concat(&["(0 - ", &*b_v2162, ")"]);
                                                    v2164
                                                } else {
                                                    let v2165: Rc<str> = Rc::<str>::from((backend_v2159).to_string());
                                                    v2165
                                                };
                                                let radius_v2168: Rc<str> = string_concat(&["(tiles ", &*b_v2166, ")"]);
                                                let v2169: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" target = "); } LIT.with(|lit| lit.clone()) };
                                                let backend_v2170: Option<usize> = backend_v21.find(&*v2169);
                                                let x_v2171: Option<usize> = method3(backend_v2170);
                                                let mut v2172: Option<i32> = x_v2171.map(|x| v25(x));
                                                let at_v2174: i32 = v2172.unwrap_or(-1i32);
                                                let v2175: bool = at_v2174 < 0i32;
                                                let v2210: Rc<str> = if v2175 {
                                                    let mut v2176: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                    v2176
                                                } else {
                                                    let backend_v2177: i32 = at_v2174.wrapping_add(10i32);
                                                    let v2178: i32 = (backend_v21.clone().len() as i32);
                                                    let backend_v2179: i32 = v2178.wrapping_sub(backend_v2177);
                                                    let x_v2180: usize = ((backend_v2177) as usize);
                                                    let backend_v2181: i32 = backend_v2177.wrapping_add(backend_v2179);
                                                    let x_v2182: usize = ((backend_v2181) as usize);
                                                    let backend_v2183: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v2180..x_v2182]);
                                                    let v2184: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                                    let v2185: bool = backend_v2183.starts_with(&*v2184);
                                                    if v2185 {
                                                        let v2186: i32 = (backend_v2183.clone().len() as i32);
                                                        let backend_v2187: i32 = v2186.wrapping_sub(1i32);
                                                        let x_v2188: usize = ((1i32) as usize);
                                                        let backend_v2189: i32 = 1i32.wrapping_add(backend_v2187);
                                                        let x_v2190: usize = ((backend_v2189) as usize);
                                                        let tail_v2191: Rc<str> = Rc::<str>::from(&(backend_v2183)[x_v2188..x_v2190]);
                                                        let backend_v2192: Option<usize> = tail_v2191.find(&*v2184);
                                                        let x_v2193: Option<usize> = method3(backend_v2192);
                                                        let mut v2194: Option<i32> = x_v2193.map(|x| v25(x));
                                                        let close_v2196: i32 = v2194.unwrap_or(-1i32);
                                                        let v2197: bool = close_v2196 < 0i32;
                                                        if v2197 {
                                                            let mut v2198: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                            v2198
                                                        } else {
                                                            let x_v2199: usize = ((0i32) as usize);
                                                            let x_v2200: usize = ((close_v2196) as usize);
                                                            let v2201: Rc<str> = Rc::<str>::from(&(tail_v2191)[x_v2199..x_v2200]);
                                                            v2201
                                                        }
                                                    } else {
                                                        let i_v2203: i32 = 0i32;
                                                        let backend_v2204: i32 = value_end_from_12(backend_v2183.clone(), i_v2203);
                                                        let x_v2205: usize = ((0i32) as usize);
                                                        let x_v2206: usize = ((backend_v2204) as usize);
                                                        let backend_v2207: Rc<str> = Rc::<str>::from(&(backend_v2183)[x_v2205..x_v2206]);
                                                        let v2208: Rc<str> = Rc::<str>::from((backend_v2207).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                                        v2208
                                                    }
                                                };
                                                let v2211: bool = &*v2210 == "true";
                                                let mut v2219: bool = if v2211 {
                                                    true
                                                } else {
                                                    let v2212: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" range = "); } LIT.with(|lit| lit.clone()) };
                                                    let backend_v2213: Option<usize> = backend_v21.find(&*v2212);
                                                    let x_v2214: Option<usize> = method3(backend_v2213);
                                                    let mut v2215: Option<i32> = x_v2214.map(|x| v25(x));
                                                    let v2217: i32 = v2215.unwrap_or(-1i32);
                                                    let v2218: bool = v2217 >= 0i32;
                                                    v2218
                                                };
                                                if v2219 {
                                                    let v2220: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" range = "); } LIT.with(|lit| lit.clone()) };
                                                    let backend_v2221: Option<usize> = backend_v21.find(&*v2220);
                                                    let x_v2222: Option<usize> = method3(backend_v2221);
                                                    let mut v2223: Option<i32> = x_v2222.map(|x| v25(x));
                                                    let at_v2225: i32 = v2223.unwrap_or(-1i32);
                                                    let v2226: bool = at_v2225 < 0i32;
                                                    let backend_v2261: Rc<str> = if v2226 {
                                                        let mut v2227: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                        v2227
                                                    } else {
                                                        let backend_v2228: i32 = at_v2225.wrapping_add(9i32);
                                                        let v2229: i32 = (backend_v21.clone().len() as i32);
                                                        let backend_v2230: i32 = v2229.wrapping_sub(backend_v2228);
                                                        let x_v2231: usize = ((backend_v2228) as usize);
                                                        let backend_v2232: i32 = backend_v2228.wrapping_add(backend_v2230);
                                                        let x_v2233: usize = ((backend_v2232) as usize);
                                                        let backend_v2234: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v2231..x_v2233]);
                                                        let v2235: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                                        let v2236: bool = backend_v2234.starts_with(&*v2235);
                                                        if v2236 {
                                                            let v2237: i32 = (backend_v2234.clone().len() as i32);
                                                            let backend_v2238: i32 = v2237.wrapping_sub(1i32);
                                                            let x_v2239: usize = ((1i32) as usize);
                                                            let backend_v2240: i32 = 1i32.wrapping_add(backend_v2238);
                                                            let x_v2241: usize = ((backend_v2240) as usize);
                                                            let tail_v2242: Rc<str> = Rc::<str>::from(&(backend_v2234)[x_v2239..x_v2241]);
                                                            let backend_v2243: Option<usize> = tail_v2242.find(&*v2235);
                                                            let x_v2244: Option<usize> = method3(backend_v2243);
                                                            let mut v2245: Option<i32> = x_v2244.map(|x| v25(x));
                                                            let close_v2247: i32 = v2245.unwrap_or(-1i32);
                                                            let v2248: bool = close_v2247 < 0i32;
                                                            if v2248 {
                                                                let mut v2249: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                                v2249
                                                            } else {
                                                                let x_v2250: usize = ((0i32) as usize);
                                                                let x_v2251: usize = ((close_v2247) as usize);
                                                                let v2252: Rc<str> = Rc::<str>::from(&(tail_v2242)[x_v2250..x_v2251]);
                                                                v2252
                                                            }
                                                        } else {
                                                            let i_v2254: i32 = 0i32;
                                                            let backend_v2255: i32 = value_end_from_12(backend_v2234.clone(), i_v2254);
                                                            let x_v2256: usize = ((0i32) as usize);
                                                            let x_v2257: usize = ((backend_v2255) as usize);
                                                            let backend_v2258: Rc<str> = Rc::<str>::from(&(backend_v2234)[x_v2256..x_v2257]);
                                                            let v2259: Rc<str> = Rc::<str>::from((backend_v2258).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                                            v2259
                                                        }
                                                    };
                                                    let t_v2262: Rc<str> = Rc::<str>::from((backend_v2261).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                                    let v2263: bool = t_v2262.starts_with(&*v66);
                                                    let backend_v2277: i32 = if v2263 {
                                                        let v2264: i32 = (t_v2262.clone().len() as i32);
                                                        let backend_v2265: i32 = v2264.wrapping_sub(1i32);
                                                        let x_v2266: usize = ((1i32) as usize);
                                                        let backend_v2267: i32 = 1i32.wrapping_add(backend_v2265);
                                                        let x_v2268: usize = ((backend_v2267) as usize);
                                                        let body_v2269: Rc<str> = Rc::<str>::from(&(t_v2262)[x_v2266..x_v2268]);
                                                        let i_v2270: i32 = 0i32;
                                                        let acc_v2271: i32 = 0i32;
                                                        let v2272: i32 = digits_from_7(body_v2269, i_v2270, acc_v2271);
                                                        let v2273: i32 = v2272.wrapping_neg();
                                                        v2273
                                                    } else {
                                                        let i_v2274: i32 = 0i32;
                                                        let acc_v2275: i32 = 0i32;
                                                        digits_from_7(t_v2262, i_v2274, acc_v2275)
                                                    };
                                                    let v2278: bool = backend_v2277 < 0i32;
                                                    let b_v2284: Rc<str> = if v2278 {
                                                        let backend_v2279: i32 = backend_v2277.wrapping_neg();
                                                        let b_v2280: Rc<str> = Rc::<str>::from((backend_v2279).to_string());
                                                        let v2282: Rc<str> = string_concat(&["(0 - ", &*b_v2280, ")"]);
                                                        v2282
                                                    } else {
                                                        let v2283: Rc<str> = Rc::<str>::from((backend_v2277).to_string());
                                                        v2283
                                                    };
                                                    let v2290: Rc<str> = string_concat(&["(burst (tiles ", &*b_v2284, ") ", &*radius_v2168, ")"]);
                                                    v2290
                                                } else {
                                                    let v2292: Rc<str> = string_concat(&["(ring ", &*radius_v2168, ")"]);
                                                    v2292
                                                }
                                            } else {
                                                let v2294: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" range = "); } LIT.with(|lit| lit.clone()) };
                                                let backend_v2295: Option<usize> = backend_v21.find(&*v2294);
                                                let x_v2296: Option<usize> = method3(backend_v2295);
                                                let mut v2297: Option<i32> = x_v2296.map(|x| v25(x));
                                                let v2299: i32 = v2297.unwrap_or(-1i32);
                                                let v2300: bool = v2299 >= 0i32;
                                                if v2300 {
                                                    let backend_v2301: Option<usize> = backend_v21.find(&*v2294);
                                                    let x_v2302: Option<usize> = method3(backend_v2301);
                                                    let mut v2303: Option<i32> = x_v2302.map(|x| v25(x));
                                                    let at_v2305: i32 = v2303.unwrap_or(-1i32);
                                                    let v2306: bool = at_v2305 < 0i32;
                                                    let backend_v2341: Rc<str> = if v2306 {
                                                        let mut v2307: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                        v2307
                                                    } else {
                                                        let backend_v2308: i32 = at_v2305.wrapping_add(9i32);
                                                        let v2309: i32 = (backend_v21.clone().len() as i32);
                                                        let backend_v2310: i32 = v2309.wrapping_sub(backend_v2308);
                                                        let x_v2311: usize = ((backend_v2308) as usize);
                                                        let backend_v2312: i32 = backend_v2308.wrapping_add(backend_v2310);
                                                        let x_v2313: usize = ((backend_v2312) as usize);
                                                        let backend_v2314: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v2311..x_v2313]);
                                                        let v2315: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                                        let v2316: bool = backend_v2314.starts_with(&*v2315);
                                                        if v2316 {
                                                            let v2317: i32 = (backend_v2314.clone().len() as i32);
                                                            let backend_v2318: i32 = v2317.wrapping_sub(1i32);
                                                            let x_v2319: usize = ((1i32) as usize);
                                                            let backend_v2320: i32 = 1i32.wrapping_add(backend_v2318);
                                                            let x_v2321: usize = ((backend_v2320) as usize);
                                                            let tail_v2322: Rc<str> = Rc::<str>::from(&(backend_v2314)[x_v2319..x_v2321]);
                                                            let backend_v2323: Option<usize> = tail_v2322.find(&*v2315);
                                                            let x_v2324: Option<usize> = method3(backend_v2323);
                                                            let mut v2325: Option<i32> = x_v2324.map(|x| v25(x));
                                                            let close_v2327: i32 = v2325.unwrap_or(-1i32);
                                                            let v2328: bool = close_v2327 < 0i32;
                                                            if v2328 {
                                                                let mut v2329: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                                v2329
                                                            } else {
                                                                let x_v2330: usize = ((0i32) as usize);
                                                                let x_v2331: usize = ((close_v2327) as usize);
                                                                let v2332: Rc<str> = Rc::<str>::from(&(tail_v2322)[x_v2330..x_v2331]);
                                                                v2332
                                                            }
                                                        } else {
                                                            let i_v2334: i32 = 0i32;
                                                            let backend_v2335: i32 = value_end_from_12(backend_v2314.clone(), i_v2334);
                                                            let x_v2336: usize = ((0i32) as usize);
                                                            let x_v2337: usize = ((backend_v2335) as usize);
                                                            let backend_v2338: Rc<str> = Rc::<str>::from(&(backend_v2314)[x_v2336..x_v2337]);
                                                            let v2339: Rc<str> = Rc::<str>::from((backend_v2338).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                                            v2339
                                                        }
                                                    };
                                                    let t_v2342: Rc<str> = Rc::<str>::from((backend_v2341).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                                    let v2343: bool = t_v2342.starts_with(&*v66);
                                                    let backend_v2357: i32 = if v2343 {
                                                        let v2344: i32 = (t_v2342.clone().len() as i32);
                                                        let backend_v2345: i32 = v2344.wrapping_sub(1i32);
                                                        let x_v2346: usize = ((1i32) as usize);
                                                        let backend_v2347: i32 = 1i32.wrapping_add(backend_v2345);
                                                        let x_v2348: usize = ((backend_v2347) as usize);
                                                        let body_v2349: Rc<str> = Rc::<str>::from(&(t_v2342)[x_v2346..x_v2348]);
                                                        let i_v2350: i32 = 0i32;
                                                        let acc_v2351: i32 = 0i32;
                                                        let v2352: i32 = digits_from_7(body_v2349, i_v2350, acc_v2351);
                                                        let v2353: i32 = v2352.wrapping_neg();
                                                        v2353
                                                    } else {
                                                        let i_v2354: i32 = 0i32;
                                                        let acc_v2355: i32 = 0i32;
                                                        digits_from_7(t_v2342, i_v2354, acc_v2355)
                                                    };
                                                    let v2358: bool = backend_v2357 < 0i32;
                                                    let b_v2364: Rc<str> = if v2358 {
                                                        let backend_v2359: i32 = backend_v2357.wrapping_neg();
                                                        let b_v2360: Rc<str> = Rc::<str>::from((backend_v2359).to_string());
                                                        let v2362: Rc<str> = string_concat(&["(0 - ", &*b_v2360, ")"]);
                                                        v2362
                                                    } else {
                                                        let v2363: Rc<str> = Rc::<str>::from((backend_v2357).to_string());
                                                        v2363
                                                    };
                                                    let v2368: Rc<str> = string_concat(&["(missile (tiles ", &*b_v2364, "))"]);
                                                    v2368
                                                } else {
                                                    let v2369: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Melee"); } LIT.with(|lit| lit.clone()) };
                                                    v2369
                                                }
                                            }
                                        };
                                        let v2373: Rc<str> = string_concat(&[&*a_v1892, &*b_v2372]);
                                        v2373
                                    } else {
                                        let v2375: Rc<str> = string_concat(&["unsupported_move \"", &*name, "\""]);
                                        v2375
                                    }
                                }
                            }
                        };
                        let v2381: Rc<str> = string_concat(&[&*a_v157, &*b_v2379, ")"]);
                        v2381
                    }
                    US0::US0_Defense => {
                        let v2382: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" interval = "); } LIT.with(|lit| lit.clone()) };
                        let backend_v2383: Option<usize> = backend_v21.find(&*v2382);
                        let x_v2384: Option<usize> = method3(backend_v2383);
                        let mut v2385: Rc<dyn Fn((usize)) -> i32> = closure0();
                        let mut v2386: Option<i32> = x_v2384.map(|x| v2385(x));
                        let at_v2388: i32 = v2386.unwrap_or(-1i32);
                        let mut v2389: bool = at_v2388 < 0i32;
                        let backend_v2424: Rc<str> = if v2389 {
                            let mut v2390: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                            v2390
                        } else {
                            let backend_v2391: i32 = at_v2388.wrapping_add(12i32);
                            let v2392: i32 = (backend_v21.clone().len() as i32);
                            let backend_v2393: i32 = v2392.wrapping_sub(backend_v2391);
                            let x_v2394: usize = ((backend_v2391) as usize);
                            let backend_v2395: i32 = backend_v2391.wrapping_add(backend_v2393);
                            let x_v2396: usize = ((backend_v2395) as usize);
                            let backend_v2397: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v2394..x_v2396]);
                            let v2398: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                            let v2399: bool = backend_v2397.starts_with(&*v2398);
                            if v2399 {
                                let v2400: i32 = (backend_v2397.clone().len() as i32);
                                let backend_v2401: i32 = v2400.wrapping_sub(1i32);
                                let x_v2402: usize = ((1i32) as usize);
                                let backend_v2403: i32 = 1i32.wrapping_add(backend_v2401);
                                let x_v2404: usize = ((backend_v2403) as usize);
                                let tail_v2405: Rc<str> = Rc::<str>::from(&(backend_v2397)[x_v2402..x_v2404]);
                                let backend_v2406: Option<usize> = tail_v2405.find(&*v2398);
                                let x_v2407: Option<usize> = method3(backend_v2406);
                                let mut v2408: Option<i32> = x_v2407.map(|x| v2385(x));
                                let close_v2410: i32 = v2408.unwrap_or(-1i32);
                                let v2411: bool = close_v2410 < 0i32;
                                if v2411 {
                                    let mut v2412: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                    v2412
                                } else {
                                    let x_v2413: usize = ((0i32) as usize);
                                    let x_v2414: usize = ((close_v2410) as usize);
                                    let v2415: Rc<str> = Rc::<str>::from(&(tail_v2405)[x_v2413..x_v2414]);
                                    v2415
                                }
                            } else {
                                let i_v2417: i32 = 0i32;
                                let backend_v2418: i32 = value_end_from_12(backend_v2397.clone(), i_v2417);
                                let x_v2419: usize = ((0i32) as usize);
                                let x_v2420: usize = ((backend_v2418) as usize);
                                let backend_v2421: Rc<str> = Rc::<str>::from(&(backend_v2397)[x_v2419..x_v2420]);
                                let v2422: Rc<str> = Rc::<str>::from((backend_v2421).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                v2422
                            }
                        };
                        let t_v2425: Rc<str> = Rc::<str>::from((backend_v2424).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                        let v2426: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
                        let v2427: bool = t_v2425.starts_with(&*v2426);
                        let backend_v2441: i32 = if v2427 {
                            let v2428: i32 = (t_v2425.clone().len() as i32);
                            let backend_v2429: i32 = v2428.wrapping_sub(1i32);
                            let x_v2430: usize = ((1i32) as usize);
                            let backend_v2431: i32 = 1i32.wrapping_add(backend_v2429);
                            let x_v2432: usize = ((backend_v2431) as usize);
                            let body_v2433: Rc<str> = Rc::<str>::from(&(t_v2425)[x_v2430..x_v2432]);
                            let i_v2434: i32 = 0i32;
                            let acc_v2435: i32 = 0i32;
                            let v2436: i32 = digits_from_7(body_v2433, i_v2434, acc_v2435);
                            let v2437: i32 = v2436.wrapping_neg();
                            v2437
                        } else {
                            let i_v2438: i32 = 0i32;
                            let acc_v2439: i32 = 0i32;
                            digits_from_7(t_v2425, i_v2438, acc_v2439)
                        };
                        let v2442: bool = backend_v2441 < 0i32;
                        let a_v2448: Rc<str> = if v2442 {
                            let backend_v2443: i32 = backend_v2441.wrapping_neg();
                            let b_v2444: Rc<str> = Rc::<str>::from((backend_v2443).to_string());
                            let v2446: Rc<str> = string_concat(&["(0 - ", &*b_v2444, ")"]);
                            v2446
                        } else {
                            let v2447: Rc<str> = Rc::<str>::from((backend_v2441).to_string());
                            v2447
                        };
                        let a_v2449: Rc<str> = string_concat(&[&*a_v2448, " "]);
                        let v2450: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" chance = "); } LIT.with(|lit| lit.clone()) };
                        let backend_v2451: Option<usize> = backend_v21.find(&*v2450);
                        let x_v2452: Option<usize> = method3(backend_v2451);
                        let mut v2453: Option<i32> = x_v2452.map(|x| v2385(x));
                        let at_v2455: i32 = v2453.unwrap_or(-1i32);
                        let v2456: bool = at_v2455 < 0i32;
                        let backend_v2491: Rc<str> = if v2456 {
                            let mut v2457: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                            v2457
                        } else {
                            let backend_v2458: i32 = at_v2455.wrapping_add(10i32);
                            let v2459: i32 = (backend_v21.clone().len() as i32);
                            let backend_v2460: i32 = v2459.wrapping_sub(backend_v2458);
                            let x_v2461: usize = ((backend_v2458) as usize);
                            let backend_v2462: i32 = backend_v2458.wrapping_add(backend_v2460);
                            let x_v2463: usize = ((backend_v2462) as usize);
                            let backend_v2464: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v2461..x_v2463]);
                            let v2465: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                            let v2466: bool = backend_v2464.starts_with(&*v2465);
                            if v2466 {
                                let v2467: i32 = (backend_v2464.clone().len() as i32);
                                let backend_v2468: i32 = v2467.wrapping_sub(1i32);
                                let x_v2469: usize = ((1i32) as usize);
                                let backend_v2470: i32 = 1i32.wrapping_add(backend_v2468);
                                let x_v2471: usize = ((backend_v2470) as usize);
                                let tail_v2472: Rc<str> = Rc::<str>::from(&(backend_v2464)[x_v2469..x_v2471]);
                                let backend_v2473: Option<usize> = tail_v2472.find(&*v2465);
                                let x_v2474: Option<usize> = method3(backend_v2473);
                                let mut v2475: Option<i32> = x_v2474.map(|x| v2385(x));
                                let close_v2477: i32 = v2475.unwrap_or(-1i32);
                                let v2478: bool = close_v2477 < 0i32;
                                if v2478 {
                                    let mut v2479: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                    v2479
                                } else {
                                    let x_v2480: usize = ((0i32) as usize);
                                    let x_v2481: usize = ((close_v2477) as usize);
                                    let v2482: Rc<str> = Rc::<str>::from(&(tail_v2472)[x_v2480..x_v2481]);
                                    v2482
                                }
                            } else {
                                let i_v2484: i32 = 0i32;
                                let backend_v2485: i32 = value_end_from_12(backend_v2464.clone(), i_v2484);
                                let x_v2486: usize = ((0i32) as usize);
                                let x_v2487: usize = ((backend_v2485) as usize);
                                let backend_v2488: Rc<str> = Rc::<str>::from(&(backend_v2464)[x_v2486..x_v2487]);
                                let v2489: Rc<str> = Rc::<str>::from((backend_v2488).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                v2489
                            }
                        };
                        let t_v2492: Rc<str> = Rc::<str>::from((backend_v2491).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                        let v2493: bool = t_v2492.starts_with(&*v2426);
                        let backend_v2507: i32 = if v2493 {
                            let v2494: i32 = (t_v2492.clone().len() as i32);
                            let backend_v2495: i32 = v2494.wrapping_sub(1i32);
                            let x_v2496: usize = ((1i32) as usize);
                            let backend_v2497: i32 = 1i32.wrapping_add(backend_v2495);
                            let x_v2498: usize = ((backend_v2497) as usize);
                            let body_v2499: Rc<str> = Rc::<str>::from(&(t_v2492)[x_v2496..x_v2498]);
                            let i_v2500: i32 = 0i32;
                            let acc_v2501: i32 = 0i32;
                            let v2502: i32 = digits_from_7(body_v2499, i_v2500, acc_v2501);
                            let v2503: i32 = v2502.wrapping_neg();
                            v2503
                        } else {
                            let i_v2504: i32 = 0i32;
                            let acc_v2505: i32 = 0i32;
                            digits_from_7(t_v2492, i_v2504, acc_v2505)
                        };
                        let v2508: bool = backend_v2507 < 0i32;
                        let b_v2514: Rc<str> = if v2508 {
                            let backend_v2509: i32 = backend_v2507.wrapping_neg();
                            let b_v2510: Rc<str> = Rc::<str>::from((backend_v2509).to_string());
                            let v2512: Rc<str> = string_concat(&["(0 - ", &*b_v2510, ")"]);
                            v2512
                        } else {
                            let v2513: Rc<str> = Rc::<str>::from((backend_v2507).to_string());
                            v2513
                        };
                        let a_v2517: Rc<str> = string_concat(&["defense_at ", &*a_v2449, &*b_v2514, " ("]);
                        let v2518: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" name = "); } LIT.with(|lit| lit.clone()) };
                        let backend_v2519: Option<usize> = backend_v21.find(&*v2518);
                        let x_v2520: Option<usize> = method3(backend_v2519);
                        let mut v2521: Option<i32> = x_v2520.map(|x| v2385(x));
                        let at_v2523: i32 = v2521.unwrap_or(-1i32);
                        let v2524: bool = at_v2523 < 0i32;
                        let v2559: Rc<str> = if v2524 {
                            let mut v2525: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                            v2525
                        } else {
                            let backend_v2526: i32 = at_v2523.wrapping_add(8i32);
                            let v2527: i32 = (backend_v21.clone().len() as i32);
                            let backend_v2528: i32 = v2527.wrapping_sub(backend_v2526);
                            let x_v2529: usize = ((backend_v2526) as usize);
                            let backend_v2530: i32 = backend_v2526.wrapping_add(backend_v2528);
                            let x_v2531: usize = ((backend_v2530) as usize);
                            let backend_v2532: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v2529..x_v2531]);
                            let v2533: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                            let v2534: bool = backend_v2532.starts_with(&*v2533);
                            if v2534 {
                                let v2535: i32 = (backend_v2532.clone().len() as i32);
                                let backend_v2536: i32 = v2535.wrapping_sub(1i32);
                                let x_v2537: usize = ((1i32) as usize);
                                let backend_v2538: i32 = 1i32.wrapping_add(backend_v2536);
                                let x_v2539: usize = ((backend_v2538) as usize);
                                let tail_v2540: Rc<str> = Rc::<str>::from(&(backend_v2532)[x_v2537..x_v2539]);
                                let backend_v2541: Option<usize> = tail_v2540.find(&*v2533);
                                let x_v2542: Option<usize> = method3(backend_v2541);
                                let mut v2543: Option<i32> = x_v2542.map(|x| v2385(x));
                                let close_v2545: i32 = v2543.unwrap_or(-1i32);
                                let v2546: bool = close_v2545 < 0i32;
                                if v2546 {
                                    let mut v2547: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                    v2547
                                } else {
                                    let x_v2548: usize = ((0i32) as usize);
                                    let x_v2549: usize = ((close_v2545) as usize);
                                    let v2550: Rc<str> = Rc::<str>::from(&(tail_v2540)[x_v2548..x_v2549]);
                                    v2550
                                }
                            } else {
                                let i_v2552: i32 = 0i32;
                                let backend_v2553: i32 = value_end_from_12(backend_v2532.clone(), i_v2552);
                                let x_v2554: usize = ((0i32) as usize);
                                let x_v2555: usize = ((backend_v2553) as usize);
                                let backend_v2556: Rc<str> = Rc::<str>::from(&(backend_v2532)[x_v2554..x_v2555]);
                                let v2557: Rc<str> = Rc::<str>::from((backend_v2556).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                v2557
                            }
                        };
                        let v2560: bool = &*v2559 == "combat";
                        let v2604: bool = if v2560 {
                            let v2561: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" type = "); } LIT.with(|lit| lit.clone()) };
                            let backend_v2562: Option<usize> = backend_v21.find(&*v2561);
                            let x_v2563: Option<usize> = method3(backend_v2562);
                            let mut v2564: Option<i32> = x_v2563.map(|x| v2385(x));
                            let at_v2566: i32 = v2564.unwrap_or(-1i32);
                            let v2567: bool = at_v2566 < 0i32;
                            let v2602: Rc<str> = if v2567 {
                                let mut v2568: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                v2568
                            } else {
                                let backend_v2569: i32 = at_v2566.wrapping_add(8i32);
                                let v2570: i32 = (backend_v21.clone().len() as i32);
                                let backend_v2571: i32 = v2570.wrapping_sub(backend_v2569);
                                let x_v2572: usize = ((backend_v2569) as usize);
                                let backend_v2573: i32 = backend_v2569.wrapping_add(backend_v2571);
                                let x_v2574: usize = ((backend_v2573) as usize);
                                let backend_v2575: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v2572..x_v2574]);
                                let v2576: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                let v2577: bool = backend_v2575.starts_with(&*v2576);
                                if v2577 {
                                    let v2578: i32 = (backend_v2575.clone().len() as i32);
                                    let backend_v2579: i32 = v2578.wrapping_sub(1i32);
                                    let x_v2580: usize = ((1i32) as usize);
                                    let backend_v2581: i32 = 1i32.wrapping_add(backend_v2579);
                                    let x_v2582: usize = ((backend_v2581) as usize);
                                    let tail_v2583: Rc<str> = Rc::<str>::from(&(backend_v2575)[x_v2580..x_v2582]);
                                    let backend_v2584: Option<usize> = tail_v2583.find(&*v2576);
                                    let x_v2585: Option<usize> = method3(backend_v2584);
                                    let mut v2586: Option<i32> = x_v2585.map(|x| v2385(x));
                                    let close_v2588: i32 = v2586.unwrap_or(-1i32);
                                    let v2589: bool = close_v2588 < 0i32;
                                    if v2589 {
                                        let mut v2590: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                        v2590
                                    } else {
                                        let x_v2591: usize = ((0i32) as usize);
                                        let x_v2592: usize = ((close_v2588) as usize);
                                        let v2593: Rc<str> = Rc::<str>::from(&(tail_v2583)[x_v2591..x_v2592]);
                                        v2593
                                    }
                                } else {
                                    let i_v2595: i32 = 0i32;
                                    let backend_v2596: i32 = value_end_from_12(backend_v2575.clone(), i_v2595);
                                    let x_v2597: usize = ((0i32) as usize);
                                    let x_v2598: usize = ((backend_v2596) as usize);
                                    let backend_v2599: Rc<str> = Rc::<str>::from(&(backend_v2575)[x_v2597..x_v2598]);
                                    let v2600: Rc<str> = Rc::<str>::from((backend_v2599).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                    v2600
                                }
                            };
                            let v2603: bool = &*v2602 == "COMBAT_HEALING";
                            v2603
                        } else {
                            false
                        };
                        let b_v3091: Rc<str> = if v2604 {
                            let v2605: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" minDamage = "); } LIT.with(|lit| lit.clone()) };
                            let backend_v2606: Option<usize> = backend_v21.find(&*v2605);
                            let x_v2607: Option<usize> = method3(backend_v2606);
                            let mut v2608: Option<i32> = x_v2607.map(|x| v2385(x));
                            let at_v2610: i32 = v2608.unwrap_or(-1i32);
                            let v2611: bool = at_v2610 < 0i32;
                            let backend_v2646: Rc<str> = if v2611 {
                                let mut v2612: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                v2612
                            } else {
                                let backend_v2613: i32 = at_v2610.wrapping_add(13i32);
                                let v2614: i32 = (backend_v21.clone().len() as i32);
                                let backend_v2615: i32 = v2614.wrapping_sub(backend_v2613);
                                let x_v2616: usize = ((backend_v2613) as usize);
                                let backend_v2617: i32 = backend_v2613.wrapping_add(backend_v2615);
                                let x_v2618: usize = ((backend_v2617) as usize);
                                let backend_v2619: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v2616..x_v2618]);
                                let v2620: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                let v2621: bool = backend_v2619.starts_with(&*v2620);
                                if v2621 {
                                    let v2622: i32 = (backend_v2619.clone().len() as i32);
                                    let backend_v2623: i32 = v2622.wrapping_sub(1i32);
                                    let x_v2624: usize = ((1i32) as usize);
                                    let backend_v2625: i32 = 1i32.wrapping_add(backend_v2623);
                                    let x_v2626: usize = ((backend_v2625) as usize);
                                    let tail_v2627: Rc<str> = Rc::<str>::from(&(backend_v2619)[x_v2624..x_v2626]);
                                    let backend_v2628: Option<usize> = tail_v2627.find(&*v2620);
                                    let x_v2629: Option<usize> = method3(backend_v2628);
                                    let mut v2630: Option<i32> = x_v2629.map(|x| v2385(x));
                                    let close_v2632: i32 = v2630.unwrap_or(-1i32);
                                    let v2633: bool = close_v2632 < 0i32;
                                    if v2633 {
                                        let mut v2634: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                        v2634
                                    } else {
                                        let x_v2635: usize = ((0i32) as usize);
                                        let x_v2636: usize = ((close_v2632) as usize);
                                        let v2637: Rc<str> = Rc::<str>::from(&(tail_v2627)[x_v2635..x_v2636]);
                                        v2637
                                    }
                                } else {
                                    let i_v2639: i32 = 0i32;
                                    let backend_v2640: i32 = value_end_from_12(backend_v2619.clone(), i_v2639);
                                    let x_v2641: usize = ((0i32) as usize);
                                    let x_v2642: usize = ((backend_v2640) as usize);
                                    let backend_v2643: Rc<str> = Rc::<str>::from(&(backend_v2619)[x_v2641..x_v2642]);
                                    let v2644: Rc<str> = Rc::<str>::from((backend_v2643).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                    v2644
                                }
                            };
                            let t_v2647: Rc<str> = Rc::<str>::from((backend_v2646).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                            let v2648: bool = t_v2647.starts_with(&*v2426);
                            let backend_v2662: i32 = if v2648 {
                                let v2649: i32 = (t_v2647.clone().len() as i32);
                                let backend_v2650: i32 = v2649.wrapping_sub(1i32);
                                let x_v2651: usize = ((1i32) as usize);
                                let backend_v2652: i32 = 1i32.wrapping_add(backend_v2650);
                                let x_v2653: usize = ((backend_v2652) as usize);
                                let body_v2654: Rc<str> = Rc::<str>::from(&(t_v2647)[x_v2651..x_v2653]);
                                let i_v2655: i32 = 0i32;
                                let acc_v2656: i32 = 0i32;
                                let v2657: i32 = digits_from_7(body_v2654, i_v2655, acc_v2656);
                                let v2658: i32 = v2657.wrapping_neg();
                                v2658
                            } else {
                                let i_v2659: i32 = 0i32;
                                let acc_v2660: i32 = 0i32;
                                digits_from_7(t_v2647, i_v2659, acc_v2660)
                            };
                            let v2663: bool = backend_v2662 < 0i32;
                            let b_v2669: Rc<str> = if v2663 {
                                let backend_v2664: i32 = backend_v2662.wrapping_neg();
                                let b_v2665: Rc<str> = Rc::<str>::from((backend_v2664).to_string());
                                let v2667: Rc<str> = string_concat(&["(0 - ", &*b_v2665, ")"]);
                                v2667
                            } else {
                                let v2668: Rc<str> = Rc::<str>::from((backend_v2662).to_string());
                                v2668
                            };
                            let a_v2671: Rc<str> = string_concat(&["(hits ", &*b_v2669, " "]);
                            let v2672: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" maxDamage = "); } LIT.with(|lit| lit.clone()) };
                            let backend_v2673: Option<usize> = backend_v21.find(&*v2672);
                            let x_v2674: Option<usize> = method3(backend_v2673);
                            let mut v2675: Option<i32> = x_v2674.map(|x| v2385(x));
                            let at_v2677: i32 = v2675.unwrap_or(-1i32);
                            let v2678: bool = at_v2677 < 0i32;
                            let backend_v2713: Rc<str> = if v2678 {
                                let mut v2679: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                v2679
                            } else {
                                let backend_v2680: i32 = at_v2677.wrapping_add(13i32);
                                let v2681: i32 = (backend_v21.clone().len() as i32);
                                let backend_v2682: i32 = v2681.wrapping_sub(backend_v2680);
                                let x_v2683: usize = ((backend_v2680) as usize);
                                let backend_v2684: i32 = backend_v2680.wrapping_add(backend_v2682);
                                let x_v2685: usize = ((backend_v2684) as usize);
                                let backend_v2686: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v2683..x_v2685]);
                                let v2687: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                let v2688: bool = backend_v2686.starts_with(&*v2687);
                                if v2688 {
                                    let v2689: i32 = (backend_v2686.clone().len() as i32);
                                    let backend_v2690: i32 = v2689.wrapping_sub(1i32);
                                    let x_v2691: usize = ((1i32) as usize);
                                    let backend_v2692: i32 = 1i32.wrapping_add(backend_v2690);
                                    let x_v2693: usize = ((backend_v2692) as usize);
                                    let tail_v2694: Rc<str> = Rc::<str>::from(&(backend_v2686)[x_v2691..x_v2693]);
                                    let backend_v2695: Option<usize> = tail_v2694.find(&*v2687);
                                    let x_v2696: Option<usize> = method3(backend_v2695);
                                    let mut v2697: Option<i32> = x_v2696.map(|x| v2385(x));
                                    let close_v2699: i32 = v2697.unwrap_or(-1i32);
                                    let v2700: bool = close_v2699 < 0i32;
                                    if v2700 {
                                        let mut v2701: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                        v2701
                                    } else {
                                        let x_v2702: usize = ((0i32) as usize);
                                        let x_v2703: usize = ((close_v2699) as usize);
                                        let v2704: Rc<str> = Rc::<str>::from(&(tail_v2694)[x_v2702..x_v2703]);
                                        v2704
                                    }
                                } else {
                                    let i_v2706: i32 = 0i32;
                                    let backend_v2707: i32 = value_end_from_12(backend_v2686.clone(), i_v2706);
                                    let x_v2708: usize = ((0i32) as usize);
                                    let x_v2709: usize = ((backend_v2707) as usize);
                                    let backend_v2710: Rc<str> = Rc::<str>::from(&(backend_v2686)[x_v2708..x_v2709]);
                                    let v2711: Rc<str> = Rc::<str>::from((backend_v2710).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                    v2711
                                }
                            };
                            let t_v2714: Rc<str> = Rc::<str>::from((backend_v2713).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                            let v2715: bool = t_v2714.starts_with(&*v2426);
                            let backend_v2729: i32 = if v2715 {
                                let v2716: i32 = (t_v2714.clone().len() as i32);
                                let backend_v2717: i32 = v2716.wrapping_sub(1i32);
                                let x_v2718: usize = ((1i32) as usize);
                                let backend_v2719: i32 = 1i32.wrapping_add(backend_v2717);
                                let x_v2720: usize = ((backend_v2719) as usize);
                                let body_v2721: Rc<str> = Rc::<str>::from(&(t_v2714)[x_v2718..x_v2720]);
                                let i_v2722: i32 = 0i32;
                                let acc_v2723: i32 = 0i32;
                                let v2724: i32 = digits_from_7(body_v2721, i_v2722, acc_v2723);
                                let v2725: i32 = v2724.wrapping_neg();
                                v2725
                            } else {
                                let i_v2726: i32 = 0i32;
                                let acc_v2727: i32 = 0i32;
                                digits_from_7(t_v2714, i_v2726, acc_v2727)
                            };
                            let v2730: bool = backend_v2729 < 0i32;
                            let b_v2736: Rc<str> = if v2730 {
                                let backend_v2731: i32 = backend_v2729.wrapping_neg();
                                let b_v2732: Rc<str> = Rc::<str>::from((backend_v2731).to_string());
                                let v2734: Rc<str> = string_concat(&["(0 - ", &*b_v2732, ")"]);
                                v2734
                            } else {
                                let v2735: Rc<str> = Rc::<str>::from((backend_v2729).to_string());
                                v2735
                            };
                            let v2739: Rc<str> = string_concat(&["heal ", &*a_v2671, &*b_v2736, ")"]);
                            v2739
                        } else {
                            let backend_v2740: Option<usize> = backend_v21.find(&*v2518);
                            let x_v2741: Option<usize> = method3(backend_v2740);
                            let mut v2742: Option<i32> = x_v2741.map(|x| v2385(x));
                            let at_v2744: i32 = v2742.unwrap_or(-1i32);
                            let v2745: bool = at_v2744 < 0i32;
                            let b_v2780: Rc<str> = if v2745 {
                                let mut v2746: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                v2746
                            } else {
                                let backend_v2747: i32 = at_v2744.wrapping_add(8i32);
                                let v2748: i32 = (backend_v21.clone().len() as i32);
                                let backend_v2749: i32 = v2748.wrapping_sub(backend_v2747);
                                let x_v2750: usize = ((backend_v2747) as usize);
                                let backend_v2751: i32 = backend_v2747.wrapping_add(backend_v2749);
                                let x_v2752: usize = ((backend_v2751) as usize);
                                let backend_v2753: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v2750..x_v2752]);
                                let v2754: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                let v2755: bool = backend_v2753.starts_with(&*v2754);
                                if v2755 {
                                    let v2756: i32 = (backend_v2753.clone().len() as i32);
                                    let backend_v2757: i32 = v2756.wrapping_sub(1i32);
                                    let x_v2758: usize = ((1i32) as usize);
                                    let backend_v2759: i32 = 1i32.wrapping_add(backend_v2757);
                                    let x_v2760: usize = ((backend_v2759) as usize);
                                    let tail_v2761: Rc<str> = Rc::<str>::from(&(backend_v2753)[x_v2758..x_v2760]);
                                    let backend_v2762: Option<usize> = tail_v2761.find(&*v2754);
                                    let x_v2763: Option<usize> = method3(backend_v2762);
                                    let mut v2764: Option<i32> = x_v2763.map(|x| v2385(x));
                                    let close_v2766: i32 = v2764.unwrap_or(-1i32);
                                    let v2767: bool = close_v2766 < 0i32;
                                    if v2767 {
                                        let mut v2768: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                        v2768
                                    } else {
                                        let x_v2769: usize = ((0i32) as usize);
                                        let x_v2770: usize = ((close_v2766) as usize);
                                        let v2771: Rc<str> = Rc::<str>::from(&(tail_v2761)[x_v2769..x_v2770]);
                                        v2771
                                    }
                                } else {
                                    let i_v2773: i32 = 0i32;
                                    let backend_v2774: i32 = value_end_from_12(backend_v2753.clone(), i_v2773);
                                    let x_v2775: usize = ((0i32) as usize);
                                    let x_v2776: usize = ((backend_v2774) as usize);
                                    let backend_v2777: Rc<str> = Rc::<str>::from(&(backend_v2753)[x_v2775..x_v2776]);
                                    let v2778: Rc<str> = Rc::<str>::from((backend_v2777).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                    v2778
                                }
                            };
                            let backend_v2781: Option<usize> = backend_v21.find(&*v2518);
                            let x_v2782: Option<usize> = method3(backend_v2781);
                            let mut v2783: Option<i32> = x_v2782.map(|x| v2385(x));
                            let at_v2785: i32 = v2783.unwrap_or(-1i32);
                            let v2786: bool = at_v2785 < 0i32;
                            let v2821: Rc<str> = if v2786 {
                                let mut v2787: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                v2787
                            } else {
                                let backend_v2788: i32 = at_v2785.wrapping_add(8i32);
                                let v2789: i32 = (backend_v21.clone().len() as i32);
                                let backend_v2790: i32 = v2789.wrapping_sub(backend_v2788);
                                let x_v2791: usize = ((backend_v2788) as usize);
                                let backend_v2792: i32 = backend_v2788.wrapping_add(backend_v2790);
                                let x_v2793: usize = ((backend_v2792) as usize);
                                let backend_v2794: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v2791..x_v2793]);
                                let v2795: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                let v2796: bool = backend_v2794.starts_with(&*v2795);
                                if v2796 {
                                    let v2797: i32 = (backend_v2794.clone().len() as i32);
                                    let backend_v2798: i32 = v2797.wrapping_sub(1i32);
                                    let x_v2799: usize = ((1i32) as usize);
                                    let backend_v2800: i32 = 1i32.wrapping_add(backend_v2798);
                                    let x_v2801: usize = ((backend_v2800) as usize);
                                    let tail_v2802: Rc<str> = Rc::<str>::from(&(backend_v2794)[x_v2799..x_v2801]);
                                    let backend_v2803: Option<usize> = tail_v2802.find(&*v2795);
                                    let x_v2804: Option<usize> = method3(backend_v2803);
                                    let mut v2805: Option<i32> = x_v2804.map(|x| v2385(x));
                                    let close_v2807: i32 = v2805.unwrap_or(-1i32);
                                    let v2808: bool = close_v2807 < 0i32;
                                    if v2808 {
                                        let mut v2809: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                        v2809
                                    } else {
                                        let x_v2810: usize = ((0i32) as usize);
                                        let x_v2811: usize = ((close_v2807) as usize);
                                        let v2812: Rc<str> = Rc::<str>::from(&(tail_v2802)[x_v2810..x_v2811]);
                                        v2812
                                    }
                                } else {
                                    let i_v2814: i32 = 0i32;
                                    let backend_v2815: i32 = value_end_from_12(backend_v2794.clone(), i_v2814);
                                    let x_v2816: usize = ((0i32) as usize);
                                    let x_v2817: usize = ((backend_v2815) as usize);
                                    let backend_v2818: Rc<str> = Rc::<str>::from(&(backend_v2794)[x_v2816..x_v2817]);
                                    let v2819: Rc<str> = Rc::<str>::from((backend_v2818).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                    v2819
                                }
                            };
                            let v2822: bool = &*v2821 == "speed";
                            let v2882: bool = if v2822 {
                                let v2823: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" speedChange = "); } LIT.with(|lit| lit.clone()) };
                                let backend_v2824: Option<usize> = backend_v21.find(&*v2823);
                                let x_v2825: Option<usize> = method3(backend_v2824);
                                let mut v2826: Option<i32> = x_v2825.map(|x| v2385(x));
                                let at_v2828: i32 = v2826.unwrap_or(-1i32);
                                let v2829: bool = at_v2828 < 0i32;
                                let backend_v2864: Rc<str> = if v2829 {
                                    let mut v2830: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                    v2830
                                } else {
                                    let backend_v2831: i32 = at_v2828.wrapping_add(15i32);
                                    let v2832: i32 = (backend_v21.clone().len() as i32);
                                    let backend_v2833: i32 = v2832.wrapping_sub(backend_v2831);
                                    let x_v2834: usize = ((backend_v2831) as usize);
                                    let backend_v2835: i32 = backend_v2831.wrapping_add(backend_v2833);
                                    let x_v2836: usize = ((backend_v2835) as usize);
                                    let backend_v2837: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v2834..x_v2836]);
                                    let v2838: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                    let v2839: bool = backend_v2837.starts_with(&*v2838);
                                    if v2839 {
                                        let v2840: i32 = (backend_v2837.clone().len() as i32);
                                        let backend_v2841: i32 = v2840.wrapping_sub(1i32);
                                        let x_v2842: usize = ((1i32) as usize);
                                        let backend_v2843: i32 = 1i32.wrapping_add(backend_v2841);
                                        let x_v2844: usize = ((backend_v2843) as usize);
                                        let tail_v2845: Rc<str> = Rc::<str>::from(&(backend_v2837)[x_v2842..x_v2844]);
                                        let backend_v2846: Option<usize> = tail_v2845.find(&*v2838);
                                        let x_v2847: Option<usize> = method3(backend_v2846);
                                        let mut v2848: Option<i32> = x_v2847.map(|x| v2385(x));
                                        let close_v2850: i32 = v2848.unwrap_or(-1i32);
                                        let v2851: bool = close_v2850 < 0i32;
                                        if v2851 {
                                            let mut v2852: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                            v2852
                                        } else {
                                            let x_v2853: usize = ((0i32) as usize);
                                            let x_v2854: usize = ((close_v2850) as usize);
                                            let v2855: Rc<str> = Rc::<str>::from(&(tail_v2845)[x_v2853..x_v2854]);
                                            v2855
                                        }
                                    } else {
                                        let i_v2857: i32 = 0i32;
                                        let backend_v2858: i32 = value_end_from_12(backend_v2837.clone(), i_v2857);
                                        let x_v2859: usize = ((0i32) as usize);
                                        let x_v2860: usize = ((backend_v2858) as usize);
                                        let backend_v2861: Rc<str> = Rc::<str>::from(&(backend_v2837)[x_v2859..x_v2860]);
                                        let v2862: Rc<str> = Rc::<str>::from((backend_v2861).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                        v2862
                                    }
                                };
                                let t_v2865: Rc<str> = Rc::<str>::from((backend_v2864).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                let v2866: bool = t_v2865.starts_with(&*v2426);
                                let v2880: i32 = if v2866 {
                                    let v2867: i32 = (t_v2865.clone().len() as i32);
                                    let backend_v2868: i32 = v2867.wrapping_sub(1i32);
                                    let x_v2869: usize = ((1i32) as usize);
                                    let backend_v2870: i32 = 1i32.wrapping_add(backend_v2868);
                                    let x_v2871: usize = ((backend_v2870) as usize);
                                    let body_v2872: Rc<str> = Rc::<str>::from(&(t_v2865)[x_v2869..x_v2871]);
                                    let i_v2873: i32 = 0i32;
                                    let acc_v2874: i32 = 0i32;
                                    let v2875: i32 = digits_from_7(body_v2872, i_v2873, acc_v2874);
                                    let v2876: i32 = v2875.wrapping_neg();
                                    v2876
                                } else {
                                    let i_v2877: i32 = 0i32;
                                    let acc_v2878: i32 = 0i32;
                                    digits_from_7(t_v2865, i_v2877, acc_v2878)
                                };
                                let v2881: bool = v2880 > 0i32;
                                v2881
                            } else {
                                false
                            };
                            if v2882 {
                                let v2883: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" speedChange = "); } LIT.with(|lit| lit.clone()) };
                                let backend_v2884: Option<usize> = backend_v21.find(&*v2883);
                                let x_v2885: Option<usize> = method3(backend_v2884);
                                let mut v2886: Option<i32> = x_v2885.map(|x| v2385(x));
                                let at_v2888: i32 = v2886.unwrap_or(-1i32);
                                let v2889: bool = at_v2888 < 0i32;
                                let backend_v2924: Rc<str> = if v2889 {
                                    let mut v2890: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                    v2890
                                } else {
                                    let backend_v2891: i32 = at_v2888.wrapping_add(15i32);
                                    let v2892: i32 = (backend_v21.clone().len() as i32);
                                    let backend_v2893: i32 = v2892.wrapping_sub(backend_v2891);
                                    let x_v2894: usize = ((backend_v2891) as usize);
                                    let backend_v2895: i32 = backend_v2891.wrapping_add(backend_v2893);
                                    let x_v2896: usize = ((backend_v2895) as usize);
                                    let backend_v2897: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v2894..x_v2896]);
                                    let v2898: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                    let v2899: bool = backend_v2897.starts_with(&*v2898);
                                    if v2899 {
                                        let v2900: i32 = (backend_v2897.clone().len() as i32);
                                        let backend_v2901: i32 = v2900.wrapping_sub(1i32);
                                        let x_v2902: usize = ((1i32) as usize);
                                        let backend_v2903: i32 = 1i32.wrapping_add(backend_v2901);
                                        let x_v2904: usize = ((backend_v2903) as usize);
                                        let tail_v2905: Rc<str> = Rc::<str>::from(&(backend_v2897)[x_v2902..x_v2904]);
                                        let backend_v2906: Option<usize> = tail_v2905.find(&*v2898);
                                        let x_v2907: Option<usize> = method3(backend_v2906);
                                        let mut v2908: Option<i32> = x_v2907.map(|x| v2385(x));
                                        let close_v2910: i32 = v2908.unwrap_or(-1i32);
                                        let v2911: bool = close_v2910 < 0i32;
                                        if v2911 {
                                            let mut v2912: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                            v2912
                                        } else {
                                            let x_v2913: usize = ((0i32) as usize);
                                            let x_v2914: usize = ((close_v2910) as usize);
                                            let v2915: Rc<str> = Rc::<str>::from(&(tail_v2905)[x_v2913..x_v2914]);
                                            v2915
                                        }
                                    } else {
                                        let i_v2917: i32 = 0i32;
                                        let backend_v2918: i32 = value_end_from_12(backend_v2897.clone(), i_v2917);
                                        let x_v2919: usize = ((0i32) as usize);
                                        let x_v2920: usize = ((backend_v2918) as usize);
                                        let backend_v2921: Rc<str> = Rc::<str>::from(&(backend_v2897)[x_v2919..x_v2920]);
                                        let v2922: Rc<str> = Rc::<str>::from((backend_v2921).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                        v2922
                                    }
                                };
                                let t_v2925: Rc<str> = Rc::<str>::from((backend_v2924).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                let v2926: bool = t_v2925.starts_with(&*v2426);
                                let backend_v2940: i32 = if v2926 {
                                    let v2927: i32 = (t_v2925.clone().len() as i32);
                                    let backend_v2928: i32 = v2927.wrapping_sub(1i32);
                                    let x_v2929: usize = ((1i32) as usize);
                                    let backend_v2930: i32 = 1i32.wrapping_add(backend_v2928);
                                    let x_v2931: usize = ((backend_v2930) as usize);
                                    let body_v2932: Rc<str> = Rc::<str>::from(&(t_v2925)[x_v2929..x_v2931]);
                                    let i_v2933: i32 = 0i32;
                                    let acc_v2934: i32 = 0i32;
                                    let v2935: i32 = digits_from_7(body_v2932, i_v2933, acc_v2934);
                                    let v2936: i32 = v2935.wrapping_neg();
                                    v2936
                                } else {
                                    let i_v2937: i32 = 0i32;
                                    let acc_v2938: i32 = 0i32;
                                    digits_from_7(t_v2925, i_v2937, acc_v2938)
                                };
                                let v2941: bool = backend_v2940 < 0i32;
                                let b_v2947: Rc<str> = if v2941 {
                                    let backend_v2942: i32 = backend_v2940.wrapping_neg();
                                    let b_v2943: Rc<str> = Rc::<str>::from((backend_v2942).to_string());
                                    let v2945: Rc<str> = string_concat(&["(0 - ", &*b_v2943, ")"]);
                                    v2945
                                } else {
                                    let v2946: Rc<str> = Rc::<str>::from((backend_v2940).to_string());
                                    v2946
                                };
                                let a_v2949: Rc<str> = string_concat(&["haste ", &*b_v2947, " "]);
                                let v2950: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" duration = "); } LIT.with(|lit| lit.clone()) };
                                let backend_v2951: Option<usize> = backend_v21.find(&*v2950);
                                let x_v2952: Option<usize> = method3(backend_v2951);
                                let mut v2953: Option<i32> = x_v2952.map(|x| v2385(x));
                                let at_v2955: i32 = v2953.unwrap_or(-1i32);
                                let v2956: bool = at_v2955 < 0i32;
                                let backend_v2991: Rc<str> = if v2956 {
                                    let mut v2957: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                    v2957
                                } else {
                                    let backend_v2958: i32 = at_v2955.wrapping_add(12i32);
                                    let v2959: i32 = (backend_v21.clone().len() as i32);
                                    let backend_v2960: i32 = v2959.wrapping_sub(backend_v2958);
                                    let x_v2961: usize = ((backend_v2958) as usize);
                                    let backend_v2962: i32 = backend_v2958.wrapping_add(backend_v2960);
                                    let x_v2963: usize = ((backend_v2962) as usize);
                                    let backend_v2964: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v2961..x_v2963]);
                                    let v2965: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                    let v2966: bool = backend_v2964.starts_with(&*v2965);
                                    if v2966 {
                                        let v2967: i32 = (backend_v2964.clone().len() as i32);
                                        let backend_v2968: i32 = v2967.wrapping_sub(1i32);
                                        let x_v2969: usize = ((1i32) as usize);
                                        let backend_v2970: i32 = 1i32.wrapping_add(backend_v2968);
                                        let x_v2971: usize = ((backend_v2970) as usize);
                                        let tail_v2972: Rc<str> = Rc::<str>::from(&(backend_v2964)[x_v2969..x_v2971]);
                                        let backend_v2973: Option<usize> = tail_v2972.find(&*v2965);
                                        let x_v2974: Option<usize> = method3(backend_v2973);
                                        let mut v2975: Option<i32> = x_v2974.map(|x| v2385(x));
                                        let close_v2977: i32 = v2975.unwrap_or(-1i32);
                                        let v2978: bool = close_v2977 < 0i32;
                                        if v2978 {
                                            let mut v2979: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                            v2979
                                        } else {
                                            let x_v2980: usize = ((0i32) as usize);
                                            let x_v2981: usize = ((close_v2977) as usize);
                                            let v2982: Rc<str> = Rc::<str>::from(&(tail_v2972)[x_v2980..x_v2981]);
                                            v2982
                                        }
                                    } else {
                                        let i_v2984: i32 = 0i32;
                                        let backend_v2985: i32 = value_end_from_12(backend_v2964.clone(), i_v2984);
                                        let x_v2986: usize = ((0i32) as usize);
                                        let x_v2987: usize = ((backend_v2985) as usize);
                                        let backend_v2988: Rc<str> = Rc::<str>::from(&(backend_v2964)[x_v2986..x_v2987]);
                                        let v2989: Rc<str> = Rc::<str>::from((backend_v2988).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                        v2989
                                    }
                                };
                                let t_v2992: Rc<str> = Rc::<str>::from((backend_v2991).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                let v2993: bool = t_v2992.starts_with(&*v2426);
                                let backend_v3007: i32 = if v2993 {
                                    let v2994: i32 = (t_v2992.clone().len() as i32);
                                    let backend_v2995: i32 = v2994.wrapping_sub(1i32);
                                    let x_v2996: usize = ((1i32) as usize);
                                    let backend_v2997: i32 = 1i32.wrapping_add(backend_v2995);
                                    let x_v2998: usize = ((backend_v2997) as usize);
                                    let body_v2999: Rc<str> = Rc::<str>::from(&(t_v2992)[x_v2996..x_v2998]);
                                    let i_v3000: i32 = 0i32;
                                    let acc_v3001: i32 = 0i32;
                                    let v3002: i32 = digits_from_7(body_v2999, i_v3000, acc_v3001);
                                    let v3003: i32 = v3002.wrapping_neg();
                                    v3003
                                } else {
                                    let i_v3004: i32 = 0i32;
                                    let acc_v3005: i32 = 0i32;
                                    digits_from_7(t_v2992, i_v3004, acc_v3005)
                                };
                                let v3008: bool = backend_v3007 < 0i32;
                                let b_v3014: Rc<str> = if v3008 {
                                    let backend_v3009: i32 = backend_v3007.wrapping_neg();
                                    let b_v3010: Rc<str> = Rc::<str>::from((backend_v3009).to_string());
                                    let v3012: Rc<str> = string_concat(&["(0 - ", &*b_v3010, ")"]);
                                    v3012
                                } else {
                                    let v3013: Rc<str> = Rc::<str>::from((backend_v3007).to_string());
                                    v3013
                                };
                                let v3017: Rc<str> = string_concat(&[&*a_v2949, "(every_ms ", &*b_v3014, ")"]);
                                v3017
                            } else {
                                let v3018: bool = &*b_v2780 == "invisible";
                                if v3018 {
                                    let v3019: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" duration = "); } LIT.with(|lit| lit.clone()) };
                                    let backend_v3020: Option<usize> = backend_v21.find(&*v3019);
                                    let x_v3021: Option<usize> = method3(backend_v3020);
                                    let mut v3022: Option<i32> = x_v3021.map(|x| v2385(x));
                                    let at_v3024: i32 = v3022.unwrap_or(-1i32);
                                    let v3025: bool = at_v3024 < 0i32;
                                    let backend_v3060: Rc<str> = if v3025 {
                                        let mut v3026: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                        v3026
                                    } else {
                                        let backend_v3027: i32 = at_v3024.wrapping_add(12i32);
                                        let v3028: i32 = (backend_v21.clone().len() as i32);
                                        let backend_v3029: i32 = v3028.wrapping_sub(backend_v3027);
                                        let x_v3030: usize = ((backend_v3027) as usize);
                                        let backend_v3031: i32 = backend_v3027.wrapping_add(backend_v3029);
                                        let x_v3032: usize = ((backend_v3031) as usize);
                                        let backend_v3033: Rc<str> = Rc::<str>::from(&(backend_v21)[x_v3030..x_v3032]);
                                        let v3034: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                                        let v3035: bool = backend_v3033.starts_with(&*v3034);
                                        if v3035 {
                                            let v3036: i32 = (backend_v3033.clone().len() as i32);
                                            let backend_v3037: i32 = v3036.wrapping_sub(1i32);
                                            let x_v3038: usize = ((1i32) as usize);
                                            let backend_v3039: i32 = 1i32.wrapping_add(backend_v3037);
                                            let x_v3040: usize = ((backend_v3039) as usize);
                                            let tail_v3041: Rc<str> = Rc::<str>::from(&(backend_v3033)[x_v3038..x_v3040]);
                                            let backend_v3042: Option<usize> = tail_v3041.find(&*v3034);
                                            let x_v3043: Option<usize> = method3(backend_v3042);
                                            let mut v3044: Option<i32> = x_v3043.map(|x| v2385(x));
                                            let close_v3046: i32 = v3044.unwrap_or(-1i32);
                                            let v3047: bool = close_v3046 < 0i32;
                                            if v3047 {
                                                let mut v3048: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                                v3048
                                            } else {
                                                let x_v3049: usize = ((0i32) as usize);
                                                let x_v3050: usize = ((close_v3046) as usize);
                                                let v3051: Rc<str> = Rc::<str>::from(&(tail_v3041)[x_v3049..x_v3050]);
                                                v3051
                                            }
                                        } else {
                                            let i_v3053: i32 = 0i32;
                                            let backend_v3054: i32 = value_end_from_12(backend_v3033.clone(), i_v3053);
                                            let x_v3055: usize = ((0i32) as usize);
                                            let x_v3056: usize = ((backend_v3054) as usize);
                                            let backend_v3057: Rc<str> = Rc::<str>::from(&(backend_v3033)[x_v3055..x_v3056]);
                                            let v3058: Rc<str> = Rc::<str>::from((backend_v3057).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                            v3058
                                        }
                                    };
                                    let t_v3061: Rc<str> = Rc::<str>::from((backend_v3060).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                                    let v3062: bool = t_v3061.starts_with(&*v2426);
                                    let backend_v3076: i32 = if v3062 {
                                        let v3063: i32 = (t_v3061.clone().len() as i32);
                                        let backend_v3064: i32 = v3063.wrapping_sub(1i32);
                                        let x_v3065: usize = ((1i32) as usize);
                                        let backend_v3066: i32 = 1i32.wrapping_add(backend_v3064);
                                        let x_v3067: usize = ((backend_v3066) as usize);
                                        let body_v3068: Rc<str> = Rc::<str>::from(&(t_v3061)[x_v3065..x_v3067]);
                                        let i_v3069: i32 = 0i32;
                                        let acc_v3070: i32 = 0i32;
                                        let v3071: i32 = digits_from_7(body_v3068, i_v3069, acc_v3070);
                                        let v3072: i32 = v3071.wrapping_neg();
                                        v3072
                                    } else {
                                        let i_v3073: i32 = 0i32;
                                        let acc_v3074: i32 = 0i32;
                                        digits_from_7(t_v3061, i_v3073, acc_v3074)
                                    };
                                    let v3077: bool = backend_v3076 < 0i32;
                                    let b_v3083: Rc<str> = if v3077 {
                                        let backend_v3078: i32 = backend_v3076.wrapping_neg();
                                        let b_v3079: Rc<str> = Rc::<str>::from((backend_v3078).to_string());
                                        let v3081: Rc<str> = string_concat(&["(0 - ", &*b_v3079, ")"]);
                                        v3081
                                    } else {
                                        let v3082: Rc<str> = Rc::<str>::from((backend_v3076).to_string());
                                        v3082
                                    };
                                    let v3086: Rc<str> = string_concat(&["invisible (every_ms ", &*b_v3083, ")"]);
                                    v3086
                                } else {
                                    let v3088: Rc<str> = string_concat(&["unsupported_move \"", &*b_v2780, "\""]);
                                    v3088
                                }
                            }
                        };
                        let v3093: Rc<str> = string_concat(&[&*a_v2517, &*b_v3091, ")"]);
                        v3093
                    }
                };
                let mut search: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("unsupported_move"); } LIT.with(|lit| lit.clone()) };
                let backend_v3097: Option<usize> = backend_v3095.find(&*search);
                let x_v3098: Option<usize> = method3(backend_v3097);
                let mut v3099: Rc<dyn Fn((usize)) -> i32> = closure0();
                let mut v3100: Option<i32> = x_v3098.map(|x| v3099(x));
                let v3102: i32 = v3100.unwrap_or(-1i32);
                let v3103: bool = v3102 >= 0i32;
                if v3103 {
                    1i32
                } else {
                    0i32
                }
            } else {
                0i32
            };
            let mut c: i32 = v3.wrapping_add(v3105);
            (v2, v3) = (i_v16, c);
            continue;
        }
    }
}
fn unresolved_from_26(mut lines: &Rc<RefCell<Vec<Rc<str>>>>, mut src_v1: Rc<str>, mut src_v2: &Rc<RefCell<Vec<Rc<str>>>>, mut v3: i32, mut v4: i32) -> i32 {
    loop {
        let mut v5: i32 = (lines.borrow().len() as i32);
        let mut v6: bool = v3 < v5;
        let mut v15: bool = if v6 {
            let backend_v7: Rc<str> = lines.borrow()[v3 as usize].clone();
            let v8: Rc<str> = Rc::<str>::from((backend_v7).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            let mut v9: bool = &*v8 == "}";
            let mut v13: bool = if v9 {
                let mut v10: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\t"); } LIT.with(|lit| lit.clone()) };
                let mut v11: bool = backend_v7.starts_with(&*v10);
                let v12: bool = v11 == false;
                v12
            } else {
                false
            };
            let mut v14: bool = v13 == false;
            v14
        } else {
            false
        };
        let mut v16: bool = v15 == false;
        if v16 {
            return v4;
        } else {
            let i_v17: i32 = v3.wrapping_add(1i32);
            let backend_v18: Rc<str> = lines.borrow()[v3 as usize].clone();
            let backend_v19: Rc<str> = Rc::<str>::from((backend_v18).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            let mut v20: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("{"); } LIT.with(|lit| lit.clone()) };
            let v21: bool = backend_v19.starts_with(&*v20);
            let v249: bool = if v21 {
                let backend_v22: Rc<str> = lines.borrow()[v3 as usize].clone();
                let v23: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" id = "); } LIT.with(|lit| lit.clone()) };
                let backend_v24: Option<usize> = backend_v22.find(&*v23);
                let x_v25: Option<usize> = method3(backend_v24);
                let mut v26: Rc<dyn Fn((usize)) -> i32> = closure0();
                let mut v27: Option<i32> = x_v25.map(|x| v26(x));
                let mut v29: i32 = v27.unwrap_or(-1i32);
                let mut v30: bool = v29 >= 0i32;
                let v247: i32 = if v30 {
                    let backend_v31: Option<usize> = backend_v22.find(&*v23);
                    let x_v32: Option<usize> = method3(backend_v31);
                    let mut v33: Option<i32> = x_v32.map(|x| v26(x));
                    let at_v35: i32 = v33.unwrap_or(-1i32);
                    let v36: bool = at_v35 < 0i32;
                    let backend_v71: Rc<str> = if v36 {
                        let mut v37: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                        v37
                    } else {
                        let backend_v38: i32 = at_v35.wrapping_add(6i32);
                        let mut v39: i32 = (backend_v22.clone().len() as i32);
                        let backend_v40: i32 = v39.wrapping_sub(backend_v38);
                        let x_v41: usize = ((backend_v38) as usize);
                        let backend_v42: i32 = backend_v38.wrapping_add(backend_v40);
                        let x_v43: usize = ((backend_v42) as usize);
                        let backend_v44: Rc<str> = Rc::<str>::from(&(backend_v22)[x_v41..x_v43]);
                        let v45: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                        let v46: bool = backend_v44.starts_with(&*v45);
                        if v46 {
                            let v47: i32 = (backend_v44.clone().len() as i32);
                            let backend_v48: i32 = v47.wrapping_sub(1i32);
                            let x_v49: usize = ((1i32) as usize);
                            let backend_v50: i32 = 1i32.wrapping_add(backend_v48);
                            let x_v51: usize = ((backend_v50) as usize);
                            let tail_v52: Rc<str> = Rc::<str>::from(&(backend_v44)[x_v49..x_v51]);
                            let backend_v53: Option<usize> = tail_v52.find(&*v45);
                            let x_v54: Option<usize> = method3(backend_v53);
                            let mut v55: Option<i32> = x_v54.map(|x| v26(x));
                            let close_v57: i32 = v55.unwrap_or(-1i32);
                            let v58: bool = close_v57 < 0i32;
                            if v58 {
                                let v59: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                v59
                            } else {
                                let x_v60: usize = ((0i32) as usize);
                                let x_v61: usize = ((close_v57) as usize);
                                let v62: Rc<str> = Rc::<str>::from(&(tail_v52)[x_v60..x_v61]);
                                v62
                            }
                        } else {
                            let i_v64: i32 = 0i32;
                            let backend_v65: i32 = value_end_from_12(backend_v44.clone(), i_v64);
                            let x_v66: usize = ((0i32) as usize);
                            let x_v67: usize = ((backend_v65) as usize);
                            let backend_v68: Rc<str> = Rc::<str>::from(&(backend_v44)[x_v66..x_v67]);
                            let v69: Rc<str> = Rc::<str>::from((backend_v68).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                            v69
                        }
                    };
                    let t_v72: Rc<str> = Rc::<str>::from((backend_v71).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                    let v73: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
                    let v74: bool = t_v72.starts_with(&*v73);
                    if v74 {
                        let v75: i32 = (t_v72.clone().len() as i32);
                        let backend_v76: i32 = v75.wrapping_sub(1i32);
                        let x_v77: usize = ((1i32) as usize);
                        let backend_v78: i32 = 1i32.wrapping_add(backend_v76);
                        let x_v79: usize = ((backend_v78) as usize);
                        let body_v80: Rc<str> = Rc::<str>::from(&(t_v72)[x_v77..x_v79]);
                        let i_v81: i32 = 0i32;
                        let acc_v82: i32 = 0i32;
                        let v83: i32 = digits_from_7(body_v80, i_v81, acc_v82);
                        let v84: i32 = v83.wrapping_neg();
                        v84
                    } else {
                        let i_v85: i32 = 0i32;
                        let acc_v86: i32 = 0i32;
                        digits_from_7(t_v72, i_v85, acc_v86)
                    }
                } else {
                    let v89: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" name = "); } LIT.with(|lit| lit.clone()) };
                    let backend_v90: Option<usize> = backend_v22.find(&*v89);
                    let x_v91: Option<usize> = method3(backend_v90);
                    let mut v92: Option<i32> = x_v91.map(|x| v26(x));
                    let at_v94: i32 = v92.unwrap_or(-1i32);
                    let v95: bool = at_v94 < 0i32;
                    let backend_v130: Rc<str> = if v95 {
                        let v96: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                        v96
                    } else {
                        let backend_v97: i32 = at_v94.wrapping_add(8i32);
                        let v98: i32 = (backend_v22.clone().len() as i32);
                        let backend_v99: i32 = v98.wrapping_sub(backend_v97);
                        let x_v100: usize = ((backend_v97) as usize);
                        let backend_v101: i32 = backend_v97.wrapping_add(backend_v99);
                        let x_v102: usize = ((backend_v101) as usize);
                        let backend_v103: Rc<str> = Rc::<str>::from(&(backend_v22)[x_v100..x_v102]);
                        let mut v104: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                        let v105: bool = backend_v103.starts_with(&*v104);
                        if v105 {
                            let v106: i32 = (backend_v103.clone().len() as i32);
                            let backend_v107: i32 = v106.wrapping_sub(1i32);
                            let x_v108: usize = ((1i32) as usize);
                            let backend_v109: i32 = 1i32.wrapping_add(backend_v107);
                            let x_v110: usize = ((backend_v109) as usize);
                            let tail_v111: Rc<str> = Rc::<str>::from(&(backend_v103)[x_v108..x_v110]);
                            let backend_v112: Option<usize> = tail_v111.find(&*v104);
                            let x_v113: Option<usize> = method3(backend_v112);
                            let mut v114: Option<i32> = x_v113.map(|x| v26(x));
                            let close_v116: i32 = v114.unwrap_or(-1i32);
                            let mut v117: bool = close_v116 < 0i32;
                            if v117 {
                                let v118: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                v118
                            } else {
                                let x_v119: usize = ((0i32) as usize);
                                let x_v120: usize = ((close_v116) as usize);
                                let v121: Rc<str> = Rc::<str>::from(&(tail_v111)[x_v119..x_v120]);
                                v121
                            }
                        } else {
                            let i_v123: i32 = 0i32;
                            let backend_v124: i32 = value_end_from_12(backend_v103.clone(), i_v123);
                            let x_v125: usize = ((0i32) as usize);
                            let x_v126: usize = ((backend_v124) as usize);
                            let backend_v127: Rc<str> = Rc::<str>::from(&(backend_v103)[x_v125..x_v126]);
                            let v128: Rc<str> = Rc::<str>::from((backend_v127).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                            v128
                        }
                    };
                    let mut b: Rc<str> = Rc::<str>::from(backend_v130.to_lowercase());
                    let backend_v133: Rc<str> = string_concat(&["name=\"", &*b, "\""]);
                    let backend_v134: Option<usize> = src_v1.find(&*backend_v133);
                    let x_v135: Option<usize> = method3(backend_v134);
                    let mut v136: Option<i32> = x_v135.map(|x| v26(x));
                    let at_v138: i32 = v136.unwrap_or(-1i32);
                    let mut v139: bool = at_v138 < 0i32;
                    if v139 {
                        -1i32
                    } else {
                        let v140: bool = at_v138 < 400i32;
                        let mut from: i32 = if v140 {
                            0i32
                        } else {
                            let v141: i32 = at_v138.wrapping_sub(400i32);
                            v141
                        };
                        let backend_v143: i32 = at_v138.wrapping_sub(from);
                        let x_v144: usize = ((from) as usize);
                        let backend_v145: i32 = from.wrapping_add(backend_v143);
                        let x_v146: usize = ((backend_v145) as usize);
                        let mut head: Rc<str> = Rc::<str>::from(&(src_v1)[x_v144..x_v146]);
                        let x_v148: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("<item "); } LIT.with(|lit| lit.clone()) };
                        let backend_v149: Option<usize> = head.rfind(&*x_v148);
                        let x_v150: Option<usize> = method3(backend_v149);
                        let mut v151: Rc<dyn Fn((usize)) -> i32> = closure1();
                        let mut v152: Option<i32> = x_v150.map(|x| v151(x));
                        let backend_v154: i32 = v152.unwrap_or(-1i32);
                        let v155: i32 = (head.clone().len() as i32);
                        let backend_v156: i32 = v155.wrapping_sub(backend_v154);
                        let x_v157: usize = ((backend_v154) as usize);
                        let backend_v158: i32 = backend_v154.wrapping_add(backend_v156);
                        let x_v159: usize = ((backend_v158) as usize);
                        let mut tag: Rc<str> = Rc::<str>::from(&(head)[x_v157..x_v159]);
                        let mut v161: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" fromid=\""); } LIT.with(|lit| lit.clone()) };
                        let backend_v162: Option<usize> = tag.find(&*v161);
                        let x_v163: Option<usize> = method3(backend_v162);
                        let mut v164: Option<i32> = x_v163.map(|x| v26(x));
                        let mut v166: i32 = v164.unwrap_or(-1i32);
                        let v167: bool = v166 >= 0i32;
                        if v167 {
                            let backend_v168: Option<usize> = tag.find(&*v161);
                            let x_v169: Option<usize> = method3(backend_v168);
                            let mut v170: Option<i32> = x_v169.map(|x| v26(x));
                            let mut v172: i32 = v170.unwrap_or(-1i32);
                            let backend_v173: i32 = v172.wrapping_add(9i32);
                            let v174: i32 = (tag.clone().len() as i32);
                            let backend_v175: i32 = v174.wrapping_sub(backend_v173);
                            let x_v176: usize = ((backend_v173) as usize);
                            let backend_v177: i32 = backend_v173.wrapping_add(backend_v175);
                            let x_v178: usize = ((backend_v177) as usize);
                            let rest_v179: Rc<str> = Rc::<str>::from(&(tag)[x_v176..x_v178]);
                            let v180: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                            let backend_v181: Option<usize> = rest_v179.find(&*v180);
                            let x_v182: Option<usize> = method3(backend_v181);
                            let mut v183: Option<i32> = x_v182.map(|x| v26(x));
                            let backend_v185: i32 = v183.unwrap_or(-1i32);
                            let x_v186: usize = ((0i32) as usize);
                            let x_v187: usize = ((backend_v185) as usize);
                            let backend_v188: Rc<str> = Rc::<str>::from(&(rest_v179)[x_v186..x_v187]);
                            let t_v189: Rc<str> = Rc::<str>::from((backend_v188).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                            let v190: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
                            let v191: bool = t_v189.starts_with(&*v190);
                            if v191 {
                                let v192: i32 = (t_v189.clone().len() as i32);
                                let backend_v193: i32 = v192.wrapping_sub(1i32);
                                let x_v194: usize = ((1i32) as usize);
                                let backend_v195: i32 = 1i32.wrapping_add(backend_v193);
                                let x_v196: usize = ((backend_v195) as usize);
                                let body_v197: Rc<str> = Rc::<str>::from(&(t_v189)[x_v194..x_v196]);
                                let i_v198: i32 = 0i32;
                                let acc_v199: i32 = 0i32;
                                let v200: i32 = digits_from_7(body_v197, i_v198, acc_v199);
                                let v201: i32 = v200.wrapping_neg();
                                v201
                            } else {
                                let i_v202: i32 = 0i32;
                                let acc_v203: i32 = 0i32;
                                digits_from_7(t_v189, i_v202, acc_v203)
                            }
                        } else {
                            let v206: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" id=\""); } LIT.with(|lit| lit.clone()) };
                            let backend_v207: Option<usize> = tag.find(&*v206);
                            let x_v208: Option<usize> = method3(backend_v207);
                            let mut v209: Option<i32> = x_v208.map(|x| v26(x));
                            let mut v211: i32 = v209.unwrap_or(-1i32);
                            let backend_v212: i32 = v211.wrapping_add(5i32);
                            let v213: i32 = (tag.clone().len() as i32);
                            let backend_v214: i32 = v213.wrapping_sub(backend_v212);
                            let x_v215: usize = ((backend_v212) as usize);
                            let backend_v216: i32 = backend_v212.wrapping_add(backend_v214);
                            let x_v217: usize = ((backend_v216) as usize);
                            let rest_v218: Rc<str> = Rc::<str>::from(&(tag)[x_v215..x_v217]);
                            let v219: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                            let backend_v220: Option<usize> = rest_v218.find(&*v219);
                            let x_v221: Option<usize> = method3(backend_v220);
                            let mut v222: Option<i32> = x_v221.map(|x| v26(x));
                            let backend_v224: i32 = v222.unwrap_or(-1i32);
                            let x_v225: usize = ((0i32) as usize);
                            let x_v226: usize = ((backend_v224) as usize);
                            let backend_v227: Rc<str> = Rc::<str>::from(&(rest_v218)[x_v225..x_v226]);
                            let t_v228: Rc<str> = Rc::<str>::from((backend_v227).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                            let v229: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
                            let mut v230: bool = t_v228.starts_with(&*v229);
                            if v230 {
                                let v231: i32 = (t_v228.clone().len() as i32);
                                let backend_v232: i32 = v231.wrapping_sub(1i32);
                                let x_v233: usize = ((1i32) as usize);
                                let backend_v234: i32 = 1i32.wrapping_add(backend_v232);
                                let x_v235: usize = ((backend_v234) as usize);
                                let body_v236: Rc<str> = Rc::<str>::from(&(t_v228)[x_v233..x_v235]);
                                let i_v237: i32 = 0i32;
                                let acc_v238: i32 = 0i32;
                                let v239: i32 = digits_from_7(body_v236, i_v237, acc_v238);
                                let v240: i32 = v239.wrapping_neg();
                                v240
                            } else {
                                let i_v241: i32 = 0i32;
                                let acc_v242: i32 = 0i32;
                                digits_from_7(t_v228, i_v241, acc_v242)
                            }
                        }
                    }
                };
                let v248: bool = v247 < 0i32;
                v248
            } else {
                false
            };
            let v250: i32 = if v249 {
                1i32
            } else {
                0i32
            };
            let mut c: i32 = v4.wrapping_add(v250);
            (v3, v4) = (i_v17, c);
            continue;
        }
    }
}
fn unpriced_from_27(mut lines: &Rc<RefCell<Vec<Rc<str>>>>, mut src_v1: Rc<str>, mut src_v2: &Rc<RefCell<Vec<Rc<str>>>>, mut v3: i32, mut v4: i32) -> i32 {
    loop {
        let mut v5: i32 = (lines.borrow().len() as i32);
        let mut v6: bool = v3 < v5;
        let mut v15: bool = if v6 {
            let backend_v7: Rc<str> = lines.borrow()[v3 as usize].clone();
            let v8: Rc<str> = Rc::<str>::from((backend_v7).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            let mut v9: bool = &*v8 == "}";
            let mut v13: bool = if v9 {
                let mut v10: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\t"); } LIT.with(|lit| lit.clone()) };
                let mut v11: bool = backend_v7.starts_with(&*v10);
                let v12: bool = v11 == false;
                v12
            } else {
                false
            };
            let mut v14: bool = v13 == false;
            v14
        } else {
            false
        };
        let mut v16: bool = v15 == false;
        if v16 {
            return v4;
        } else {
            let i_v17: i32 = v3.wrapping_add(1i32);
            let backend_v18: Rc<str> = lines.borrow()[v3 as usize].clone();
            let backend_v19: Rc<str> = Rc::<str>::from((backend_v18).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            let mut v20: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("{"); } LIT.with(|lit| lit.clone()) };
            let v21: bool = backend_v19.starts_with(&*v20);
            let v279: i32 = if v21 {
                let backend_v22: Rc<str> = lines.borrow()[v3 as usize].clone();
                let v23: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" id = "); } LIT.with(|lit| lit.clone()) };
                let backend_v24: Option<usize> = backend_v22.find(&*v23);
                let x_v25: Option<usize> = method3(backend_v24);
                let mut v26: Rc<dyn Fn((usize)) -> i32> = closure0();
                let mut v27: Option<i32> = x_v25.map(|x| v26(x));
                let mut v29: i32 = v27.unwrap_or(-1i32);
                let mut v30: bool = v29 >= 0i32;
                let mut id: i32 = if v30 {
                    let backend_v31: Option<usize> = backend_v22.find(&*v23);
                    let x_v32: Option<usize> = method3(backend_v31);
                    let mut v33: Option<i32> = x_v32.map(|x| v26(x));
                    let at_v35: i32 = v33.unwrap_or(-1i32);
                    let v36: bool = at_v35 < 0i32;
                    let backend_v71: Rc<str> = if v36 {
                        let mut v37: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                        v37
                    } else {
                        let backend_v38: i32 = at_v35.wrapping_add(6i32);
                        let mut v39: i32 = (backend_v22.clone().len() as i32);
                        let backend_v40: i32 = v39.wrapping_sub(backend_v38);
                        let x_v41: usize = ((backend_v38) as usize);
                        let backend_v42: i32 = backend_v38.wrapping_add(backend_v40);
                        let x_v43: usize = ((backend_v42) as usize);
                        let backend_v44: Rc<str> = Rc::<str>::from(&(backend_v22)[x_v41..x_v43]);
                        let v45: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                        let v46: bool = backend_v44.starts_with(&*v45);
                        if v46 {
                            let v47: i32 = (backend_v44.clone().len() as i32);
                            let backend_v48: i32 = v47.wrapping_sub(1i32);
                            let x_v49: usize = ((1i32) as usize);
                            let backend_v50: i32 = 1i32.wrapping_add(backend_v48);
                            let x_v51: usize = ((backend_v50) as usize);
                            let tail_v52: Rc<str> = Rc::<str>::from(&(backend_v44)[x_v49..x_v51]);
                            let backend_v53: Option<usize> = tail_v52.find(&*v45);
                            let x_v54: Option<usize> = method3(backend_v53);
                            let mut v55: Option<i32> = x_v54.map(|x| v26(x));
                            let close_v57: i32 = v55.unwrap_or(-1i32);
                            let v58: bool = close_v57 < 0i32;
                            if v58 {
                                let v59: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                v59
                            } else {
                                let x_v60: usize = ((0i32) as usize);
                                let x_v61: usize = ((close_v57) as usize);
                                let v62: Rc<str> = Rc::<str>::from(&(tail_v52)[x_v60..x_v61]);
                                v62
                            }
                        } else {
                            let i_v64: i32 = 0i32;
                            let backend_v65: i32 = value_end_from_12(backend_v44.clone(), i_v64);
                            let x_v66: usize = ((0i32) as usize);
                            let x_v67: usize = ((backend_v65) as usize);
                            let backend_v68: Rc<str> = Rc::<str>::from(&(backend_v44)[x_v66..x_v67]);
                            let v69: Rc<str> = Rc::<str>::from((backend_v68).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                            v69
                        }
                    };
                    let t_v72: Rc<str> = Rc::<str>::from((backend_v71).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                    let v73: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
                    let v74: bool = t_v72.starts_with(&*v73);
                    if v74 {
                        let v75: i32 = (t_v72.clone().len() as i32);
                        let backend_v76: i32 = v75.wrapping_sub(1i32);
                        let x_v77: usize = ((1i32) as usize);
                        let backend_v78: i32 = 1i32.wrapping_add(backend_v76);
                        let x_v79: usize = ((backend_v78) as usize);
                        let body_v80: Rc<str> = Rc::<str>::from(&(t_v72)[x_v77..x_v79]);
                        let i_v81: i32 = 0i32;
                        let acc_v82: i32 = 0i32;
                        let v83: i32 = digits_from_7(body_v80, i_v81, acc_v82);
                        let v84: i32 = v83.wrapping_neg();
                        v84
                    } else {
                        let i_v85: i32 = 0i32;
                        let acc_v86: i32 = 0i32;
                        digits_from_7(t_v72, i_v85, acc_v86)
                    }
                } else {
                    let v89: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" name = "); } LIT.with(|lit| lit.clone()) };
                    let backend_v90: Option<usize> = backend_v22.find(&*v89);
                    let x_v91: Option<usize> = method3(backend_v90);
                    let mut v92: Option<i32> = x_v91.map(|x| v26(x));
                    let at_v94: i32 = v92.unwrap_or(-1i32);
                    let v95: bool = at_v94 < 0i32;
                    let backend_v130: Rc<str> = if v95 {
                        let v96: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                        v96
                    } else {
                        let backend_v97: i32 = at_v94.wrapping_add(8i32);
                        let v98: i32 = (backend_v22.clone().len() as i32);
                        let backend_v99: i32 = v98.wrapping_sub(backend_v97);
                        let x_v100: usize = ((backend_v97) as usize);
                        let backend_v101: i32 = backend_v97.wrapping_add(backend_v99);
                        let x_v102: usize = ((backend_v101) as usize);
                        let backend_v103: Rc<str> = Rc::<str>::from(&(backend_v22)[x_v100..x_v102]);
                        let mut v104: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                        let v105: bool = backend_v103.starts_with(&*v104);
                        if v105 {
                            let v106: i32 = (backend_v103.clone().len() as i32);
                            let backend_v107: i32 = v106.wrapping_sub(1i32);
                            let x_v108: usize = ((1i32) as usize);
                            let backend_v109: i32 = 1i32.wrapping_add(backend_v107);
                            let x_v110: usize = ((backend_v109) as usize);
                            let tail_v111: Rc<str> = Rc::<str>::from(&(backend_v103)[x_v108..x_v110]);
                            let backend_v112: Option<usize> = tail_v111.find(&*v104);
                            let x_v113: Option<usize> = method3(backend_v112);
                            let mut v114: Option<i32> = x_v113.map(|x| v26(x));
                            let close_v116: i32 = v114.unwrap_or(-1i32);
                            let mut v117: bool = close_v116 < 0i32;
                            if v117 {
                                let v118: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                v118
                            } else {
                                let x_v119: usize = ((0i32) as usize);
                                let x_v120: usize = ((close_v116) as usize);
                                let v121: Rc<str> = Rc::<str>::from(&(tail_v111)[x_v119..x_v120]);
                                v121
                            }
                        } else {
                            let i_v123: i32 = 0i32;
                            let backend_v124: i32 = value_end_from_12(backend_v103.clone(), i_v123);
                            let x_v125: usize = ((0i32) as usize);
                            let x_v126: usize = ((backend_v124) as usize);
                            let backend_v127: Rc<str> = Rc::<str>::from(&(backend_v103)[x_v125..x_v126]);
                            let v128: Rc<str> = Rc::<str>::from((backend_v127).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                            v128
                        }
                    };
                    let b_v131: Rc<str> = Rc::<str>::from(backend_v130.to_lowercase());
                    let backend_v133: Rc<str> = string_concat(&["name=\"", &*b_v131, "\""]);
                    let backend_v134: Option<usize> = src_v1.find(&*backend_v133);
                    let x_v135: Option<usize> = method3(backend_v134);
                    let mut v136: Option<i32> = x_v135.map(|x| v26(x));
                    let at_v138: i32 = v136.unwrap_or(-1i32);
                    let mut v139: bool = at_v138 < 0i32;
                    if v139 {
                        -1i32
                    } else {
                        let v140: bool = at_v138 < 400i32;
                        let mut from: i32 = if v140 {
                            0i32
                        } else {
                            let v141: i32 = at_v138.wrapping_sub(400i32);
                            v141
                        };
                        let backend_v143: i32 = at_v138.wrapping_sub(from);
                        let x_v144: usize = ((from) as usize);
                        let backend_v145: i32 = from.wrapping_add(backend_v143);
                        let x_v146: usize = ((backend_v145) as usize);
                        let mut head: Rc<str> = Rc::<str>::from(&(src_v1)[x_v144..x_v146]);
                        let x_v148: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("<item "); } LIT.with(|lit| lit.clone()) };
                        let backend_v149: Option<usize> = head.rfind(&*x_v148);
                        let x_v150: Option<usize> = method3(backend_v149);
                        let mut v151: Rc<dyn Fn((usize)) -> i32> = closure1();
                        let mut v152: Option<i32> = x_v150.map(|x| v151(x));
                        let backend_v154: i32 = v152.unwrap_or(-1i32);
                        let v155: i32 = (head.clone().len() as i32);
                        let backend_v156: i32 = v155.wrapping_sub(backend_v154);
                        let x_v157: usize = ((backend_v154) as usize);
                        let backend_v158: i32 = backend_v154.wrapping_add(backend_v156);
                        let x_v159: usize = ((backend_v158) as usize);
                        let mut tag: Rc<str> = Rc::<str>::from(&(head)[x_v157..x_v159]);
                        let mut v161: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" fromid=\""); } LIT.with(|lit| lit.clone()) };
                        let backend_v162: Option<usize> = tag.find(&*v161);
                        let x_v163: Option<usize> = method3(backend_v162);
                        let mut v164: Option<i32> = x_v163.map(|x| v26(x));
                        let mut v166: i32 = v164.unwrap_or(-1i32);
                        let v167: bool = v166 >= 0i32;
                        if v167 {
                            let backend_v168: Option<usize> = tag.find(&*v161);
                            let x_v169: Option<usize> = method3(backend_v168);
                            let mut v170: Option<i32> = x_v169.map(|x| v26(x));
                            let mut v172: i32 = v170.unwrap_or(-1i32);
                            let backend_v173: i32 = v172.wrapping_add(9i32);
                            let v174: i32 = (tag.clone().len() as i32);
                            let backend_v175: i32 = v174.wrapping_sub(backend_v173);
                            let x_v176: usize = ((backend_v173) as usize);
                            let backend_v177: i32 = backend_v173.wrapping_add(backend_v175);
                            let x_v178: usize = ((backend_v177) as usize);
                            let rest_v179: Rc<str> = Rc::<str>::from(&(tag)[x_v176..x_v178]);
                            let v180: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                            let backend_v181: Option<usize> = rest_v179.find(&*v180);
                            let x_v182: Option<usize> = method3(backend_v181);
                            let mut v183: Option<i32> = x_v182.map(|x| v26(x));
                            let backend_v185: i32 = v183.unwrap_or(-1i32);
                            let x_v186: usize = ((0i32) as usize);
                            let x_v187: usize = ((backend_v185) as usize);
                            let backend_v188: Rc<str> = Rc::<str>::from(&(rest_v179)[x_v186..x_v187]);
                            let t_v189: Rc<str> = Rc::<str>::from((backend_v188).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                            let v190: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
                            let v191: bool = t_v189.starts_with(&*v190);
                            if v191 {
                                let v192: i32 = (t_v189.clone().len() as i32);
                                let backend_v193: i32 = v192.wrapping_sub(1i32);
                                let x_v194: usize = ((1i32) as usize);
                                let backend_v195: i32 = 1i32.wrapping_add(backend_v193);
                                let x_v196: usize = ((backend_v195) as usize);
                                let body_v197: Rc<str> = Rc::<str>::from(&(t_v189)[x_v194..x_v196]);
                                let i_v198: i32 = 0i32;
                                let acc_v199: i32 = 0i32;
                                let v200: i32 = digits_from_7(body_v197, i_v198, acc_v199);
                                let v201: i32 = v200.wrapping_neg();
                                v201
                            } else {
                                let i_v202: i32 = 0i32;
                                let acc_v203: i32 = 0i32;
                                digits_from_7(t_v189, i_v202, acc_v203)
                            }
                        } else {
                            let v206: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" id=\""); } LIT.with(|lit| lit.clone()) };
                            let backend_v207: Option<usize> = tag.find(&*v206);
                            let x_v208: Option<usize> = method3(backend_v207);
                            let mut v209: Option<i32> = x_v208.map(|x| v26(x));
                            let mut v211: i32 = v209.unwrap_or(-1i32);
                            let backend_v212: i32 = v211.wrapping_add(5i32);
                            let v213: i32 = (tag.clone().len() as i32);
                            let backend_v214: i32 = v213.wrapping_sub(backend_v212);
                            let x_v215: usize = ((backend_v212) as usize);
                            let backend_v216: i32 = backend_v212.wrapping_add(backend_v214);
                            let x_v217: usize = ((backend_v216) as usize);
                            let rest_v218: Rc<str> = Rc::<str>::from(&(tag)[x_v215..x_v217]);
                            let v219: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                            let backend_v220: Option<usize> = rest_v218.find(&*v219);
                            let x_v221: Option<usize> = method3(backend_v220);
                            let mut v222: Option<i32> = x_v221.map(|x| v26(x));
                            let backend_v224: i32 = v222.unwrap_or(-1i32);
                            let x_v225: usize = ((0i32) as usize);
                            let x_v226: usize = ((backend_v224) as usize);
                            let backend_v227: Rc<str> = Rc::<str>::from(&(rest_v218)[x_v225..x_v226]);
                            let t_v228: Rc<str> = Rc::<str>::from((backend_v227).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                            let v229: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
                            let mut v230: bool = t_v228.starts_with(&*v229);
                            if v230 {
                                let v231: i32 = (t_v228.clone().len() as i32);
                                let backend_v232: i32 = v231.wrapping_sub(1i32);
                                let x_v233: usize = ((1i32) as usize);
                                let backend_v234: i32 = 1i32.wrapping_add(backend_v232);
                                let x_v235: usize = ((backend_v234) as usize);
                                let body_v236: Rc<str> = Rc::<str>::from(&(t_v228)[x_v233..x_v235]);
                                let i_v237: i32 = 0i32;
                                let acc_v238: i32 = 0i32;
                                let v239: i32 = digits_from_7(body_v236, i_v237, acc_v238);
                                let v240: i32 = v239.wrapping_neg();
                                v240
                            } else {
                                let i_v241: i32 = 0i32;
                                let acc_v242: i32 = 0i32;
                                digits_from_7(t_v228, i_v241, acc_v242)
                            }
                        }
                    }
                };
                let v248: bool = id >= 0i32;
                let v277: bool = if v248 {
                    let v249: bool = id == 3031i32;
                    let mut coin: Rc<str> = if v249 {
                        let v250: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("coins::GoldCoin"); } LIT.with(|lit| lit.clone()) };
                        v250
                    } else {
                        let v251: bool = id == 3035i32;
                        if v251 {
                            let v252: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("coins::PlatinumCoin"); } LIT.with(|lit| lit.clone()) };
                            v252
                        } else {
                            let v253: bool = id == 3043i32;
                            if v253 {
                                let mut v254: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("coins::CrystalCoin"); } LIT.with(|lit| lit.clone()) };
                                v254
                            } else {
                                let v255: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                v255
                            }
                        }
                    };
                    let v259: bool = &*coin != "";
                    let mut v275: Rc<str> = if v259 {
                        let v260: Rc<str> = string_concat(&["Coin ", &*coin]);
                        v260
                    } else {
                        let i_v261: i32 = 0i32;
                        let mut best: i32 = 0i32;
                        let mut sell: i32 = best_sell_from_21(src_v2, id, i_v261, best);
                        let v264: bool = sell > 0i32;
                        if v264 {
                            let mut v265: bool = sell < 0i32;
                            let b_v271: Rc<str> = if v265 {
                                let backend_v266: i32 = sell.wrapping_neg();
                                let b_v267: Rc<str> = Rc::<str>::from((backend_v266).to_string());
                                let v269: Rc<str> = string_concat(&["(0 - ", &*b_v267, ")"]);
                                v269
                            } else {
                                let v270: Rc<str> = Rc::<str>::from((sell).to_string());
                                v270
                            };
                            let v272: Rc<str> = string_concat(&["ShopSell ", &*b_v271]);
                            v272
                        } else {
                            let v273: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("NoBuyer"); } LIT.with(|lit| lit.clone()) };
                            v273
                        }
                    };
                    let mut v276: bool = &*v275 == "NoBuyer";
                    v276
                } else {
                    false
                };
                if v277 {
                    1i32
                } else {
                    0i32
                }
            } else {
                0i32
            };
            let mut c: i32 = v4.wrapping_add(v279);
            (v3, v4) = (i_v17, c);
            continue;
        }
    }
}
fn open_from_28(mut lines: &Rc<RefCell<Vec<Rc<str>>>>, mut v1: i32, mut v2: i32) -> i32 {
    loop {
        let v3: i32 = (lines.borrow().len() as i32);
        let mut v4: bool = v1 >= v3;
        if v4 {
            return v2;
        } else {
            let mut i: i32 = v1.wrapping_add(1i32);
            let backend_v6: Rc<str> = lines.borrow()[v1 as usize].clone();
            let backend_v7: Rc<str> = Rc::<str>::from((backend_v6).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            let v8: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("{"); } LIT.with(|lit| lit.clone()) };
            let mut v9: bool = backend_v7.starts_with(&*v8);
            let mut v30: bool = if v9 {
                let backend_v10: Rc<str> = lines.borrow()[v1 as usize].clone();
                let search_v11: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" --"); } LIT.with(|lit| lit.clone()) };
                let backend_v12: Option<usize> = backend_v10.find(&*search_v11);
                let x_v13: Option<usize> = method3(backend_v12);
                let mut v14: Rc<dyn Fn((usize)) -> i32> = closure0();
                let mut v15: Option<i32> = x_v13.map(|x| v14(x));
                let at_v17: i32 = v15.unwrap_or(-1i32);
                let v18: bool = at_v17 < 0i32;
                let backend_v22: Rc<str> = if v18 {
                    backend_v10
                } else {
                    let x_v19: usize = ((0i32) as usize);
                    let x_v20: usize = ((at_v17) as usize);
                    let v21: Rc<str> = Rc::<str>::from(&(backend_v10)[x_v19..x_v20]);
                    v21
                };
                let mut t: Rc<str> = Rc::<str>::from((backend_v22).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                let search_v24: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("}"); } LIT.with(|lit| lit.clone()) };
                let mut v25: bool = t.ends_with(&*search_v24);
                let mut v28: bool = if v25 {
                    true
                } else {
                    let search_v26: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("},"); } LIT.with(|lit| lit.clone()) };
                    let mut v27: bool = t.ends_with(&*search_v26);
                    v27
                };
                let mut v29: bool = v28 == false;
                v29
            } else {
                false
            };
            let mut n: i32 = if v30 {
                let v31: i32 = v2.wrapping_add(1i32);
                v31
            } else {
                v2
            };
            (v1, v2) = (i, n);
            continue;
        }
    }
}
fn closure2() -> Rc<dyn Fn(Rc<str>) -> Rc<str>> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(Rc<str>) -> Rc<str>> = Rc::new(move |mut v0: Rc<str>| -> Rc<str> {
        let mut v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" type = "); } LIT.with(|lit| lit.clone()) };
        let mut v2: Option<usize> = v0.find(&*v1);
        let v3: Option<usize> = method3(v2);
        let mut v4: Rc<dyn Fn((usize)) -> i32> = closure0();
        let mut v5: Option<i32> = v3.map(|x| v4(x));
        let mut v7: i32 = v5.unwrap_or(-1i32);
        let v8: bool = v7 < 0i32;
        let v43: Rc<str> = if v8 {
            let mut v9: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
            v9
        } else {
            let mut v10: i32 = v7.wrapping_add(8i32);
            let mut v11: i32 = (v0.clone().len() as i32);
            let v12: i32 = v11.wrapping_sub(v10);
            let mut v13: usize = ((v10) as usize);
            let mut v14: i32 = v10.wrapping_add(v12);
            let mut v15: usize = ((v14) as usize);
            let mut v16: Rc<str> = Rc::<str>::from(&(v0)[v13..v15]);
            let mut v17: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
            let v18: bool = v16.starts_with(&*v17);
            if v18 {
                let v19: i32 = (v16.clone().len() as i32);
                let mut v20: i32 = v19.wrapping_sub(1i32);
                let v21: usize = ((1i32) as usize);
                let mut v22: i32 = 1i32.wrapping_add(v20);
                let v23: usize = ((v22) as usize);
                let v24: Rc<str> = Rc::<str>::from(&(v16)[v21..v23]);
                let mut v25: Option<usize> = v24.find(&*v17);
                let mut v26: Option<usize> = method3(v25);
                let mut v27: Option<i32> = v26.map(|x| v4(x));
                let mut v29: i32 = v27.unwrap_or(-1i32);
                let mut v30: bool = v29 < 0i32;
                if v30 {
                    let v31: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                    v31
                } else {
                    let mut v32: usize = ((0i32) as usize);
                    let mut v33: usize = ((v29) as usize);
                    let v34: Rc<str> = Rc::<str>::from(&(v24)[v32..v33]);
                    v34
                }
            } else {
                let v36: i32 = 0i32;
                let mut v37: i32 = value_end_from_12(v16.clone(), v36);
                let v38: usize = ((0i32) as usize);
                let mut v39: usize = ((v37) as usize);
                let v40: Rc<str> = Rc::<str>::from(&(v16)[v38..v39]);
                let v41: Rc<str> = Rc::<str>::from((v40).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                v41
            }
        };
        let v44: bool = "COMBAT_PHYSICALDAMAGE" == &*v43;
        let v59: Rc<str> = if v44 {
            let v45: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Physical"); } LIT.with(|lit| lit.clone()) };
            v45
        } else {
            let v46: bool = "COMBAT_FIREDAMAGE" == &*v43;
            if v46 {
                let v47: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Fire"); } LIT.with(|lit| lit.clone()) };
                v47
            } else {
                let mut v48: bool = "COMBAT_ENERGYDAMAGE" == &*v43;
                if v48 {
                    let mut v49: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Energy"); } LIT.with(|lit| lit.clone()) };
                    v49
                } else {
                    let v50: bool = "COMBAT_EARTHDAMAGE" == &*v43;
                    if v50 {
                        let v51: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Earth"); } LIT.with(|lit| lit.clone()) };
                        v51
                    } else {
                        let mut v52: bool = "COMBAT_ICEDAMAGE" == &*v43;
                        if v52 {
                            let v53: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Ice"); } LIT.with(|lit| lit.clone()) };
                            v53
                        } else {
                            let v54: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                            v54
                        }
                    }
                }
            }
        };
        let v60: bool = &*v59 != "";
        let v77: Rc<str> = if v60 {
            v59
        } else {
            let v61: bool = "COMBAT_HOLYDAMAGE" == &*v43;
            if v61 {
                let v62: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Holy"); } LIT.with(|lit| lit.clone()) };
                v62
            } else {
                let v63: bool = "COMBAT_DEATHDAMAGE" == &*v43;
                if v63 {
                    let v64: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Death"); } LIT.with(|lit| lit.clone()) };
                    v64
                } else {
                    let v65: bool = "COMBAT_DROWNDAMAGE" == &*v43;
                    if v65 {
                        let v66: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Drown"); } LIT.with(|lit| lit.clone()) };
                        v66
                    } else {
                        let v67: bool = "COMBAT_LIFEDRAIN" == &*v43;
                        if v67 {
                            let v68: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("LifeDrain"); } LIT.with(|lit| lit.clone()) };
                            v68
                        } else {
                            let v69: bool = "COMBAT_MANADRAIN" == &*v43;
                            if v69 {
                                let v70: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("ManaDrain"); } LIT.with(|lit| lit.clone()) };
                                v70
                            } else {
                                let mut v71: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                v71
                            }
                        }
                    }
                }
            }
        };
        let mut v78: bool = &*v77 == "";
        let mut v139: bool = if v78 {
            true
        } else {
            let mut v79: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" percent = "); } LIT.with(|lit| lit.clone()) };
            let v80: Option<usize> = v0.find(&*v79);
            let v81: Option<usize> = method3(v80);
            let mut v82: Option<i32> = v81.map(|x| v4(x));
            let v84: i32 = v82.unwrap_or(-1i32);
            let v85: bool = v84 < 0i32;
            let v120: Rc<str> = if v85 {
                let mut v86: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                v86
            } else {
                let v87: i32 = v84.wrapping_add(11i32);
                let v88: i32 = (v0.clone().len() as i32);
                let v89: i32 = v88.wrapping_sub(v87);
                let v90: usize = ((v87) as usize);
                let v91: i32 = v87.wrapping_add(v89);
                let mut v92: usize = ((v91) as usize);
                let mut v93: Rc<str> = Rc::<str>::from(&(v0)[v90..v92]);
                let mut v94: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                let v95: bool = v93.starts_with(&*v94);
                if v95 {
                    let v96: i32 = (v93.clone().len() as i32);
                    let mut v97: i32 = v96.wrapping_sub(1i32);
                    let v98: usize = ((1i32) as usize);
                    let v99: i32 = 1i32.wrapping_add(v97);
                    let v100: usize = ((v99) as usize);
                    let mut v101: Rc<str> = Rc::<str>::from(&(v93)[v98..v100]);
                    let v102: Option<usize> = v101.find(&*v94);
                    let v103: Option<usize> = method3(v102);
                    let mut v104: Option<i32> = v103.map(|x| v4(x));
                    let v106: i32 = v104.unwrap_or(-1i32);
                    let v107: bool = v106 < 0i32;
                    if v107 {
                        let mut v108: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                        v108
                    } else {
                        let v109: usize = ((0i32) as usize);
                        let v110: usize = ((v106) as usize);
                        let v111: Rc<str> = Rc::<str>::from(&(v101)[v109..v110]);
                        v111
                    }
                } else {
                    let v113: i32 = 0i32;
                    let mut v114: i32 = value_end_from_12(v93.clone(), v113);
                    let mut v115: usize = ((0i32) as usize);
                    let mut v116: usize = ((v114) as usize);
                    let mut v117: Rc<str> = Rc::<str>::from(&(v93)[v115..v116]);
                    let v118: Rc<str> = Rc::<str>::from((v117).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                    v118
                }
            };
            let v121: Rc<str> = Rc::<str>::from((v120).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            let v122: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
            let mut v123: bool = v121.starts_with(&*v122);
            let v137: i32 = if v123 {
                let v124: i32 = (v121.clone().len() as i32);
                let v125: i32 = v124.wrapping_sub(1i32);
                let v126: usize = ((1i32) as usize);
                let v127: i32 = 1i32.wrapping_add(v125);
                let v128: usize = ((v127) as usize);
                let v129: Rc<str> = Rc::<str>::from(&(v121)[v126..v128]);
                let v130: i32 = 0i32;
                let v131: i32 = 0i32;
                let v132: i32 = digits_from_7(v129, v130, v131);
                let v133: i32 = v132.wrapping_neg();
                v133
            } else {
                let v134: i32 = 0i32;
                let v135: i32 = 0i32;
                digits_from_7(v121, v134, v135)
            };
            let mut v138: bool = v137 == 0i32;
            v138
        };
        if v139 {
            let v140: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
            v140
        } else {
            let v142: Rc<str> = string_concat(&["resists ", &*v77, " "]);
            let v143: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" percent = "); } LIT.with(|lit| lit.clone()) };
            let v144: Option<usize> = v0.find(&*v143);
            let v145: Option<usize> = method3(v144);
            let mut v146: Option<i32> = v145.map(|x| v4(x));
            let v148: i32 = v146.unwrap_or(-1i32);
            let v149: bool = v148 < 0i32;
            let v184: Rc<str> = if v149 {
                let v150: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                v150
            } else {
                let mut v151: i32 = v148.wrapping_add(11i32);
                let mut v152: i32 = (v0.clone().len() as i32);
                let mut v153: i32 = v152.wrapping_sub(v151);
                let mut v154: usize = ((v151) as usize);
                let v155: i32 = v151.wrapping_add(v153);
                let v156: usize = ((v155) as usize);
                let mut v157: Rc<str> = Rc::<str>::from(&(v0)[v154..v156]);
                let v158: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
                let v159: bool = v157.starts_with(&*v158);
                if v159 {
                    let v160: i32 = (v157.clone().len() as i32);
                    let mut v161: i32 = v160.wrapping_sub(1i32);
                    let v162: usize = ((1i32) as usize);
                    let v163: i32 = 1i32.wrapping_add(v161);
                    let mut v164: usize = ((v163) as usize);
                    let mut v165: Rc<str> = Rc::<str>::from(&(v157)[v162..v164]);
                    let mut v166: Option<usize> = v165.find(&*v158);
                    let v167: Option<usize> = method3(v166);
                    let mut v168: Option<i32> = v167.map(|x| v4(x));
                    let mut v170: i32 = v168.unwrap_or(-1i32);
                    let v171: bool = v170 < 0i32;
                    if v171 {
                        let mut v172: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                        v172
                    } else {
                        let v173: usize = ((0i32) as usize);
                        let v174: usize = ((v170) as usize);
                        let v175: Rc<str> = Rc::<str>::from(&(v165)[v173..v174]);
                        v175
                    }
                } else {
                    let v177: i32 = 0i32;
                    let v178: i32 = value_end_from_12(v157.clone(), v177);
                    let v179: usize = ((0i32) as usize);
                    let v180: usize = ((v178) as usize);
                    let v181: Rc<str> = Rc::<str>::from(&(v157)[v179..v180]);
                    let v182: Rc<str> = Rc::<str>::from((v181).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                    v182
                }
            };
            let mut v185: Rc<str> = Rc::<str>::from((v184).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            let mut v186: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
            let mut v187: bool = v185.starts_with(&*v186);
            let v201: i32 = if v187 {
                let v188: i32 = (v185.clone().len() as i32);
                let v189: i32 = v188.wrapping_sub(1i32);
                let v190: usize = ((1i32) as usize);
                let v191: i32 = 1i32.wrapping_add(v189);
                let v192: usize = ((v191) as usize);
                let v193: Rc<str> = Rc::<str>::from(&(v185)[v190..v192]);
                let v194: i32 = 0i32;
                let v195: i32 = 0i32;
                let mut v196: i32 = digits_from_7(v193, v194, v195);
                let v197: i32 = v196.wrapping_neg();
                v197
            } else {
                let v198: i32 = 0i32;
                let v199: i32 = 0i32;
                digits_from_7(v185, v198, v199)
            };
            let v202: bool = v201 < 0i32;
            let mut v208: Rc<str> = if v202 {
                let v203: i32 = v201.wrapping_neg();
                let mut v204: Rc<str> = Rc::<str>::from((v203).to_string());
                let v206: Rc<str> = string_concat(&["(0 - ", &*v204, ")"]);
                v206
            } else {
                let v207: Rc<str> = Rc::<str>::from((v201).to_string());
                v207
            };
            let mut v209: Rc<str> = string_concat(&[&*v142, &*v208]);
            v209
        }
    }); } CLOSURE.with(|closure| closure.clone())
}
fn closure3() -> Rc<dyn Fn(Rc<str>) -> Rc<str>> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(Rc<str>) -> Rc<str>> = Rc::new(move |mut v0: Rc<str>| -> Rc<str> {
        let mut v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" name = "); } LIT.with(|lit| lit.clone()) };
        let mut v2: Option<usize> = v0.find(&*v1);
        let v3: Option<usize> = method3(v2);
        let mut v4: Rc<dyn Fn((usize)) -> i32> = closure0();
        let mut v5: Option<i32> = v3.map(|x| v4(x));
        let mut v7: i32 = v5.unwrap_or(-1i32);
        let v8: bool = v7 < 0i32;
        let v43: Rc<str> = if v8 {
            let mut v9: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
            v9
        } else {
            let mut v10: i32 = v7.wrapping_add(8i32);
            let mut v11: i32 = (v0.clone().len() as i32);
            let v12: i32 = v11.wrapping_sub(v10);
            let mut v13: usize = ((v10) as usize);
            let mut v14: i32 = v10.wrapping_add(v12);
            let mut v15: usize = ((v14) as usize);
            let mut v16: Rc<str> = Rc::<str>::from(&(v0)[v13..v15]);
            let mut v17: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
            let v18: bool = v16.starts_with(&*v17);
            if v18 {
                let v19: i32 = (v16.clone().len() as i32);
                let mut v20: i32 = v19.wrapping_sub(1i32);
                let v21: usize = ((1i32) as usize);
                let mut v22: i32 = 1i32.wrapping_add(v20);
                let v23: usize = ((v22) as usize);
                let v24: Rc<str> = Rc::<str>::from(&(v16)[v21..v23]);
                let mut v25: Option<usize> = v24.find(&*v17);
                let mut v26: Option<usize> = method3(v25);
                let mut v27: Option<i32> = v26.map(|x| v4(x));
                let mut v29: i32 = v27.unwrap_or(-1i32);
                let mut v30: bool = v29 < 0i32;
                if v30 {
                    let v31: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                    v31
                } else {
                    let mut v32: usize = ((0i32) as usize);
                    let mut v33: usize = ((v29) as usize);
                    let v34: Rc<str> = Rc::<str>::from(&(v24)[v32..v33]);
                    v34
                }
            } else {
                let v36: i32 = 0i32;
                let mut v37: i32 = value_end_from_12(v16.clone(), v36);
                let v38: usize = ((0i32) as usize);
                let mut v39: usize = ((v37) as usize);
                let v40: Rc<str> = Rc::<str>::from(&(v16)[v38..v39]);
                let v41: Rc<str> = Rc::<str>::from((v40).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                v41
            }
        };
        let v45: Rc<str> = string_concat(&["summoned \"", &*v43, "\" "]);
        let v46: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" chance = "); } LIT.with(|lit| lit.clone()) };
        let v47: Option<usize> = v0.find(&*v46);
        let mut v48: Option<usize> = method3(v47);
        let mut v49: Option<i32> = v48.map(|x| v4(x));
        let v51: i32 = v49.unwrap_or(-1i32);
        let mut v52: bool = v51 < 0i32;
        let v87: Rc<str> = if v52 {
            let v53: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
            v53
        } else {
            let v54: i32 = v51.wrapping_add(10i32);
            let mut v55: i32 = (v0.clone().len() as i32);
            let v56: i32 = v55.wrapping_sub(v54);
            let mut v57: usize = ((v54) as usize);
            let v58: i32 = v54.wrapping_add(v56);
            let v59: usize = ((v58) as usize);
            let v60: Rc<str> = Rc::<str>::from(&(v0)[v57..v59]);
            let v61: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
            let v62: bool = v60.starts_with(&*v61);
            if v62 {
                let v63: i32 = (v60.clone().len() as i32);
                let v64: i32 = v63.wrapping_sub(1i32);
                let v65: usize = ((1i32) as usize);
                let v66: i32 = 1i32.wrapping_add(v64);
                let v67: usize = ((v66) as usize);
                let v68: Rc<str> = Rc::<str>::from(&(v60)[v65..v67]);
                let v69: Option<usize> = v68.find(&*v61);
                let v70: Option<usize> = method3(v69);
                let mut v71: Option<i32> = v70.map(|x| v4(x));
                let v73: i32 = v71.unwrap_or(-1i32);
                let v74: bool = v73 < 0i32;
                if v74 {
                    let v75: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                    v75
                } else {
                    let v76: usize = ((0i32) as usize);
                    let v77: usize = ((v73) as usize);
                    let mut v78: Rc<str> = Rc::<str>::from(&(v68)[v76..v77]);
                    v78
                }
            } else {
                let v80: i32 = 0i32;
                let v81: i32 = value_end_from_12(v60.clone(), v80);
                let mut v82: usize = ((0i32) as usize);
                let v83: usize = ((v81) as usize);
                let v84: Rc<str> = Rc::<str>::from(&(v60)[v82..v83]);
                let v85: Rc<str> = Rc::<str>::from((v84).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                v85
            }
        };
        let v88: Rc<str> = Rc::<str>::from((v87).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
        let v89: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
        let v90: bool = v88.starts_with(&*v89);
        let mut v104: i32 = if v90 {
            let v91: i32 = (v88.clone().len() as i32);
            let mut v92: i32 = v91.wrapping_sub(1i32);
            let mut v93: usize = ((1i32) as usize);
            let mut v94: i32 = 1i32.wrapping_add(v92);
            let v95: usize = ((v94) as usize);
            let v96: Rc<str> = Rc::<str>::from(&(v88)[v93..v95]);
            let mut v97: i32 = 0i32;
            let v98: i32 = 0i32;
            let v99: i32 = digits_from_7(v96, v97, v98);
            let v100: i32 = v99.wrapping_neg();
            v100
        } else {
            let mut v101: i32 = 0i32;
            let v102: i32 = 0i32;
            digits_from_7(v88, v101, v102)
        };
        let v105: bool = v104 < 0i32;
        let v111: Rc<str> = if v105 {
            let v106: i32 = v104.wrapping_neg();
            let v107: Rc<str> = Rc::<str>::from((v106).to_string());
            let v109: Rc<str> = string_concat(&["(0 - ", &*v107, ")"]);
            v109
        } else {
            let v110: Rc<str> = Rc::<str>::from((v104).to_string());
            v110
        };
        let v113: Rc<str> = string_concat(&["(chance_percent ", &*v111, ") (every_ms "]);
        let mut v114: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" interval = "); } LIT.with(|lit| lit.clone()) };
        let mut v115: Option<usize> = v0.find(&*v114);
        let mut v116: Option<usize> = method3(v115);
        let mut v117: Option<i32> = v116.map(|x| v4(x));
        let mut v119: i32 = v117.unwrap_or(-1i32);
        let v120: bool = v119 < 0i32;
        let v155: Rc<str> = if v120 {
            let v121: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
            v121
        } else {
            let v122: i32 = v119.wrapping_add(12i32);
            let mut v123: i32 = (v0.clone().len() as i32);
            let v124: i32 = v123.wrapping_sub(v122);
            let v125: usize = ((v122) as usize);
            let v126: i32 = v122.wrapping_add(v124);
            let v127: usize = ((v126) as usize);
            let v128: Rc<str> = Rc::<str>::from(&(v0)[v125..v127]);
            let v129: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
            let v130: bool = v128.starts_with(&*v129);
            if v130 {
                let v131: i32 = (v128.clone().len() as i32);
                let v132: i32 = v131.wrapping_sub(1i32);
                let v133: usize = ((1i32) as usize);
                let v134: i32 = 1i32.wrapping_add(v132);
                let v135: usize = ((v134) as usize);
                let mut v136: Rc<str> = Rc::<str>::from(&(v128)[v133..v135]);
                let v137: Option<usize> = v136.find(&*v129);
                let mut v138: Option<usize> = method3(v137);
                let mut v139: Option<i32> = v138.map(|x| v4(x));
                let v141: i32 = v139.unwrap_or(-1i32);
                let v142: bool = v141 < 0i32;
                if v142 {
                    let v143: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                    v143
                } else {
                    let v144: usize = ((0i32) as usize);
                    let v145: usize = ((v141) as usize);
                    let mut v146: Rc<str> = Rc::<str>::from(&(v136)[v144..v145]);
                    v146
                }
            } else {
                let v148: i32 = 0i32;
                let v149: i32 = value_end_from_12(v128.clone(), v148);
                let v150: usize = ((0i32) as usize);
                let mut v151: usize = ((v149) as usize);
                let mut v152: Rc<str> = Rc::<str>::from(&(v128)[v150..v151]);
                let mut v153: Rc<str> = Rc::<str>::from((v152).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                v153
            }
        };
        let v156: Rc<str> = Rc::<str>::from((v155).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
        let mut v157: bool = v156.starts_with(&*v89);
        let v171: i32 = if v157 {
            let v158: i32 = (v156.clone().len() as i32);
            let v159: i32 = v158.wrapping_sub(1i32);
            let v160: usize = ((1i32) as usize);
            let mut v161: i32 = 1i32.wrapping_add(v159);
            let v162: usize = ((v161) as usize);
            let v163: Rc<str> = Rc::<str>::from(&(v156)[v160..v162]);
            let mut v164: i32 = 0i32;
            let mut v165: i32 = 0i32;
            let mut v166: i32 = digits_from_7(v163, v164, v165);
            let v167: i32 = v166.wrapping_neg();
            v167
        } else {
            let mut v168: i32 = 0i32;
            let v169: i32 = 0i32;
            digits_from_7(v156, v168, v169)
        };
        let mut v172: bool = v171 < 0i32;
        let v178: Rc<str> = if v172 {
            let v173: i32 = v171.wrapping_neg();
            let v174: Rc<str> = Rc::<str>::from((v173).to_string());
            let v176: Rc<str> = string_concat(&["(0 - ", &*v174, ")"]);
            v176
        } else {
            let v177: Rc<str> = Rc::<str>::from((v171).to_string());
            v177
        };
        let v182: Rc<str> = string_concat(&[&*v45, &*v113, &*v178, ") "]);
        let mut v183: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" count = "); } LIT.with(|lit| lit.clone()) };
        let v184: Option<usize> = v0.find(&*v183);
        let mut v185: Option<usize> = method3(v184);
        let mut v186: Option<i32> = v185.map(|x| v4(x));
        let v188: i32 = v186.unwrap_or(-1i32);
        let v189: bool = v188 < 0i32;
        let mut v224: Rc<str> = if v189 {
            let v190: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
            v190
        } else {
            let v191: i32 = v188.wrapping_add(9i32);
            let v192: i32 = (v0.clone().len() as i32);
            let v193: i32 = v192.wrapping_sub(v191);
            let v194: usize = ((v191) as usize);
            let v195: i32 = v191.wrapping_add(v193);
            let mut v196: usize = ((v195) as usize);
            let v197: Rc<str> = Rc::<str>::from(&(v0)[v194..v196]);
            let v198: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
            let v199: bool = v197.starts_with(&*v198);
            if v199 {
                let v200: i32 = (v197.clone().len() as i32);
                let v201: i32 = v200.wrapping_sub(1i32);
                let v202: usize = ((1i32) as usize);
                let v203: i32 = 1i32.wrapping_add(v201);
                let mut v204: usize = ((v203) as usize);
                let v205: Rc<str> = Rc::<str>::from(&(v197)[v202..v204]);
                let v206: Option<usize> = v205.find(&*v198);
                let v207: Option<usize> = method3(v206);
                let mut v208: Option<i32> = v207.map(|x| v4(x));
                let v210: i32 = v208.unwrap_or(-1i32);
                let mut v211: bool = v210 < 0i32;
                if v211 {
                    let v212: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                    v212
                } else {
                    let v213: usize = ((0i32) as usize);
                    let v214: usize = ((v210) as usize);
                    let v215: Rc<str> = Rc::<str>::from(&(v205)[v213..v214]);
                    v215
                }
            } else {
                let v217: i32 = 0i32;
                let v218: i32 = value_end_from_12(v197.clone(), v217);
                let v219: usize = ((0i32) as usize);
                let v220: usize = ((v218) as usize);
                let v221: Rc<str> = Rc::<str>::from(&(v197)[v219..v220]);
                let mut v222: Rc<str> = Rc::<str>::from((v221).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                v222
            }
        };
        let v225: Rc<str> = Rc::<str>::from((v224).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
        let mut v226: bool = v225.starts_with(&*v89);
        let v240: i32 = if v226 {
            let v227: i32 = (v225.clone().len() as i32);
            let v228: i32 = v227.wrapping_sub(1i32);
            let v229: usize = ((1i32) as usize);
            let mut v230: i32 = 1i32.wrapping_add(v228);
            let v231: usize = ((v230) as usize);
            let v232: Rc<str> = Rc::<str>::from(&(v225)[v229..v231]);
            let v233: i32 = 0i32;
            let v234: i32 = 0i32;
            let v235: i32 = digits_from_7(v232, v233, v234);
            let v236: i32 = v235.wrapping_neg();
            v236
        } else {
            let v237: i32 = 0i32;
            let v238: i32 = 0i32;
            digits_from_7(v225, v237, v238)
        };
        let v241: bool = v240 < 0i32;
        let v247: Rc<str> = if v241 {
            let v242: i32 = v240.wrapping_neg();
            let mut v243: Rc<str> = Rc::<str>::from((v242).to_string());
            let v245: Rc<str> = string_concat(&["(0 - ", &*v243, ")"]);
            v245
        } else {
            let v246: Rc<str> = Rc::<str>::from((v240).to_string());
            v246
        };
        let v248: Rc<str> = string_concat(&[&*v182, &*v247]);
        v248
    }); } CLOSURE.with(|closure| closure.clone())
}
fn files_2(mut src_v0: Rc<str>, mut src_v1: &Rc<RefCell<Vec<Rc<str>>>>, mut backend_v2: Rc<str>, mut a_v3: Rc<str>, mut a_v4: Rc<str>, mut a_v5: Rc<str>) -> (Rc<str>, Rc<str>, Rc<str>) {
    loop {
        let mut search: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(";"); } LIT.with(|lit| lit.clone()) };
        let backend_v7: Option<usize> = backend_v2.find(&*search);
        let x_v8: Option<usize> = method3(backend_v7);
        let mut v9: Rc<dyn Fn((usize)) -> i32> = closure0();
        let mut v10: Option<i32> = x_v8.map(|x| v9(x));
        let at_v12: i32 = v10.unwrap_or(-1i32);
        let mut v13: bool = at_v12 < 0i32;
        let backend_v17: Rc<str> = if v13 {
            backend_v2.clone()
        } else {
            let x_v14: usize = ((0i32) as usize);
            let x_v15: usize = ((at_v12) as usize);
            let mut v16: Rc<str> = Rc::<str>::from(&(backend_v2)[x_v14..x_v15]);
            v16
        };
        let v18: Rc<str> = Rc::<str>::from((backend_v17).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
        let v19: bool = &*v18 == "";
        if v19 {
            return (a_v3, a_v4, a_v5);
        } else {
            let backend_v20: Option<usize> = backend_v2.find(&*search);
            let x_v21: Option<usize> = method3(backend_v20);
            let mut v22: Option<i32> = x_v21.map(|x| v9(x));
            let at_v24: i32 = v22.unwrap_or(-1i32);
            let mut v25: bool = at_v24 < 0i32;
            let rest_v34: Rc<str> = if v25 {
                let mut v26: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                v26
            } else {
                let backend_v27: i32 = at_v24.wrapping_add(1i32);
                let mut v28: i32 = (backend_v2.clone().len() as i32);
                let backend_v29: i32 = v28.wrapping_sub(backend_v27);
                let x_v30: usize = ((backend_v27) as usize);
                let backend_v31: i32 = backend_v27.wrapping_add(backend_v29);
                let x_v32: usize = ((backend_v31) as usize);
                let mut v33: Rc<str> = Rc::<str>::from(&(backend_v2)[x_v30..x_v32]);
                v33
            };
            let backend_v35: Option<usize> = backend_v2.find(&*search);
            let x_v36: Option<usize> = method3(backend_v35);
            let mut v37: Option<i32> = x_v36.map(|x| v9(x));
            let at_v39: i32 = v37.unwrap_or(-1i32);
            let v40: bool = at_v39 < 0i32;
            let backend_v44: Rc<str> = if v40 {
                backend_v2
            } else {
                let x_v41: usize = ((0i32) as usize);
                let x_v42: usize = ((at_v39) as usize);
                let v43: Rc<str> = Rc::<str>::from(&(backend_v2)[x_v41..x_v42]);
                v43
            };
            let backend_v45: Rc<str> = Rc::<str>::from((backend_v44).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            let v47: Result<Vec<u8>, std::io::Error> = std::fs::read(&*backend_v45);
            let mut v49: Vec<u8> = v47.unwrap();
            let mut bytes: Vec<u8> = method1(v49);
            let mut v52: Result<std::string::String, std::string::FromUtf8Error> = std::string::String::from_utf8(bytes);
            let backend_v54: std::string::String = v52.unwrap();
            let backend_v56: Rc<str> = Rc::<str>::from(String::as_str(&backend_v54));
            let mut lines: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(backend_v56.lines().map(Rc::<str>::from).collect::<Vec<Rc<str>>>()));
            let prefix_v58: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("local mType = Game.createMonsterType(\""); } LIT.with(|lit| lit.clone()) };
            let i_v59: i32 = 0i32;
            let text_v60: Rc<str> = scalar_from_4(&lines, prefix_v58.clone(), i_v59);
            let mut name: Rc<str> = loop_6(text_v60);
            let old_v62: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
            let new_v63: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("_"); } LIT.with(|lit| lit.clone()) };
            let backend_v64: Rc<str> = Rc::<str>::from(name.replace(&*old_v62, &*new_v63));
            let old_v65: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("'"); } LIT.with(|lit| lit.clone()) };
            let new_v66: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
            let backend_v67: Rc<str> = Rc::<str>::from(backend_v64.replace(&*old_v65, &*new_v66));
            let old_v68: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" "); } LIT.with(|lit| lit.clone()) };
            let backend_v69: Rc<str> = Rc::<str>::from(backend_v67.replace(&*old_v68, &*new_v63));
            let mut f: Rc<str> = Rc::<str>::from(backend_v69.to_lowercase());
            let prefix_v71: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("monster.experience ="); } LIT.with(|lit| lit.clone()) };
            let i_v72: i32 = 0i32;
            let backend_v73: Rc<str> = scalar_from_4(&lines, prefix_v71, i_v72);
            let t_v74: Rc<str> = Rc::<str>::from((backend_v73).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            let v75: bool = t_v74.starts_with(&*old_v62);
            let backend_v89: i32 = if v75 {
                let v76: i32 = (t_v74.clone().len() as i32);
                let backend_v77: i32 = v76.wrapping_sub(1i32);
                let x_v78: usize = ((1i32) as usize);
                let backend_v79: i32 = 1i32.wrapping_add(backend_v77);
                let x_v80: usize = ((backend_v79) as usize);
                let body_v81: Rc<str> = Rc::<str>::from(&(t_v74)[x_v78..x_v80]);
                let i_v82: i32 = 0i32;
                let acc_v83: i32 = 0i32;
                let v84: i32 = digits_from_7(body_v81, i_v82, acc_v83);
                let v85: i32 = v84.wrapping_neg();
                v85
            } else {
                let i_v86: i32 = 0i32;
                let acc_v87: i32 = 0i32;
                digits_from_7(t_v74, i_v86, acc_v87)
            };
            let v90: bool = backend_v89 < 0i32;
            let b_v96: Rc<str> = if v90 {
                let backend_v91: i32 = backend_v89.wrapping_neg();
                let b_v92: Rc<str> = Rc::<str>::from((backend_v91).to_string());
                let mut v94: Rc<str> = string_concat(&["(0 - ", &*b_v92, ")"]);
                v94
            } else {
                let v95: Rc<str> = Rc::<str>::from((backend_v89).to_string());
                v95
            };
            let a_v98: Rc<str> = string_concat(&["experience = units::amount_of ", &*b_v96, "; health = quantity::hp "]);
            let prefix_v99: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("monster.maxHealth ="); } LIT.with(|lit| lit.clone()) };
            let i_v100: i32 = 0i32;
            let backend_v101: Rc<str> = scalar_from_4(&lines, prefix_v99, i_v100);
            let t_v102: Rc<str> = Rc::<str>::from((backend_v101).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            let v103: bool = t_v102.starts_with(&*old_v62);
            let backend_v117: i32 = if v103 {
                let mut v104: i32 = (t_v102.clone().len() as i32);
                let backend_v105: i32 = v104.wrapping_sub(1i32);
                let x_v106: usize = ((1i32) as usize);
                let backend_v107: i32 = 1i32.wrapping_add(backend_v105);
                let x_v108: usize = ((backend_v107) as usize);
                let body_v109: Rc<str> = Rc::<str>::from(&(t_v102)[x_v106..x_v108]);
                let i_v110: i32 = 0i32;
                let acc_v111: i32 = 0i32;
                let v112: i32 = digits_from_7(body_v109, i_v110, acc_v111);
                let v113: i32 = v112.wrapping_neg();
                v113
            } else {
                let i_v114: i32 = 0i32;
                let acc_v115: i32 = 0i32;
                digits_from_7(t_v102, i_v114, acc_v115)
            };
            let v118: bool = backend_v117 < 0i32;
            let b_v124: Rc<str> = if v118 {
                let backend_v119: i32 = backend_v117.wrapping_neg();
                let b_v120: Rc<str> = Rc::<str>::from((backend_v119).to_string());
                let v122: Rc<str> = string_concat(&["(0 - ", &*b_v120, ")"]);
                v122
            } else {
                let mut v123: Rc<str> = Rc::<str>::from((backend_v117).to_string());
                v123
            };
            let a_v126: Rc<str> = string_concat(&[&*a_v98, &*b_v124, "; speed = units::amount_of "]);
            let prefix_v127: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("monster.speed ="); } LIT.with(|lit| lit.clone()) };
            let i_v128: i32 = 0i32;
            let backend_v129: Rc<str> = scalar_from_4(&lines, prefix_v127, i_v128);
            let t_v130: Rc<str> = Rc::<str>::from((backend_v129).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            let v131: bool = t_v130.starts_with(&*old_v62);
            let backend_v145: i32 = if v131 {
                let v132: i32 = (t_v130.clone().len() as i32);
                let backend_v133: i32 = v132.wrapping_sub(1i32);
                let x_v134: usize = ((1i32) as usize);
                let backend_v135: i32 = 1i32.wrapping_add(backend_v133);
                let x_v136: usize = ((backend_v135) as usize);
                let body_v137: Rc<str> = Rc::<str>::from(&(t_v130)[x_v134..x_v136]);
                let i_v138: i32 = 0i32;
                let acc_v139: i32 = 0i32;
                let v140: i32 = digits_from_7(body_v137, i_v138, acc_v139);
                let v141: i32 = v140.wrapping_neg();
                v141
            } else {
                let i_v142: i32 = 0i32;
                let acc_v143: i32 = 0i32;
                digits_from_7(t_v130, i_v142, acc_v143)
            };
            let mut v146: bool = backend_v145 < 0i32;
            let b_v152: Rc<str> = if v146 {
                let backend_v147: i32 = backend_v145.wrapping_neg();
                let b_v148: Rc<str> = Rc::<str>::from((backend_v147).to_string());
                let v150: Rc<str> = string_concat(&["(0 - ", &*b_v148, ")"]);
                v150
            } else {
                let mut v151: Rc<str> = Rc::<str>::from((backend_v145).to_string());
                v151
            };
            let a_v154: Rc<str> = string_concat(&["\n\n:= ", &*f]);
            let a_v155: Rc<str> = string_concat(&[&*a_v154, "_"]);
            let a_v161: Rc<str> = string_concat(&[&*a_v155, "vitals () : vital_part = { ", &*a_v126, &*b_v152, " }"]);
            let prefix_v162: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("armor ="); } LIT.with(|lit| lit.clone()) };
            let i_v163: i32 = 0i32;
            let backend_v164: Rc<str> = scalar_from_4(&lines, prefix_v162, i_v163);
            let t_v165: Rc<str> = Rc::<str>::from((backend_v164).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            let mut v166: bool = t_v165.starts_with(&*old_v62);
            let backend_v180: i32 = if v166 {
                let v167: i32 = (t_v165.clone().len() as i32);
                let backend_v168: i32 = v167.wrapping_sub(1i32);
                let x_v169: usize = ((1i32) as usize);
                let backend_v170: i32 = 1i32.wrapping_add(backend_v168);
                let x_v171: usize = ((backend_v170) as usize);
                let body_v172: Rc<str> = Rc::<str>::from(&(t_v165)[x_v169..x_v171]);
                let i_v173: i32 = 0i32;
                let acc_v174: i32 = 0i32;
                let v175: i32 = digits_from_7(body_v172, i_v173, acc_v174);
                let v176: i32 = v175.wrapping_neg();
                v176
            } else {
                let i_v177: i32 = 0i32;
                let acc_v178: i32 = 0i32;
                digits_from_7(t_v165, i_v177, acc_v178)
            };
            let v181: bool = backend_v180 < 0i32;
            let b_v187: Rc<str> = if v181 {
                let backend_v182: i32 = backend_v180.wrapping_neg();
                let b_v183: Rc<str> = Rc::<str>::from((backend_v182).to_string());
                let mut v185: Rc<str> = string_concat(&["(0 - ", &*b_v183, ")"]);
                v185
            } else {
                let mut v186: Rc<str> = Rc::<str>::from((backend_v180).to_string());
                v186
            };
            let a_v189: Rc<str> = string_concat(&["armor = ", &*b_v187, "; defense_value = "]);
            let prefix_v190: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("defense ="); } LIT.with(|lit| lit.clone()) };
            let i_v191: i32 = 0i32;
            let backend_v192: Rc<str> = scalar_from_4(&lines, prefix_v190, i_v191);
            let t_v193: Rc<str> = Rc::<str>::from((backend_v192).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            let v194: bool = t_v193.starts_with(&*old_v62);
            let backend_v208: i32 = if v194 {
                let v195: i32 = (t_v193.clone().len() as i32);
                let backend_v196: i32 = v195.wrapping_sub(1i32);
                let x_v197: usize = ((1i32) as usize);
                let backend_v198: i32 = 1i32.wrapping_add(backend_v196);
                let x_v199: usize = ((backend_v198) as usize);
                let body_v200: Rc<str> = Rc::<str>::from(&(t_v193)[x_v197..x_v199]);
                let i_v201: i32 = 0i32;
                let acc_v202: i32 = 0i32;
                let v203: i32 = digits_from_7(body_v200, i_v201, acc_v202);
                let mut v204: i32 = v203.wrapping_neg();
                v204
            } else {
                let i_v205: i32 = 0i32;
                let acc_v206: i32 = 0i32;
                digits_from_7(t_v193, i_v205, acc_v206)
            };
            let mut v209: bool = backend_v208 < 0i32;
            let b_v215: Rc<str> = if v209 {
                let backend_v210: i32 = backend_v208.wrapping_neg();
                let b_v211: Rc<str> = Rc::<str>::from((backend_v210).to_string());
                let v213: Rc<str> = string_concat(&["(0 - ", &*b_v211, ")"]);
                v213
            } else {
                let v214: Rc<str> = Rc::<str>::from((backend_v208).to_string());
                v214
            };
            let a_v217: Rc<str> = string_concat(&[&*a_v189, &*b_v215, "; target_distance = tiles "]);
            let prefix_v218: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("targetDistance ="); } LIT.with(|lit| lit.clone()) };
            let i_v219: i32 = 0i32;
            let backend_v220: Rc<str> = scalar_from_4(&lines, prefix_v218, i_v219);
            let t_v221: Rc<str> = Rc::<str>::from((backend_v220).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            let mut v222: bool = t_v221.starts_with(&*old_v62);
            let backend_v236: i32 = if v222 {
                let v223: i32 = (t_v221.clone().len() as i32);
                let backend_v224: i32 = v223.wrapping_sub(1i32);
                let x_v225: usize = ((1i32) as usize);
                let backend_v226: i32 = 1i32.wrapping_add(backend_v224);
                let x_v227: usize = ((backend_v226) as usize);
                let body_v228: Rc<str> = Rc::<str>::from(&(t_v221)[x_v225..x_v227]);
                let i_v229: i32 = 0i32;
                let acc_v230: i32 = 0i32;
                let v231: i32 = digits_from_7(body_v228, i_v229, acc_v230);
                let v232: i32 = v231.wrapping_neg();
                v232
            } else {
                let i_v233: i32 = 0i32;
                let acc_v234: i32 = 0i32;
                digits_from_7(t_v221, i_v233, acc_v234)
            };
            let v237: bool = backend_v236 < 0i32;
            let b_v243: Rc<str> = if v237 {
                let backend_v238: i32 = backend_v236.wrapping_neg();
                let b_v239: Rc<str> = Rc::<str>::from((backend_v238).to_string());
                let v241: Rc<str> = string_concat(&["(0 - ", &*b_v239, ")"]);
                v241
            } else {
                let v242: Rc<str> = Rc::<str>::from((backend_v236).to_string());
                v242
            };
            let a_v245: Rc<str> = string_concat(&[&*a_v217, &*b_v243, "; run_health = quantity::hp "]);
            let prefix_v246: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("runHealth ="); } LIT.with(|lit| lit.clone()) };
            let i_v247: i32 = 0i32;
            let backend_v248: Rc<str> = scalar_from_4(&lines, prefix_v246, i_v247);
            let t_v249: Rc<str> = Rc::<str>::from((backend_v248).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            let v250: bool = t_v249.starts_with(&*old_v62);
            let backend_v264: i32 = if v250 {
                let v251: i32 = (t_v249.clone().len() as i32);
                let backend_v252: i32 = v251.wrapping_sub(1i32);
                let x_v253: usize = ((1i32) as usize);
                let backend_v254: i32 = 1i32.wrapping_add(backend_v252);
                let x_v255: usize = ((backend_v254) as usize);
                let body_v256: Rc<str> = Rc::<str>::from(&(t_v249)[x_v253..x_v255]);
                let i_v257: i32 = 0i32;
                let acc_v258: i32 = 0i32;
                let v259: i32 = digits_from_7(body_v256, i_v257, acc_v258);
                let v260: i32 = v259.wrapping_neg();
                v260
            } else {
                let i_v261: i32 = 0i32;
                let acc_v262: i32 = 0i32;
                digits_from_7(t_v249, i_v261, acc_v262)
            };
            let mut v265: bool = backend_v264 < 0i32;
            let b_v271: Rc<str> = if v265 {
                let backend_v266: i32 = backend_v264.wrapping_neg();
                let b_v267: Rc<str> = Rc::<str>::from((backend_v266).to_string());
                let v269: Rc<str> = string_concat(&["(0 - ", &*b_v267, ")"]);
                v269
            } else {
                let v270: Rc<str> = Rc::<str>::from((backend_v264).to_string());
                v270
            };
            let a_v290: Rc<str> = string_concat(&[&*a_v161, &*a_v155, "guard () : guard_part = { ", &*a_v245, &*b_v271, " }", &*a_v155, "stats () : combat_stats = { vital = ", &*f, "_vitals (); guard = ", &*f, "_guard () }"]);
            let header_v291: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("monster.attacks = {"); } LIT.with(|lit| lit.clone()) };
            let i_v292: i32 = 0i32;
            let at_v293: i32 = header_from_8(&lines, header_v291.clone(), i_v292);
            let v294: bool = at_v293 < 0i32;
            let s_v297: i32 = if v294 {
                let v295: i32 = (lines.borrow().len() as i32);
                v295
            } else {
                let v296: i32 = at_v293.wrapping_add(1i32);
                v296
            };
            let c_v298: i32 = 0i32;
            let c_v299: i32 = entries_in_9(&lines, s_v297, c_v298);
            let k_v300: US0 = US0::US0_Attack;
            let j_v301: i32 = 1i32;
            let a_v302: Rc<str> = defs_upto_10(&lines, f.clone(), k_v300, s_v297, j_v301, c_v299);
            let a_v303: Rc<str> = string_concat(&[&*f, "_"]);
            let b_v305: Rc<str> = string_concat(&[&*a_v303, "attacks"]);
            let v306: bool = c_v299 == 0i32;
            let rest_v310: Rc<str> = if v306 {
                new_v66.clone()
            } else {
                let k_v307: US0 = US0::US0_Attack;
                let j_v308: i32 = 1i32;
                names_upto_13(f.clone(), k_v307, j_v308, c_v299)
            };
            let c_v311: i32 = 0i32;
            let v312: i32 = count_items_14(rest_v310.clone(), c_v311);
            let v313: i32 = v312.wrapping_add(4i32);
            let mut v314: i32 = v313.wrapping_sub(1i32);
            let n_v315: i32 = v314.wrapping_div(4i32);
            let v316: bool = n_v315 <= 1i32;
            let b_v339: Rc<str> = if v316 {
                let a_v320: Rc<str> = string_concat(&["\n\n:= ", &*b_v305, " () : array (timed offense) = "]);
                let v321: bool = &*rest_v310 == "";
                let b_v325: Rc<str> = if v321 {
                    let v322: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("no_attacks ()"); } LIT.with(|lit| lit.clone()) };
                    v322
                } else {
                    let v324: Rc<str> = string_concat(&[";[ ", &*rest_v310, " ]"]);
                    v324
                };
                let v326: Rc<str> = string_concat(&[&*a_v320, &*b_v325]);
                v326
            } else {
                let s_v327: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("array (timed offense)"); } LIT.with(|lit| lit.clone()) };
                let s_v328: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("no_attacks ()"); } LIT.with(|lit| lit.clone()) };
                let p_v329: i32 = 1i32;
                let a_v330: Rc<str> = parts_upto_15(b_v305.clone(), s_v327.clone(), &s_v328, rest_v310, p_v329, n_v315);
                let a_v335: Rc<str> = string_concat(&[&*a_v330, "\n\n:= ", &*b_v305, " () : array (timed offense) = "]);
                let p_v336: i32 = 1i32;
                let b_v337: Rc<str> = appended_18(b_v305, &s_v327, &s_v328, p_v336, n_v315);
                let v338: Rc<str> = string_concat(&[&*a_v335, &*b_v337]);
                v338
            };
            let a_v340: Rc<str> = string_concat(&[&*a_v302, &*b_v339]);
            let header_v341: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("monster.defenses = {"); } LIT.with(|lit| lit.clone()) };
            let i_v342: i32 = 0i32;
            let at_v343: i32 = header_from_8(&lines, header_v341.clone(), i_v342);
            let v344: bool = at_v343 < 0i32;
            let s_v347: i32 = if v344 {
                let v345: i32 = (lines.borrow().len() as i32);
                v345
            } else {
                let v346: i32 = at_v343.wrapping_add(1i32);
                v346
            };
            let c_v348: i32 = 0i32;
            let c_v349: i32 = entries_in_9(&lines, s_v347, c_v348);
            let k_v350: US0 = US0::US0_Defense;
            let j_v351: i32 = 1i32;
            let a_v352: Rc<str> = defs_upto_10(&lines, f.clone(), k_v350, s_v347, j_v351, c_v349);
            let b_v354: Rc<str> = string_concat(&[&*a_v303, "defenses"]);
            let v355: bool = c_v349 == 0i32;
            let rest_v359: Rc<str> = if v355 {
                new_v66.clone()
            } else {
                let k_v356: US0 = US0::US0_Defense;
                let j_v357: i32 = 1i32;
                names_upto_13(f.clone(), k_v356, j_v357, c_v349)
            };
            let c_v360: i32 = 0i32;
            let mut v361: i32 = count_items_14(rest_v359.clone(), c_v360);
            let v362: i32 = v361.wrapping_add(4i32);
            let v363: i32 = v362.wrapping_sub(1i32);
            let n_v364: i32 = v363.wrapping_div(4i32);
            let mut v365: bool = n_v364 <= 1i32;
            let b_v388: Rc<str> = if v365 {
                let a_v369: Rc<str> = string_concat(&["\n\n:= ", &*b_v354, " () : array (timed defense) = "]);
                let v370: bool = &*rest_v359 == "";
                let b_v374: Rc<str> = if v370 {
                    let v371: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("no_defenses ()"); } LIT.with(|lit| lit.clone()) };
                    v371
                } else {
                    let v373: Rc<str> = string_concat(&[";[ ", &*rest_v359, " ]"]);
                    v373
                };
                let v375: Rc<str> = string_concat(&[&*a_v369, &*b_v374]);
                v375
            } else {
                let s_v376: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("array (timed defense)"); } LIT.with(|lit| lit.clone()) };
                let s_v377: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("no_defenses ()"); } LIT.with(|lit| lit.clone()) };
                let p_v378: i32 = 1i32;
                let a_v379: Rc<str> = parts_upto_15(b_v354.clone(), s_v376.clone(), &s_v377, rest_v359, p_v378, n_v364);
                let a_v384: Rc<str> = string_concat(&[&*a_v379, "\n\n:= ", &*b_v354, " () : array (timed defense) = "]);
                let p_v385: i32 = 1i32;
                let b_v386: Rc<str> = appended_18(b_v354, &s_v376, &s_v377, p_v385, n_v364);
                let v387: Rc<str> = string_concat(&[&*a_v384, &*b_v386]);
                v387
            };
            let a_v390: Rc<str> = string_concat(&[&*a_v340, &*a_v352, &*b_v388]);
            let s_v391: Rc<str> = string_concat(&[&*f, "_resistances"]);
            let render_v392: Rc<dyn Fn(Rc<str>) -> Rc<str>> = closure2();
            let header_v393: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("monster.elements = {"); } LIT.with(|lit| lit.clone()) };
            let i_v394: i32 = 0i32;
            let at_v395: i32 = header_from_8(&lines, header_v393, i_v394);
            let v396: bool = at_v395 < 0i32;
            let i_v399: i32 = if v396 {
                let v397: i32 = (lines.borrow().len() as i32);
                v397
            } else {
                let v398: i32 = at_v395.wrapping_add(1i32);
                v398
            };
            let rest_v400: Rc<str> = joined_from_19(&lines, render_v392, i_v399, new_v66.clone());
            let c_v401: i32 = 0i32;
            let v402: i32 = count_items_14(rest_v400.clone(), c_v401);
            let v403: i32 = v402.wrapping_add(4i32);
            let mut v404: i32 = v403.wrapping_sub(1i32);
            let n_v405: i32 = v404.wrapping_div(4i32);
            let v406: bool = n_v405 <= 1i32;
            let b_v429: Rc<str> = if v406 {
                let a_v410: Rc<str> = string_concat(&["\n\n:= ", &*s_v391, " () : array resistance = "]);
                let v411: bool = &*rest_v400 == "";
                let b_v415: Rc<str> = if v411 {
                    let v412: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("no_resistances ()"); } LIT.with(|lit| lit.clone()) };
                    v412
                } else {
                    let v414: Rc<str> = string_concat(&[";[ ", &*rest_v400, " ]"]);
                    v414
                };
                let v416: Rc<str> = string_concat(&[&*a_v410, &*b_v415]);
                v416
            } else {
                let s_v417: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("array resistance"); } LIT.with(|lit| lit.clone()) };
                let s_v418: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("no_resistances ()"); } LIT.with(|lit| lit.clone()) };
                let p_v419: i32 = 1i32;
                let a_v420: Rc<str> = parts_upto_15(s_v391.clone(), s_v417.clone(), &s_v418, rest_v400, p_v419, n_v405);
                let a_v425: Rc<str> = string_concat(&[&*a_v420, "\n\n:= ", &*s_v391, " () : array resistance = "]);
                let p_v426: i32 = 1i32;
                let b_v427: Rc<str> = appended_18(s_v391, &s_v417, &s_v418, p_v426, n_v405);
                let v428: Rc<str> = string_concat(&[&*a_v425, &*b_v427]);
                v428
            };
            let a_v430: Rc<str> = string_concat(&[&*a_v390, &*b_v429]);
            let s_v431: Rc<str> = string_concat(&[&*f, "_summons"]);
            let render_v432: Rc<dyn Fn(Rc<str>) -> Rc<str>> = closure3();
            let header_v433: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("monster.summon = {"); } LIT.with(|lit| lit.clone()) };
            let i_v434: i32 = 0i32;
            let at_v435: i32 = header_from_8(&lines, header_v433, i_v434);
            let v436: bool = at_v435 < 0i32;
            let i_v439: i32 = if v436 {
                let v437: i32 = (lines.borrow().len() as i32);
                v437
            } else {
                let v438: i32 = at_v435.wrapping_add(1i32);
                v438
            };
            let rest_v440: Rc<str> = joined_from_19(&lines, render_v432, i_v439, new_v66.clone());
            let c_v441: i32 = 0i32;
            let v442: i32 = count_items_14(rest_v440.clone(), c_v441);
            let v443: i32 = v442.wrapping_add(4i32);
            let v444: i32 = v443.wrapping_sub(1i32);
            let n_v445: i32 = v444.wrapping_div(4i32);
            let v446: bool = n_v445 <= 1i32;
            let b_v469: Rc<str> = if v446 {
                let a_v450: Rc<str> = string_concat(&["\n\n:= ", &*s_v431, " () : array summon = "]);
                let v451: bool = &*rest_v440 == "";
                let b_v455: Rc<str> = if v451 {
                    let v452: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("no_summons ()"); } LIT.with(|lit| lit.clone()) };
                    v452
                } else {
                    let v454: Rc<str> = string_concat(&[";[ ", &*rest_v440, " ]"]);
                    v454
                };
                let v456: Rc<str> = string_concat(&[&*a_v450, &*b_v455]);
                v456
            } else {
                let s_v457: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("array summon"); } LIT.with(|lit| lit.clone()) };
                let s_v458: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("no_summons ()"); } LIT.with(|lit| lit.clone()) };
                let p_v459: i32 = 1i32;
                let a_v460: Rc<str> = parts_upto_15(s_v431.clone(), s_v457.clone(), &s_v458, rest_v440, p_v459, n_v445);
                let a_v465: Rc<str> = string_concat(&[&*a_v460, "\n\n:= ", &*s_v431, " () : array summon = "]);
                let p_v466: i32 = 1i32;
                let b_v467: Rc<str> = appended_18(s_v431, &s_v457, &s_v458, p_v466, n_v445);
                let v468: Rc<str> = string_concat(&[&*a_v465, &*b_v467]);
                v468
            };
            let a_v470: Rc<str> = string_concat(&[&*a_v430, &*b_v469]);
            let header_v471: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("monster.loot = {"); } LIT.with(|lit| lit.clone()) };
            let i_v472: i32 = 0i32;
            let at_v473: i32 = header_from_8(&lines, header_v471.clone(), i_v472);
            let v474: bool = at_v473 < 0i32;
            let s_v477: i32 = if v474 {
                let v475: i32 = (lines.borrow().len() as i32);
                v475
            } else {
                let v476: i32 = at_v473.wrapping_add(1i32);
                v476
            };
            let c_v478: i32 = 0i32;
            let c_v479: i32 = entries_in_9(&lines, s_v477, c_v478);
            let mut spec: Rc<str> = string_concat(&[&*f, "_loot"]);
            let j_v481: i32 = 1i32;
            let a_v482: Rc<str> = loot_defs_upto_20(&lines, src_v0.clone(), src_v1, f.clone(), s_v477, j_v481, c_v479);
            let j_v483: i32 = 1i32;
            let rest_v484: Rc<str> = loot_names_upto_22(&lines, src_v0.clone(), src_v1, f.clone(), s_v477, j_v483, c_v479, new_v66.clone());
            let c_v485: i32 = 0i32;
            let mut v486: i32 = count_items_14(rest_v484.clone(), c_v485);
            let v487: i32 = v486.wrapping_add(4i32);
            let v488: i32 = v487.wrapping_sub(1i32);
            let n_v489: i32 = v488.wrapping_div(4i32);
            let v490: bool = n_v489 <= 1i32;
            let b_v513: Rc<str> = if v490 {
                let a_v494: Rc<str> = string_concat(&["\n\n:= ", &*spec, " () : array drop = "]);
                let v495: bool = &*rest_v484 == "";
                let b_v499: Rc<str> = if v495 {
                    let v496: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("no_loot ()"); } LIT.with(|lit| lit.clone()) };
                    v496
                } else {
                    let v498: Rc<str> = string_concat(&[";[ ", &*rest_v484, " ]"]);
                    v498
                };
                let v500: Rc<str> = string_concat(&[&*a_v494, &*b_v499]);
                v500
            } else {
                let s_v501: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("array drop"); } LIT.with(|lit| lit.clone()) };
                let s_v502: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("no_loot ()"); } LIT.with(|lit| lit.clone()) };
                let p_v503: i32 = 1i32;
                let a_v504: Rc<str> = parts_upto_15(spec.clone(), s_v501.clone(), &s_v502, rest_v484, p_v503, n_v489);
                let a_v509: Rc<str> = string_concat(&[&*a_v504, "\n\n:= ", &*spec, " () : array drop = "]);
                let p_v510: i32 = 1i32;
                let b_v511: Rc<str> = appended_18(spec, &s_v501, &s_v502, p_v510, n_v489);
                let v512: Rc<str> = string_concat(&[&*a_v509, &*b_v511]);
                v512
            };
            let a_v515: Rc<str> = string_concat(&[&*a_v470, &*a_v482, &*b_v513]);
            let i_v516: i32 = 0i32;
            let at_v517: i32 = header_from_8(&lines, header_v471.clone(), i_v516);
            let v518: bool = at_v517 < 0i32;
            let i_v521: i32 = if v518 {
                let v519: i32 = (lines.borrow().len() as i32);
                v519
            } else {
                let v520: i32 = at_v517.wrapping_add(1i32);
                v520
            };
            let acc_v522: i64 = 0i64;
            let acc_v523: i64 = 0i64;
            let acc_v524: i64 = 0i64;
            let (mut s_v525, mut s_v526, mut s_v527): (i64, i64, i64) = sums_from_23(&lines, src_v0.clone(), src_v1, i_v521, acc_v522, acc_v523, acc_v524);
            let b_v529: Rc<str> = Rc::<str>::from((s_v525).to_string());
            let b_v532: Rc<str> = Rc::<str>::from((s_v526).to_string());
            let b_v535: Rc<str> = Rc::<str>::from((s_v527).to_string());
            let a_v538: Rc<str> = string_concat(&[&*a_v515, &*a_v154, "_loot_value () : loot_value = { gold_scaled = ", &*b_v529, "i64; unpriced_scaled = ", &*b_v532, "i64; items_scaled = ", &*b_v535, "i64 }"]);
            let a_v542: Rc<str> = string_concat(&["attacks = ", &*f, "_attacks (); summons = ", &*f, "_summons (); max_summons = "]);
            let prefix_v543: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("maxSummons ="); } LIT.with(|lit| lit.clone()) };
            let i_v544: i32 = 0i32;
            let backend_v545: Rc<str> = scalar_from_4(&lines, prefix_v543, i_v544);
            let t_v546: Rc<str> = Rc::<str>::from((backend_v545).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            let v547: bool = t_v546.starts_with(&*old_v62);
            let backend_v561: i32 = if v547 {
                let v548: i32 = (t_v546.clone().len() as i32);
                let backend_v549: i32 = v548.wrapping_sub(1i32);
                let x_v550: usize = ((1i32) as usize);
                let backend_v551: i32 = 1i32.wrapping_add(backend_v549);
                let x_v552: usize = ((backend_v551) as usize);
                let body_v553: Rc<str> = Rc::<str>::from(&(t_v546)[x_v550..x_v552]);
                let i_v554: i32 = 0i32;
                let acc_v555: i32 = 0i32;
                let v556: i32 = digits_from_7(body_v553, i_v554, acc_v555);
                let v557: i32 = v556.wrapping_neg();
                v557
            } else {
                let i_v558: i32 = 0i32;
                let acc_v559: i32 = 0i32;
                digits_from_7(t_v546, i_v558, acc_v559)
            };
            let v562: bool = backend_v561 < 0i32;
            let b_v568: Rc<str> = if v562 {
                let backend_v563: i32 = backend_v561.wrapping_neg();
                let b_v564: Rc<str> = Rc::<str>::from((backend_v563).to_string());
                let v566: Rc<str> = string_concat(&["(0 - ", &*b_v564, ")"]);
                v566
            } else {
                let v567: Rc<str> = Rc::<str>::from((backend_v561).to_string());
                v567
            };
            let g_v610: Rc<str> = string_concat(&[&*a_v3, &*a_v290, &*a_v538, &*a_v155, "offense () : offense_side = { ", &*a_v542, &*b_v568, " }", &*a_v155, "defense () : defense_side = { defenses = ", &*f, "_defenses (); resistances = ", &*f, "_resistances () }", &*a_v155, "moves () : moveset = { offense = ", &*f, "_offense (); defense = ", &*f, "_defense (); loot = ", &*f, "_loot () }", &*a_v154, " () : monster_kind = { name = \"", &*name, "\"; stats = ", &*f, "_stats (); moves = ", &*f, "_moves () }"]);
            let i_v611: i32 = 0i32;
            let text_v612: Rc<str> = scalar_from_4(&lines, prefix_v58.clone(), i_v611);
            let backend_v613: Rc<str> = loop_6(text_v612);
            let backend_v614: Rc<str> = Rc::<str>::from(backend_v613.replace(&*old_v62, &*old_v68));
            let rest_v615: Rc<str> = Rc::<str>::from(backend_v614.replace(&*old_v65, &*new_v66));
            let b_v616: Rc<str> = words_from_24(rest_v615, new_v66);
            let g_v619: Rc<str> = string_concat(&[&*a_v4, "    | ", &*b_v616, "\n"]);
            let i_v620: i32 = 0i32;
            let text_v621: Rc<str> = scalar_from_4(&lines, prefix_v58, i_v620);
            let b_v622: Rc<str> = loop_6(text_v621);
            let a_v623: Rc<str> = string_concat(&["bestiary-gen ", &*b_v622]);
            let i_v624: i32 = 0i32;
            let at_v625: i32 = header_from_8(&lines, header_v291.clone(), i_v624);
            let v626: bool = at_v625 < 0i32;
            let i_v629: i32 = if v626 {
                let mut v627: i32 = (lines.borrow().len() as i32);
                v627
            } else {
                let v628: i32 = at_v625.wrapping_add(1i32);
                v628
            };
            let c_v630: i32 = 0i32;
            let backend_v631: i32 = entries_in_9(&lines, i_v629, c_v630);
            let b_v632: Rc<str> = Rc::<str>::from((backend_v631).to_string());
            let a_v634: Rc<str> = string_concat(&[" attacks=", &*b_v632, " defenses="]);
            let i_v635: i32 = 0i32;
            let at_v636: i32 = header_from_8(&lines, header_v341.clone(), i_v635);
            let v637: bool = at_v636 < 0i32;
            let i_v640: i32 = if v637 {
                let v638: i32 = (lines.borrow().len() as i32);
                v638
            } else {
                let v639: i32 = at_v636.wrapping_add(1i32);
                v639
            };
            let c_v641: i32 = 0i32;
            let backend_v642: i32 = entries_in_9(&lines, i_v640, c_v641);
            let b_v643: Rc<str> = Rc::<str>::from((backend_v642).to_string());
            let a_v645: Rc<str> = string_concat(&[&*a_v634, &*b_v643, " unsupported="]);
            let k_v646: US0 = US0::US0_Attack;
            let i_v647: i32 = 0i32;
            let at_v648: i32 = header_from_8(&lines, header_v291, i_v647);
            let v649: bool = at_v648 < 0i32;
            let i_v652: i32 = if v649 {
                let v650: i32 = (lines.borrow().len() as i32);
                v650
            } else {
                let v651: i32 = at_v648.wrapping_add(1i32);
                v651
            };
            let c_v653: i32 = 0i32;
            let v654: i32 = odd_from_25(&lines, k_v646, i_v652, c_v653);
            let k_v655: US0 = US0::US0_Defense;
            let i_v656: i32 = 0i32;
            let at_v657: i32 = header_from_8(&lines, header_v341, i_v656);
            let v658: bool = at_v657 < 0i32;
            let i_v661: i32 = if v658 {
                let v659: i32 = (lines.borrow().len() as i32);
                v659
            } else {
                let v660: i32 = at_v657.wrapping_add(1i32);
                v660
            };
            let c_v662: i32 = 0i32;
            let v663: i32 = odd_from_25(&lines, k_v655, i_v661, c_v662);
            let backend_v664: i32 = v654.wrapping_add(v663);
            let b_v665: Rc<str> = Rc::<str>::from((backend_v664).to_string());
            let a_v667: Rc<str> = string_concat(&[&*a_v623, &*a_v645, &*b_v665]);
            let i_v668: i32 = 0i32;
            let at_v669: i32 = header_from_8(&lines, header_v471, i_v668);
            let v670: bool = at_v669 < 0i32;
            let s_v673: i32 = if v670 {
                let v671: i32 = (lines.borrow().len() as i32);
                v671
            } else {
                let v672: i32 = at_v669.wrapping_add(1i32);
                v672
            };
            let c_v674: i32 = 0i32;
            let backend_v675: i32 = entries_in_9(&lines, s_v673, c_v674);
            let b_v676: Rc<str> = Rc::<str>::from((backend_v675).to_string());
            let c_v679: i32 = 0i32;
            let backend_v680: i32 = unresolved_from_26(&lines, src_v0.clone(), src_v1, s_v673, c_v679);
            let b_v681: Rc<str> = Rc::<str>::from((backend_v680).to_string());
            let c_v684: i32 = 0i32;
            let backend_v685: i32 = unpriced_from_27(&lines, src_v0.clone(), src_v1, s_v673, c_v684);
            let b_v686: Rc<str> = Rc::<str>::from((backend_v685).to_string());
            let i_v690: i32 = 0i32;
            let n_v691: i32 = 0i32;
            let backend_v692: i32 = open_from_28(&lines, i_v690, n_v691);
            let b_v693: Rc<str> = Rc::<str>::from((backend_v692).to_string());
            let g_v698: Rc<str> = string_concat(&[&*a_v5, &*a_v667, " loot=", &*b_v676, " unresolved_loot=", &*b_v681, " no_buyer=", &*b_v686, " open_entries=", &*b_v693, " file=", &*backend_v45, "\n"]);
            (backend_v2, a_v3, a_v4, a_v5) = (rest_v34, g_v610, g_v619, g_v698);
            continue;
        }
    }
}
fn spiral_main() -> i32 {
    let var_v0: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_ITEMS_XML"); } LIT.with(|lit| lit.clone()) };
    let backend_v1: Rc<str> = get_environment_variable_0(var_v0);
    let v3: Result<Vec<u8>, std::io::Error> = std::fs::read(&*backend_v1);
    let mut v5: Vec<u8> = v3.unwrap();
    let bytes_v6: Vec<u8> = method1(v5);
    let v8: Result<std::string::String, std::string::FromUtf8Error> = std::string::String::from_utf8(bytes_v6);
    let backend_v10: std::string::String = v8.unwrap();
    let backend_v12: Rc<str> = Rc::<str>::from(String::as_str(&backend_v10));
    let mut items: Rc<str> = Rc::<str>::from(backend_v12.to_lowercase());
    let var_v14: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_SHOPS_FILE"); } LIT.with(|lit| lit.clone()) };
    let backend_v15: Rc<str> = get_environment_variable_0(var_v14);
    let mut v17: Result<Vec<u8>, std::io::Error> = std::fs::read(&*backend_v15);
    let v19: Vec<u8> = v17.unwrap();
    let bytes_v20: Vec<u8> = method1(v19);
    let mut v22: Result<std::string::String, std::string::FromUtf8Error> = std::string::String::from_utf8(bytes_v20);
    let backend_v24: std::string::String = v22.unwrap();
    let backend_v26: Rc<str> = Rc::<str>::from(String::as_str(&backend_v24));
    let mut shops: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(backend_v26.lines().map(Rc::<str>::from).collect::<Vec<Rc<str>>>()));
    let var_v28: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_MONSTER_FILES"); } LIT.with(|lit| lit.clone()) };
    let mut rest: Rc<str> = get_environment_variable_0(var_v28);
    let mut g: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
    let (mut b_v31, mut b_v32, mut b_v33): (Rc<str>, Rc<str>, Rc<str>) = files_2(items, &shops, rest, g.clone(), g.clone(), g.clone());
    let backend_v38: Rc<str> = string_concat(&["///- --package .\n:# monsters static =\n    :< testing\n\n:< bestiary", &*b_v31, "\n\n:| monster_name =\n", &*b_v32, "\n", &*b_v33]);
    println!("{}", backend_v38);
    0
}
fn main() { #[cfg(target_arch = "wasm32")] { spiral_main(); return; }
    let main = std::thread::Builder::new().stack_size(1 << 30).spawn(spiral_main).unwrap();
    std::process::exit(match main.join() { Ok(code) => code, Err(_) => 1 });
}
