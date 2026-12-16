#![allow(unused_mut, unused_variables, unused_imports, unused_parens, unused_braces, unused_assignments, dead_code, non_snake_case, non_camel_case_types, unreachable_code, while_true)]
use std::cell::RefCell;
use std::rc::Rc;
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
    US0_Some(f64),
    US0_None,
}
struct Mut0 { l0: US0 }
#[derive(Clone)]
enum US1 {
    US1_Some(i32, i32),
    US1_None,
}
struct Mut1 { l0: US1 }
struct Mut2 { l0: bool }
#[derive(Clone)]
enum UH0 {
    UH0_Nil,
    UH0_Cons(u32, i32, i32, Rc<UH0>),
}
struct Mut3 { l0: Rc<UH0> }
struct Mut4 { l0: Rc<str> }
struct Mut5 { l0: i32 }
#[derive(Clone)]
enum US2 {
    US2_Some(u32, i32, i32),
    US2_None,
}
fn method1(mut v0: &Rc<RefCell<Mut4>>, mut x: Rc<str>) -> () {
    let mut s: Rc<str> = v0.borrow().l0.clone();
    let mut v3: Rc<str> = string_concat(&[&*s, &*x]);
    v0.borrow_mut().l0 = v3;
    ()
}
fn format_real_0(mut x: u32) -> Rc<str> {
    let v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
    let mut result: Rc<RefCell<Mut4>> = Rc::new(RefCell::new(Mut4 { l0: v1 }));
    let s_v3: Rc<str> = Rc::<str>::from(format!("{}", x));
    method1(&result, s_v3);
    let mut v4: Rc<str> = result.borrow().l0.clone();
    v4
}
fn format_real_2(mut x: i32) -> Rc<str> {
    let v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
    let mut result: Rc<RefCell<Mut4>> = Rc::new(RefCell::new(Mut4 { l0: v1 }));
    let mut s: Rc<str> = Rc::<str>::from(format!("{}", x));
    method1(&result, s);
    let mut v4: Rc<str> = result.borrow().l0.clone();
    v4
}
fn closure1(mut v0: any, mut v1: any, mut v2: Rc<RefCell<Mut0>>, mut v3: Rc<RefCell<Mut1>>, mut v4: Rc<RefCell<Mut2>>, mut v5: Rc<RefCell<Mut3>>, mut v6: u32, mut v7: i32, mut v8: Rc<str>) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        let v9: any = Creature(v6);
        let mut v10: US0 = v2.borrow().l0.clone();
        let v16: i32 = match v10 {
            US0::US0_None => {
                -1i32
            }
            US0::US0_Some(v11) => {
                let v11: f64 = v11;
                let v12: f64 = systemTime();
                let v13: f64 = v12 - v11;
                let v14: i32 = (v13 as i32);
                v14
            }
        };
        let v17: bool = (v9.clone()) ~= nil;
        let v19: bool = if v17 {
            let v18: bool = v16 >= 0i32;
            v18
        } else {
            false
        };
        if v19 {
            let v20: any = (v9):getPosition();
            let v21: Rc<str> = format_real_0(v6);
            let v24: i32 = (v20).x;
            let v25: i32 = (v20).y;
            let v26: Rc<str> = format_real_2(v24);
            let v29: Rc<str> = format_real_2(v25);
            let v32: Rc<str> = string_concat(&["boxed-check ", &*v21, " at ", &*v26, ",", &*v29, " exit "]);
            let v33: any = Tile(v1.clone());
            let v34: bool = (v33.clone()) ~= nil;
            let v35: bool = v34 == false;
            let v44: Rc<str> = if v35 {
                let mut v36: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("none"); } LIT.with(|lit| lit.clone()) };
                v36
            } else {
                let v37: any = (v33):getTopCreature();
                let v38: bool = (v37.clone()) ~= nil;
                if v38 {
                    let mut v39: u32 = (v37):getId();
                    let mut v40: Rc<str> = format_real_0(v39);
                    let v41: Rc<str> = string_concat(&["", &*v40]);
                    v41
                } else {
                    let v42: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("free"); } LIT.with(|lit| lit.clone()) };
                    v42
                }
            };
            let v49: Rc<str> = format_real_2(v7);
            let v52: Rc<str> = format_real_2(v16);
            let v55: Rc<str> = string_concat(&["lead-trace ", &*v32, &*v44, " think-exit ", &*v8, " think @knight+", &*v49, " @knight+", &*v52, "\n"]);
            let v56: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("lead-trace.log"); } LIT.with(|lit| lit.clone()) };
            let mut v57: std::io::Result<std::fs::File> = std::fs::OpenOptions::new().create(true).append(true).open(&*v56);
            let v58: bool = v57.is_ok();
            let mut v59: bool = v58 == false;
            if v59 {
                std::panic::panic_any::<std::string::String>(format!("{}", { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file_system.append_all_text: the file could not be opened"); } LIT.with(|lit| lit.clone()) }))
            };
            let mut v60: std::fs::File = v57.unwrap();
            let mut v61: std::io::Result<()> = std::io::Write::write_all(&mut v60, (v55).as_bytes());
            let v62: bool = v61.is_ok();
            let v63: bool = v62 == false;
            if v63 {
                std::panic::panic_any::<std::string::String>(format!("{}", { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file_system.append_all_text: the write failed"); } LIT.with(|lit| lit.clone()) }))
            }
        }
    })
}
fn closure0(mut v0: any, mut v1: any, mut v2: Rc<RefCell<Mut0>>, mut v3: Rc<RefCell<Mut1>>, mut v4: Rc<RefCell<Mut2>>, mut v5: Rc<RefCell<Mut3>>) -> Rc<dyn Fn(any) -> bool> {
    Rc::new(move |mut v6: any| -> bool {
        let mut v7: US0 = v2.borrow().l0.clone();
        let v13: i32 = match v7 {
            US0::US0_None => {
                -1i32
            }
            US0::US0_Some(v8) => {
                let v8: f64 = v8;
                let v9: f64 = systemTime();
                let mut v10: f64 = v9 - v8;
                let v11: i32 = (v10 as i32);
                v11
            }
        };
        let v14: bool = v13 >= 0i32;
        let v16: bool = if v14 {
            let v15: bool = v13 <= 10000i32;
            v15
        } else {
            false
        };
        if v16 {
            let v17: any = (v6.clone()):getPosition();
            let v18: i32 = (v17).x;
            let v19: i32 = (v17).y;
            let v20: u32 = (v6):getId();
            let v21: Rc<str> = format_real_0(v20);
            let v24: Rc<str> = format_real_2(v18);
            let v27: Rc<str> = format_real_2(v19);
            let v31: Rc<str> = format_real_2(v13);
            let v34: Rc<str> = string_concat(&["lead-trace think ", &*v21, " at ", &*v24, ",", &*v27, " @knight+", &*v31, "\n"]);
            let v35: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("lead-trace.log"); } LIT.with(|lit| lit.clone()) };
            let mut v36: std::io::Result<std::fs::File> = std::fs::OpenOptions::new().create(true).append(true).open(&*v35);
            let v37: bool = v36.is_ok();
            let v38: bool = v37 == false;
            if v38 {
                std::panic::panic_any::<std::string::String>(format!("{}", { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file_system.append_all_text: the file could not be opened"); } LIT.with(|lit| lit.clone()) }))
            };
            let mut v39: std::fs::File = v36.unwrap();
            let mut v40: std::io::Result<()> = std::io::Write::write_all(&mut v39, (v34).as_bytes());
            let v41: bool = v40.is_ok();
            let v42: bool = v41 == false;
            if v42 {
                std::panic::panic_any::<std::string::String>(format!("{}", { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file_system.append_all_text: the write failed"); } LIT.with(|lit| lit.clone()) }))
            };
            let v43: bool = v18 == 1931i32;
            let v45: bool = if v43 {
                let v44: bool = v19 == 1353i32;
                v44
            } else {
                false
            };
            if v45 {
                let v46: any = Tile(v1.clone());
                let mut v47: bool = (v46.clone()) ~= nil;
                let v48: bool = v47 == false;
                let mut v57: Rc<str> = if v48 {
                    let v49: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("none"); } LIT.with(|lit| lit.clone()) };
                    v49
                } else {
                    let mut v50: any = (v46):getTopCreature();
                    let mut v51: bool = (v50.clone()) ~= nil;
                    if v51 {
                        let v52: u32 = (v50):getId();
                        let v53: Rc<str> = format_real_0(v52);
                        let v54: Rc<str> = string_concat(&["", &*v53]);
                        v54
                    } else {
                        let v55: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("free"); } LIT.with(|lit| lit.clone()) };
                        v55
                    }
                };
                let v58: Rc<str> = format_real_0(v20);
                let v63: Rc<str> = format_real_2(v13);
                let v66: Rc<str> = string_concat(&["lead-trace boxed-think ", &*v58, " exit ", &*v57, " @knight+", &*v63, "\n"]);
                let mut v67: std::io::Result<std::fs::File> = std::fs::OpenOptions::new().create(true).append(true).open(&*v35);
                let v68: bool = v67.is_ok();
                let v69: bool = v68 == false;
                if v69 {
                    std::panic::panic_any::<std::string::String>(format!("{}", { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file_system.append_all_text: the file could not be opened"); } LIT.with(|lit| lit.clone()) }))
                };
                let mut v70: std::fs::File = v67.unwrap();
                let mut v71: std::io::Result<()> = std::io::Write::write_all(&mut v70, (v66).as_bytes());
                let v72: bool = v71.is_ok();
                let v73: bool = v72 == false;
                if v73 {
                    std::panic::panic_any::<std::string::String>(format!("{}", { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file_system.append_all_text: the write failed"); } LIT.with(|lit| lit.clone()) }))
                };
                let mut v74: Rc<dyn Fn() -> ()> = closure1(v0.clone(), v1.clone(), v2.clone(), v3.clone(), v4.clone(), v5.clone(), v20, v13, v57);
                addEvent(v74, 750i32);
                ()
            }
        };
        true
    })
}
fn method3(mut v0: i32, mut v1: &Rc<RefCell<Mut5>>) -> bool {
    let mut v2: i32 = v1.borrow().l0;
    let mut v3: bool = v2 < v0;
    v3
}
fn method4(mut v0: u32, mut v1: Rc<UH0>, mut v2: US2) -> US2 {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH0::UH0_Cons(v3, v4, v5, v6) => {
                let mut v3: u32 = v3;
                let mut v4: i32 = v4;
                let mut v5: i32 = v5;
                let v6: Rc<UH0> = v6;
                let mut s: US2 = match &v2 {
                    US2::US2_None => {
                        let mut v10: bool = v3 == v0;
                        if v10 {
                            US2::US2_Some(v3, v4, v5)
                        } else {
                            US2::US2_None
                        }
                    }
                    US2::US2_Some(_, _, _) => {
                        v2
                    }
                };
                (v1, v2) = (v6, s);
                continue;
            }
            UH0::UH0_Nil => {
                return v2;
            }
        }
    }
}
fn method5(mut v0: Rc<UH0>, mut v1: Rc<UH0>) -> Rc<UH0> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(v2, v3, v4, v5) => {
                let mut v2: u32 = v2;
                let mut v3: i32 = v3;
                let mut v4: i32 = v4;
                let mut v5: Rc<UH0> = v5;
                let mut s: Rc<UH0> = Rc::new(UH0::UH0_Cons(v2, v3, v4, v1));
                (v0, v1) = (v5, s);
                continue;
            }
            UH0::UH0_Nil => {
                return v1;
            }
        }
    }
}
fn method6(mut v0: u32, mut v1: i32, mut v2: i32, mut v3: Rc<UH0>, mut v4: Rc<UH0>) -> Rc<UH0> {
    loop {
        match Rc::unwrap_or_clone(v3) {
            UH0::UH0_Cons(v5, v6, v7, v8) => {
                let mut v5: u32 = v5;
                let v6: i32 = v6;
                let mut v7: i32 = v7;
                let v8: Rc<UH0> = v8;
                let v9: bool = v5 == v0;
                let (mut v10, mut v11, mut v12): (u32, i32, i32) = if v9 {
                    (v5, v1, v2)
                } else {
                    (v5, v6, v7)
                };
                let mut s: Rc<UH0> = Rc::new(UH0::UH0_Cons(v10, v11, v12, v4));
                (v3, v4) = (v8, s);
                continue;
            }
            UH0::UH0_Nil => {
                return v4;
            }
        }
    }
}
fn closure2(mut v0: any, mut v1: any, mut v2: Rc<RefCell<Mut0>>, mut v3: Rc<RefCell<Mut1>>, mut v4: Rc<RefCell<Mut2>>, mut v5: Rc<RefCell<Mut3>>) -> Rc<dyn Fn(i32) -> bool> {
    Rc::new(move |mut v6: i32| -> bool {
        let mut v7: Rc<RefCell<Mut2>> = Rc::new(RefCell::new(Mut2 { l0: false }));
        let v8: Rc<RefCell<Vec<any>>> = Game.getSpectators(v0.clone(), false, false, 11i32, 11i32, 11i32, 11i32);
        let v9: i32 = (v8.borrow().len() as i32);
        let mut v10: Rc<RefCell<Mut5>> = Rc::new(RefCell::new(Mut5 { l0: 0i32 }));
        while method3(v9, &v10) {
            let v12: i32 = v10.borrow().l0;
            let v13: any = v8.borrow()[v12 as usize].clone();
            let v14: u32 = (v13.clone()):getId();
            let v15: any = (v13.clone()):getPosition();
            let v16: i32 = (v15).x;
            let v17: i32 = (v15).y;
            let v18: bool = (v13.clone()):isPlayer();
            if v18 {
                let v19: Rc<str> = (v13.clone()):getName();
                let v20: bool = &*v19 == "Knight Sample";
                if v20 {
                    v7.borrow_mut().l0 = true;
                    let v21: any = (v13):getTarget();
                    let v22: US0 = v2.borrow().l0.clone();
                    let v25: bool = match v22 {
                        US0::US0_None => {
                            false
                        }
                        US0::US0_Some(_) => {
                            true
                        }
                    };
                    let v27: bool = if v25 {
                        let v26: bool = (v21.clone()) ~= nil;
                        v26
                    } else {
                        false
                    };
                    let v30: bool = if v27 {
                        let v28: bool = v4.borrow().l0;
                        let v29: bool = v28 == false;
                        v29
                    } else {
                        false
                    };
                    if v30 {
                        v4.borrow_mut().l0 = true;
                        let v31: u32 = (v21):getId();
                        let v32: Rc<str> = format_real_0(v31);
                        let v33: Rc<str> = string_concat(&["knight targets ", &*v32]);
                        let v34: US0 = v2.borrow().l0.clone();
                        let mut v40: i32 = match v34 {
                            US0::US0_None => {
                                -1i32
                            }
                            US0::US0_Some(v35) => {
                                let v35: f64 = v35;
                                let mut v36: f64 = systemTime();
                                let v37: f64 = v36 - v35;
                                let v38: i32 = (v37 as i32);
                                v38
                            }
                        };
                        let v42: Rc<str> = format_real_2(v40);
                        let v45: Rc<str> = string_concat(&["lead-trace ", &*v33, " @knight+", &*v42, "\n"]);
                        let v46: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("lead-trace.log"); } LIT.with(|lit| lit.clone()) };
                        let mut v47: std::io::Result<std::fs::File> = std::fs::OpenOptions::new().create(true).append(true).open(&*v46);
                        let v48: bool = v47.is_ok();
                        let v49: bool = v48 == false;
                        if v49 {
                            std::panic::panic_any::<std::string::String>(format!("{}", { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file_system.append_all_text: the file could not be opened"); } LIT.with(|lit| lit.clone()) }))
                        };
                        let mut v50: std::fs::File = v47.unwrap();
                        let mut v51: std::io::Result<()> = std::io::Write::write_all(&mut v50, (v45).as_bytes());
                        let v52: bool = v51.is_ok();
                        let v53: bool = v52 == false;
                        if v53 {
                            std::panic::panic_any::<std::string::String>(format!("{}", { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file_system.append_all_text: the write failed"); } LIT.with(|lit| lit.clone()) }))
                        }
                    }
                };
                let v54: US0 = v2.borrow().l0.clone();
                let v55: US1 = v3.borrow().l0.clone();
                match v54 {
                    US0::US0_None => {
                        if v20 {
                            let v56: f64 = systemTime();
                            let mut v57: US0 = US0::US0_Some(v56);
                            v2.borrow_mut().l0 = v57;
                            let v58: US1 = US1::US1_Some(v16, v17);
                            v3.borrow_mut().l0 = v58;
                            let mut v59: chrono::NaiveDateTime = chrono::Local::now().naive_local();
                            let mut v60: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("%Y%m%d-%H%M%S"); } LIT.with(|lit| lit.clone()) };
                            let mut v61: Rc<str> = Rc::<str>::from(v59.format(&*v60).to_string());
                            let v64: Rc<str> = format_real_2(v16);
                            let mut v67: Rc<str> = format_real_2(v17);
                            let v72: Rc<str> = string_concat(&["lead-trace run ", &*v61, " knight seen at ", &*v64, ",", &*v67, " @knight+0\n"]);
                            let v73: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("lead-trace.log"); } LIT.with(|lit| lit.clone()) };
                            let mut v74: std::io::Result<std::fs::File> = std::fs::OpenOptions::new().create(true).append(true).open(&*v73);
                            let v75: bool = v74.is_ok();
                            let v76: bool = v75 == false;
                            if v76 {
                                std::panic::panic_any::<std::string::String>(format!("{}", { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file_system.append_all_text: the file could not be opened"); } LIT.with(|lit| lit.clone()) }))
                            };
                            let mut v77: std::fs::File = v74.unwrap();
                            let mut v78: std::io::Result<()> = std::io::Write::write_all(&mut v77, (v72).as_bytes());
                            let v79: bool = v78.is_ok();
                            let v80: bool = v79 == false;
                            if v80 {
                                std::panic::panic_any::<std::string::String>(format!("{}", { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file_system.append_all_text: the write failed"); } LIT.with(|lit| lit.clone()) }))
                            }
                        } else {
                            match v55 {
                                US1::US1_Some(_, _) => {
                                    ()
                                }
                                _ => {
                                    ()
                                }
                            }
                        }
                    }
                    _ => {
                        match v55 {
                            US1::US1_Some(v83, v84) => {
                                let v83: i32 = v83;
                                let v84: i32 = v84;
                                let v88: bool = if v20 {
                                    let v85: bool = v83 != v16;
                                    if v85 {
                                        true
                                    } else {
                                        let v86: bool = v84 != v17;
                                        v86
                                    }
                                } else {
                                    false
                                };
                                if v88 {
                                    let v89: US0 = v2.borrow().l0.clone();
                                    let v95: i32 = match v89 {
                                        US0::US0_None => {
                                            -1i32
                                        }
                                        US0::US0_Some(v90) => {
                                            let v90: f64 = v90;
                                            let v91: f64 = systemTime();
                                            let v92: f64 = v91 - v90;
                                            let v93: i32 = (v92 as i32);
                                            v93
                                        }
                                    };
                                    let v96: bool = v95 <= 10000i32;
                                    if v96 {
                                        let v97: Rc<str> = format_real_2(v16);
                                        let v100: Rc<str> = format_real_2(v17);
                                        let v104: Rc<str> = format_real_2(v95);
                                        let v107: Rc<str> = string_concat(&["lead-trace knight moved to ", &*v97, ",", &*v100, " @knight+", &*v104, "\n"]);
                                        let v108: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("lead-trace.log"); } LIT.with(|lit| lit.clone()) };
                                        let mut v109: std::io::Result<std::fs::File> = std::fs::OpenOptions::new().create(true).append(true).open(&*v108);
                                        let v110: bool = v109.is_ok();
                                        let v111: bool = v110 == false;
                                        if v111 {
                                            std::panic::panic_any::<std::string::String>(format!("{}", { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file_system.append_all_text: the file could not be opened"); } LIT.with(|lit| lit.clone()) }))
                                        };
                                        let mut v112: std::fs::File = v109.unwrap();
                                        let mut v113: std::io::Result<()> = std::io::Write::write_all(&mut v112, (v107).as_bytes());
                                        let v114: bool = v113.is_ok();
                                        let v115: bool = v114 == false;
                                        if v115 {
                                            std::panic::panic_any::<std::string::String>(format!("{}", { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file_system.append_all_text: the write failed"); } LIT.with(|lit| lit.clone()) }))
                                        }
                                    };
                                    let v116: US1 = US1::US1_Some(v16, v17);
                                    v3.borrow_mut().l0 = v116;
                                    ()
                                }
                            }
                            _ => {
                                ()
                            }
                        }
                    }
                }
            } else {
                let v117: bool = (v13.clone()):isMonster();
                if v117 {
                    let v118: Rc<UH0> = v5.borrow().l0.clone();
                    let v119: US2 = US2::US2_None;
                    let v120: US2 = method4(v14, v118, v119);
                    match v120 {
                        US2::US2_None => {
                            let v121: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("LeadTraceThink"); } LIT.with(|lit| lit.clone()) };
                            (v13.clone()):registerEvent(v121);
                            let v122: Rc<UH0> = v5.borrow().l0.clone();
                            let v123: Rc<UH0> = Rc::new(UH0::UH0_Cons(v14, v16, v17, v122));
                            v5.borrow_mut().l0 = v123;
                            let v124: Rc<str> = format_real_0(v14);
                            let v127: Rc<str> = (v13):getName();
                            let v130: Rc<str> = format_real_2(v16);
                            let v133: Rc<str> = format_real_2(v17);
                            let v135: Rc<str> = string_concat(&["monster ", &*v124, " ", &*v127, " starts at ", &*v130, ",", &*v133]);
                            let v136: US0 = v2.borrow().l0.clone();
                            let v142: i32 = match v136 {
                                US0::US0_None => {
                                    -1i32
                                }
                                US0::US0_Some(v137) => {
                                    let v137: f64 = v137;
                                    let v138: f64 = systemTime();
                                    let v139: f64 = v138 - v137;
                                    let v140: i32 = (v139 as i32);
                                    v140
                                }
                            };
                            let v144: Rc<str> = format_real_2(v142);
                            let v147: Rc<str> = string_concat(&["lead-trace ", &*v135, " @knight+", &*v144, "\n"]);
                            let v148: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("lead-trace.log"); } LIT.with(|lit| lit.clone()) };
                            let mut v149: std::io::Result<std::fs::File> = std::fs::OpenOptions::new().create(true).append(true).open(&*v148);
                            let v150: bool = v149.is_ok();
                            let v151: bool = v150 == false;
                            if v151 {
                                std::panic::panic_any::<std::string::String>(format!("{}", { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file_system.append_all_text: the file could not be opened"); } LIT.with(|lit| lit.clone()) }))
                            };
                            let mut v152: std::fs::File = v149.unwrap();
                            let mut v153: std::io::Result<()> = std::io::Write::write_all(&mut v152, (v147).as_bytes());
                            let v154: bool = v153.is_ok();
                            let v155: bool = v154 == false;
                            if v155 {
                                std::panic::panic_any::<std::string::String>(format!("{}", { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file_system.append_all_text: the write failed"); } LIT.with(|lit| lit.clone()) }))
                            }
                        }
                        US2::US2_Some(_, v157, v158) => {
                            let v157: i32 = v157;
                            let v158: i32 = v158;
                            let v159: bool = v157 != v16;
                            let v161: bool = if v159 {
                                true
                            } else {
                                let v160: bool = v158 != v17;
                                v160
                            };
                            if v161 {
                                let v162: US0 = v2.borrow().l0.clone();
                                let v168: i32 = match v162 {
                                    US0::US0_None => {
                                        -1i32
                                    }
                                    US0::US0_Some(v163) => {
                                        let v163: f64 = v163;
                                        let v164: f64 = systemTime();
                                        let v165: f64 = v164 - v163;
                                        let v166: i32 = (v165 as i32);
                                        v166
                                    }
                                };
                                let v169: bool = v168 <= 10000i32;
                                if v169 {
                                    let v170: Rc<str> = format_real_0(v14);
                                    let v173: Rc<str> = format_real_2(v16);
                                    let v176: Rc<str> = format_real_2(v17);
                                    let v180: Rc<str> = format_real_2(v168);
                                    let v183: Rc<str> = string_concat(&["lead-trace monster ", &*v170, " moved to ", &*v173, ",", &*v176, " @knight+", &*v180, "\n"]);
                                    let v184: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("lead-trace.log"); } LIT.with(|lit| lit.clone()) };
                                    let mut v185: std::io::Result<std::fs::File> = std::fs::OpenOptions::new().create(true).append(true).open(&*v184);
                                    let v186: bool = v185.is_ok();
                                    let v187: bool = v186 == false;
                                    if v187 {
                                        std::panic::panic_any::<std::string::String>(format!("{}", { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file_system.append_all_text: the file could not be opened"); } LIT.with(|lit| lit.clone()) }))
                                    };
                                    let mut v188: std::fs::File = v185.unwrap();
                                    let mut v189: std::io::Result<()> = std::io::Write::write_all(&mut v188, (v183).as_bytes());
                                    let v190: bool = v189.is_ok();
                                    let v191: bool = v190 == false;
                                    if v191 {
                                        std::panic::panic_any::<std::string::String>(format!("{}", { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file_system.append_all_text: the write failed"); } LIT.with(|lit| lit.clone()) }))
                                    }
                                };
                                let v192: Rc<UH0> = v5.borrow().l0.clone();
                                let v193: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                                let v194: Rc<UH0> = method5(v192, v193);
                                let v195: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                                let v196: Rc<UH0> = method6(v14, v16, v17, v194, v195);
                                v5.borrow_mut().l0 = v196;
                                ()
                            }
                        }
                    }
                }
            };
            let v197: i32 = v12.wrapping_add(1i32);
            v10.borrow_mut().l0 = v197;
            ()
        };
        let v198: US0 = v2.borrow().l0.clone();
        let v201: bool = match v198 {
            US0::US0_None => {
                false
            }
            US0::US0_Some(_) => {
                true
            }
        };
        let v204: bool = if v201 {
            let v202: bool = v7.borrow().l0;
            let v203: bool = v202 == false;
            v203
        } else {
            false
        };
        if v204 {
            let v205: US0 = v2.borrow().l0.clone();
            let v211: i32 = match v205 {
                US0::US0_None => {
                    -1i32
                }
                US0::US0_Some(v206) => {
                    let v206: f64 = v206;
                    let v207: f64 = systemTime();
                    let v208: f64 = v207 - v206;
                    let v209: i32 = (v208 as i32);
                    v209
                }
            };
            let v212: Rc<str> = format_real_2(v211);
            let v215: Rc<str> = string_concat(&["lead-trace knight gone @knight+", &*v212, "\n"]);
            let v216: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("lead-trace.log"); } LIT.with(|lit| lit.clone()) };
            let mut v217: std::io::Result<std::fs::File> = std::fs::OpenOptions::new().create(true).append(true).open(&*v216);
            let v218: bool = v217.is_ok();
            let v219: bool = v218 == false;
            if v219 {
                std::panic::panic_any::<std::string::String>(format!("{}", { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file_system.append_all_text: the file could not be opened"); } LIT.with(|lit| lit.clone()) }))
            };
            let mut v220: std::fs::File = v217.unwrap();
            let mut v221: std::io::Result<()> = std::io::Write::write_all(&mut v220, (v215).as_bytes());
            let v222: bool = v221.is_ok();
            let v223: bool = v222 == false;
            if v223 {
                std::panic::panic_any::<std::string::String>(format!("{}", { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file_system.append_all_text: the write failed"); } LIT.with(|lit| lit.clone()) }))
            };
            let v224: US0 = US0::US0_None;
            v2.borrow_mut().l0 = v224;
            let v225: US1 = US1::US1_None;
            v3.borrow_mut().l0 = v225;
            v4.borrow_mut().l0 = false;
            let v226: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
            v5.borrow_mut().l0 = v226;
            ()
        };
        true
    })
}
fn spiral_main() -> i32 {
    let g_v0: any = Position(1931i32, 1352i32, 7i32);
    let g_v1: any = Position(1931i32, 1352i32, 7i32);
    let mut v2: US0 = US0::US0_None;
    let g_v3: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: v2 }));
    let mut v4: US1 = US1::US1_None;
    let g_v5: Rc<RefCell<Mut1>> = Rc::new(RefCell::new(Mut1 { l0: v4 }));
    let g_v6: Rc<RefCell<Mut2>> = Rc::new(RefCell::new(Mut2 { l0: false }));
    let mut v7: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let g_v8: Rc<RefCell<Mut3>> = Rc::new(RefCell::new(Mut3 { l0: v7 }));
    let v9: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("LeadTraceThink"); } LIT.with(|lit| lit.clone()) };
    let mut think: any = CreatureEvent(v9);
    let v11: Rc<dyn Fn(any) -> bool> = closure0(g_v0.clone(), g_v1.clone(), g_v3.clone(), g_v5.clone(), g_v6.clone(), g_v8.clone());
    (think).onThink = v11;
    (think):register();
    let v12: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("LeadTracePoll"); } LIT.with(|lit| lit.clone()) };
    let mut poll: any = GlobalEvent(v12);
    let v14: Rc<dyn Fn(i32) -> bool> = closure2(g_v0, g_v1, g_v3, g_v5, g_v6, g_v8);
    (poll).onThink = v14;
    (poll.clone()):interval(50i32);
    (poll):register();
    0
}
fn main() { #[cfg(target_arch = "wasm32")] { spiral_main(); return; }
    let main = std::thread::Builder::new().stack_size(1 << 30).spawn(spiral_main).unwrap();
    std::process::exit(match main.join() { Ok(code) => code, Err(_) => 1 });
}
