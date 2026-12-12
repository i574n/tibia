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
enum UH0 {
    UH0_Nil,
    UH0_Cons(Rc<str>, Rc<UH0>),
}
#[derive(Clone)]
enum US0 {
    US0_Some(Rc<str>),
    US0_None,
}
#[derive(Clone)]
enum UH1 {
    UH1_Nil,
    UH1_Cons(Rc<str>, Rc<str>, Rc<str>, Rc<str>, Rc<str>, f64, Rc<UH1>),
}
#[derive(Clone)]
enum UH2 {
    UH2_Nil,
    UH2_Cons(Rc<str>, Rc<str>, f64, f64, f64, f64, Rc<UH2>),
}
#[derive(Clone)]
enum US1 {
    US1_Ok(Rc<UH1>, Rc<UH2>),
    US1_Error(Rc<str>),
}
struct Mut0 { l0: i32, l1: Rc<UH0> }
#[derive(Clone)]
enum US2 {
    US2_Some(Rc<str>, i32, i32, Rc<str>, f64, f64, f64),
    US2_None,
}
#[derive(Clone)]
enum UH3 {
    UH3_Nil,
    UH3_Cons(Rc<str>, i32, i32, Rc<str>, f64, f64, f64, Rc<UH3>),
}
#[derive(Clone)]
enum US3 {
    US3_Ok(Rc<UH3>),
    US3_Error(Rc<str>),
}
struct Mut1 { l0: Rc<str> }
#[derive(Clone)]
enum US5 {
    US5_Some(f64),
    US5_None,
}
#[derive(Clone)]
enum US4 {
    US4_Some(Rc<str>, i32, Rc<str>, f64, US5),
    US4_None,
}
#[derive(Clone)]
enum UH4 {
    UH4_Nil,
    UH4_Cons(Rc<str>, i32, Rc<str>, f64, US5, Rc<UH4>),
}
#[derive(Clone)]
enum US6 {
    US6_Ok(Rc<UH4>),
    US6_Error(Rc<str>),
}
#[derive(Clone)]
enum US7 {
    US7_Some(Rc<str>, i32, f64, f64, f64, f64),
    US7_None,
}
#[derive(Clone)]
enum UH5 {
    UH5_Nil,
    UH5_Cons(Rc<str>, i32, f64, f64, f64, f64, Rc<UH5>),
}
#[derive(Clone)]
enum US8 {
    US8_Ok(Rc<UH5>),
    US8_Error(Rc<str>),
}
#[derive(Clone)]
enum US10 {
    US10_CpuBench(Rc<UH3>),
    US10_GpuRounds(Rc<UH4>),
    US10_Rooflines(Rc<UH5>),
}
#[derive(Clone)]
enum US9 {
    US9_Ok(US10),
    US9_Error(Rc<str>),
}
#[derive(Clone)]
enum US11 {
    US11_Some(i32),
    US11_None,
}
#[derive(Clone)]
enum US12 {
    US12_Some(US5),
    US12_None,
}
#[derive(Clone)]
enum US13 {
    US13_Some(Rc<UH3>, Rc<UH5>),
    US13_None,
}
#[derive(Clone)]
enum US14 {
    US14_Ok(Rc<UH0>, Rc<UH1>, Rc<UH2>),
    US14_Error(Rc<str>),
}
#[derive(Clone)]
enum UH6 {
    UH6_Nil,
    UH6_Cons(Rc<str>, Rc<str>, Rc<str>, Rc<UH6>),
}
#[derive(Clone)]
enum US15 {
    US15_Won,
    US15_Tie,
    US15_Lost,
    US15_Void,
}
#[derive(Clone)]
enum UH7 {
    UH7_Nil,
    UH7_Cons(f64, Rc<UH7>),
}
#[derive(Clone)]
enum UH8 {
    UH8_Nil,
    UH8_Cons(US15, Rc<str>, Rc<UH8>),
}
#[derive(Clone)]
enum US16 {
    US16_Some(Rc<str>, Rc<str>, f64, f64, f64, f64),
    US16_None,
}
fn command_line_argument_count_1() -> i32 {
    let mut backend: usize = std::env::args().count();
    let x_v1: i32 = ((backend) as i32);
    let v2: i32 = x_v1.wrapping_sub(1i32);
    v2
}
fn command_line_argument_2(mut v0: i32) -> Rc<str> {
    let x_v1: i32 = v0.wrapping_add(1i32);
    let x_v2: usize = ((x_v1) as usize);
    let v3: Rc<str> = Rc::<str>::from(std::env::args().nth(x_v2).unwrap_or_default());
    v3
}
fn arguments_from_0(mut index_v0: i32) -> Rc<UH0> {
    let mut v1: bool = index_v0 >= 0i32;
    let v4: bool = if v1 {
        let v2: i32 = command_line_argument_count_1();
        let v3: bool = index_v0 < v2;
        v3
    } else {
        false
    };
    let v8: US0 = if v4 {
        let v5: Rc<str> = command_line_argument_2(index_v0);
        US0::US0_Some(v5)
    } else {
        US0::US0_None
    };
    match v8 {
        US0::US0_None => {
            { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) }
        }
        US0::US0_Some(argument) => {
            let mut argument: Rc<str> = argument;
            let index_v11: i32 = index_v0.wrapping_add(1i32);
            let v12: Rc<UH0> = arguments_from_0(index_v11);
            Rc::new(UH0::UH0_Cons(argument, v12))
        }
    }
}
fn method5(mut v0: Rc<UH0>, mut v1: Rc<UH0>) -> Rc<UH0> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(v2, v3) => {
                let v2: Rc<str> = v2;
                let v3: Rc<UH0> = v3;
                let mut s: Rc<UH0> = Rc::new(UH0::UH0_Cons(v2, v1));
                (v0, v1) = (v3, s);
                continue;
            }
            UH0::UH0_Nil => {
                return v1;
            }
        }
    }
}
fn method6(mut v0: i32, mut v1: &Rc<RefCell<Mut0>>) -> bool {
    let v2: i32 = v1.borrow().l0;
    let v3: bool = v2 < v0;
    v3
}
fn split_list_4(mut backend_v0: Rc<str>, mut backend_v1: Rc<str>) -> Rc<UH0> {
    let v2: i32 = (backend_v0.clone().len() as i32);
    let v3: bool = v2 == 0i32;
    if v3 {
        let v4: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
        Rc::new(UH0::UH0_Cons(backend_v1, v4))
    } else {
        let mut v6: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(backend_v1.split(&*backend_v0).map(|x| Rc::<str>::from(x)).collect::<Vec<Rc<str>>>()));
        let v7: i32 = (v6.borrow().len() as i32);
        let v8: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
        let mut s_v9: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32, l1: v8 }));
        while method6(v7, &s_v9) {
            let mut i: i32 = s_v9.borrow().l0;
            let v12: Rc<UH0> = s_v9.borrow().l1.clone();
            let mut v13: Rc<str> = v6.borrow()[i as usize].clone();
            let mut v14: i32 = i.wrapping_add(1i32);
            let mut v15: Rc<UH0> = Rc::new(UH0::UH0_Cons(v13, v12));
            s_v9.borrow_mut().l0 = v14;
            s_v9.borrow_mut().l1 = v15;
            ()
        };
        let mut v16: Rc<UH0> = s_v9.borrow().l1.clone();
        let s_v17: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
        method5(v16, s_v17)
    }
}
fn method9(mut v0: &Rc<RefCell<Mut1>>, mut x: Rc<str>) -> () {
    let mut s: Rc<str> = v0.borrow().l0.clone();
    let v3: Rc<str> = string_concat(&[&*s, &*x]);
    v0.borrow_mut().l0 = v3;
    ()
}
fn format_real_8(mut x: i32) -> Rc<str> {
    let mut v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
    let mut result: Rc<RefCell<Mut1>> = Rc::new(RefCell::new(Mut1 { l0: v1 }));
    let s_v3: Rc<str> = Rc::<str>::from(format!("{}", x));
    method9(&result, s_v3);
    let v4: Rc<str> = result.borrow().l0.clone();
    v4
}
fn method10(mut v0: Rc<UH3>, mut v1: Rc<UH3>) -> Rc<UH3> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH3::UH3_Cons(v2, v3, v4, v5, v6, v7, v8, v9) => {
                let v2: Rc<str> = v2;
                let v3: i32 = v3;
                let v4: i32 = v4;
                let v5: Rc<str> = v5;
                let mut v6: f64 = v6;
                let v7: f64 = v7;
                let v8: f64 = v8;
                let v9: Rc<UH3> = v9;
                let mut s: Rc<UH3> = Rc::new(UH3::UH3_Cons(v2, v3, v4, v5, v6, v7, v8, v1));
                (v0, v1) = (v9, s);
                continue;
            }
            UH3::UH3_Nil => {
                return v1;
            }
        }
    }
}
fn rows_from_7(mut kind: Rc<str>, mut parse: Rc<dyn Fn(Rc<UH0>) -> US2>, mut x: i32, mut v3: Rc<UH0>, mut acc_v4: Rc<UH3>) -> US3 {
    loop {
        match Rc::unwrap_or_clone(v3) {
            UH0::UH0_Cons(s_v8, lines) => {
                let s_v8: Rc<str> = s_v8;
                let mut lines: Rc<UH0> = lines;
                let v10: bool = "" == &*s_v8;
                if v10 {
                    let n_v11: i32 = x.wrapping_add(1i32);
                    (x, v3) = (n_v11, lines);
                    continue;
                } else {
                    let mut separator: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\t"); } LIT.with(|lit| lit.clone()) };
                    let mut v14: Rc<UH0> = split_list_4(separator, s_v8.clone());
                    let mut v15: US2 = parse(v14);
                    match v15 {
                        US2::US2_None => {
                            let mut b: Rc<str> = format_real_8(x);
                            let v30: Rc<str> = string_concat(&[&*kind, " line ", &*b, " refused: ", &*s_v8]);
                            return US3::US3_Error(v30);
                        }
                        US2::US2_Some(r_v16, r_v17, r_v18, r_v19, r_v20, r_v21, r_v22) => {
                            let r_v16: Rc<str> = r_v16;
                            let r_v17: i32 = r_v17;
                            let r_v18: i32 = r_v18;
                            let r_v19: Rc<str> = r_v19;
                            let r_v20: f64 = r_v20;
                            let r_v21: f64 = r_v21;
                            let r_v22: f64 = r_v22;
                            let n_v23: i32 = x.wrapping_add(1i32);
                            let acc_v24: Rc<UH3> = Rc::new(UH3::UH3_Cons(r_v16, r_v17, r_v18, r_v19, r_v20, r_v21, r_v22, acc_v4));
                            (x, v3, acc_v4) = (n_v23, lines, acc_v24);
                            continue;
                        }
                    }
                }
            }
            UH0::UH0_Nil => {
                let s_v5: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
                let mut v6: Rc<UH3> = method10(acc_v4, s_v5);
                return US3::US3_Ok(v6);
            }
        }
    }
}
fn method12(mut v0: Rc<UH4>, mut v1: Rc<UH4>) -> Rc<UH4> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH4::UH4_Cons(v2, v3, v4, v5, v6, v7) => {
                let v2: Rc<str> = v2;
                let v3: i32 = v3;
                let v4: Rc<str> = v4;
                let v5: f64 = v5;
                let mut v6: US5 = v6;
                let v7: Rc<UH4> = v7;
                let mut s: Rc<UH4> = Rc::new(UH4::UH4_Cons(v2, v3, v4, v5, v6, v1));
                (v0, v1) = (v7, s);
                continue;
            }
            UH4::UH4_Nil => {
                return v1;
            }
        }
    }
}
fn rows_from_11(mut kind: Rc<str>, mut parse: Rc<dyn Fn(Rc<UH0>) -> US4>, mut x: i32, mut v3: Rc<UH0>, mut acc_v4: Rc<UH4>) -> US6 {
    loop {
        match Rc::unwrap_or_clone(v3) {
            UH0::UH0_Cons(s_v8, lines) => {
                let s_v8: Rc<str> = s_v8;
                let mut lines: Rc<UH0> = lines;
                let v10: bool = "" == &*s_v8;
                if v10 {
                    let n_v11: i32 = x.wrapping_add(1i32);
                    (x, v3) = (n_v11, lines);
                    continue;
                } else {
                    let mut separator: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\t"); } LIT.with(|lit| lit.clone()) };
                    let mut v14: Rc<UH0> = split_list_4(separator, s_v8.clone());
                    let mut v15: US4 = parse(v14);
                    match v15 {
                        US4::US4_None => {
                            let mut b: Rc<str> = format_real_8(x);
                            let v28: Rc<str> = string_concat(&[&*kind, " line ", &*b, " refused: ", &*s_v8]);
                            return US6::US6_Error(v28);
                        }
                        US4::US4_Some(r_v16, r_v17, r_v18, r_v19, r_v20) => {
                            let r_v16: Rc<str> = r_v16;
                            let r_v17: i32 = r_v17;
                            let r_v18: Rc<str> = r_v18;
                            let r_v19: f64 = r_v19;
                            let r_v20: US5 = r_v20;
                            let n_v21: i32 = x.wrapping_add(1i32);
                            let acc_v22: Rc<UH4> = Rc::new(UH4::UH4_Cons(r_v16, r_v17, r_v18, r_v19, r_v20, acc_v4));
                            (x, v3, acc_v4) = (n_v21, lines, acc_v22);
                            continue;
                        }
                    }
                }
            }
            UH0::UH0_Nil => {
                let s_v5: Rc<UH4> = { thread_local!{ static CASE: Rc<UH4> = Rc::new(UH4::UH4_Nil); } CASE.with(|case| case.clone()) };
                let mut v6: Rc<UH4> = method12(acc_v4, s_v5);
                return US6::US6_Ok(v6);
            }
        }
    }
}
fn method14(mut v0: Rc<UH5>, mut v1: Rc<UH5>) -> Rc<UH5> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH5::UH5_Cons(v2, v3, v4, v5, v6, v7, v8) => {
                let v2: Rc<str> = v2;
                let v3: i32 = v3;
                let v4: f64 = v4;
                let v5: f64 = v5;
                let mut v6: f64 = v6;
                let v7: f64 = v7;
                let v8: Rc<UH5> = v8;
                let mut s: Rc<UH5> = Rc::new(UH5::UH5_Cons(v2, v3, v4, v5, v6, v7, v1));
                (v0, v1) = (v8, s);
                continue;
            }
            UH5::UH5_Nil => {
                return v1;
            }
        }
    }
}
fn rows_from_13(mut kind: Rc<str>, mut parse: Rc<dyn Fn(Rc<UH0>) -> US7>, mut x: i32, mut v3: Rc<UH0>, mut acc_v4: Rc<UH5>) -> US8 {
    loop {
        match Rc::unwrap_or_clone(v3) {
            UH0::UH0_Cons(s_v8, lines) => {
                let s_v8: Rc<str> = s_v8;
                let mut lines: Rc<UH0> = lines;
                let v10: bool = "" == &*s_v8;
                if v10 {
                    let n_v11: i32 = x.wrapping_add(1i32);
                    (x, v3) = (n_v11, lines);
                    continue;
                } else {
                    let mut separator: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\t"); } LIT.with(|lit| lit.clone()) };
                    let mut v14: Rc<UH0> = split_list_4(separator, s_v8.clone());
                    let mut v15: US7 = parse(v14);
                    match v15 {
                        US7::US7_None => {
                            let mut b: Rc<str> = format_real_8(x);
                            let v29: Rc<str> = string_concat(&[&*kind, " line ", &*b, " refused: ", &*s_v8]);
                            return US8::US8_Error(v29);
                        }
                        US7::US7_Some(r_v16, r_v17, r_v18, r_v19, r_v20, r_v21) => {
                            let r_v16: Rc<str> = r_v16;
                            let r_v17: i32 = r_v17;
                            let r_v18: f64 = r_v18;
                            let r_v19: f64 = r_v19;
                            let r_v20: f64 = r_v20;
                            let r_v21: f64 = r_v21;
                            let n_v22: i32 = x.wrapping_add(1i32);
                            let acc_v23: Rc<UH5> = Rc::new(UH5::UH5_Cons(r_v16, r_v17, r_v18, r_v19, r_v20, r_v21, acc_v4));
                            (x, v3, acc_v4) = (n_v22, lines, acc_v23);
                            continue;
                        }
                    }
                }
            }
            UH0::UH0_Nil => {
                let s_v5: Rc<UH5> = { thread_local!{ static CASE: Rc<UH5> = Rc::new(UH5::UH5_Nil); } CASE.with(|case| case.clone()) };
                let mut v6: Rc<UH5> = method14(acc_v4, s_v5);
                return US8::US8_Ok(v6);
            }
        }
    }
}
fn method15(mut v0: Rc<UH3>, mut v1: Rc<UH3>) -> Rc<UH3> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH3::UH3_Cons(v2, v3, v4, v5, v6, v7, v8, v9) => {
                let v2: Rc<str> = v2;
                let v3: i32 = v3;
                let v4: i32 = v4;
                let v5: Rc<str> = v5;
                let mut v6: f64 = v6;
                let v7: f64 = v7;
                let v8: f64 = v8;
                let v9: Rc<UH3> = v9;
                let mut s: Rc<UH3> = Rc::new(UH3::UH3_Cons(v2, v3, v4, v5, v6, v7, v8, v1));
                (v0, v1) = (v9, s);
                continue;
            }
            UH3::UH3_Nil => {
                return v1;
            }
        }
    }
}
fn method16(mut v0: Rc<str>, mut v1: Rc<UH3>, mut v2: Rc<UH1>) -> Rc<UH1> {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH3::UH3_Cons(v3, x_v4, x_v5, v6, v7, _, _, v10) => {
                let v3: Rc<str> = v3;
                let x_v4: i32 = x_v4;
                let x_v5: i32 = x_v5;
                let mut v6: Rc<str> = v6;
                let v7: f64 = v7;
                let v10: Rc<UH3> = v10;
                let b_v11: Rc<str> = format_real_8(x_v4);
                let v12: Rc<str> = string_concat(&["", &*b_v11]);
                let b_v13: Rc<str> = format_real_8(x_v5);
                let mut v14: Rc<str> = string_concat(&["", &*b_v13]);
                let mut s: Rc<UH1> = Rc::new(UH1::UH1_Cons(v0.clone(), v3, v12, v14, v6, v7, v2));
                (v1, v2) = (v10, s);
                continue;
            }
            UH3::UH3_Nil => {
                return v2;
            }
        }
    }
}
fn method17(mut v0: Rc<UH5>, mut v1: Rc<UH5>) -> Rc<UH5> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH5::UH5_Cons(v2, v3, v4, v5, v6, v7, v8) => {
                let v2: Rc<str> = v2;
                let v3: i32 = v3;
                let v4: f64 = v4;
                let v5: f64 = v5;
                let mut v6: f64 = v6;
                let v7: f64 = v7;
                let v8: Rc<UH5> = v8;
                let mut s: Rc<UH5> = Rc::new(UH5::UH5_Cons(v2, v3, v4, v5, v6, v7, v1));
                (v0, v1) = (v8, s);
                continue;
            }
            UH5::UH5_Nil => {
                return v1;
            }
        }
    }
}
fn method18(mut v0: Rc<UH5>, mut v1: Rc<UH2>) -> Rc<UH2> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH5::UH5_Cons(v2, x, v4, v5, v6, v7, v8) => {
                let v2: Rc<str> = v2;
                let mut x: i32 = x;
                let v4: f64 = v4;
                let v5: f64 = v5;
                let mut v6: f64 = v6;
                let v7: f64 = v7;
                let v8: Rc<UH5> = v8;
                let mut b: Rc<str> = format_real_8(x);
                let v10: Rc<str> = string_concat(&["", &*b]);
                let mut s: Rc<UH2> = Rc::new(UH2::UH2_Cons(v2, v10, v4, v5, v6, v7, v1));
                (v0, v1) = (v8, s);
                continue;
            }
            UH5::UH5_Nil => {
                return v1;
            }
        }
    }
}
fn method19(mut v0: Rc<UH1>, mut v1: Rc<UH1>) -> Rc<UH1> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH1::UH1_Cons(v2, v3, v4, v5, v6, v7, v8) => {
                let v2: Rc<str> = v2;
                let v3: Rc<str> = v3;
                let v4: Rc<str> = v4;
                let v5: Rc<str> = v5;
                let mut v6: Rc<str> = v6;
                let v7: f64 = v7;
                let v8: Rc<UH1> = v8;
                let mut s: Rc<UH1> = Rc::new(UH1::UH1_Cons(v2, v3, v4, v5, v6, v7, v1));
                (v0, v1) = (v8, s);
                continue;
            }
            UH1::UH1_Nil => {
                return v1;
            }
        }
    }
}
fn method20(mut v0: Rc<UH1>, mut v1: Rc<UH1>) -> Rc<UH1> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH1::UH1_Cons(v2, v3, v4, v5, v6, v7, v8) => {
                let v2: Rc<str> = v2;
                let v3: Rc<str> = v3;
                let v4: Rc<str> = v4;
                let v5: Rc<str> = v5;
                let mut v6: Rc<str> = v6;
                let v7: f64 = v7;
                let v8: Rc<UH1> = v8;
                let mut s: Rc<UH1> = Rc::new(UH1::UH1_Cons(v2, v3, v4, v5, v6, v7, v1));
                (v0, v1) = (v8, s);
                continue;
            }
            UH1::UH1_Nil => {
                return v1;
            }
        }
    }
}
fn method21(mut v0: Rc<UH2>, mut v1: Rc<UH2>) -> Rc<UH2> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH2::UH2_Cons(v2, v3, v4, v5, v6, v7, v8) => {
                let v2: Rc<str> = v2;
                let v3: Rc<str> = v3;
                let v4: f64 = v4;
                let v5: f64 = v5;
                let mut v6: f64 = v6;
                let v7: f64 = v7;
                let v8: Rc<UH2> = v8;
                let mut s: Rc<UH2> = Rc::new(UH2::UH2_Cons(v2, v3, v4, v5, v6, v7, v1));
                (v0, v1) = (v8, s);
                continue;
            }
            UH2::UH2_Nil => {
                return v1;
            }
        }
    }
}
fn method22(mut v0: Rc<UH2>, mut v1: Rc<UH2>) -> Rc<UH2> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH2::UH2_Cons(v2, v3, v4, v5, v6, v7, v8) => {
                let v2: Rc<str> = v2;
                let v3: Rc<str> = v3;
                let v4: f64 = v4;
                let v5: f64 = v5;
                let mut v6: f64 = v6;
                let v7: f64 = v7;
                let v8: Rc<UH2> = v8;
                let mut s: Rc<UH2> = Rc::new(UH2::UH2_Cons(v2, v3, v4, v5, v6, v7, v1));
                (v0, v1) = (v8, s);
                continue;
            }
            UH2::UH2_Nil => {
                return v1;
            }
        }
    }
}
fn method23(mut v0: Option<i32>) -> Option<i32> {
    v0
}
fn closure1() -> Rc<dyn Fn((i32)) -> US11> {
    thread_local!{ static CLOSURE: Rc<dyn Fn((i32)) -> US11> = Rc::new(move |mut v0: (i32)| -> US11 {
        let mut v1: i32 = (v0);
        US11::US11_Some(v1)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn closure0() -> Rc<dyn Fn(Rc<UH0>) -> US2> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(Rc<UH0>) -> US2> = Rc::new(move |mut v0: Rc<UH0>| -> US2 {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(v1, v2) => {
                let mut v1: Rc<str> = v1;
                let v2: Rc<UH0> = v2;
                match Rc::unwrap_or_clone(v2) {
                    UH0::UH0_Cons(v3, v4) => {
                        let v3: Rc<str> = v3;
                        let v4: Rc<UH0> = v4;
                        match Rc::unwrap_or_clone(v4) {
                            UH0::UH0_Cons(v5, v6) => {
                                let v5: Rc<str> = v5;
                                let mut v6: Rc<UH0> = v6;
                                match Rc::unwrap_or_clone(v6) {
                                    UH0::UH0_Cons(v7, v8) => {
                                        let v7: Rc<str> = v7;
                                        let v8: Rc<UH0> = v8;
                                        match Rc::unwrap_or_clone(v8) {
                                            UH0::UH0_Cons(v9, v10) => {
                                                let v9: Rc<str> = v9;
                                                let v10: Rc<UH0> = v10;
                                                match Rc::unwrap_or_clone(v10) {
                                                    UH0::UH0_Cons(v11, v12) => {
                                                        let v11: Rc<str> = v11;
                                                        let v12: Rc<UH0> = v12;
                                                        match Rc::unwrap_or_clone(v12) {
                                                            UH0::UH0_Cons(v13, v14) => {
                                                                let mut v13: Rc<str> = v13;
                                                                let mut v14: Rc<UH0> = v14;
                                                                match Rc::unwrap_or_clone(v14) {
                                                                    UH0::UH0_Nil => {
                                                                        let mut v15: Option<i32> = (v3).trim().parse::<i32>().ok();
                                                                        let mut v16: Option<i32> = method23(v15);
                                                                        let mut v17: Rc<dyn Fn((i32)) -> US11> = closure1();
                                                                        let mut v18: Option<US11> = v16.map(|x| v17(x));
                                                                        let v20: US11 = US11::US11_None;
                                                                        let v21: US11 = v20.clone();
                                                                        let v22: US11 = v18.unwrap_or(v21);
                                                                        let v23: Option<i32> = (v5).trim().parse::<i32>().ok();
                                                                        let v24: Option<i32> = method23(v23);
                                                                        let mut v25: Option<US11> = v24.map(|x| v17(x));
                                                                        let v27: US11 = US11::US11_None;
                                                                        let v28: US11 = v27.clone();
                                                                        let v29: US11 = v25.unwrap_or(v28);
                                                                        let (mut v30, mut v31): (f64, bool) = match (v9).trim().parse::<f64>() { Ok(f) => (f, true), Err(_) => (0.0, false) };
                                                                        let v34: US5 = if v31 {
                                                                            US5::US5_Some(v30)
                                                                        } else {
                                                                            US5::US5_None
                                                                        };
                                                                        let (mut v35, mut v36): (f64, bool) = match (v11).trim().parse::<f64>() { Ok(f) => (f, true), Err(_) => (0.0, false) };
                                                                        let v39: US5 = if v36 {
                                                                            US5::US5_Some(v35)
                                                                        } else {
                                                                            US5::US5_None
                                                                        };
                                                                        let (mut v40, mut v41): (f64, bool) = match (v13).trim().parse::<f64>() { Ok(f) => (f, true), Err(_) => (0.0, false) };
                                                                        let v44: US5 = if v41 {
                                                                            US5::US5_Some(v40)
                                                                        } else {
                                                                            US5::US5_None
                                                                        };
                                                                        match v22 {
                                                                            US11::US11_Some(v45) => {
                                                                                let v45: i32 = v45;
                                                                                match v29 {
                                                                                    US11::US11_Some(v46) => {
                                                                                        let v46: i32 = v46;
                                                                                        match v34 {
                                                                                            US5::US5_Some(v47) => {
                                                                                                let v47: f64 = v47;
                                                                                                match v39 {
                                                                                                    US5::US5_Some(v48) => {
                                                                                                        let v48: f64 = v48;
                                                                                                        match v44 {
                                                                                                            US5::US5_Some(v49) => {
                                                                                                                let v49: f64 = v49;
                                                                                                                US2::US2_Some(v1, v45, v46, v7, v47, v48, v49)
                                                                                                            }
                                                                                                            _ => {
                                                                                                                US2::US2_None
                                                                                                            }
                                                                                                        }
                                                                                                    }
                                                                                                    _ => {
                                                                                                        US2::US2_None
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                            _ => {
                                                                                                US2::US2_None
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                    _ => {
                                                                                        US2::US2_None
                                                                                    }
                                                                                }
                                                                            }
                                                                            _ => {
                                                                                US2::US2_None
                                                                            }
                                                                        }
                                                                    }
                                                                    _ => {
                                                                        US2::US2_None
                                                                    }
                                                                }
                                                            }
                                                            _ => {
                                                                US2::US2_None
                                                            }
                                                        }
                                                    }
                                                    _ => {
                                                        US2::US2_None
                                                    }
                                                }
                                            }
                                            _ => {
                                                US2::US2_None
                                            }
                                        }
                                    }
                                    _ => {
                                        US2::US2_None
                                    }
                                }
                            }
                            _ => {
                                US2::US2_None
                            }
                        }
                    }
                    _ => {
                        US2::US2_None
                    }
                }
            }
            _ => {
                US2::US2_None
            }
        }
    }); } CLOSURE.with(|closure| closure.clone())
}
fn closure2() -> Rc<dyn Fn(Rc<UH0>) -> US4> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(Rc<UH0>) -> US4> = Rc::new(move |mut v0: Rc<UH0>| -> US4 {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(v1, v2) => {
                let mut v1: Rc<str> = v1;
                let v2: Rc<UH0> = v2;
                match Rc::unwrap_or_clone(v2) {
                    UH0::UH0_Cons(v3, v4) => {
                        let v3: Rc<str> = v3;
                        let v4: Rc<UH0> = v4;
                        match Rc::unwrap_or_clone(v4) {
                            UH0::UH0_Cons(v5, v6) => {
                                let v5: Rc<str> = v5;
                                let mut v6: Rc<UH0> = v6;
                                match Rc::unwrap_or_clone(v6) {
                                    UH0::UH0_Cons(v7, v8) => {
                                        let v7: Rc<str> = v7;
                                        let v8: Rc<UH0> = v8;
                                        match Rc::unwrap_or_clone(v8) {
                                            UH0::UH0_Cons(v9, v10) => {
                                                let v9: Rc<str> = v9;
                                                let v10: Rc<UH0> = v10;
                                                match Rc::unwrap_or_clone(v10) {
                                                    UH0::UH0_Nil => {
                                                        let v11: Option<i32> = (v3).trim().parse::<i32>().ok();
                                                        let v12: Option<i32> = method23(v11);
                                                        let mut v13: Rc<dyn Fn((i32)) -> US11> = closure1();
                                                        let mut v14: Option<US11> = v12.map(|x| v13(x));
                                                        let mut v16: US11 = US11::US11_None;
                                                        let mut v17: US11 = v16.clone();
                                                        let mut v18: US11 = v14.unwrap_or(v17);
                                                        let (mut v19, mut v20): (f64, bool) = match (v7).trim().parse::<f64>() { Ok(f) => (f, true), Err(_) => (0.0, false) };
                                                        let v23: US5 = if v20 {
                                                            US5::US5_Some(v19)
                                                        } else {
                                                            US5::US5_None
                                                        };
                                                        let v24: bool = &*v9 == "NA";
                                                        let v38: US12 = if v24 {
                                                            let mut v25: US5 = US5::US5_None;
                                                            US12::US12_Some(v25)
                                                        } else {
                                                            let (mut v27, mut v28): (f64, bool) = match (v9).trim().parse::<f64>() { Ok(f) => (f, true), Err(_) => (0.0, false) };
                                                            let v31: US5 = if v28 {
                                                                US5::US5_Some(v27)
                                                            } else {
                                                                US5::US5_None
                                                            };
                                                            match v31 {
                                                                US5::US5_None => {
                                                                    US12::US12_None
                                                                }
                                                                US5::US5_Some(v32) => {
                                                                    let v32: f64 = v32;
                                                                    let v33: US5 = US5::US5_Some(v32);
                                                                    US12::US12_Some(v33)
                                                                }
                                                            }
                                                        };
                                                        match v18 {
                                                            US11::US11_Some(v39) => {
                                                                let v39: i32 = v39;
                                                                match v23 {
                                                                    US5::US5_Some(v40) => {
                                                                        let v40: f64 = v40;
                                                                        match v38 {
                                                                            US12::US12_Some(v41) => {
                                                                                let v41: US5 = v41;
                                                                                US4::US4_Some(v1, v39, v5, v40, v41)
                                                                            }
                                                                            _ => {
                                                                                US4::US4_None
                                                                            }
                                                                        }
                                                                    }
                                                                    _ => {
                                                                        US4::US4_None
                                                                    }
                                                                }
                                                            }
                                                            _ => {
                                                                US4::US4_None
                                                            }
                                                        }
                                                    }
                                                    _ => {
                                                        US4::US4_None
                                                    }
                                                }
                                            }
                                            _ => {
                                                US4::US4_None
                                            }
                                        }
                                    }
                                    _ => {
                                        US4::US4_None
                                    }
                                }
                            }
                            _ => {
                                US4::US4_None
                            }
                        }
                    }
                    _ => {
                        US4::US4_None
                    }
                }
            }
            _ => {
                US4::US4_None
            }
        }
    }); } CLOSURE.with(|closure| closure.clone())
}
fn closure3() -> Rc<dyn Fn(Rc<UH0>) -> US7> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(Rc<UH0>) -> US7> = Rc::new(move |mut v0: Rc<UH0>| -> US7 {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(v1, v2) => {
                let mut v1: Rc<str> = v1;
                let v2: Rc<UH0> = v2;
                match Rc::unwrap_or_clone(v2) {
                    UH0::UH0_Cons(v3, v4) => {
                        let v3: Rc<str> = v3;
                        let v4: Rc<UH0> = v4;
                        match Rc::unwrap_or_clone(v4) {
                            UH0::UH0_Cons(v5, v6) => {
                                let v5: Rc<str> = v5;
                                let mut v6: Rc<UH0> = v6;
                                match Rc::unwrap_or_clone(v6) {
                                    UH0::UH0_Cons(v7, v8) => {
                                        let v7: Rc<str> = v7;
                                        let v8: Rc<UH0> = v8;
                                        match Rc::unwrap_or_clone(v8) {
                                            UH0::UH0_Cons(v9, v10) => {
                                                let v9: Rc<str> = v9;
                                                let v10: Rc<UH0> = v10;
                                                match Rc::unwrap_or_clone(v10) {
                                                    UH0::UH0_Cons(v11, v12) => {
                                                        let v11: Rc<str> = v11;
                                                        let v12: Rc<UH0> = v12;
                                                        match Rc::unwrap_or_clone(v12) {
                                                            UH0::UH0_Nil => {
                                                                let mut v13: Option<i32> = (v3).trim().parse::<i32>().ok();
                                                                let mut v14: Option<i32> = method23(v13);
                                                                let mut v15: Rc<dyn Fn((i32)) -> US11> = closure1();
                                                                let mut v16: Option<US11> = v14.map(|x| v15(x));
                                                                let mut v18: US11 = US11::US11_None;
                                                                let v19: US11 = v18.clone();
                                                                let v20: US11 = v16.unwrap_or(v19);
                                                                let (mut v21, mut v22): (f64, bool) = match (v5).trim().parse::<f64>() { Ok(f) => (f, true), Err(_) => (0.0, false) };
                                                                let mut v25: US5 = if v22 {
                                                                    US5::US5_Some(v21)
                                                                } else {
                                                                    US5::US5_None
                                                                };
                                                                let (mut v26, mut v27): (f64, bool) = match (v7).trim().parse::<f64>() { Ok(f) => (f, true), Err(_) => (0.0, false) };
                                                                let v30: US5 = if v27 {
                                                                    US5::US5_Some(v26)
                                                                } else {
                                                                    US5::US5_None
                                                                };
                                                                let (mut v31, mut v32): (f64, bool) = match (v9).trim().parse::<f64>() { Ok(f) => (f, true), Err(_) => (0.0, false) };
                                                                let v35: US5 = if v32 {
                                                                    US5::US5_Some(v31)
                                                                } else {
                                                                    US5::US5_None
                                                                };
                                                                let (mut v36, mut v37): (f64, bool) = match (v11).trim().parse::<f64>() { Ok(f) => (f, true), Err(_) => (0.0, false) };
                                                                let v40: US5 = if v37 {
                                                                    US5::US5_Some(v36)
                                                                } else {
                                                                    US5::US5_None
                                                                };
                                                                match v20 {
                                                                    US11::US11_Some(v41) => {
                                                                        let v41: i32 = v41;
                                                                        match v25 {
                                                                            US5::US5_Some(v42) => {
                                                                                let v42: f64 = v42;
                                                                                match v30 {
                                                                                    US5::US5_Some(v43) => {
                                                                                        let v43: f64 = v43;
                                                                                        match v35 {
                                                                                            US5::US5_Some(v44) => {
                                                                                                let v44: f64 = v44;
                                                                                                match v40 {
                                                                                                    US5::US5_Some(v45) => {
                                                                                                        let v45: f64 = v45;
                                                                                                        US7::US7_Some(v1, v41, v42, v43, v44, v45)
                                                                                                    }
                                                                                                    _ => {
                                                                                                        US7::US7_None
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                            _ => {
                                                                                                US7::US7_None
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                    _ => {
                                                                                        US7::US7_None
                                                                                    }
                                                                                }
                                                                            }
                                                                            _ => {
                                                                                US7::US7_None
                                                                            }
                                                                        }
                                                                    }
                                                                    _ => {
                                                                        US7::US7_None
                                                                    }
                                                                }
                                                            }
                                                            _ => {
                                                                US7::US7_None
                                                            }
                                                        }
                                                    }
                                                    _ => {
                                                        US7::US7_None
                                                    }
                                                }
                                            }
                                            _ => {
                                                US7::US7_None
                                            }
                                        }
                                    }
                                    _ => {
                                        US7::US7_None
                                    }
                                }
                            }
                            _ => {
                                US7::US7_None
                            }
                        }
                    }
                    _ => {
                        US7::US7_None
                    }
                }
            }
            _ => {
                US7::US7_None
            }
        }
    }); } CLOSURE.with(|closure| closure.clone())
}
fn method3(mut v0: Rc<UH0>, mut v1: US1) -> US1 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(backend_v2, v3) => {
                let backend_v2: Rc<str> = backend_v2;
                let v3: Rc<UH0> = v3;
                let s_v122: US1 = match v1 {
                    US1::US1_Error(e_v4) => {
                        let e_v4: Rc<str> = e_v4;
                        US1::US1_Error(e_v4)
                    }
                    US1::US1_Ok(v6, v7) => {
                        let mut v6: Rc<UH1> = v6;
                        let v7: Rc<UH2> = v7;
                        let backend_v8: Rc<str> = std::rc::Rc::<str>::from(String::from_utf8_lossy(&std::fs::read(&*backend_v2).unwrap_or_default()).as_ref());
                        let mut old: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\r\n"); } LIT.with(|lit| lit.clone()) };
                        let mut new: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\n"); } LIT.with(|lit| lit.clone()) };
                        let s_v11: Rc<str> = Rc::<str>::from(backend_v8.replace(&*old, &*new));
                        let v12: Rc<UH0> = split_list_4(new, s_v11);
                        let v62: US9 = match Rc::unwrap_or_clone(v12) {
                            UH0::UH0_Cons(b_v13, lines) => {
                                let b_v13: Rc<str> = b_v13;
                                let mut lines: Rc<UH0> = lines;
                                let mut v15: bool = "cpu_bench_row v1" == &*b_v13;
                                if v15 {
                                    let kind_v16: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("cpu_bench_row v1"); } LIT.with(|lit| lit.clone()) };
                                    let parse_v17: Rc<dyn Fn(Rc<UH0>) -> US2> = closure0();
                                    let n_v18: i32 = 2i32;
                                    let acc_v19: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
                                    let v20: US3 = rows_from_7(kind_v16, parse_v17, n_v18, lines, acc_v19);
                                    match v20 {
                                        US3::US3_Error(e_v24) => {
                                            let e_v24: Rc<str> = e_v24;
                                            US9::US9_Error(e_v24)
                                        }
                                        US3::US3_Ok(rs_v21) => {
                                            let rs_v21: Rc<UH3> = rs_v21;
                                            let v22: US10 = US10::US10_CpuBench(rs_v21);
                                            US9::US9_Ok(v22)
                                        }
                                    }
                                } else {
                                    let v28: bool = "gpu_round_row v1" == &*b_v13;
                                    if v28 {
                                        let kind_v29: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("gpu_round_row v1"); } LIT.with(|lit| lit.clone()) };
                                        let parse_v30: Rc<dyn Fn(Rc<UH0>) -> US4> = closure2();
                                        let n_v31: i32 = 2i32;
                                        let acc_v32: Rc<UH4> = { thread_local!{ static CASE: Rc<UH4> = Rc::new(UH4::UH4_Nil); } CASE.with(|case| case.clone()) };
                                        let v33: US6 = rows_from_11(kind_v29, parse_v30, n_v31, lines, acc_v32);
                                        match v33 {
                                            US6::US6_Error(e_v37) => {
                                                let e_v37: Rc<str> = e_v37;
                                                US9::US9_Error(e_v37)
                                            }
                                            US6::US6_Ok(rs_v34) => {
                                                let rs_v34: Rc<UH4> = rs_v34;
                                                let v35: US10 = US10::US10_GpuRounds(rs_v34);
                                                US9::US9_Ok(v35)
                                            }
                                        }
                                    } else {
                                        let v41: bool = "roofline_row v1" == &*b_v13;
                                        if v41 {
                                            let kind_v42: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("roofline_row v1"); } LIT.with(|lit| lit.clone()) };
                                            let parse_v43: Rc<dyn Fn(Rc<UH0>) -> US7> = closure3();
                                            let n_v44: i32 = 2i32;
                                            let acc_v45: Rc<UH5> = { thread_local!{ static CASE: Rc<UH5> = Rc::new(UH5::UH5_Nil); } CASE.with(|case| case.clone()) };
                                            let v46: US8 = rows_from_13(kind_v42, parse_v43, n_v44, lines, acc_v45);
                                            match v46 {
                                                US8::US8_Error(e_v50) => {
                                                    let e_v50: Rc<str> = e_v50;
                                                    US9::US9_Error(e_v50)
                                                }
                                                US8::US8_Ok(rs_v47) => {
                                                    let rs_v47: Rc<UH5> = rs_v47;
                                                    let v48: US10 = US10::US10_Rooflines(rs_v47);
                                                    US9::US9_Ok(v48)
                                                }
                                            }
                                        } else {
                                            let v54: Rc<str> = string_concat(&["not a bench_rows v1 file: ", &*b_v13]);
                                            US9::US9_Error(v54)
                                        }
                                    }
                                }
                            }
                            UH0::UH0_Nil => {
                                let v59: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("empty bench_rows file"); } LIT.with(|lit| lit.clone()) };
                                US9::US9_Error(v59)
                            }
                        };
                        let v107: US1 = match v62 {
                            US9::US9_Error(e_v63) => {
                                let e_v63: Rc<str> = e_v63;
                                let v65: Rc<str> = string_concat(&[&*backend_v2, ": ", &*e_v63]);
                                US1::US1_Error(v65)
                            }
                            US9::US9_Ok(b_v67) => {
                                let b_v67: US10 = b_v67;
                                let v78: US13 = match &b_v67 {
                                    US10::US10_CpuBench(rs_v68) => {
                                        let rs_v68: Rc<UH3> = rs_v68.clone();
                                        let v69: Rc<UH5> = { thread_local!{ static CASE: Rc<UH5> = Rc::new(UH5::UH5_Nil); } CASE.with(|case| case.clone()) };
                                        US13::US13_Some(rs_v68, v69)
                                    }
                                    US10::US10_GpuRounds(_) => {
                                        US13::US13_None
                                    }
                                    US10::US10_Rooflines(rs_v71) => {
                                        let rs_v71: Rc<UH5> = rs_v71.clone();
                                        let v72: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
                                        US13::US13_Some(v72, rs_v71)
                                    }
                                };
                                match v78 {
                                    US13::US13_None => {
                                        let a_v90: Rc<str> = string_concat(&[&*backend_v2, ": "]);
                                        let b_v99: Rc<str> = match b_v67 {
                                            US10::US10_CpuBench(_) => {
                                                let v92: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("cpu_bench_row v1"); } LIT.with(|lit| lit.clone()) };
                                                v92
                                            }
                                            US10::US10_GpuRounds(_) => {
                                                let v94: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("gpu_round_row v1"); } LIT.with(|lit| lit.clone()) };
                                                v94
                                            }
                                            US10::US10_Rooflines(_) => {
                                                let v96: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("roofline_row v1"); } LIT.with(|lit| lit.clone()) };
                                                v96
                                            }
                                        };
                                        let v102: Rc<str> = string_concat(&[&*a_v90, &*b_v99, " refused; acceptance judges cpu_bench_row v1 and roofline_row v1 files"]);
                                        US1::US1_Error(v102)
                                    }
                                    US13::US13_Some(v79, v80) => {
                                        let v79: Rc<UH3> = v79;
                                        let v80: Rc<UH5> = v80;
                                        let s_v81: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
                                        let v82: Rc<UH3> = method15(v79, s_v81);
                                        let s_v83: Rc<UH1> = { thread_local!{ static CASE: Rc<UH1> = Rc::new(UH1::UH1_Nil); } CASE.with(|case| case.clone()) };
                                        let v84: Rc<UH1> = method16(backend_v2, v82, s_v83);
                                        let s_v85: Rc<UH5> = { thread_local!{ static CASE: Rc<UH5> = Rc::new(UH5::UH5_Nil); } CASE.with(|case| case.clone()) };
                                        let v86: Rc<UH5> = method17(v80, s_v85);
                                        let s_v87: Rc<UH2> = { thread_local!{ static CASE: Rc<UH2> = Rc::new(UH2::UH2_Nil); } CASE.with(|case| case.clone()) };
                                        let v88: Rc<UH2> = method18(v86, s_v87);
                                        US1::US1_Ok(v84, v88)
                                    }
                                }
                            }
                        };
                        match v107 {
                            US1::US1_Error(e_v117) => {
                                let e_v117: Rc<str> = e_v117;
                                US1::US1_Error(e_v117)
                            }
                            US1::US1_Ok(s_v108, s_v109) => {
                                let s_v108: Rc<UH1> = s_v108;
                                let s_v109: Rc<UH2> = s_v109;
                                let s_v110: Rc<UH1> = { thread_local!{ static CASE: Rc<UH1> = Rc::new(UH1::UH1_Nil); } CASE.with(|case| case.clone()) };
                                let v111: Rc<UH1> = method19(v6, s_v110);
                                let v112: Rc<UH1> = method20(v111, s_v108);
                                let s_v113: Rc<UH2> = { thread_local!{ static CASE: Rc<UH2> = Rc::new(UH2::UH2_Nil); } CASE.with(|case| case.clone()) };
                                let v114: Rc<UH2> = method21(v7, s_v113);
                                let v115: Rc<UH2> = method22(v114, s_v109);
                                US1::US1_Ok(v112, v115)
                            }
                        }
                    }
                };
                (v0, v1) = (v3, s_v122);
                continue;
            }
            UH0::UH0_Nil => {
                return v1;
            }
        }
    }
}
fn method25(mut v0: &Rc<str>, mut v1: Rc<str>, mut v2: Rc<str>, mut v3: &Rc<str>, mut v4: &Rc<str>, mut v5: f64, mut v6: Rc<UH6>) -> bool {
    loop {
        match Rc::unwrap_or_clone(v6) {
            UH6::UH6_Cons(v7, v8, _, v10) => {
                let v7: Rc<str> = v7;
                let v8: Rc<str> = v8;
                let v10: Rc<UH6> = v10;
                let v11: bool = &*v7 == &*v1;
                let mut v13: bool = if v11 {
                    let v12: bool = &*v8 == &*v2;
                    v12
                } else {
                    false
                };
                if v13 {
                    return true;
                } else {
                    v6 = v10;
                    continue;
                }
            }
            UH6::UH6_Nil => {
                return false;
            }
        }
    }
}
fn method24(mut v0: Rc<str>, mut v1: Rc<UH1>, mut v2: Rc<UH6>) -> Rc<UH6> {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH1::UH1_Cons(v3, v4, v5, v6, v7, v8, v9) => {
                let v3: Rc<str> = v3;
                let v4: Rc<str> = v4;
                let v5: Rc<str> = v5;
                let mut v6: Rc<str> = v6;
                let v7: Rc<str> = v7;
                let v8: f64 = v8;
                let v9: Rc<UH1> = v9;
                let v10: bool = &*v7 == &*v0;
                let mut s: Rc<UH6> = if v10 {
                    let v11: bool = method25(&v3, v4.clone(), v5.clone(), &v6, &v7, v8, v2.clone());
                    if v11 {
                        v2
                    } else {
                        Rc::new(UH6::UH6_Cons(v4, v5, v7, v2))
                    }
                } else {
                    v2
                };
                (v1, v2) = (v9, s);
                continue;
            }
            UH1::UH1_Nil => {
                return v2;
            }
        }
    }
}
fn method26(mut v0: Rc<UH6>, mut v1: Rc<UH6>) -> Rc<UH6> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH6::UH6_Cons(v2, v3, v4, v5) => {
                let v2: Rc<str> = v2;
                let v3: Rc<str> = v3;
                let v4: Rc<str> = v4;
                let v5: Rc<UH6> = v5;
                let mut s: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2, v3, v4, v1));
                (v0, v1) = (v5, s);
                continue;
            }
            UH6::UH6_Nil => {
                return v1;
            }
        }
    }
}
fn method29(mut v0: Rc<str>, mut v1: Rc<str>, mut v2: Rc<str>, mut v3: Rc<str>, mut v4: Rc<str>, mut v5: &Rc<str>, mut v6: f64, mut v7: Rc<UH1>, mut v8: US5) -> US5 {
    loop {
        match Rc::unwrap_or_clone(v7) {
            UH1::UH1_Cons(v9, v10, v11, v12, v13, v14, v15) => {
                let v9: Rc<str> = v9;
                let v10: Rc<str> = v10;
                let v11: Rc<str> = v11;
                let v12: Rc<str> = v12;
                let mut v13: Rc<str> = v13;
                let mut v14: f64 = v14;
                let mut v15: Rc<UH1> = v15;
                let mut s: US5 = match &v8 {
                    US5::US5_None => {
                        let mut v17: bool = &*v13 == &*v0;
                        let mut v25: bool = if v17 {
                            let mut v18: bool = &*v1 == &*v9;
                            let v20: bool = if v18 {
                                let v19: bool = &*v2 == &*v10;
                                v19
                            } else {
                                false
                            };
                            let v22: bool = if v20 {
                                let v21: bool = &*v3 == &*v11;
                                v21
                            } else {
                                false
                            };
                            if v22 {
                                let v23: bool = &*v4 == &*v12;
                                v23
                            } else {
                                false
                            }
                        } else {
                            false
                        };
                        if v25 {
                            US5::US5_Some(v14)
                        } else {
                            US5::US5_None
                        }
                    }
                    US5::US5_Some(_) => {
                        v8
                    }
                };
                (v7, v8) = (v15, s);
                continue;
            }
            UH1::UH1_Nil => {
                return v8;
            }
        }
    }
}
fn method28(mut v0: Rc<str>, mut v1: Rc<str>, mut v2: Rc<str>, mut v3: Rc<str>, mut v4: Rc<UH1>, mut v5: Rc<UH1>, mut v6: Rc<UH7>) -> Rc<UH7> {
    loop {
        match Rc::unwrap_or_clone(v5) {
            UH1::UH1_Cons(v7, v8, v9, v10, v11, v12, v13) => {
                let v7: Rc<str> = v7;
                let v8: Rc<str> = v8;
                let v9: Rc<str> = v9;
                let v10: Rc<str> = v10;
                let v11: Rc<str> = v11;
                let v12: f64 = v12;
                let mut v13: Rc<UH1> = v13;
                let mut v14: bool = &*v11 == &*v2;
                let mut v18: bool = if v14 {
                    let mut v15: bool = &*v8 == &*v0;
                    if v15 {
                        let mut v16: bool = &*v9 == &*v1;
                        v16
                    } else {
                        false
                    }
                } else {
                    false
                };
                let s_v27: Rc<UH7> = if v18 {
                    let s_v19: US5 = US5::US5_None;
                    let v20: US5 = method29(v3.clone(), v7, v8, v9, v10, &v11, v12, v4.clone(), s_v19);
                    match v20 {
                        US5::US5_None => {
                            v6
                        }
                        US5::US5_Some(t) => {
                            let mut t: f64 = t;
                            let v22: f64 = t / v12;
                            let v23: f64 = (v22).ln();
                            Rc::new(UH7::UH7_Cons(v23, v6))
                        }
                    }
                } else {
                    v6
                };
                (v5, v6) = (v13, s_v27);
                continue;
            }
            UH1::UH1_Nil => {
                return v6;
            }
        }
    }
}
fn method30(mut v0: Rc<UH7>, mut v1: Rc<UH7>) -> Rc<UH7> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH7::UH7_Cons(v2, v3) => {
                let v2: f64 = v2;
                let v3: Rc<UH7> = v3;
                let mut s: Rc<UH7> = Rc::new(UH7::UH7_Cons(v2, v1));
                (v0, v1) = (v3, s);
                continue;
            }
            UH7::UH7_Nil => {
                return v1;
            }
        }
    }
}
fn method31(mut v0: Rc<UH7>, mut v1: Rc<UH7>) -> Rc<UH7> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH7::UH7_Cons(v2, v3) => {
                let v2: f64 = v2;
                let v3: Rc<UH7> = v3;
                let mut s: Rc<UH7> = Rc::new(UH7::UH7_Cons(v2, v1));
                (v0, v1) = (v3, s);
                continue;
            }
            UH7::UH7_Nil => {
                return v1;
            }
        }
    }
}
fn method32(mut v0: Rc<UH7>, mut v1: Rc<UH7>) -> Rc<UH7> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH7::UH7_Cons(v2, v3) => {
                let v2: f64 = v2;
                let v3: Rc<UH7> = v3;
                let v4: f64 = -(v2);
                let v5: bool = v2 >= v4;
                let mut v6: f64 = if v5 {
                    v2
                } else {
                    v4
                };
                let mut s: Rc<UH7> = Rc::new(UH7::UH7_Cons(v6, v1));
                (v0, v1) = (v3, s);
                continue;
            }
            UH7::UH7_Nil => {
                return v1;
            }
        }
    }
}
fn method33(mut v0: Rc<UH7>, mut v1: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH7::UH7_Cons(_, v3) => {
                let v3: Rc<UH7> = v3;
                let mut s: i32 = v1.wrapping_add(1i32);
                (v0, v1) = (v3, s);
                continue;
            }
            UH7::UH7_Nil => {
                return v1;
            }
        }
    }
}
fn insert_sorted_35(mut value: f64, mut v1: Rc<UH7>) -> Rc<UH7> {
    match &*v1 {
        UH7::UH7_Cons(v4, xs) => {
            let v4: f64 = *v4;
            let mut xs: Rc<UH7> = xs.clone();
            let mut v6: bool = value <= v4;
            if v6 {
                Rc::new(UH7::UH7_Cons(value, v1))
            } else {
                let v8: Rc<UH7> = insert_sorted_35(value, xs);
                Rc::new(UH7::UH7_Cons(v4, v8))
            }
        }
        UH7::UH7_Nil => {
            let v2: Rc<UH7> = { thread_local!{ static CASE: Rc<UH7> = Rc::new(UH7::UH7_Nil); } CASE.with(|case| case.clone()) };
            Rc::new(UH7::UH7_Cons(value, v2))
        }
    }
}
fn method34(mut v0: Rc<UH7>, mut xs: Rc<UH7>) -> Rc<UH7> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH7::UH7_Cons(value, v3) => {
                let mut value: f64 = value;
                let v3: Rc<UH7> = v3;
                let mut s: Rc<UH7> = insert_sorted_35(value, xs);
                (v0, xs) = (v3, s);
                continue;
            }
            UH7::UH7_Nil => {
                return xs;
            }
        }
    }
}
fn nth_36(mut v0: i32, mut v1: Rc<UH7>) -> f64 {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH7::UH7_Cons(v2, xs) => {
                let v2: f64 = v2;
                let mut xs: Rc<UH7> = xs;
                let v4: bool = v0 == 0i32;
                if v4 {
                    return v2;
                } else {
                    let mut index: i32 = v0.wrapping_sub(1i32);
                    (v0, v1) = (index, xs);
                    continue;
                }
            }
            UH7::UH7_Nil => {
                return 0.0f64;
            }
        }
    }
}
fn method37(mut v0: Rc<str>, mut v1: Rc<str>, mut v2: Rc<str>, mut v3: Rc<UH1>, mut v4: Rc<UH0>, mut v5: Rc<UH0>) -> Rc<UH0> {
    loop {
        match Rc::unwrap_or_clone(v4) {
            UH0::UH0_Cons(v6, v7) => {
                let mut v6: Rc<str> = v6;
                let v7: Rc<UH0> = v7;
                let s_v8: Rc<UH7> = { thread_local!{ static CASE: Rc<UH7> = Rc::new(UH7::UH7_Nil); } CASE.with(|case| case.clone()) };
                let v9: Rc<UH7> = method28(v0.clone(), v1.clone(), v2.clone(), v6.clone(), v3.clone(), v3.clone(), s_v8);
                let s_v10: Rc<UH7> = { thread_local!{ static CASE: Rc<UH7> = Rc::new(UH7::UH7_Nil); } CASE.with(|case| case.clone()) };
                let v11: Rc<UH7> = method30(v9, s_v10);
                let s_v12: i32 = 0i32;
                let mut v13: i32 = method33(v11, s_v12);
                let mut v14: bool = v13 > 0i32;
                let s_v16: Rc<UH0> = if v14 {
                    Rc::new(UH0::UH0_Cons(v6, v5))
                } else {
                    v5
                };
                (v4, v5) = (v7, s_v16);
                continue;
            }
            UH0::UH0_Nil => {
                return v5;
            }
        }
    }
}
fn method38(mut v0: Rc<UH0>, mut v1: Rc<UH0>) -> Rc<UH0> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(v2, v3) => {
                let v2: Rc<str> = v2;
                let v3: Rc<UH0> = v3;
                let mut s: Rc<UH0> = Rc::new(UH0::UH0_Cons(v2, v1));
                (v0, v1) = (v3, s);
                continue;
            }
            UH0::UH0_Nil => {
                return v1;
            }
        }
    }
}
fn walsh_from_41(mut x: f64, mut v1: Rc<UH7>, mut v2: Rc<UH7>) -> Rc<UH7> {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH7::UH7_Cons(v3, rest) => {
                let v3: f64 = v3;
                let mut rest: Rc<UH7> = rest;
                let v5: f64 = x + v3;
                let mut v6: f64 = v5 / 2.0f64;
                let mut acc: Rc<UH7> = Rc::new(UH7::UH7_Cons(v6, v2));
                (v1, v2) = (rest, acc);
                continue;
            }
            UH7::UH7_Nil => {
                return v2;
            }
        }
    }
}
fn walsh_all_40(mut rest: Rc<UH7>, mut acc_v1: Rc<UH7>) -> Rc<UH7> {
    loop {
        match &*rest {
            UH7::UH7_Cons(x, xs) => {
                let mut x: f64 = *x;
                let mut xs: Rc<UH7> = xs.clone();
                let acc_v4: Rc<UH7> = walsh_from_41(x, rest, acc_v1);
                (rest, acc_v1) = (xs, acc_v4);
                continue;
            }
            UH7::UH7_Nil => {
                return acc_v1;
            }
        }
    }
}
fn method42(mut v0: Rc<UH7>, mut v1: f64) -> f64 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH7::UH7_Cons(v2, v3) => {
                let v2: f64 = v2;
                let v3: Rc<UH7> = v3;
                let v4: bool = v2 > 0.0f64;
                let mut s: f64 = if v4 {
                    let v5: f64 = v1 + 1.0f64;
                    v5
                } else {
                    let mut v6: bool = v2 == 0.0f64;
                    if v6 {
                        let v7: f64 = v1 + 0.5f64;
                        v7
                    } else {
                        v1
                    }
                };
                (v0, v1) = (v3, s);
                continue;
            }
            UH7::UH7_Nil => {
                return v1;
            }
        }
    }
}
fn method39(mut v0: Rc<str>, mut v1: Rc<str>, mut v2: Rc<str>, mut v3: f64, mut v4: Rc<UH1>, mut v5: Rc<UH0>, mut v6: Rc<UH8>) -> Rc<UH8> {
    loop {
        match Rc::unwrap_or_clone(v5) {
            UH0::UH0_Cons(b_v7, v8) => {
                let b_v7: Rc<str> = b_v7;
                let v8: Rc<UH0> = v8;
                let mut s_v9: Rc<UH7> = { thread_local!{ static CASE: Rc<UH7> = Rc::new(UH7::UH7_Nil); } CASE.with(|case| case.clone()) };
                let v10: Rc<UH7> = method28(v0.clone(), v1.clone(), v2.clone(), b_v7.clone(), v4.clone(), v4.clone(), s_v9);
                let s_v11: Rc<UH7> = { thread_local!{ static CASE: Rc<UH7> = Rc::new(UH7::UH7_Nil); } CASE.with(|case| case.clone()) };
                let xs_v12: Rc<UH7> = method30(v10, s_v11);
                let s_v13: i32 = 0i32;
                let mut n: i32 = method33(xs_v12.clone(), s_v13);
                let mut nf: f64 = (n as f64);
                let mut acc: Rc<UH7> = { thread_local!{ static CASE: Rc<UH7> = Rc::new(UH7::UH7_Nil); } CASE.with(|case| case.clone()) };
                let mut v17: Rc<UH7> = walsh_all_40(xs_v12, acc);
                let s_v18: Rc<UH7> = { thread_local!{ static CASE: Rc<UH7> = Rc::new(UH7::UH7_Nil); } CASE.with(|case| case.clone()) };
                let xs_v19: Rc<UH7> = method34(v17, s_v18);
                let v20: f64 = nf + 1.0f64;
                let v21: f64 = nf * v20;
                let v22: f64 = v21 / 4.0f64;
                let v23: f64 = 2.0f64 * nf;
                let v24: f64 = v23 + 1.0f64;
                let mut v25: f64 = v21 * v24;
                let v26: f64 = v25 / 24.0f64;
                let v27: f64 = (v26).sqrt();
                let v28: f64 = 2.576f64 * v27;
                let mut cut: f64 = v22 - v28;
                let v30: bool = cut > 0.0f64;
                let mut k: i32 = if v30 {
                    let v31: i32 = (cut as i32);
                    v31
                } else {
                    0i32
                };
                let s_v33: f64 = 0.0f64;
                let mut plus: f64 = method42(xs_v19.clone(), s_v33);
                let v35: f64 = plus - v22;
                let t_v36: f64 = v35 / v27;
                let s_v37: i32 = 0i32;
                let mut m: i32 = method33(xs_v19.clone(), s_v37);
                let v39: i32 = m.wrapping_rem(2i32);
                let v40: bool = v39 == 1i32;
                let t_v49: f64 = if v40 {
                    let index_v41: i32 = m.wrapping_div(2i32);
                    nth_36(index_v41, xs_v19.clone())
                } else {
                    let index_v43: i32 = m.wrapping_div(2i32);
                    let index_v44: i32 = index_v43.wrapping_sub(1i32);
                    let v45: f64 = nth_36(index_v44, xs_v19.clone());
                    let v46: f64 = nth_36(index_v43, xs_v19.clone());
                    let v47: f64 = v45 + v46;
                    let v48: f64 = v47 / 2.0f64;
                    v48
                };
                let t_v50: f64 = nth_36(k, xs_v19.clone());
                let s_v51: i32 = 0i32;
                let v52: i32 = method33(xs_v19.clone(), s_v51);
                let v53: i32 = v52.wrapping_sub(1i32);
                let index_v54: i32 = v53.wrapping_sub(k);
                let t_v55: f64 = nth_36(index_v54, xs_v19);
                let v56: bool = n < 36i32;
                let mut v: US15 = if v56 {
                    US15::US15_Void
                } else {
                    let v58: bool = t_v36 >= 2.326f64;
                    let v60: bool = if v58 {
                        let v59: bool = t_v50 >= v3;
                        v59
                    } else {
                        false
                    };
                    if v60 {
                        US15::US15_Won
                    } else {
                        let v62: bool = t_v55 < 0.0f64;
                        if v62 {
                            US15::US15_Lost
                        } else {
                            US15::US15_Tie
                        }
                    }
                };
                let v68: f64 = t_v36 * 100.0f64;
                let mut z100: i32 = (v68 as i32);
                let b_v72: Rc<str> = format_real_8(n);
                let b_v75: Rc<str> = format_real_8(z100);
                let a_v77: Rc<str> = string_concat(&["  vs ", &*b_v7, ": n=", &*b_v72, " z*100=", &*b_v75, " hl="]);
                let v78: f64 = (t_v49).exp();
                let v79: f64 = v78 - 1.0f64;
                let v80: f64 = -(v79);
                let v81: bool = v79 >= v80;
                let v82: f64 = if v81 {
                    v79
                } else {
                    v80
                };
                let v83: f64 = v82 * 1000.0f64;
                let v84: f64 = v83 + 0.5f64;
                let tenths_v85: i32 = (v84 as i32);
                let v86: bool = v79 < 0.0f64;
                let a_v89: Rc<str> = if v86 {
                    let v87: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
                    v87
                } else {
                    let v88: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("+"); } LIT.with(|lit| lit.clone()) };
                    v88
                };
                let x_v90: i32 = tenths_v85.wrapping_div(10i32);
                let b_v91: Rc<str> = format_real_8(x_v90);
                let x_v94: i32 = tenths_v85.wrapping_rem(10i32);
                let b_v95: Rc<str> = format_real_8(x_v94);
                let a_v99: Rc<str> = string_concat(&[&*a_v77, &*a_v89, &*b_v91, ".", &*b_v95, "% ci99=["]);
                let v100: f64 = (t_v50).exp();
                let v101: f64 = v100 - 1.0f64;
                let v102: f64 = -(v101);
                let v103: bool = v101 >= v102;
                let v104: f64 = if v103 {
                    v101
                } else {
                    v102
                };
                let v105: f64 = v104 * 1000.0f64;
                let v106: f64 = v105 + 0.5f64;
                let tenths_v107: i32 = (v106 as i32);
                let v108: bool = v101 < 0.0f64;
                let a_v111: Rc<str> = if v108 {
                    let v109: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
                    v109
                } else {
                    let v110: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("+"); } LIT.with(|lit| lit.clone()) };
                    v110
                };
                let x_v112: i32 = tenths_v107.wrapping_div(10i32);
                let b_v113: Rc<str> = format_real_8(x_v112);
                let x_v116: i32 = tenths_v107.wrapping_rem(10i32);
                let b_v117: Rc<str> = format_real_8(x_v116);
                let a_v121: Rc<str> = string_concat(&[&*a_v99, &*a_v111, &*b_v113, ".", &*b_v117, "%, "]);
                let v122: f64 = (t_v55).exp();
                let v123: f64 = v122 - 1.0f64;
                let v124: f64 = -(v123);
                let v125: bool = v123 >= v124;
                let v126: f64 = if v125 {
                    v123
                } else {
                    v124
                };
                let v127: f64 = v126 * 1000.0f64;
                let v128: f64 = v127 + 0.5f64;
                let tenths_v129: i32 = (v128 as i32);
                let v130: bool = v123 < 0.0f64;
                let a_v133: Rc<str> = if v130 {
                    let v131: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
                    v131
                } else {
                    let v132: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("+"); } LIT.with(|lit| lit.clone()) };
                    v132
                };
                let x_v134: i32 = tenths_v129.wrapping_div(10i32);
                let b_v135: Rc<str> = format_real_8(x_v134);
                let x_v138: i32 = tenths_v129.wrapping_rem(10i32);
                let b_v139: Rc<str> = format_real_8(x_v138);
                let a_v143: Rc<str> = string_concat(&[&*a_v121, &*a_v133, &*b_v135, ".", &*b_v139, "%] -> "]);
                let b_v151: Rc<str> = match &v {
                    US15::US15_Lost => {
                        let v146: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("LOST"); } LIT.with(|lit| lit.clone()) };
                        v146
                    }
                    US15::US15_Tie => {
                        let v145: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIE"); } LIT.with(|lit| lit.clone()) };
                        v145
                    }
                    US15::US15_Void => {
                        let v147: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("VOID"); } LIT.with(|lit| lit.clone()) };
                        v147
                    }
                    US15::US15_Won => {
                        let v144: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("WON"); } LIT.with(|lit| lit.clone()) };
                        v144
                    }
                };
                let v152: Rc<str> = string_concat(&[&*a_v143, &*b_v151]);
                let s_v153: Rc<UH8> = Rc::new(UH8::UH8_Cons(v, v152, v6));
                (v5, v6) = (v8, s_v153);
                continue;
            }
            UH0::UH0_Nil => {
                return v6;
            }
        }
    }
}
fn method43(mut v0: Rc<str>, mut v1: Rc<str>, mut v2: &Rc<str>, mut v3: Rc<UH2>, mut v4: US16) -> US16 {
    loop {
        match Rc::unwrap_or_clone(v3) {
            UH2::UH2_Cons(v5, v6, v7, v8, v9, v10, v11) => {
                let v5: Rc<str> = v5;
                let mut v6: Rc<str> = v6;
                let v7: f64 = v7;
                let v8: f64 = v8;
                let v9: f64 = v9;
                let v10: f64 = v10;
                let v11: Rc<UH2> = v11;
                let v12: bool = &*v5 == &*v0;
                let mut v14: bool = if v12 {
                    let mut v13: bool = &*v6 == &*v1;
                    v13
                } else {
                    false
                };
                let mut s: US16 = if v14 {
                    US16::US16_Some(v5, v6, v7, v8, v9, v10)
                } else {
                    v4
                };
                (v3, v4) = (v11, s);
                continue;
            }
            UH2::UH2_Nil => {
                return v4;
            }
        }
    }
}
fn method44(mut v0: Rc<str>, mut v1: Rc<str>, mut v2: Rc<str>, mut v3: Rc<UH1>, mut v4: Rc<UH7>) -> Rc<UH7> {
    loop {
        match Rc::unwrap_or_clone(v3) {
            UH1::UH1_Cons(_, v6, v7, _, v9, v10, v11) => {
                let mut v6: Rc<str> = v6;
                let v7: Rc<str> = v7;
                let v9: Rc<str> = v9;
                let v10: f64 = v10;
                let v11: Rc<UH1> = v11;
                let v12: bool = &*v9 == &*v2;
                let mut v16: bool = if v12 {
                    let mut v13: bool = &*v6 == &*v0;
                    if v13 {
                        let mut v14: bool = &*v7 == &*v1;
                        v14
                    } else {
                        false
                    }
                } else {
                    false
                };
                let mut s: Rc<UH7> = if v16 {
                    Rc::new(UH7::UH7_Cons(v10, v4))
                } else {
                    v4
                };
                (v3, v4) = (v11, s);
                continue;
            }
            UH1::UH1_Nil => {
                return v4;
            }
        }
    }
}
fn method46(mut v0: Rc<str>, mut v1: Rc<UH0>) -> bool {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH0::UH0_Cons(v2, v3) => {
                let v2: Rc<str> = v2;
                let v3: Rc<UH0> = v3;
                let v4: bool = &*v2 == &*v0;
                if v4 {
                    return true;
                } else {
                    v1 = v3;
                    continue;
                }
            }
            UH0::UH0_Nil => {
                return false;
            }
        }
    }
}
fn method45(mut v0: Rc<str>, mut v1: Rc<str>, mut v2: Rc<str>, mut v3: Rc<UH1>, mut v4: Rc<UH0>) -> Rc<UH0> {
    loop {
        match Rc::unwrap_or_clone(v3) {
            UH1::UH1_Cons(v5, v6, v7, _, v9, _, v11) => {
                let v5: Rc<str> = v5;
                let mut v6: Rc<str> = v6;
                let v7: Rc<str> = v7;
                let v9: Rc<str> = v9;
                let v11: Rc<UH1> = v11;
                let v12: bool = &*v9 == &*v2;
                let mut v16: bool = if v12 {
                    let mut v13: bool = &*v6 == &*v0;
                    if v13 {
                        let mut v14: bool = &*v7 == &*v1;
                        v14
                    } else {
                        false
                    }
                } else {
                    false
                };
                let mut s: Rc<UH0> = if v16 {
                    let mut v17: bool = method46(v5.clone(), v4.clone());
                    if v17 {
                        v4
                    } else {
                        Rc::new(UH0::UH0_Cons(v5, v4))
                    }
                } else {
                    v4
                };
                (v3, v4) = (v11, s);
                continue;
            }
            UH1::UH1_Nil => {
                return v4;
            }
        }
    }
}
fn method47(mut v0: Rc<UH0>, mut v1: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(_, v3) => {
                let v3: Rc<UH0> = v3;
                let mut s: i32 = v1.wrapping_add(1i32);
                (v0, v1) = (v3, s);
                continue;
            }
            UH0::UH0_Nil => {
                return v1;
            }
        }
    }
}
fn method48(mut v0: Rc<UH8>, mut v1: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH8::UH8_Cons(_, _, v4) => {
                let v4: Rc<UH8> = v4;
                let mut s: i32 = v1.wrapping_add(1i32);
                (v0, v1) = (v4, s);
                continue;
            }
            UH8::UH8_Nil => {
                return v1;
            }
        }
    }
}
fn method49(mut v0: Rc<UH8>, mut v1: US15) -> US15 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH8::UH8_Cons(v2, _, v4) => {
                let v2: US15 = v2;
                let v4: Rc<UH8> = v4;
                let mut s: US15 = match &v1 {
                    US15::US15_Lost => {
                        US15::US15_Lost
                    }
                    _ => {
                        match &v2 {
                            US15::US15_Lost => {
                                US15::US15_Lost
                            }
                            _ => {
                                match &v1 {
                                    US15::US15_Void => {
                                        US15::US15_Void
                                    }
                                    _ => {
                                        match &v2 {
                                            US15::US15_Void => {
                                                US15::US15_Void
                                            }
                                            _ => {
                                                match v1 {
                                                    US15::US15_Tie => {
                                                        US15::US15_Tie
                                                    }
                                                    _ => {
                                                        match v2 {
                                                            US15::US15_Tie => {
                                                                US15::US15_Tie
                                                            }
                                                            _ => {
                                                                US15::US15_Won
                                                            }
                                                        }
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
                (v0, v1) = (v4, s);
                continue;
            }
            UH8::UH8_Nil => {
                return v1;
            }
        }
    }
}
fn method50(mut v0: Rc<UH8>, mut v1: Rc<UH8>) -> Rc<UH8> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH8::UH8_Cons(v2, v3, v4) => {
                let v2: US15 = v2;
                let v3: Rc<str> = v3;
                let v4: Rc<UH8> = v4;
                let mut s: Rc<UH8> = Rc::new(UH8::UH8_Cons(v2, v3, v1));
                (v0, v1) = (v4, s);
                continue;
            }
            UH8::UH8_Nil => {
                return v1;
            }
        }
    }
}
fn method51(mut v0: Rc<UH8>, mut v1: Rc<UH0>) -> Rc<UH0> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH8::UH8_Cons(_, v3, v4) => {
                let v3: Rc<str> = v3;
                let v4: Rc<UH8> = v4;
                let mut s: Rc<UH0> = Rc::new(UH0::UH0_Cons(v3, v1));
                (v0, v1) = (v4, s);
                continue;
            }
            UH8::UH8_Nil => {
                return v1;
            }
        }
    }
}
fn method52(mut v0: Rc<UH0>, mut v1: Rc<UH0>) -> Rc<UH0> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(v2, v3) => {
                let v2: Rc<str> = v2;
                let v3: Rc<UH0> = v3;
                let mut s: Rc<UH0> = Rc::new(UH0::UH0_Cons(v2, v1));
                (v0, v1) = (v3, s);
                continue;
            }
            UH0::UH0_Nil => {
                return v1;
            }
        }
    }
}
fn method27(mut v0: Rc<UH0>, mut v1: Rc<UH1>, mut v2: Rc<UH2>, mut v3: Rc<UH6>, mut v4: US15, mut v5: Rc<UH0>) -> (US15, Rc<UH0>) {
    loop {
        match Rc::unwrap_or_clone(v3) {
            UH6::UH6_Cons(b_v6, b_v7, a_v8, v9) => {
                let b_v6: Rc<str> = b_v6;
                let b_v7: Rc<str> = b_v7;
                let a_v8: Rc<str> = a_v8;
                let v9: Rc<UH6> = v9;
                let b_v10: Rc<str> = string_concat(&[&*a_v8, ".aa"]);
                let s_v11: Rc<UH7> = { thread_local!{ static CASE: Rc<UH7> = Rc::new(UH7::UH7_Nil); } CASE.with(|case| case.clone()) };
                let v12: Rc<UH7> = method28(b_v6.clone(), b_v7.clone(), a_v8.clone(), b_v10.clone(), v1.clone(), v1.clone(), s_v11);
                let s_v13: Rc<UH7> = { thread_local!{ static CASE: Rc<UH7> = Rc::new(UH7::UH7_Nil); } CASE.with(|case| case.clone()) };
                let mut v14: Rc<UH7> = method30(v12, s_v13);
                let s_v15: Rc<UH7> = { thread_local!{ static CASE: Rc<UH7> = Rc::new(UH7::UH7_Nil); } CASE.with(|case| case.clone()) };
                let mut v16: Rc<UH7> = method31(v14, s_v15);
                let s_v17: Rc<UH7> = { thread_local!{ static CASE: Rc<UH7> = Rc::new(UH7::UH7_Nil); } CASE.with(|case| case.clone()) };
                let mut d: Rc<UH7> = method32(v16, s_v17);
                let s_v19: i32 = 0i32;
                let v20: i32 = method33(d.clone(), s_v19);
                let v21: bool = v20 == 0i32;
                let v39: US5 = if v21 {
                    US5::US5_None
                } else {
                    let s_v23: Rc<UH7> = { thread_local!{ static CASE: Rc<UH7> = Rc::new(UH7::UH7_Nil); } CASE.with(|case| case.clone()) };
                    let xs_v24: Rc<UH7> = method34(d, s_v23);
                    let s_v25: i32 = 0i32;
                    let m_v26: i32 = method33(xs_v24.clone(), s_v25);
                    let v27: i32 = m_v26.wrapping_rem(2i32);
                    let v28: bool = v27 == 1i32;
                    let v37: f64 = if v28 {
                        let index_v29: i32 = m_v26.wrapping_div(2i32);
                        nth_36(index_v29, xs_v24)
                    } else {
                        let index_v31: i32 = m_v26.wrapping_div(2i32);
                        let index_v32: i32 = index_v31.wrapping_sub(1i32);
                        let v33: f64 = nth_36(index_v32, xs_v24.clone());
                        let v34: f64 = nth_36(index_v31, xs_v24);
                        let v35: f64 = v33 + v34;
                        let v36: f64 = v35 / 2.0f64;
                        v36
                    };
                    US5::US5_Some(v37)
                };
                let (mut v204, mut v205): (US15, Rc<UH0>) = match v39 {
                    US5::US5_None => {
                        let v40: Rc<str> = string_concat(&["  VOID: no A/A twin rows for ", &*b_v10]);
                        let v41: US15 = US15::US15_Void;
                        let v42: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                        let v43: Rc<UH0> = Rc::new(UH0::UH0_Cons(v40, v42));
                        (v41, v43)
                    }
                    US5::US5_Some(aa) => {
                        let mut aa: f64 = aa;
                        let v45: f64 = 2.0f64 * aa;
                        let v46: bool = 0.02955880224154443f64 >= v45;
                        let v47: f64 = if v46 {
                            0.02955880224154443f64
                        } else {
                            v45
                        };
                        let s_v48: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                        let v49: Rc<UH0> = method37(b_v6.clone(), b_v7.clone(), a_v8.clone(), v1.clone(), v0.clone(), s_v48);
                        let s_v50: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                        let v51: Rc<UH0> = method5(v49, s_v50);
                        let s_v52: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                        let v53: Rc<UH0> = method38(v51, s_v52);
                        let s_v54: Rc<UH8> = { thread_local!{ static CASE: Rc<UH8> = Rc::new(UH8::UH8_Nil); } CASE.with(|case| case.clone()) };
                        let mut refs: Rc<UH8> = method39(b_v6.clone(), b_v7.clone(), a_v8.clone(), v47, v1.clone(), v53, s_v54);
                        let s_v56: US16 = US16::US16_None;
                        let v57: US16 = method43(b_v6.clone(), b_v7.clone(), &a_v8, v2.clone(), s_v56);
                        let (mut v131, mut v132): (US15, Rc<str>) = match v57 {
                            US16::US16_None => {
                                let v58: US15 = US15::US15_Void;
                                let v59: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("  VOID: no roofline row (rule part 6) for this cell"); } LIT.with(|lit| lit.clone()) };
                                (v58, v59)
                            }
                            US16::US16_Some(_, _, r_v62, r_v63, r_v64, r_v65) => {
                                let r_v62: f64 = r_v62;
                                let r_v63: f64 = r_v63;
                                let r_v64: f64 = r_v64;
                                let r_v65: f64 = r_v65;
                                let v66: f64 = r_v65 * 1000.0f64;
                                let s_v67: Rc<UH7> = { thread_local!{ static CASE: Rc<UH7> = Rc::new(UH7::UH7_Nil); } CASE.with(|case| case.clone()) };
                                let v68: Rc<UH7> = method44(b_v6.clone(), b_v7.clone(), a_v8.clone(), v1.clone(), s_v67);
                                let s_v69: Rc<UH7> = { thread_local!{ static CASE: Rc<UH7> = Rc::new(UH7::UH7_Nil); } CASE.with(|case| case.clone()) };
                                let xs_v70: Rc<UH7> = method34(v68, s_v69);
                                let s_v71: i32 = 0i32;
                                let m_v72: i32 = method33(xs_v70.clone(), s_v71);
                                let v73: i32 = m_v72.wrapping_rem(2i32);
                                let v74: bool = v73 == 1i32;
                                let v83: f64 = if v74 {
                                    let index_v75: i32 = m_v72.wrapping_div(2i32);
                                    nth_36(index_v75, xs_v70)
                                } else {
                                    let index_v77: i32 = m_v72.wrapping_div(2i32);
                                    let index_v78: i32 = index_v77.wrapping_sub(1i32);
                                    let v79: f64 = nth_36(index_v78, xs_v70.clone());
                                    let v80: f64 = nth_36(index_v77, xs_v70);
                                    let v81: f64 = v79 + v80;
                                    let v82: f64 = v81 / 2.0f64;
                                    v82
                                };
                                let mut tok_s: f64 = v66 / v83;
                                let v85: f64 = r_v64 * r_v63;
                                let v86: f64 = v85 * 1000000000.0f64;
                                let mut target: f64 = v86 / r_v62;
                                let v88: bool = tok_s >= target;
                                let mut v: US15 = if v88 {
                                    US15::US15_Won
                                } else {
                                    US15::US15_Tie
                                };
                                let x_v92: i32 = (tok_s as i32);
                                let x_v93: i32 = (target as i32);
                                let v94: f64 = -(r_v64);
                                let v95: bool = r_v64 >= v94;
                                let v96: f64 = if v95 {
                                    r_v64
                                } else {
                                    v94
                                };
                                let v97: f64 = v96 * 1000.0f64;
                                let v98: f64 = v97 + 0.5f64;
                                let tenths_v99: i32 = (v98 as i32);
                                let v100: bool = r_v64 < 0.0f64;
                                let a_v103: Rc<str> = if v100 {
                                    let v101: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
                                    v101
                                } else {
                                    let v102: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("+"); } LIT.with(|lit| lit.clone()) };
                                    v102
                                };
                                let x_v104: i32 = tenths_v99.wrapping_div(10i32);
                                let b_v105: Rc<str> = format_real_8(x_v104);
                                let x_v108: i32 = tenths_v99.wrapping_rem(10i32);
                                let b_v109: Rc<str> = format_real_8(x_v108);
                                let a_v113: Rc<str> = string_concat(&[" needed (", &*a_v103, &*b_v105, ".", &*b_v109, "% of measured bandwidth) -> "]);
                                let b_v121: Rc<str> = match &v {
                                    US15::US15_Lost => {
                                        let v116: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("LOST"); } LIT.with(|lit| lit.clone()) };
                                        v116
                                    }
                                    US15::US15_Tie => {
                                        let v115: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIE"); } LIT.with(|lit| lit.clone()) };
                                        v115
                                    }
                                    US15::US15_Void => {
                                        let v117: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("VOID"); } LIT.with(|lit| lit.clone()) };
                                        v117
                                    }
                                    US15::US15_Won => {
                                        let v114: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("WON"); } LIT.with(|lit| lit.clone()) };
                                        v114
                                    }
                                };
                                let b_v123: Rc<str> = format_real_8(x_v92);
                                let b_v126: Rc<str> = format_real_8(x_v93);
                                let v128: Rc<str> = string_concat(&["  roofline: ", &*b_v123, " tok/s vs ", &*b_v126, &*a_v113, &*b_v121]);
                                (v, v128)
                            }
                        };
                        let s_v133: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                        let v134: Rc<UH0> = method45(b_v6.clone(), b_v7.clone(), a_v8.clone(), v1.clone(), s_v133);
                        let s_v135: i32 = 0i32;
                        let v136: i32 = method47(v134, s_v135);
                        let v137: bool = v136 < 3i32;
                        let v141: bool = if v137 {
                            true
                        } else {
                            let s_v138: i32 = 0i32;
                            let v139: i32 = method48(refs.clone(), s_v138);
                            let v140: bool = v139 == 0i32;
                            v140
                        };
                        let s_v143: US15 = if v141 {
                            US15::US15_Void
                        } else {
                            v131
                        };
                        let v144: US15 = method49(refs.clone(), s_v143);
                        let s_v145: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                        let v146: Rc<UH0> = method45(b_v6.clone(), b_v7.clone(), a_v8, v1.clone(), s_v145);
                        let s_v147: i32 = 0i32;
                        let x_v148: i32 = method47(v146, s_v147);
                        let b_v149: Rc<str> = format_real_8(x_v148);
                        let a_v151: Rc<str> = string_concat(&["  pods=", &*b_v149, " aa="]);
                        let v152: f64 = (aa).exp();
                        let v153: f64 = v152 - 1.0f64;
                        let v154: f64 = -(v153);
                        let v155: bool = v153 >= v154;
                        let v156: f64 = if v155 {
                            v153
                        } else {
                            v154
                        };
                        let v157: f64 = v156 * 1000.0f64;
                        let v158: f64 = v157 + 0.5f64;
                        let tenths_v159: i32 = (v158 as i32);
                        let v160: bool = v153 < 0.0f64;
                        let a_v163: Rc<str> = if v160 {
                            let v161: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
                            v161
                        } else {
                            let v162: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("+"); } LIT.with(|lit| lit.clone()) };
                            v162
                        };
                        let x_v164: i32 = tenths_v159.wrapping_div(10i32);
                        let b_v165: Rc<str> = format_real_8(x_v164);
                        let x_v168: i32 = tenths_v159.wrapping_rem(10i32);
                        let b_v169: Rc<str> = format_real_8(x_v168);
                        let a_v173: Rc<str> = string_concat(&[&*a_v151, &*a_v163, &*b_v165, ".", &*b_v169, "% margin="]);
                        let v174: f64 = if v46 {
                            0.02955880224154443f64
                        } else {
                            v45
                        };
                        let v175: f64 = (v174).exp();
                        let v176: f64 = v175 - 1.0f64;
                        let v177: f64 = -(v176);
                        let v178: bool = v176 >= v177;
                        let v179: f64 = if v178 {
                            v176
                        } else {
                            v177
                        };
                        let v180: f64 = v179 * 1000.0f64;
                        let v181: f64 = v180 + 0.5f64;
                        let tenths_v182: i32 = (v181 as i32);
                        let v183: bool = v176 < 0.0f64;
                        let a_v186: Rc<str> = if v183 {
                            let v184: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
                            v184
                        } else {
                            let v185: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("+"); } LIT.with(|lit| lit.clone()) };
                            v185
                        };
                        let x_v187: i32 = tenths_v182.wrapping_div(10i32);
                        let b_v188: Rc<str> = format_real_8(x_v187);
                        let x_v191: i32 = tenths_v182.wrapping_rem(10i32);
                        let b_v192: Rc<str> = format_real_8(x_v191);
                        let v195: Rc<str> = string_concat(&[&*a_v173, &*a_v186, &*b_v188, ".", &*b_v192, "%"]);
                        let s_v196: Rc<UH8> = { thread_local!{ static CASE: Rc<UH8> = Rc::new(UH8::UH8_Nil); } CASE.with(|case| case.clone()) };
                        let v197: Rc<UH8> = method50(refs, s_v196);
                        let s_v198: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                        let v199: Rc<UH0> = method51(v197, s_v198);
                        let v200: Rc<UH0> = Rc::new(UH0::UH0_Cons(v132, v199));
                        let v201: Rc<UH0> = Rc::new(UH0::UH0_Cons(v195, v200));
                        (v144, v201)
                    }
                };
                let s_v218: US15 = match &v4 {
                    US15::US15_Lost => {
                        US15::US15_Lost
                    }
                    _ => {
                        match &v204 {
                            US15::US15_Lost => {
                                US15::US15_Lost
                            }
                            _ => {
                                match &v4 {
                                    US15::US15_Void => {
                                        US15::US15_Void
                                    }
                                    _ => {
                                        match &v204 {
                                            US15::US15_Void => {
                                                US15::US15_Void
                                            }
                                            _ => {
                                                match v4 {
                                                    US15::US15_Tie => {
                                                        US15::US15_Tie
                                                    }
                                                    _ => {
                                                        match &v204 {
                                                            US15::US15_Tie => {
                                                                US15::US15_Tie
                                                            }
                                                            _ => {
                                                                US15::US15_Won
                                                            }
                                                        }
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
                let a_v222: Rc<str> = string_concat(&["CELL ", &*b_v6, " t=", &*b_v7, ": "]);
                let b_v230: Rc<str> = match v204 {
                    US15::US15_Lost => {
                        let v225: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("LOST"); } LIT.with(|lit| lit.clone()) };
                        v225
                    }
                    US15::US15_Tie => {
                        let v224: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIE"); } LIT.with(|lit| lit.clone()) };
                        v224
                    }
                    US15::US15_Void => {
                        let v226: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("VOID"); } LIT.with(|lit| lit.clone()) };
                        v226
                    }
                    US15::US15_Won => {
                        let v223: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("WON"); } LIT.with(|lit| lit.clone()) };
                        v223
                    }
                };
                let v231: Rc<str> = string_concat(&[&*a_v222, &*b_v230]);
                let s_v232: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                let v233: Rc<UH0> = method38(v5, s_v232);
                let s_v234: Rc<UH0> = Rc::new(UH0::UH0_Cons(v231, v205));
                let s_v235: Rc<UH0> = method52(v233, s_v234);
                (v3, v4, v5) = (v9, s_v218, s_v235);
                continue;
            }
            UH6::UH6_Nil => {
                return (v4, v5);
            }
        }
    }
}
fn method53(mut v0: Rc<UH0>) -> () {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(backend, v2) => {
                let mut backend: Rc<str> = backend;
                let v2: Rc<UH0> = v2;
                println!("{}", backend);
                v0 = v2;
                continue;
            }
            UH0::UH0_Nil => {
                return ();
            }
        }
        return ();
    }
}
fn spiral_main() -> i32 {
    let mut index: i32 = 0i32;
    let mut v1: Rc<UH0> = arguments_from_0(index);
    let mut v15: Rc<UH0> = match &*v1 {
        UH0::UH0_Cons(backend_v2, v3) => {
            let backend_v2: Rc<str> = backend_v2.clone();
            let v3: Rc<UH0> = v3.clone();
            let search_v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("/"); } LIT.with(|lit| lit.clone()) };
            let v5: bool = backend_v2.contains(&*search_v4);
            let v8: bool = if v5 {
                true
            } else {
                let search_v6: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\\"); } LIT.with(|lit| lit.clone()) };
                let v7: bool = backend_v2.contains(&*search_v6);
                v7
            };
            let v11: bool = if v8 {
                true
            } else {
                let search_v9: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(".exe"); } LIT.with(|lit| lit.clone()) };
                let v10: bool = backend_v2.contains(&*search_v9);
                v10
            };
            if v11 {
                v3
            } else {
                v1
            }
        }
        UH0::UH0_Nil => {
            { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) }
        }
    };
    match Rc::unwrap_or_clone(v15) {
        UH0::UH0_Cons(v16, v17) => {
            let mut v16: Rc<str> = v16;
            let mut v17: Rc<UH0> = v17;
            match Rc::unwrap_or_clone(v17) {
                UH0::UH0_Cons(s_v18, v19) => {
                    let s_v18: Rc<str> = s_v18;
                    let v19: Rc<UH0> = v19;
                    let v20: Rc<UH1> = { thread_local!{ static CASE: Rc<UH1> = Rc::new(UH1::UH1_Nil); } CASE.with(|case| case.clone()) };
                    let v21: Rc<UH2> = { thread_local!{ static CASE: Rc<UH2> = Rc::new(UH2::UH2_Nil); } CASE.with(|case| case.clone()) };
                    let s_v22: US1 = US1::US1_Ok(v20, v21);
                    let v23: US1 = method3(v19, s_v22);
                    let v32: US14 = match v23 {
                        US1::US1_Error(e_v29) => {
                            let e_v29: Rc<str> = e_v29;
                            US14::US14_Error(e_v29)
                        }
                        US1::US1_Ok(v24, v25) => {
                            let v24: Rc<UH1> = v24;
                            let mut v25: Rc<UH2> = v25;
                            let mut separator: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(","); } LIT.with(|lit| lit.clone()) };
                            let v27: Rc<UH0> = split_list_4(separator, s_v18);
                            US14::US14_Ok(v27, v24, v25)
                        }
                    };
                    match v32 {
                        US14::US14_Error(e_v57) => {
                            let e_v57: Rc<str> = e_v57;
                            let backend_v58: Rc<str> = string_concat(&["ACCEPTANCE REFUSED ", &*e_v57]);
                            println!("{}", backend_v58);
                            2i32
                        }
                        US14::US14_Ok(e_v33, e_v34, e_v35) => {
                            let e_v33: Rc<UH0> = e_v33;
                            let e_v34: Rc<UH1> = e_v34;
                            let e_v35: Rc<UH2> = e_v35;
                            let s_v36: Rc<UH6> = { thread_local!{ static CASE: Rc<UH6> = Rc::new(UH6::UH6_Nil); } CASE.with(|case| case.clone()) };
                            let v37: Rc<UH6> = method24(v16, e_v34.clone(), s_v36);
                            let s_v38: Rc<UH6> = { thread_local!{ static CASE: Rc<UH6> = Rc::new(UH6::UH6_Nil); } CASE.with(|case| case.clone()) };
                            let v39: Rc<UH6> = method26(v37, s_v38);
                            let s_v40: US15 = US15::US15_Won;
                            let s_v41: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                            let (mut v42, mut v43): (US15, Rc<UH0>) = method27(e_v33, e_v34, e_v35, v39, s_v40, s_v41);
                            method53(v43);
                            let v51: Rc<str> = match v42 {
                                US15::US15_Lost => {
                                    let v46: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("LOST"); } LIT.with(|lit| lit.clone()) };
                                    v46
                                }
                                US15::US15_Tie => {
                                    let v45: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIE"); } LIT.with(|lit| lit.clone()) };
                                    v45
                                }
                                US15::US15_Void => {
                                    let v47: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("VOID"); } LIT.with(|lit| lit.clone()) };
                                    v47
                                }
                                US15::US15_Won => {
                                    let v44: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("WON"); } LIT.with(|lit| lit.clone()) };
                                    v44
                                }
                            };
                            let v52: bool = &*v51 == "WON";
                            let mut b: Rc<str> = if v52 {
                                let v53: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("WON"); } LIT.with(|lit| lit.clone()) };
                                v53
                            } else {
                                let v54: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("NOT-WON"); } LIT.with(|lit| lit.clone()) };
                                v54
                            };
                            let backend_v56: Rc<str> = string_concat(&["ACCEPTANCE ", &*b]);
                            println!("{}", backend_v56);
                            0i32
                        }
                    }
                }
                _ => {
                    let v61: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("usage: acceptance <ours> <ref,ref,...> <cpu_bench_row v1 file per pod or roofline_row v1 file>..."); } LIT.with(|lit| lit.clone()) };
                    println!("{}", v61);
                    2i32
                }
            }
        }
        _ => {
            let v63: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("usage: acceptance <ours> <ref,ref,...> <cpu_bench_row v1 file per pod or roofline_row v1 file>..."); } LIT.with(|lit| lit.clone()) };
            println!("{}", v63);
            2i32
        }
    }
}
fn main() { #[cfg(target_arch = "wasm32")] { spiral_main(); return; }
    let main = std::thread::Builder::new().stack_size(1 << 30).spawn(spiral_main).unwrap();
    std::process::exit(match main.join() { Ok(code) => code, Err(_) => 1 });
}
