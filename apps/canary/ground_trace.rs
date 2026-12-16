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
struct Mut1 { l0: bool }
#[derive(Clone)]
enum UH0 {
    UH0_Nil,
    UH0_Cons(u32, i32, i32, Rc<UH0>),
}
struct Mut2 { l0: Rc<UH0> }
struct Mut3 { l0: Rc<str> }
#[derive(Clone)]
enum UH1 {
    UH1_Nil,
    UH1_Cons(u32, Rc<UH1>),
}
struct Mut4 { l0: Rc<UH1> }
struct Mut5 { l0: i32 }
#[derive(Clone)]
enum US1 {
    US1_Some(u32, i32, i32),
    US1_None,
}
fn method1(mut v0: &Rc<RefCell<Mut3>>, mut x: Rc<str>) -> () {
    let mut s: Rc<str> = v0.borrow().l0.clone();
    let v3: Rc<str> = string_concat(&[&*s, &*x]);
    v0.borrow_mut().l0 = v3;
    ()
}
fn format_real_0(mut x: u32) -> Rc<str> {
    let mut v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
    let mut result: Rc<RefCell<Mut3>> = Rc::new(RefCell::new(Mut3 { l0: v1 }));
    let s_v3: Rc<str> = Rc::<str>::from(format!("{}", x));
    method1(&result, s_v3);
    let mut v4: Rc<str> = result.borrow().l0.clone();
    v4
}
fn format_real_2(mut x: i32) -> Rc<str> {
    let mut v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
    let mut result: Rc<RefCell<Mut3>> = Rc::new(RefCell::new(Mut3 { l0: v1 }));
    let mut s: Rc<str> = Rc::<str>::from(format!("{}", x));
    method1(&result, s);
    let mut v4: Rc<str> = result.borrow().l0.clone();
    v4
}
fn closure0(mut v0: Rc<RefCell<Mut0>>, mut v1: Rc<RefCell<Mut1>>, mut v2: Rc<RefCell<Mut2>>) -> Rc<dyn Fn(any) -> bool> {
    Rc::new(move |mut v3: any| -> bool {
        let mut v4: any = (v3.clone()):getPosition();
        let v5: u32 = (v3.clone()):getId();
        let mut v6: Rc<str> = format_real_0(v5);
        let v9: Rc<str> = (v3):getName();
        let v12: i32 = (v4).x;
        let v13: i32 = (v4).y;
        let v14: Rc<str> = format_real_2(v12);
        let v17: Rc<str> = format_real_2(v13);
        let v20: Rc<str> = string_concat(&["death ", &*v6, " ", &*v9, " at ", &*v14, ",", &*v17, " @knight+"]);
        let v21: US0 = v0.borrow().l0.clone();
        let v27: i32 = match v21 {
            US0::US0_None => {
                -1i32
            }
            US0::US0_Some(v22) => {
                let v22: f64 = v22;
                let mut v23: f64 = systemTime();
                let v24: f64 = v23 - v22;
                let v25: i32 = (v24 as i32);
                v25
            }
        };
        let v28: Rc<str> = format_real_2(v27);
        let mut v31: Rc<str> = string_concat(&["ground-trace ", &*v20, &*v28, "\n"]);
        let v32: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("ground-trace.log"); } LIT.with(|lit| lit.clone()) };
        let mut v33: std::io::Result<std::fs::File> = std::fs::OpenOptions::new().create(true).append(true).open(&*v32);
        let v34: bool = v33.is_ok();
        let v35: bool = v34 == false;
        if v35 {
            std::panic::panic_any::<std::string::String>(format!("{}", { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file_system.append_all_text: the file could not be opened"); } LIT.with(|lit| lit.clone()) }))
        };
        let mut v36: std::fs::File = v33.unwrap();
        let mut v37: std::io::Result<()> = std::io::Write::write_all(&mut v36, (v31).as_bytes());
        let mut v38: bool = v37.is_ok();
        let v39: bool = v38 == false;
        if v39 {
            std::panic::panic_any::<std::string::String>(format!("{}", { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file_system.append_all_text: the write failed"); } LIT.with(|lit| lit.clone()) }))
        };
        true
    })
}
fn method3(mut v0: i32, mut v1: &Rc<RefCell<Mut5>>) -> bool {
    let mut v2: i32 = v1.borrow().l0;
    let v3: bool = v2 < v0;
    v3
}
fn method4(mut v0: u32, mut v1: Rc<UH0>, mut v2: US1) -> US1 {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH0::UH0_Cons(v3, v4, v5, v6) => {
                let v3: u32 = v3;
                let mut v4: i32 = v4;
                let v5: i32 = v5;
                let mut v6: Rc<UH0> = v6;
                let mut s: US1 = match &v2 {
                    US1::US1_None => {
                        let mut v10: bool = v3 == v0;
                        if v10 {
                            US1::US1_Some(v3, v4, v5)
                        } else {
                            US1::US1_None
                        }
                    }
                    US1::US1_Some(_, _, _) => {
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
                let v3: i32 = v3;
                let mut v4: i32 = v4;
                let v5: Rc<UH0> = v5;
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
                let v5: u32 = v5;
                let mut v6: i32 = v6;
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
fn method8(mut v0: u32, mut v1: Rc<UH1>, mut v2: bool) -> bool {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH1::UH1_Cons(v3, v4) => {
                let v3: u32 = v3;
                let mut v4: Rc<UH1> = v4;
                let mut s: bool = if v2 {
                    true
                } else {
                    let v5: bool = v3 == v0;
                    v5
                };
                (v1, v2) = (v4, s);
                continue;
            }
            UH1::UH1_Nil => {
                return v2;
            }
        }
    }
}
fn method7(mut v0: &Rc<RefCell<Mut0>>, mut v1: &Rc<RefCell<Mut1>>, mut v2: &Rc<RefCell<Mut2>>, mut v3: Rc<UH1>, mut v4: Rc<UH0>) -> () {
    loop {
        match Rc::unwrap_or_clone(v4) {
            UH0::UH0_Cons(x_v5, _, _, v8) => {
                let x_v5: u32 = x_v5;
                let v8: Rc<UH0> = v8;
                let mut s: bool = false;
                let mut v10: bool = method8(x_v5, v3.clone(), s);
                let v11: bool = v10 == false;
                if v11 {
                    let b_v12: Rc<str> = format_real_0(x_v5);
                    let a_v14: Rc<str> = string_concat(&["gone ", &*b_v12, " @knight+"]);
                    let v15: US0 = v0.borrow().l0.clone();
                    let x_v21: i32 = match v15 {
                        US0::US0_None => {
                            -1i32
                        }
                        US0::US0_Some(t) => {
                            let mut t: f64 = t;
                            let v17: f64 = systemTime();
                            let v18: f64 = v17 - t;
                            let v19: i32 = (v18 as i32);
                            v19
                        }
                    };
                    let b_v22: Rc<str> = format_real_2(x_v21);
                    let mut backend: Rc<str> = string_concat(&["ground-trace ", &*a_v14, &*b_v22, "\n"]);
                    let v26: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("ground-trace.log"); } LIT.with(|lit| lit.clone()) };
                    let mut opened: std::io::Result<std::fs::File> = std::fs::OpenOptions::new().create(true).append(true).open(&*v26);
                    let v28: bool = opened.is_ok();
                    let v29: bool = v28 == false;
                    if v29 {
                        std::panic::panic_any::<std::string::String>(format!("{}", { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file_system.append_all_text: the file could not be opened"); } LIT.with(|lit| lit.clone()) }))
                    };
                    let mut file: std::fs::File = opened.unwrap();
                    let mut v31: std::io::Result<()> = std::io::Write::write_all(&mut file, (backend).as_bytes());
                    let v32: bool = v31.is_ok();
                    let mut v33: bool = v32 == false;
                    if v33 {
                        std::panic::panic_any::<std::string::String>(format!("{}", { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file_system.append_all_text: the write failed"); } LIT.with(|lit| lit.clone()) }))
                    }
                };
                v4 = v8;
                continue;
            }
            UH0::UH0_Nil => {
                return ();
            }
        }
        return ();
    }
}
fn method9(mut v0: Rc<UH1>, mut v1: Rc<UH0>, mut v2: Rc<UH0>) -> Rc<UH0> {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH0::UH0_Cons(v3, v4, v5, v6) => {
                let v3: u32 = v3;
                let mut v4: i32 = v4;
                let v5: i32 = v5;
                let mut v6: Rc<UH0> = v6;
                let s_v7: bool = false;
                let v8: bool = method8(v3, v0.clone(), s_v7);
                let s_v10: Rc<UH0> = if v8 {
                    Rc::new(UH0::UH0_Cons(v3, v4, v5, v2))
                } else {
                    v2
                };
                (v1, v2) = (v6, s_v10);
                continue;
            }
            UH0::UH0_Nil => {
                return v2;
            }
        }
    }
}
fn method10(mut v0: Rc<UH0>, mut v1: Rc<UH0>) -> Rc<UH0> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(v2, v3, v4, v5) => {
                let mut v2: u32 = v2;
                let v3: i32 = v3;
                let mut v4: i32 = v4;
                let v5: Rc<UH0> = v5;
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
fn closure1(mut v0: Rc<RefCell<Mut0>>, mut v1: Rc<RefCell<Mut1>>, mut v2: Rc<RefCell<Mut2>>, mut v3: any) -> Rc<dyn Fn(i32) -> bool> {
    Rc::new(move |mut v4: i32| -> bool {
        let v5: Rc<UH1> = { thread_local!{ static CASE: Rc<UH1> = Rc::new(UH1::UH1_Nil); } CASE.with(|case| case.clone()) };
        let mut v6: Rc<RefCell<Mut4>> = Rc::new(RefCell::new(Mut4 { l0: v5 }));
        let mut v7: Rc<RefCell<Mut1>> = Rc::new(RefCell::new(Mut1 { l0: false }));
        let v8: Rc<RefCell<Vec<any>>> = Game.getSpectators(v3.clone(), false, false, 16i32, 16i32, 16i32, 16i32);
        let v9: i32 = (v8.borrow().len() as i32);
        let mut v10: Rc<RefCell<Mut5>> = Rc::new(RefCell::new(Mut5 { l0: 0i32 }));
        while method3(v9, &v10) {
            let v12: i32 = v10.borrow().l0;
            let v13: any = v8.borrow()[v12 as usize].clone();
            let v14: any = (v13.clone()):getPosition();
            let v15: i32 = (v14).x;
            let v16: i32 = (v14).y;
            let v17: bool = (v13.clone()):isPlayer();
            if v17 {
                let v18: Rc<str> = (v13):getName();
                let v19: bool = &*v18 == "Knight Sample";
                if v19 {
                    v7.borrow_mut().l0 = true;
                    let v20: US0 = v0.borrow().l0.clone();
                    match v20 {
                        US0::US0_None => {
                            let v21: f64 = systemTime();
                            let v22: US0 = US0::US0_Some(v21);
                            v0.borrow_mut().l0 = v22;
                            let mut v23: chrono::NaiveDateTime = chrono::Local::now().naive_local();
                            let v24: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("%Y%m%d-%H%M%S"); } LIT.with(|lit| lit.clone()) };
                            let v25: Rc<str> = Rc::<str>::from(v23.format(&*v24).to_string());
                            let v28: Rc<str> = format_real_2(v15);
                            let mut v31: Rc<str> = format_real_2(v16);
                            let mut v36: Rc<str> = string_concat(&["ground-trace run ", &*v25, " knight seen at ", &*v28, ",", &*v31, " @knight+0\n"]);
                            let mut v37: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("ground-trace.log"); } LIT.with(|lit| lit.clone()) };
                            let mut v38: std::io::Result<std::fs::File> = std::fs::OpenOptions::new().create(true).append(true).open(&*v37);
                            let v39: bool = v38.is_ok();
                            let v40: bool = v39 == false;
                            if v40 {
                                std::panic::panic_any::<std::string::String>(format!("{}", { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file_system.append_all_text: the file could not be opened"); } LIT.with(|lit| lit.clone()) }))
                            };
                            let mut v41: std::fs::File = v38.unwrap();
                            let mut v42: std::io::Result<()> = std::io::Write::write_all(&mut v41, (v36).as_bytes());
                            let v43: bool = v42.is_ok();
                            let v44: bool = v43 == false;
                            if v44 {
                                std::panic::panic_any::<std::string::String>(format!("{}", { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file_system.append_all_text: the write failed"); } LIT.with(|lit| lit.clone()) }))
                            }
                        }
                        US0::US0_Some(_) => {
                            ()
                        }
                    }
                }
            } else {
                let v46: bool = (v13.clone()):isMonster();
                if v46 {
                    let v47: u32 = (v13.clone()):getId();
                    let v48: Rc<UH1> = v6.borrow().l0.clone();
                    let v49: Rc<UH1> = Rc::new(UH1::UH1_Cons(v47, v48));
                    v6.borrow_mut().l0 = v49;
                    let v50: Rc<UH0> = v2.borrow().l0.clone();
                    let v51: US1 = US1::US1_None;
                    let v52: US1 = method4(v47, v50, v51);
                    match v52 {
                        US1::US1_None => {
                            let v53: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("GroundTraceDeath"); } LIT.with(|lit| lit.clone()) };
                            (v13.clone()):registerEvent(v53);
                            let v54: Rc<UH0> = v2.borrow().l0.clone();
                            let v55: Rc<UH0> = Rc::new(UH0::UH0_Cons(v47, v15, v16, v54));
                            v2.borrow_mut().l0 = v55;
                            let v56: Rc<str> = format_real_0(v47);
                            let v59: Rc<str> = (v13):getName();
                            let v62: Rc<str> = format_real_2(v15);
                            let v65: Rc<str> = format_real_2(v16);
                            let v68: Rc<str> = string_concat(&["appear ", &*v56, " ", &*v59, " at ", &*v62, ",", &*v65, " @knight+"]);
                            let v69: US0 = v0.borrow().l0.clone();
                            let v75: i32 = match v69 {
                                US0::US0_None => {
                                    -1i32
                                }
                                US0::US0_Some(v70) => {
                                    let v70: f64 = v70;
                                    let v71: f64 = systemTime();
                                    let v72: f64 = v71 - v70;
                                    let v73: i32 = (v72 as i32);
                                    v73
                                }
                            };
                            let v76: Rc<str> = format_real_2(v75);
                            let v79: Rc<str> = string_concat(&["ground-trace ", &*v68, &*v76, "\n"]);
                            let v80: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("ground-trace.log"); } LIT.with(|lit| lit.clone()) };
                            let mut v81: std::io::Result<std::fs::File> = std::fs::OpenOptions::new().create(true).append(true).open(&*v80);
                            let v82: bool = v81.is_ok();
                            let v83: bool = v82 == false;
                            if v83 {
                                std::panic::panic_any::<std::string::String>(format!("{}", { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file_system.append_all_text: the file could not be opened"); } LIT.with(|lit| lit.clone()) }))
                            };
                            let mut v84: std::fs::File = v81.unwrap();
                            let mut v85: std::io::Result<()> = std::io::Write::write_all(&mut v84, (v79).as_bytes());
                            let v86: bool = v85.is_ok();
                            let v87: bool = v86 == false;
                            if v87 {
                                std::panic::panic_any::<std::string::String>(format!("{}", { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file_system.append_all_text: the write failed"); } LIT.with(|lit| lit.clone()) }))
                            }
                        }
                        US1::US1_Some(_, v89, v90) => {
                            let v89: i32 = v89;
                            let v90: i32 = v90;
                            let v91: bool = v89 != v15;
                            let v93: bool = if v91 {
                                true
                            } else {
                                let v92: bool = v90 != v16;
                                v92
                            };
                            if v93 {
                                let v94: Rc<str> = format_real_0(v47);
                                let v97: Rc<str> = format_real_2(v15);
                                let v100: Rc<str> = format_real_2(v16);
                                let v103: Rc<str> = string_concat(&["move ", &*v94, " to ", &*v97, ",", &*v100, " @knight+"]);
                                let v104: US0 = v0.borrow().l0.clone();
                                let v110: i32 = match v104 {
                                    US0::US0_None => {
                                        -1i32
                                    }
                                    US0::US0_Some(v105) => {
                                        let v105: f64 = v105;
                                        let v106: f64 = systemTime();
                                        let v107: f64 = v106 - v105;
                                        let v108: i32 = (v107 as i32);
                                        v108
                                    }
                                };
                                let v111: Rc<str> = format_real_2(v110);
                                let v114: Rc<str> = string_concat(&["ground-trace ", &*v103, &*v111, "\n"]);
                                let v115: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("ground-trace.log"); } LIT.with(|lit| lit.clone()) };
                                let mut v116: std::io::Result<std::fs::File> = std::fs::OpenOptions::new().create(true).append(true).open(&*v115);
                                let v117: bool = v116.is_ok();
                                let v118: bool = v117 == false;
                                if v118 {
                                    std::panic::panic_any::<std::string::String>(format!("{}", { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file_system.append_all_text: the file could not be opened"); } LIT.with(|lit| lit.clone()) }))
                                };
                                let mut v119: std::fs::File = v116.unwrap();
                                let mut v120: std::io::Result<()> = std::io::Write::write_all(&mut v119, (v114).as_bytes());
                                let v121: bool = v120.is_ok();
                                let v122: bool = v121 == false;
                                if v122 {
                                    std::panic::panic_any::<std::string::String>(format!("{}", { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file_system.append_all_text: the write failed"); } LIT.with(|lit| lit.clone()) }))
                                };
                                let v123: Rc<UH0> = v2.borrow().l0.clone();
                                let v124: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                                let v125: Rc<UH0> = method5(v123, v124);
                                let v126: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                                let v127: Rc<UH0> = method6(v47, v15, v16, v125, v126);
                                v2.borrow_mut().l0 = v127;
                                ()
                            }
                        }
                    }
                }
            };
            let v128: i32 = v12.wrapping_add(1i32);
            v10.borrow_mut().l0 = v128;
            ()
        };
        let v129: Rc<UH1> = v6.borrow().l0.clone();
        let v130: Rc<UH0> = v2.borrow().l0.clone();
        method7(&v0, &v1, &v2, v129.clone(), v130);
        let v131: Rc<UH0> = v2.borrow().l0.clone();
        let v132: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
        let v133: Rc<UH0> = method9(v129, v131, v132);
        let v134: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
        let v135: Rc<UH0> = method10(v133, v134);
        v2.borrow_mut().l0 = v135;
        let v136: bool = v7.borrow().l0;
        let v137: US0 = v0.borrow().l0.clone();
        let v140: bool = match v137 {
            US0::US0_None => {
                false
            }
            US0::US0_Some(_) => {
                true
            }
        };
        let v143: bool = if v140 {
            let v141: bool = v1.borrow().l0;
            let v142: bool = v136 == v141;
            v142
        } else {
            false
        };
        if v143 {
            let v144: bool = v136 == false;
            v1.borrow_mut().l0 = v144;
            let v145: bool = v1.borrow().l0;
            let v148: Rc<str> = if v145 {
                let v146: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("out of view"); } LIT.with(|lit| lit.clone()) };
                v146
            } else {
                let v147: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("back in view"); } LIT.with(|lit| lit.clone()) };
                v147
            };
            let v150: Rc<str> = string_concat(&["knight ", &*v148, " @knight+"]);
            let v151: US0 = v0.borrow().l0.clone();
            let v157: i32 = match v151 {
                US0::US0_None => {
                    -1i32
                }
                US0::US0_Some(v152) => {
                    let v152: f64 = v152;
                    let v153: f64 = systemTime();
                    let v154: f64 = v153 - v152;
                    let v155: i32 = (v154 as i32);
                    v155
                }
            };
            let v158: Rc<str> = format_real_2(v157);
            let v161: Rc<str> = string_concat(&["ground-trace ", &*v150, &*v158, "\n"]);
            let v162: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("ground-trace.log"); } LIT.with(|lit| lit.clone()) };
            let mut v163: std::io::Result<std::fs::File> = std::fs::OpenOptions::new().create(true).append(true).open(&*v162);
            let v164: bool = v163.is_ok();
            let v165: bool = v164 == false;
            if v165 {
                std::panic::panic_any::<std::string::String>(format!("{}", { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file_system.append_all_text: the file could not be opened"); } LIT.with(|lit| lit.clone()) }))
            };
            let mut v166: std::fs::File = v163.unwrap();
            let mut v167: std::io::Result<()> = std::io::Write::write_all(&mut v166, (v161).as_bytes());
            let v168: bool = v167.is_ok();
            let v169: bool = v168 == false;
            if v169 {
                std::panic::panic_any::<std::string::String>(format!("{}", { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file_system.append_all_text: the write failed"); } LIT.with(|lit| lit.clone()) }))
            }
        };
        true
    })
}
fn spiral_main() -> i32 {
    let mut v0: US0 = US0::US0_None;
    let g_v1: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: v0 }));
    let g_v2: Rc<RefCell<Mut1>> = Rc::new(RefCell::new(Mut1 { l0: false }));
    let v3: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let g_v4: Rc<RefCell<Mut2>> = Rc::new(RefCell::new(Mut2 { l0: v3 }));
    let v5: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("GroundTraceDeath"); } LIT.with(|lit| lit.clone()) };
    let mut death: any = CreatureEvent(v5);
    let mut v7: Rc<dyn Fn(any) -> bool> = closure0(g_v1.clone(), g_v2.clone(), g_v4.clone());
    (death).onDeath = v7;
    (death):register();
    let mut centre: any = Position(1947i32, 1345i32, 7i32);
    let v9: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("GroundTracePoll"); } LIT.with(|lit| lit.clone()) };
    let mut poll: any = GlobalEvent(v9);
    let v11: Rc<dyn Fn(i32) -> bool> = closure1(g_v1, g_v2, g_v4, centre);
    (poll).onThink = v11;
    (poll.clone()):interval(250i32);
    (poll):register();
    0
}
fn main() { #[cfg(target_arch = "wasm32")] { spiral_main(); return; }
    let main = std::thread::Builder::new().stack_size(1 << 30).spawn(spiral_main).unwrap();
    std::process::exit(match main.join() { Ok(code) => code, Err(_) => 1 });
}
