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
fn string_slice(value: &str, from: i64, to: i64) -> Rc<str> {
    let bytes = value.as_bytes();
    let length = bytes.len() as i64;
    if from < 0 || from > length || to < from - 1 || to >= length { std::process::abort(); }
    if to < from { return { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) }; }
    if (bytes[from as usize] & 0xC0) == 0x80 || (to + 1 < length && (bytes[(to + 1) as usize] & 0xC0) == 0x80) { std::process::exit(3); }
    let slice = &bytes[from as usize..(to + 1) as usize];
    match std::str::from_utf8(slice) { Ok(text) => Rc::<str>::from(text), Err(error) => Rc::<str>::from(std::str::from_utf8(&slice[..error.valid_up_to()]).unwrap_or("")) }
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
struct Mut0 { l0: i32, l1: Rc<UH0> }
#[derive(Clone)]
enum US1 {
    US1_Some(Rc<str>, Rc<str>, i32, f64, Rc<str>, Rc<str>, Rc<str>),
    US1_None,
}
#[derive(Clone)]
enum UH1 {
    UH1_Nil,
    UH1_Cons(Rc<str>, Rc<str>, i32, f64, Rc<str>, Rc<str>, Rc<str>, Rc<UH1>),
}
#[derive(Clone)]
enum US2 {
    US2_Ok(Rc<UH1>),
    US2_Error(Rc<str>),
}
struct Mut1 { l0: Rc<str> }
#[derive(Clone)]
enum US3 {
    US3_Some(Rc<str>, f64, i32),
    US3_None,
}
#[derive(Clone)]
enum UH2 {
    UH2_Nil,
    UH2_Cons(Rc<str>, f64, i32, Rc<UH2>),
}
#[derive(Clone)]
enum US4 {
    US4_Ok(Rc<UH2>),
    US4_Error(Rc<str>),
}
#[derive(Clone)]
enum US5 {
    US5_Some(Rc<str>, Rc<str>, Rc<str>, Rc<str>, i32, Rc<str>),
    US5_None,
}
#[derive(Clone)]
enum UH3 {
    UH3_Nil,
    UH3_Cons(Rc<str>, Rc<str>, Rc<str>, Rc<str>, i32, Rc<str>, Rc<UH3>),
}
#[derive(Clone)]
enum US6 {
    US6_Ok(Rc<UH3>),
    US6_Error(Rc<str>),
}
#[derive(Clone)]
enum US7 {
    US7_Some(Rc<str>, Rc<str>, i32, Rc<str>, Rc<str>, Rc<str>),
    US7_None,
}
#[derive(Clone)]
enum UH4 {
    UH4_Nil,
    UH4_Cons(Rc<str>, Rc<str>, i32, Rc<str>, Rc<str>, Rc<str>, Rc<UH4>),
}
#[derive(Clone)]
enum US8 {
    US8_Ok(Rc<UH4>),
    US8_Error(Rc<str>),
}
#[derive(Clone)]
enum US9 {
    US9_Markup(Rc<str>),
}
#[derive(Clone)]
enum UH5 {
    UH5_Nil,
    UH5_Cons(Rc<UH0>, Rc<UH5>),
}
#[derive(Clone)]
enum US11 {
    US11_Machines(Rc<UH1>),
    US11_Files(Rc<UH2>),
    US11_Tests(Rc<UH3>),
    US11_Wgsl(Rc<UH4>),
}
#[derive(Clone)]
enum US10 {
    US10_Ok(US11),
    US10_Error(Rc<str>),
}
#[derive(Clone)]
enum US12 {
    US12_Some(i32),
    US12_None,
}
#[derive(Clone)]
enum US13 {
    US13_Some(f64),
    US13_None,
}
fn command_line_argument_count_1() -> i32 {
    let mut backend: usize = std::env::args().count();
    let x_v1: i32 = ((backend) as i32);
    let mut v2: i32 = x_v1.wrapping_sub(1i32);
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
        let mut v2: i32 = command_line_argument_count_1();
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
                let mut v2: Rc<str> = v2;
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
    let mut v2: i32 = v1.borrow().l0;
    let v3: bool = v2 < v0;
    v3
}
fn split_list_4(mut backend_v0: Rc<str>, mut backend_v1: Rc<str>) -> Rc<UH0> {
    let mut v2: i32 = (backend_v0.clone().len() as i32);
    let v3: bool = v2 == 0i32;
    if v3 {
        let v4: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
        Rc::new(UH0::UH0_Cons(backend_v1, v4))
    } else {
        let v6: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(backend_v1.split(&*backend_v0).map(|x| Rc::<str>::from(x)).collect::<Vec<Rc<str>>>()));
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
fn method10(mut v0: Rc<UH1>, mut v1: Rc<UH1>) -> Rc<UH1> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH1::UH1_Cons(v2, v3, v4, v5, v6, v7, v8, v9) => {
                let mut v2: Rc<str> = v2;
                let v3: Rc<str> = v3;
                let v4: i32 = v4;
                let v5: f64 = v5;
                let v6: Rc<str> = v6;
                let v7: Rc<str> = v7;
                let v8: Rc<str> = v8;
                let v9: Rc<UH1> = v9;
                let mut s: Rc<UH1> = Rc::new(UH1::UH1_Cons(v2, v3, v4, v5, v6, v7, v8, v1));
                (v0, v1) = (v9, s);
                continue;
            }
            UH1::UH1_Nil => {
                return v1;
            }
        }
    }
}
fn rows_from_7(mut kind: Rc<str>, mut parse: Rc<dyn Fn(Rc<UH0>) -> US1>, mut x: i32, mut v3: Rc<UH0>, mut acc_v4: Rc<UH1>) -> US2 {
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
                    let mut v15: US1 = parse(v14);
                    match v15 {
                        US1::US1_None => {
                            let mut b: Rc<str> = format_real_8(x);
                            let v30: Rc<str> = string_concat(&[&*kind, " line ", &*b, " refused: ", &*s_v8]);
                            return US2::US2_Error(v30);
                        }
                        US1::US1_Some(r_v16, r_v17, r_v18, r_v19, r_v20, r_v21, r_v22) => {
                            let r_v16: Rc<str> = r_v16;
                            let r_v17: Rc<str> = r_v17;
                            let r_v18: i32 = r_v18;
                            let r_v19: f64 = r_v19;
                            let r_v20: Rc<str> = r_v20;
                            let r_v21: Rc<str> = r_v21;
                            let r_v22: Rc<str> = r_v22;
                            let n_v23: i32 = x.wrapping_add(1i32);
                            let acc_v24: Rc<UH1> = Rc::new(UH1::UH1_Cons(r_v16, r_v17, r_v18, r_v19, r_v20, r_v21, r_v22, acc_v4));
                            (x, v3, acc_v4) = (n_v23, lines, acc_v24);
                            continue;
                        }
                    }
                }
            }
            UH0::UH0_Nil => {
                let s_v5: Rc<UH1> = { thread_local!{ static CASE: Rc<UH1> = Rc::new(UH1::UH1_Nil); } CASE.with(|case| case.clone()) };
                let v6: Rc<UH1> = method10(acc_v4, s_v5);
                return US2::US2_Ok(v6);
            }
        }
    }
}
fn method12(mut v0: Rc<UH2>, mut v1: Rc<UH2>) -> Rc<UH2> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH2::UH2_Cons(v2, v3, v4, v5) => {
                let mut v2: Rc<str> = v2;
                let v3: f64 = v3;
                let v4: i32 = v4;
                let v5: Rc<UH2> = v5;
                let mut s: Rc<UH2> = Rc::new(UH2::UH2_Cons(v2, v3, v4, v1));
                (v0, v1) = (v5, s);
                continue;
            }
            UH2::UH2_Nil => {
                return v1;
            }
        }
    }
}
fn rows_from_11(mut kind: Rc<str>, mut parse: Rc<dyn Fn(Rc<UH0>) -> US3>, mut x: i32, mut v3: Rc<UH0>, mut acc_v4: Rc<UH2>) -> US4 {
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
                    let mut v15: US3 = parse(v14);
                    match v15 {
                        US3::US3_None => {
                            let mut b: Rc<str> = format_real_8(x);
                            let v26: Rc<str> = string_concat(&[&*kind, " line ", &*b, " refused: ", &*s_v8]);
                            return US4::US4_Error(v26);
                        }
                        US3::US3_Some(r_v16, r_v17, r_v18) => {
                            let r_v16: Rc<str> = r_v16;
                            let r_v17: f64 = r_v17;
                            let r_v18: i32 = r_v18;
                            let n_v19: i32 = x.wrapping_add(1i32);
                            let acc_v20: Rc<UH2> = Rc::new(UH2::UH2_Cons(r_v16, r_v17, r_v18, acc_v4));
                            (x, v3, acc_v4) = (n_v19, lines, acc_v20);
                            continue;
                        }
                    }
                }
            }
            UH0::UH0_Nil => {
                let s_v5: Rc<UH2> = { thread_local!{ static CASE: Rc<UH2> = Rc::new(UH2::UH2_Nil); } CASE.with(|case| case.clone()) };
                let v6: Rc<UH2> = method12(acc_v4, s_v5);
                return US4::US4_Ok(v6);
            }
        }
    }
}
fn method14(mut v0: Rc<UH3>, mut v1: Rc<UH3>) -> Rc<UH3> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH3::UH3_Cons(v2, v3, v4, v5, v6, v7, v8) => {
                let mut v2: Rc<str> = v2;
                let v3: Rc<str> = v3;
                let v4: Rc<str> = v4;
                let v5: Rc<str> = v5;
                let v6: i32 = v6;
                let v7: Rc<str> = v7;
                let v8: Rc<UH3> = v8;
                let mut s: Rc<UH3> = Rc::new(UH3::UH3_Cons(v2, v3, v4, v5, v6, v7, v1));
                (v0, v1) = (v8, s);
                continue;
            }
            UH3::UH3_Nil => {
                return v1;
            }
        }
    }
}
fn rows_from_13(mut kind: Rc<str>, mut parse: Rc<dyn Fn(Rc<UH0>) -> US5>, mut x: i32, mut v3: Rc<UH0>, mut acc_v4: Rc<UH3>) -> US6 {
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
                    let mut v15: US5 = parse(v14);
                    match v15 {
                        US5::US5_None => {
                            let mut b: Rc<str> = format_real_8(x);
                            let v29: Rc<str> = string_concat(&[&*kind, " line ", &*b, " refused: ", &*s_v8]);
                            return US6::US6_Error(v29);
                        }
                        US5::US5_Some(r_v16, r_v17, r_v18, r_v19, r_v20, r_v21) => {
                            let r_v16: Rc<str> = r_v16;
                            let r_v17: Rc<str> = r_v17;
                            let r_v18: Rc<str> = r_v18;
                            let r_v19: Rc<str> = r_v19;
                            let r_v20: i32 = r_v20;
                            let r_v21: Rc<str> = r_v21;
                            let n_v22: i32 = x.wrapping_add(1i32);
                            let acc_v23: Rc<UH3> = Rc::new(UH3::UH3_Cons(r_v16, r_v17, r_v18, r_v19, r_v20, r_v21, acc_v4));
                            (x, v3, acc_v4) = (n_v22, lines, acc_v23);
                            continue;
                        }
                    }
                }
            }
            UH0::UH0_Nil => {
                let s_v5: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
                let v6: Rc<UH3> = method14(acc_v4, s_v5);
                return US6::US6_Ok(v6);
            }
        }
    }
}
fn method16(mut v0: Rc<UH4>, mut v1: Rc<UH4>) -> Rc<UH4> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH4::UH4_Cons(v2, v3, v4, v5, v6, v7, v8) => {
                let mut v2: Rc<str> = v2;
                let v3: Rc<str> = v3;
                let v4: i32 = v4;
                let v5: Rc<str> = v5;
                let v6: Rc<str> = v6;
                let v7: Rc<str> = v7;
                let v8: Rc<UH4> = v8;
                let mut s: Rc<UH4> = Rc::new(UH4::UH4_Cons(v2, v3, v4, v5, v6, v7, v1));
                (v0, v1) = (v8, s);
                continue;
            }
            UH4::UH4_Nil => {
                return v1;
            }
        }
    }
}
fn rows_from_15(mut kind: Rc<str>, mut parse: Rc<dyn Fn(Rc<UH0>) -> US7>, mut x: i32, mut v3: Rc<UH0>, mut acc_v4: Rc<UH4>) -> US8 {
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
                            let r_v17: Rc<str> = r_v17;
                            let r_v18: i32 = r_v18;
                            let r_v19: Rc<str> = r_v19;
                            let r_v20: Rc<str> = r_v20;
                            let r_v21: Rc<str> = r_v21;
                            let n_v22: i32 = x.wrapping_add(1i32);
                            let acc_v23: Rc<UH4> = Rc::new(UH4::UH4_Cons(r_v16, r_v17, r_v18, r_v19, r_v20, r_v21, acc_v4));
                            (x, v3, acc_v4) = (n_v22, lines, acc_v23);
                            continue;
                        }
                    }
                }
            }
            UH0::UH0_Nil => {
                let s_v5: Rc<UH4> = { thread_local!{ static CASE: Rc<UH4> = Rc::new(UH4::UH4_Nil); } CASE.with(|case| case.clone()) };
                let v6: Rc<UH4> = method16(acc_v4, s_v5);
                return US8::US8_Ok(v6);
            }
        }
    }
}
fn method17(mut v0: Option<usize>) -> Option<usize> {
    v0
}
fn entity_21(mut v0: u8) -> Rc<str> {
    let mut v1: bool = v0 == b'&';
    if v1 {
        let mut v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("&amp;"); } LIT.with(|lit| lit.clone()) };
        v2
    } else {
        let v3: bool = v0 == b'<';
        if v3 {
            let v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("&lt;"); } LIT.with(|lit| lit.clone()) };
            v4
        } else {
            let v5: bool = v0 == b'>';
            if v5 {
                let v6: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("&gt;"); } LIT.with(|lit| lit.clone()) };
                v6
            } else {
                let v7: bool = v0 == b'"';
                if v7 {
                    let v8: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("&quot;"); } LIT.with(|lit| lit.clone()) };
                    v8
                } else {
                    let v9: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                    v9
                }
            }
        }
    }
}
fn escape_step_20(mut v0: Rc<str>, mut v1: i32, mut v2: i32, mut a_v3: Rc<str>) -> (i32, Rc<str>) {
    let mut c: u8 = v0.clone().as_bytes()[v1 as usize];
    let mut e: Rc<str> = entity_21(c);
    let v6: bool = &*e == "";
    if v6 {
        (v2, a_v3)
    } else {
        let v7: i32 = v1.wrapping_add(1i32);
        let v8: bool = v1 <= v2;
        let mut b: Rc<str> = if v8 {
            let v9: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
            v9
        } else {
            let v10: i32 = v1.wrapping_sub(1i32);
            let v11: Rc<str> = string_slice(&v0, v2 as i64, v10 as i64);
            v11
        };
        let mut v14: Rc<str> = string_concat(&[&*a_v3, &*b, &*e]);
        (v7, v14)
    }
}
fn escape_from_19(mut s: Rc<str>, mut i_v1: i32, mut start_v2: i32, mut a: Rc<str>) -> Rc<str> {
    loop {
        let v4: i32 = (s.clone().len() as i32);
        let v5: bool = i_v1 >= v4;
        if v5 {
            let v6: bool = i_v1 <= start_v2;
            let mut b: Rc<str> = if v6 {
                let v7: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                v7
            } else {
                let v8: i32 = i_v1.wrapping_sub(1i32);
                let v9: Rc<str> = string_slice(&s, start_v2 as i64, v8 as i64);
                v9
            };
            let v11: Rc<str> = string_concat(&[&*a, &*b]);
            return v11;
        } else {
            let (mut start_v12, mut acc): (i32, Rc<str>) = escape_step_20(s.clone(), i_v1, start_v2, a);
            let i_v14: i32 = i_v1.wrapping_add(1i32);
            (i_v1, start_v2, a) = (i_v14, start_v12, acc);
            continue;
        }
    }
}
fn escape_18(mut s: Rc<str>) -> US9 {
    let mut i: i32 = 0i32;
    let mut start: i32 = 0i32;
    let mut acc: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
    let v4: Rc<str> = escape_from_19(s, i, start, acc);
    US9::US9_Markup(v4)
}
fn markup_text_22(mut v0: US9) -> Rc<str> {
    match v0 {
        US9::US9_Markup(x) => {
            let mut x: Rc<str> = x;
            x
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
fn method23(mut v0: Rc<UH0>, mut a_v1: Rc<str>) -> Rc<str> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(backend_v2, v3) => {
                let backend_v2: Rc<str> = backend_v2;
                let v3: Rc<UH0> = v3;
                let mut old: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\\"); } LIT.with(|lit| lit.clone()) };
                let mut new: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("/"); } LIT.with(|lit| lit.clone()) };
                let mut forward: Rc<str> = Rc::<str>::from(backend_v2.replace(&*old, &*new));
                let v7: bool = forward.starts_with(&*new);
                let v10: bool = if v7 {
                    true
                } else {
                    let mut search: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(":/"); } LIT.with(|lit| lit.clone()) };
                    let v9: bool = forward.contains(&*search);
                    v9
                };
                let s_v24: Rc<str> = if v10 {
                    let backend_v11: Option<usize> = forward.rfind(&*new);
                    let x_v12: Option<usize> = method17(backend_v11);
                    let mut v13: Rc<dyn Fn((usize)) -> i32> = closure0();
                    let mut v14: Option<i32> = x_v12.map(|x| v13(x));
                    let mut v16: i32 = v14.unwrap_or(-1i32);
                    let mut cut: i32 = v16.wrapping_add(1i32);
                    let mut v18: i32 = (forward.clone().len() as i32);
                    let backend_v19: i32 = v18.wrapping_sub(cut);
                    let x_v20: usize = ((cut) as usize);
                    let backend_v21: i32 = cut.wrapping_add(backend_v19);
                    let x_v22: usize = ((backend_v21) as usize);
                    let v23: Rc<str> = Rc::<str>::from(&(forward)[x_v20..x_v22]);
                    v23
                } else {
                    backend_v2
                };
                let m_v25: US9 = escape_18(s_v24);
                let b_v26: Rc<str> = markup_text_22(m_v25);
                let s_v31: Rc<str> = string_concat(&[&*a_v1, "<th>", &*b_v26, "</th>"]);
                (v0, a_v1) = (v3, s_v31);
                continue;
            }
            UH0::UH0_Nil => {
                return a_v1;
            }
        }
    }
}
fn method24(mut v0: Rc<UH2>, mut v1: Rc<UH2>) -> Rc<UH2> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH2::UH2_Cons(v2, v3, v4, v5) => {
                let mut v2: Rc<str> = v2;
                let v3: f64 = v3;
                let v4: i32 = v4;
                let v5: Rc<UH2> = v5;
                let mut s: Rc<UH2> = Rc::new(UH2::UH2_Cons(v2, v3, v4, v1));
                (v0, v1) = (v5, s);
                continue;
            }
            UH2::UH2_Nil => {
                return v1;
            }
        }
    }
}
fn position_of_27(mut c: u8, mut s: Rc<str>, mut v2: i32) -> i32 {
    loop {
        let v3: i32 = (s.clone().len() as i32);
        let v4: bool = v2 >= v3;
        if v4 {
            return -1i32;
        } else {
            let v5: u8 = s.clone().as_bytes()[v2 as usize];
            let v6: bool = v5 == c;
            if v6 {
                return v2;
            } else {
                let mut i: i32 = v2.wrapping_add(1i32);
                v2 = i;
                continue;
            }
        }
    }
}
fn digits_value_28(mut s_v0: Rc<str>, mut v1: i32, mut v2: i32) -> i32 {
    loop {
        let v3: i32 = (s_v0.clone().len() as i32);
        let v4: bool = v1 >= v3;
        if v4 {
            return v2;
        } else {
            let i_v5: i32 = v1.wrapping_add(1i32);
            let v6: i32 = v2.wrapping_mul(10i32);
            let mut c: u8 = s_v0.clone().as_bytes()[v1 as usize];
            let s_v8: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("0123456789"); } LIT.with(|lit| lit.clone()) };
            let i_v9: i32 = 0i32;
            let v10: i32 = position_of_27(c, s_v8, i_v9);
            let mut acc: i32 = v6.wrapping_add(v10);
            (v1, v2) = (i_v5, acc);
            continue;
        }
    }
}
fn zeros_from_29(mut s: Rc<str>, mut v1: i32) -> i32 {
    loop {
        let mut v2: i32 = (s.clone().len() as i32);
        let v3: bool = v1 < v2;
        let v6: bool = if v3 {
            let v4: u8 = s.clone().as_bytes()[v1 as usize];
            let v5: bool = v4 == b'0';
            v5
        } else {
            false
        };
        if v6 {
            let mut i: i32 = v1.wrapping_add(1i32);
            v1 = i;
            continue;
        } else {
            return v1;
        }
    }
}
fn zeros_before_30(mut s: Rc<str>, mut v1: i32) -> i32 {
    loop {
        let mut v2: bool = v1 > 0i32;
        let v6: bool = if v2 {
            let v3: i32 = v1.wrapping_sub(1i32);
            let v4: u8 = s.clone().as_bytes()[v3 as usize];
            let v5: bool = v4 == b'0';
            v5
        } else {
            false
        };
        if v6 {
            let mut i: i32 = v1.wrapping_sub(1i32);
            v1 = i;
            continue;
        } else {
            return v1;
        }
    }
}
fn repeated_zeros_31(mut v0: i32, mut v1: Rc<str>) -> Rc<str> {
    loop {
        let mut v2: bool = v0 <= 0i32;
        if v2 {
            return v1;
        } else {
            let mut count: i32 = v0.wrapping_sub(1i32);
            let mut acc: Rc<str> = string_concat(&[&*v1, "0"]);
            (v0, v1) = (count, acc);
            continue;
        }
    }
}
fn digits_text_32(mut v0: i32, mut v1: Rc<str>) -> Rc<str> {
    loop {
        let mut v2: i32 = v0.wrapping_rem(10i32);
        let v3: i32 = v2.wrapping_add(1i32);
        let v4: i32 = v3.wrapping_sub(1i32);
        let mut digit: Rc<str> = string_slice(&{ thread_local!{ static LIT: Rc<str> = Rc::<str>::from("0123456789"); } LIT.with(|lit| lit.clone()) }, v2 as i64, v4 as i64);
        let v6: bool = v0 < 10i32;
        if v6 {
            let v7: Rc<str> = string_concat(&[&*digit, &*v1]);
            return v7;
        } else {
            let mut n: i32 = v0.wrapping_div(10i32);
            let mut acc: Rc<str> = string_concat(&[&*digit, &*v1]);
            (v0, v1) = (n, acc);
            continue;
        }
    }
}
fn format_real_26(mut x: f64) -> Rc<str> {
    let acc_v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
    let mut result: Rc<RefCell<Mut1>> = Rc::new(RefCell::new(Mut1 { l0: acc_v1.clone() }));
    () /* backend_switch: no Rust arm (lib/spiral) */;
    let v3: bool = x.is_nan();
    let s_v13: Rc<str> = if v3 {
        let v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("NaN"); } LIT.with(|lit| lit.clone()) };
        v4
    } else {
        () /* backend_switch: no Rust arm (lib/spiral) */;
        let v5: bool = x.is_infinite();
        if v5 {
            let v6: f64 = -(x);
            let v7: bool = x > v6;
            if v7 {
                let v8: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Infinity"); } LIT.with(|lit| lit.clone()) };
                v8
            } else {
                let v9: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-Infinity"); } LIT.with(|lit| lit.clone()) };
                v9
            }
        } else {
            let v11: Rc<str> = Rc::<str>::from(format!("{:?}", x));
            v11
        }
    };
    let mut v14: bool = &*s_v13 == "NaN";
    let mut v16: bool = if v14 {
        true
    } else {
        let mut v15: bool = &*s_v13 == "Infinity";
        v15
    };
    let mut v18: bool = if v16 {
        true
    } else {
        let mut v17: bool = &*s_v13 == "-Infinity";
        v17
    };
    let s_v165: Rc<str> = if v18 {
        s_v13
    } else {
        let v19: i32 = (s_v13.clone().len() as i32);
        let v20: bool = v19 > 0i32;
        let mut negative: bool = if v20 {
            let v21: u8 = s_v13.clone().as_bytes()[0i32 as usize];
            let v22: bool = v21 == b'-';
            v22
        } else {
            false
        };
        let mut unsigned: Rc<str> = if negative {
            let v24: i32 = v19.wrapping_sub(1i32);
            let v25: bool = v24 <= 0i32;
            if v25 {
                acc_v1.clone()
            } else {
                let v26: i32 = 1i32.wrapping_add(v24);
                let v27: i32 = v26.wrapping_sub(1i32);
                let v28: Rc<str> = string_slice(&s_v13, 1i32 as i64, v27 as i64);
                v28
            }
        } else {
            s_v13
        };
        let v32: Rc<str> = if negative {
            let v31: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
            v31
        } else {
            acc_v1.clone()
        };
        let c_v33: u8 = b'e';
        let i_v34: i32 = 0i32;
        let mut lower: i32 = position_of_27(c_v33, unsigned.clone(), i_v34);
        let v36: bool = lower >= 0i32;
        let mut marker: i32 = if v36 {
            lower
        } else {
            let c_v37: u8 = b'E';
            let i_v38: i32 = 0i32;
            position_of_27(c_v37, unsigned.clone(), i_v38)
        };
        let v41: bool = marker < 0i32;
        let s_v46: Rc<str> = if v41 {
            unsigned.clone()
        } else {
            let v42: bool = marker <= 0i32;
            if v42 {
                acc_v1.clone()
            } else {
                let v43: i32 = marker.wrapping_sub(1i32);
                let v44: Rc<str> = string_slice(&unsigned.clone(), 0i32 as i64, v43 as i64);
                v44
            }
        };
        let c_v47: u8 = b'.';
        let i_v48: i32 = 0i32;
        let mut point_at: i32 = position_of_27(c_v47, s_v46.clone(), i_v48);
        let v50: bool = point_at < 0i32;
        let mut whole: Rc<str> = if v50 {
            s_v46.clone()
        } else {
            let v51: bool = point_at <= 0i32;
            if v51 {
                acc_v1.clone()
            } else {
                let v52: i32 = point_at.wrapping_sub(1i32);
                let v53: Rc<str> = string_slice(&s_v46.clone(), 0i32 as i64, v52 as i64);
                v53
            }
        };
        let v65: Rc<str> = if v50 {
            acc_v1.clone()
        } else {
            let v56: i32 = point_at.wrapping_add(1i32);
            let v57: i32 = (s_v46.clone().len() as i32);
            let v58: i32 = v57.wrapping_sub(point_at);
            let v59: i32 = v58.wrapping_sub(1i32);
            let v60: bool = v59 <= 0i32;
            if v60 {
                acc_v1.clone()
            } else {
                let v61: i32 = v56.wrapping_add(v59);
                let v62: i32 = v61.wrapping_sub(1i32);
                let v63: Rc<str> = string_slice(&s_v46, v56 as i64, v62 as i64);
                v63
            }
        };
        let s_v66: Rc<str> = string_concat(&[&*whole, &*v65]);
        let v67: i32 = (whole.len() as i32);
        let v95: i32 = if v41 {
            0i32
        } else {
            let v68: i32 = marker.wrapping_add(1i32);
            let v69: i32 = (unsigned.clone().len() as i32);
            let v70: i32 = v69.wrapping_sub(marker);
            let v71: i32 = v70.wrapping_sub(1i32);
            let v72: bool = v71 <= 0i32;
            let s_v76: Rc<str> = if v72 {
                acc_v1.clone()
            } else {
                let v73: i32 = v68.wrapping_add(v71);
                let v74: i32 = v73.wrapping_sub(1i32);
                let v75: Rc<str> = string_slice(&unsigned, v68 as i64, v74 as i64);
                v75
            };
            let mut v77: i32 = (s_v76.clone().len() as i32);
            let v78: bool = v77 == 0i32;
            if v78 {
                0i32
            } else {
                let v79: u8 = s_v76.clone().as_bytes()[0i32 as usize];
                let v80: bool = v79 == b'-';
                if v80 {
                    let i_v81: i32 = 1i32;
                    let acc_v82: i32 = 0i32;
                    let v83: i32 = digits_value_28(s_v76, i_v81, acc_v82);
                    let v84: i32 = v83.wrapping_neg();
                    v84
                } else {
                    let v85: bool = v79 == b'+';
                    if v85 {
                        let i_v86: i32 = 1i32;
                        let acc_v87: i32 = 0i32;
                        digits_value_28(s_v76, i_v86, acc_v87)
                    } else {
                        let i_v89: i32 = 0i32;
                        let acc_v90: i32 = 0i32;
                        digits_value_28(s_v76, i_v89, acc_v90)
                    }
                }
            }
        };
        let v96: i32 = v67.wrapping_add(v95);
        let i_v97: i32 = 0i32;
        let v98: i32 = zeros_from_29(s_v66.clone(), i_v97);
        let i_v99: i32 = (s_v66.clone().len() as i32);
        let v100: i32 = zeros_before_30(s_v66.clone(), i_v99);
        let v101: bool = v98 >= v100;
        if v101 {
            let v102: Rc<str> = string_concat(&[&*v32, "0.0"]);
            v102
        } else {
            let v103: i32 = v100.wrapping_sub(v98);
            let v104: bool = v103 <= 0i32;
            let v108: Rc<str> = if v104 {
                acc_v1.clone()
            } else {
                let v105: i32 = v98.wrapping_add(v103);
                let v106: i32 = v105.wrapping_sub(1i32);
                let v107: Rc<str> = string_slice(&s_v66, v98 as i64, v106 as i64);
                v107
            };
            let v109: i32 = v96.wrapping_sub(v98);
            let mut exponent: i32 = v109.wrapping_sub(1i32);
            let v111: bool = -4i32 <= exponent;
            let v113: bool = if v111 {
                let v112: bool = exponent < 16i32;
                v112
            } else {
                false
            };
            if v113 {
                let count_v114: i32 = (v108.clone().len() as i32);
                let v115: bool = v109 <= 0i32;
                let v135: Rc<str> = if v115 {
                    let count_v116: i32 = v109.wrapping_neg();
                    let v117: Rc<str> = repeated_zeros_31(count_v116, acc_v1);
                    let v119: Rc<str> = string_concat(&["0.", &*v117, &*v108]);
                    v119
                } else {
                    let v120: bool = count_v114 <= v109;
                    if v120 {
                        let count_v121: i32 = v109.wrapping_sub(count_v114);
                        let v122: Rc<str> = repeated_zeros_31(count_v121, acc_v1);
                        let v124: Rc<str> = string_concat(&[&*v108, &*v122, ".0"]);
                        v124
                    } else {
                        let v125: Rc<str> = string_slice(&v108.clone(), 0i32 as i64, exponent as i64);
                        let v126: i32 = count_v114.wrapping_sub(v109);
                        let v127: bool = v126 <= 0i32;
                        let v131: Rc<str> = if v127 {
                            acc_v1
                        } else {
                            let v128: i32 = v109.wrapping_add(v126);
                            let v129: i32 = v128.wrapping_sub(1i32);
                            let v130: Rc<str> = string_slice(&v108, v109 as i64, v129 as i64);
                            v130
                        };
                        let v133: Rc<str> = string_concat(&[&*v125, ".", &*v131]);
                        v133
                    }
                };
                let v136: Rc<str> = string_concat(&[&*v32, &*v135]);
                v136
            } else {
                let count_v137: i32 = (v108.clone().len() as i32);
                let v138: bool = count_v137 > 1i32;
                let mut tail: Rc<str> = if v138 {
                    let v139: i32 = count_v137.wrapping_sub(1i32);
                    let v140: bool = v139 <= 0i32;
                    let v144: Rc<str> = if v140 {
                        acc_v1.clone()
                    } else {
                        let v141: i32 = 1i32.wrapping_add(v139);
                        let v142: i32 = v141.wrapping_sub(1i32);
                        let v143: Rc<str> = string_slice(&v108.clone(), 1i32 as i64, v142 as i64);
                        v143
                    };
                    let v145: Rc<str> = string_concat(&[".", &*v144]);
                    v145
                } else {
                    acc_v1.clone()
                };
                let v147: Rc<str> = string_slice(&v108, 0i32 as i64, 0i32 as i64);
                let v148: bool = exponent < 0i32;
                let sign_v151: Rc<str> = if v148 {
                    let v149: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("e-"); } LIT.with(|lit| lit.clone()) };
                    v149
                } else {
                    let v150: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("e+"); } LIT.with(|lit| lit.clone()) };
                    v150
                };
                let mut n: i32 = if v148 {
                    let v152: i32 = exponent.wrapping_neg();
                    v152
                } else {
                    exponent
                };
                let v154: bool = n < 10i32;
                let v158: Rc<str> = if v154 {
                    let v155: Rc<str> = digits_text_32(n, acc_v1);
                    let v156: Rc<str> = string_concat(&["0", &*v155]);
                    v156
                } else {
                    digits_text_32(n, acc_v1)
                };
                let v162: Rc<str> = string_concat(&[&*v32, &*v147, &*tail, &*sign_v151, &*v158]);
                v162
            }
        }
    };
    method9(&result, s_v165);
    let v166: Rc<str> = result.borrow().l0.clone();
    v166
}
fn method25(mut v0: Rc<UH2>, mut v1: Rc<UH5>) -> Rc<UH5> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH2::UH2_Cons(v2, x_v3, x_v4, v5) => {
                let mut v2: Rc<str> = v2;
                let x_v3: f64 = x_v3;
                let x_v4: i32 = x_v4;
                let v5: Rc<UH2> = v5;
                let b_v6: Rc<str> = format_real_26(x_v3);
                let v7: Rc<str> = string_concat(&["", &*b_v6]);
                let b_v8: Rc<str> = format_real_8(x_v4);
                let v9: Rc<str> = string_concat(&["", &*b_v8]);
                let v10: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                let v11: Rc<UH0> = Rc::new(UH0::UH0_Cons(v9, v10));
                let v12: Rc<UH0> = Rc::new(UH0::UH0_Cons(v7, v11));
                let mut v13: Rc<UH0> = Rc::new(UH0::UH0_Cons(v2, v12));
                let mut s: Rc<UH5> = Rc::new(UH5::UH5_Cons(v13, v1));
                (v0, v1) = (v5, s);
                continue;
            }
            UH2::UH2_Nil => {
                return v1;
            }
        }
    }
}
fn method33(mut v0: Rc<UH1>, mut v1: Rc<UH1>) -> Rc<UH1> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH1::UH1_Cons(v2, v3, v4, v5, v6, v7, v8, v9) => {
                let mut v2: Rc<str> = v2;
                let v3: Rc<str> = v3;
                let v4: i32 = v4;
                let v5: f64 = v5;
                let v6: Rc<str> = v6;
                let v7: Rc<str> = v7;
                let v8: Rc<str> = v8;
                let v9: Rc<UH1> = v9;
                let mut s: Rc<UH1> = Rc::new(UH1::UH1_Cons(v2, v3, v4, v5, v6, v7, v8, v1));
                (v0, v1) = (v9, s);
                continue;
            }
            UH1::UH1_Nil => {
                return v1;
            }
        }
    }
}
fn method34(mut v0: Rc<UH1>, mut v1: Rc<UH5>) -> Rc<UH5> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH1::UH1_Cons(v2, v3, x_v4, x_v5, v6, v7, v8, v9) => {
                let mut v2: Rc<str> = v2;
                let v3: Rc<str> = v3;
                let x_v4: i32 = x_v4;
                let x_v5: f64 = x_v5;
                let v6: Rc<str> = v6;
                let v7: Rc<str> = v7;
                let v8: Rc<str> = v8;
                let v9: Rc<UH1> = v9;
                let b_v10: Rc<str> = format_real_8(x_v4);
                let v11: Rc<str> = string_concat(&["", &*b_v10]);
                let b_v12: Rc<str> = format_real_26(x_v5);
                let mut v13: Rc<str> = string_concat(&["", &*b_v12]);
                let mut v14: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                let mut v15: Rc<UH0> = Rc::new(UH0::UH0_Cons(v8, v14));
                let mut v16: Rc<UH0> = Rc::new(UH0::UH0_Cons(v7, v15));
                let mut v17: Rc<UH0> = Rc::new(UH0::UH0_Cons(v6, v16));
                let mut v18: Rc<UH0> = Rc::new(UH0::UH0_Cons(v13, v17));
                let v19: Rc<UH0> = Rc::new(UH0::UH0_Cons(v11, v18));
                let v20: Rc<UH0> = Rc::new(UH0::UH0_Cons(v3, v19));
                let v21: Rc<UH0> = Rc::new(UH0::UH0_Cons(v2, v20));
                let mut s: Rc<UH5> = Rc::new(UH5::UH5_Cons(v21, v1));
                (v0, v1) = (v9, s);
                continue;
            }
            UH1::UH1_Nil => {
                return v1;
            }
        }
    }
}
fn method35(mut v0: Rc<UH3>, mut v1: Rc<UH3>) -> Rc<UH3> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH3::UH3_Cons(v2, v3, v4, v5, v6, v7, v8) => {
                let mut v2: Rc<str> = v2;
                let v3: Rc<str> = v3;
                let v4: Rc<str> = v4;
                let v5: Rc<str> = v5;
                let v6: i32 = v6;
                let v7: Rc<str> = v7;
                let v8: Rc<UH3> = v8;
                let mut s: Rc<UH3> = Rc::new(UH3::UH3_Cons(v2, v3, v4, v5, v6, v7, v1));
                (v0, v1) = (v8, s);
                continue;
            }
            UH3::UH3_Nil => {
                return v1;
            }
        }
    }
}
fn method36(mut v0: Rc<UH3>, mut v1: Rc<UH5>) -> Rc<UH5> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH3::UH3_Cons(v2, v3, v4, v5, x, v7, v8) => {
                let mut v2: Rc<str> = v2;
                let v3: Rc<str> = v3;
                let v4: Rc<str> = v4;
                let v5: Rc<str> = v5;
                let mut x: i32 = x;
                let v7: Rc<str> = v7;
                let v8: Rc<UH3> = v8;
                let mut b: Rc<str> = format_real_8(x);
                let v10: Rc<str> = string_concat(&["", &*b]);
                let v11: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                let v12: Rc<UH0> = Rc::new(UH0::UH0_Cons(v7, v11));
                let mut v13: Rc<UH0> = Rc::new(UH0::UH0_Cons(v10, v12));
                let mut v14: Rc<UH0> = Rc::new(UH0::UH0_Cons(v5, v13));
                let mut v15: Rc<UH0> = Rc::new(UH0::UH0_Cons(v4, v14));
                let mut v16: Rc<UH0> = Rc::new(UH0::UH0_Cons(v3, v15));
                let mut v17: Rc<UH0> = Rc::new(UH0::UH0_Cons(v2, v16));
                let mut s: Rc<UH5> = Rc::new(UH5::UH5_Cons(v17, v1));
                (v0, v1) = (v8, s);
                continue;
            }
            UH3::UH3_Nil => {
                return v1;
            }
        }
    }
}
fn method37(mut v0: Rc<UH4>, mut v1: Rc<UH4>) -> Rc<UH4> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH4::UH4_Cons(v2, v3, v4, v5, v6, v7, v8) => {
                let mut v2: Rc<str> = v2;
                let v3: Rc<str> = v3;
                let v4: i32 = v4;
                let v5: Rc<str> = v5;
                let v6: Rc<str> = v6;
                let v7: Rc<str> = v7;
                let v8: Rc<UH4> = v8;
                let mut s: Rc<UH4> = Rc::new(UH4::UH4_Cons(v2, v3, v4, v5, v6, v7, v1));
                (v0, v1) = (v8, s);
                continue;
            }
            UH4::UH4_Nil => {
                return v1;
            }
        }
    }
}
fn method38(mut v0: Rc<UH4>, mut v1: Rc<UH5>) -> Rc<UH5> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH4::UH4_Cons(v2, v3, x, v5, v6, v7, v8) => {
                let mut v2: Rc<str> = v2;
                let v3: Rc<str> = v3;
                let mut x: i32 = x;
                let v5: Rc<str> = v5;
                let v6: Rc<str> = v6;
                let v7: Rc<str> = v7;
                let v8: Rc<UH4> = v8;
                let mut b: Rc<str> = format_real_8(x);
                let v10: Rc<str> = string_concat(&["", &*b]);
                let v11: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                let v12: Rc<UH0> = Rc::new(UH0::UH0_Cons(v7, v11));
                let mut v13: Rc<UH0> = Rc::new(UH0::UH0_Cons(v6, v12));
                let mut v14: Rc<UH0> = Rc::new(UH0::UH0_Cons(v5, v13));
                let mut v15: Rc<UH0> = Rc::new(UH0::UH0_Cons(v10, v14));
                let mut v16: Rc<UH0> = Rc::new(UH0::UH0_Cons(v3, v15));
                let mut v17: Rc<UH0> = Rc::new(UH0::UH0_Cons(v2, v16));
                let mut s: Rc<UH5> = Rc::new(UH5::UH5_Cons(v17, v1));
                (v0, v1) = (v8, s);
                continue;
            }
            UH4::UH4_Nil => {
                return v1;
            }
        }
    }
}
fn method40(mut v0: Rc<UH0>, mut a_v1: Rc<str>) -> Rc<str> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(backend_v2, v3) => {
                let backend_v2: Rc<str> = backend_v2;
                let v3: Rc<UH0> = v3;
                let v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\\"); } LIT.with(|lit| lit.clone()) };
                let x_v5: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("/"); } LIT.with(|lit| lit.clone()) };
                let mut forward: Rc<str> = Rc::<str>::from(backend_v2.replace(&*v4, &*x_v5));
                let v7: bool = forward.starts_with(&*x_v5);
                let v10: bool = if v7 {
                    true
                } else {
                    let v8: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(":/"); } LIT.with(|lit| lit.clone()) };
                    let v9: bool = forward.contains(&*v8);
                    v9
                };
                let s_v24: Rc<str> = if v10 {
                    let backend_v11: Option<usize> = forward.rfind(&*x_v5);
                    let x_v12: Option<usize> = method17(backend_v11);
                    let mut v13: Rc<dyn Fn((usize)) -> i32> = closure0();
                    let mut v14: Option<i32> = x_v12.map(|x| v13(x));
                    let mut v16: i32 = v14.unwrap_or(-1i32);
                    let mut cut: i32 = v16.wrapping_add(1i32);
                    let mut v18: i32 = (forward.clone().len() as i32);
                    let backend_v19: i32 = v18.wrapping_sub(cut);
                    let x_v20: usize = ((cut) as usize);
                    let backend_v21: i32 = cut.wrapping_add(backend_v19);
                    let x_v22: usize = ((backend_v21) as usize);
                    let v23: Rc<str> = Rc::<str>::from(&(forward)[x_v20..x_v22]);
                    v23
                } else {
                    backend_v2
                };
                let mut m: US9 = escape_18(s_v24);
                let b_v26: Rc<str> = markup_text_22(m);
                let s_v31: Rc<str> = string_concat(&[&*a_v1, "<td>", &*b_v26, "</td>"]);
                (v0, a_v1) = (v3, s_v31);
                continue;
            }
            UH0::UH0_Nil => {
                return a_v1;
            }
        }
    }
}
fn method39(mut v0: Rc<UH5>, mut a_v1: Rc<str>) -> Rc<str> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH5::UH5_Cons(v2, v3) => {
                let mut v2: Rc<UH0> = v2;
                let v3: Rc<UH5> = v3;
                let s_v5: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                let b_v6: Rc<str> = method40(v2, s_v5);
                let mut s_v9: Rc<str> = string_concat(&[&*a_v1, "\n<tr>", &*b_v6, "</tr>"]);
                (v0, a_v1) = (v3, s_v9);
                continue;
            }
            UH5::UH5_Nil => {
                return a_v1;
            }
        }
    }
}
fn method41(mut v0: Option<i32>) -> Option<i32> {
    v0
}
fn closure2() -> Rc<dyn Fn((i32)) -> US12> {
    thread_local!{ static CLOSURE: Rc<dyn Fn((i32)) -> US12> = Rc::new(move |mut v0: (i32)| -> US12 {
        let mut v1: i32 = (v0);
        US12::US12_Some(v1)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn closure1() -> Rc<dyn Fn(Rc<UH0>) -> US1> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(Rc<UH0>) -> US1> = Rc::new(move |mut v0: Rc<UH0>| -> US1 {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(v1, v2) => {
                let mut v1: Rc<str> = v1;
                let mut v2: Rc<UH0> = v2;
                match Rc::unwrap_or_clone(v2) {
                    UH0::UH0_Cons(v3, v4) => {
                        let v3: Rc<str> = v3;
                        let v4: Rc<UH0> = v4;
                        match Rc::unwrap_or_clone(v4) {
                            UH0::UH0_Cons(v5, v6) => {
                                let v5: Rc<str> = v5;
                                let v6: Rc<UH0> = v6;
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
                                                                        let mut v15: Option<i32> = (v5).trim().parse::<i32>().ok();
                                                                        let mut v16: Option<i32> = method41(v15);
                                                                        let mut v17: Rc<dyn Fn((i32)) -> US12> = closure2();
                                                                        let mut v18: Option<US12> = v16.map(|x| v17(x));
                                                                        let v20: US12 = US12::US12_None;
                                                                        let v21: US12 = v20.clone();
                                                                        let v22: US12 = v18.unwrap_or(v21);
                                                                        let (mut v23, mut v24): (f64, bool) = match (v7).trim().parse::<f64>() { Ok(f) => (f, true), Err(_) => (0.0, false) };
                                                                        let v27: US13 = if v24 {
                                                                            US13::US13_Some(v23)
                                                                        } else {
                                                                            US13::US13_None
                                                                        };
                                                                        match v22 {
                                                                            US12::US12_Some(v28) => {
                                                                                let v28: i32 = v28;
                                                                                match v27 {
                                                                                    US13::US13_Some(v29) => {
                                                                                        let v29: f64 = v29;
                                                                                        US1::US1_Some(v1, v3, v28, v29, v9, v11, v13)
                                                                                    }
                                                                                    _ => {
                                                                                        US1::US1_None
                                                                                    }
                                                                                }
                                                                            }
                                                                            _ => {
                                                                                US1::US1_None
                                                                            }
                                                                        }
                                                                    }
                                                                    _ => {
                                                                        US1::US1_None
                                                                    }
                                                                }
                                                            }
                                                            _ => {
                                                                US1::US1_None
                                                            }
                                                        }
                                                    }
                                                    _ => {
                                                        US1::US1_None
                                                    }
                                                }
                                            }
                                            _ => {
                                                US1::US1_None
                                            }
                                        }
                                    }
                                    _ => {
                                        US1::US1_None
                                    }
                                }
                            }
                            _ => {
                                US1::US1_None
                            }
                        }
                    }
                    _ => {
                        US1::US1_None
                    }
                }
            }
            _ => {
                US1::US1_None
            }
        }
    }); } CLOSURE.with(|closure| closure.clone())
}
fn closure3() -> Rc<dyn Fn(Rc<UH0>) -> US3> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(Rc<UH0>) -> US3> = Rc::new(move |mut v0: Rc<UH0>| -> US3 {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(v1, v2) => {
                let mut v1: Rc<str> = v1;
                let mut v2: Rc<UH0> = v2;
                match Rc::unwrap_or_clone(v2) {
                    UH0::UH0_Cons(v3, v4) => {
                        let v3: Rc<str> = v3;
                        let v4: Rc<UH0> = v4;
                        match Rc::unwrap_or_clone(v4) {
                            UH0::UH0_Cons(v5, v6) => {
                                let v5: Rc<str> = v5;
                                let v6: Rc<UH0> = v6;
                                match Rc::unwrap_or_clone(v6) {
                                    UH0::UH0_Nil => {
                                        let (mut v7, mut v8): (f64, bool) = match (v3).trim().parse::<f64>() { Ok(f) => (f, true), Err(_) => (0.0, false) };
                                        let v11: US13 = if v8 {
                                            US13::US13_Some(v7)
                                        } else {
                                            US13::US13_None
                                        };
                                        let v12: Option<i32> = (v5).trim().parse::<i32>().ok();
                                        let mut v13: Option<i32> = method41(v12);
                                        let mut v14: Rc<dyn Fn((i32)) -> US12> = closure2();
                                        let mut v15: Option<US12> = v13.map(|x| v14(x));
                                        let mut v17: US12 = US12::US12_None;
                                        let mut v18: US12 = v17.clone();
                                        let v19: US12 = v15.unwrap_or(v18);
                                        match v11 {
                                            US13::US13_Some(v20) => {
                                                let v20: f64 = v20;
                                                match v19 {
                                                    US12::US12_Some(v21) => {
                                                        let v21: i32 = v21;
                                                        US3::US3_Some(v1, v20, v21)
                                                    }
                                                    _ => {
                                                        US3::US3_None
                                                    }
                                                }
                                            }
                                            _ => {
                                                US3::US3_None
                                            }
                                        }
                                    }
                                    _ => {
                                        US3::US3_None
                                    }
                                }
                            }
                            _ => {
                                US3::US3_None
                            }
                        }
                    }
                    _ => {
                        US3::US3_None
                    }
                }
            }
            _ => {
                US3::US3_None
            }
        }
    }); } CLOSURE.with(|closure| closure.clone())
}
fn closure4() -> Rc<dyn Fn(Rc<UH0>) -> US5> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(Rc<UH0>) -> US5> = Rc::new(move |mut v0: Rc<UH0>| -> US5 {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(v1, v2) => {
                let mut v1: Rc<str> = v1;
                let mut v2: Rc<UH0> = v2;
                match Rc::unwrap_or_clone(v2) {
                    UH0::UH0_Cons(v3, v4) => {
                        let v3: Rc<str> = v3;
                        let v4: Rc<UH0> = v4;
                        match Rc::unwrap_or_clone(v4) {
                            UH0::UH0_Cons(v5, v6) => {
                                let v5: Rc<str> = v5;
                                let v6: Rc<UH0> = v6;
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
                                                                let mut v13: Option<i32> = (v9).trim().parse::<i32>().ok();
                                                                let mut v14: Option<i32> = method41(v13);
                                                                let mut v15: Rc<dyn Fn((i32)) -> US12> = closure2();
                                                                let mut v16: Option<US12> = v14.map(|x| v15(x));
                                                                let mut v18: US12 = US12::US12_None;
                                                                let v19: US12 = v18.clone();
                                                                let v20: US12 = v16.unwrap_or(v19);
                                                                match v20 {
                                                                    US12::US12_None => {
                                                                        US5::US5_None
                                                                    }
                                                                    US12::US12_Some(v21) => {
                                                                        let v21: i32 = v21;
                                                                        US5::US5_Some(v1, v3, v5, v7, v21, v11)
                                                                    }
                                                                }
                                                            }
                                                            _ => {
                                                                US5::US5_None
                                                            }
                                                        }
                                                    }
                                                    _ => {
                                                        US5::US5_None
                                                    }
                                                }
                                            }
                                            _ => {
                                                US5::US5_None
                                            }
                                        }
                                    }
                                    _ => {
                                        US5::US5_None
                                    }
                                }
                            }
                            _ => {
                                US5::US5_None
                            }
                        }
                    }
                    _ => {
                        US5::US5_None
                    }
                }
            }
            _ => {
                US5::US5_None
            }
        }
    }); } CLOSURE.with(|closure| closure.clone())
}
fn closure5() -> Rc<dyn Fn(Rc<UH0>) -> US7> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(Rc<UH0>) -> US7> = Rc::new(move |mut v0: Rc<UH0>| -> US7 {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(v1, v2) => {
                let mut v1: Rc<str> = v1;
                let mut v2: Rc<UH0> = v2;
                match Rc::unwrap_or_clone(v2) {
                    UH0::UH0_Cons(v3, v4) => {
                        let v3: Rc<str> = v3;
                        let v4: Rc<UH0> = v4;
                        match Rc::unwrap_or_clone(v4) {
                            UH0::UH0_Cons(v5, v6) => {
                                let v5: Rc<str> = v5;
                                let v6: Rc<UH0> = v6;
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
                                                                let mut v13: Option<i32> = (v5).trim().parse::<i32>().ok();
                                                                let mut v14: Option<i32> = method41(v13);
                                                                let mut v15: Rc<dyn Fn((i32)) -> US12> = closure2();
                                                                let mut v16: Option<US12> = v14.map(|x| v15(x));
                                                                let mut v18: US12 = US12::US12_None;
                                                                let v19: US12 = v18.clone();
                                                                let v20: US12 = v16.unwrap_or(v19);
                                                                match v20 {
                                                                    US12::US12_None => {
                                                                        US7::US7_None
                                                                    }
                                                                    US12::US12_Some(v21) => {
                                                                        let v21: i32 = v21;
                                                                        US7::US7_Some(v1, v3, v21, v7, v9, v11)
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
fn method3(mut v0: Rc<UH0>) -> () {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(backend_v1, v2) => {
                let mut backend_v1: Rc<str> = backend_v1;
                let mut v2: Rc<UH0> = v2;
                let backend_v3: Rc<str> = std::rc::Rc::<str>::from(String::from_utf8_lossy(&std::fs::read(&*backend_v1).unwrap_or_default()).as_ref());
                let mut old: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\r\n"); } LIT.with(|lit| lit.clone()) };
                let mut new: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\n"); } LIT.with(|lit| lit.clone()) };
                let s_v6: Rc<str> = Rc::<str>::from(backend_v3.replace(&*old, &*new));
                let v7: Rc<UH0> = split_list_4(new, s_v6);
                let v71: US10 = match Rc::unwrap_or_clone(v7) {
                    UH0::UH0_Cons(b_v8, lines) => {
                        let b_v8: Rc<str> = b_v8;
                        let mut lines: Rc<UH0> = lines;
                        let v10: bool = "machine_row v1" == &*b_v8;
                        if v10 {
                            let kind_v11: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("machine_row v1"); } LIT.with(|lit| lit.clone()) };
                            let parse_v12: Rc<dyn Fn(Rc<UH0>) -> US1> = closure1();
                            let n_v13: i32 = 2i32;
                            let acc_v14: Rc<UH1> = { thread_local!{ static CASE: Rc<UH1> = Rc::new(UH1::UH1_Nil); } CASE.with(|case| case.clone()) };
                            let mut v15: US2 = rows_from_7(kind_v11, parse_v12, n_v13, lines, acc_v14);
                            match v15 {
                                US2::US2_Error(e_v19) => {
                                    let e_v19: Rc<str> = e_v19;
                                    US10::US10_Error(e_v19)
                                }
                                US2::US2_Ok(rs_v16) => {
                                    let rs_v16: Rc<UH1> = rs_v16;
                                    let mut v17: US11 = US11::US11_Machines(rs_v16);
                                    US10::US10_Ok(v17)
                                }
                            }
                        } else {
                            let v23: bool = "file_row v1" == &*b_v8;
                            if v23 {
                                let kind_v24: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file_row v1"); } LIT.with(|lit| lit.clone()) };
                                let parse_v25: Rc<dyn Fn(Rc<UH0>) -> US3> = closure3();
                                let n_v26: i32 = 2i32;
                                let acc_v27: Rc<UH2> = { thread_local!{ static CASE: Rc<UH2> = Rc::new(UH2::UH2_Nil); } CASE.with(|case| case.clone()) };
                                let v28: US4 = rows_from_11(kind_v24, parse_v25, n_v26, lines, acc_v27);
                                match v28 {
                                    US4::US4_Error(e_v32) => {
                                        let e_v32: Rc<str> = e_v32;
                                        US10::US10_Error(e_v32)
                                    }
                                    US4::US4_Ok(rs_v29) => {
                                        let rs_v29: Rc<UH2> = rs_v29;
                                        let v30: US11 = US11::US11_Files(rs_v29);
                                        US10::US10_Ok(v30)
                                    }
                                }
                            } else {
                                let v36: bool = "test_row v1" == &*b_v8;
                                if v36 {
                                    let kind_v37: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("test_row v1"); } LIT.with(|lit| lit.clone()) };
                                    let parse_v38: Rc<dyn Fn(Rc<UH0>) -> US5> = closure4();
                                    let n_v39: i32 = 2i32;
                                    let acc_v40: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
                                    let v41: US6 = rows_from_13(kind_v37, parse_v38, n_v39, lines, acc_v40);
                                    match v41 {
                                        US6::US6_Error(e_v45) => {
                                            let e_v45: Rc<str> = e_v45;
                                            US10::US10_Error(e_v45)
                                        }
                                        US6::US6_Ok(rs_v42) => {
                                            let rs_v42: Rc<UH3> = rs_v42;
                                            let v43: US11 = US11::US11_Tests(rs_v42);
                                            US10::US10_Ok(v43)
                                        }
                                    }
                                } else {
                                    let v49: bool = "wgsl_row v1" == &*b_v8;
                                    if v49 {
                                        let kind_v50: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("wgsl_row v1"); } LIT.with(|lit| lit.clone()) };
                                        let parse_v51: Rc<dyn Fn(Rc<UH0>) -> US7> = closure5();
                                        let n_v52: i32 = 2i32;
                                        let acc_v53: Rc<UH4> = { thread_local!{ static CASE: Rc<UH4> = Rc::new(UH4::UH4_Nil); } CASE.with(|case| case.clone()) };
                                        let v54: US8 = rows_from_15(kind_v50, parse_v51, n_v52, lines, acc_v53);
                                        match v54 {
                                            US8::US8_Error(e_v58) => {
                                                let e_v58: Rc<str> = e_v58;
                                                US10::US10_Error(e_v58)
                                            }
                                            US8::US8_Ok(rs_v55) => {
                                                let rs_v55: Rc<UH4> = rs_v55;
                                                let v56: US11 = US11::US11_Wgsl(rs_v55);
                                                US10::US10_Ok(v56)
                                            }
                                        }
                                    } else {
                                        let v62: Rc<str> = string_concat(&["not a metric_rows v1 file: ", &*b_v8]);
                                        US10::US10_Error(v62)
                                    }
                                }
                            }
                        }
                    }
                    UH0::UH0_Nil => {
                        let v68: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("empty metric_rows file"); } LIT.with(|lit| lit.clone()) };
                        US10::US10_Error(v68)
                    }
                };
                let backend_v203: Rc<str> = match v71 {
                    US10::US10_Error(e_v179) => {
                        let e_v179: Rc<str> = e_v179;
                        let x_v180: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("/"); } LIT.with(|lit| lit.clone()) };
                        let backend_v181: Option<usize> = backend_v1.rfind(&*x_v180);
                        let x_v182: Option<usize> = method17(backend_v181);
                        let mut v183: Rc<dyn Fn((usize)) -> i32> = closure0();
                        let mut v184: Option<i32> = x_v182.map(|x| v183(x));
                        let v186: i32 = v184.unwrap_or(-1i32);
                        let cut_v187: i32 = v186.wrapping_add(1i32);
                        let v188: i32 = (backend_v1.clone().len() as i32);
                        let backend_v189: i32 = v188.wrapping_sub(cut_v187);
                        let x_v190: usize = ((cut_v187) as usize);
                        let backend_v191: i32 = cut_v187.wrapping_add(backend_v189);
                        let x_v192: usize = ((backend_v191) as usize);
                        let s_v193: Rc<str> = Rc::<str>::from(&(backend_v1)[x_v190..x_v192]);
                        let m_v194: US9 = escape_18(s_v193);
                        let b_v195: Rc<str> = markup_text_22(m_v194);
                        let m_v198: US9 = escape_18(e_v179);
                        let b_v199: Rc<str> = markup_text_22(m_v198);
                        let v201: Rc<str> = string_concat(&["<p>", &*b_v195, ": ", &*b_v199, "</p>"]);
                        v201
                    }
                    US10::US10_Ok(t) => {
                        let mut t: US11 = t;
                        let x_v73: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("/"); } LIT.with(|lit| lit.clone()) };
                        let backend_v74: Option<usize> = backend_v1.rfind(&*x_v73);
                        let x_v75: Option<usize> = method17(backend_v74);
                        let mut v76: Rc<dyn Fn((usize)) -> i32> = closure0();
                        let mut v77: Option<i32> = x_v75.map(|x| v76(x));
                        let v79: i32 = v77.unwrap_or(-1i32);
                        let cut_v80: i32 = v79.wrapping_add(1i32);
                        let v81: i32 = (backend_v1.clone().len() as i32);
                        let backend_v82: i32 = v81.wrapping_sub(cut_v80);
                        let x_v83: usize = ((cut_v80) as usize);
                        let backend_v84: i32 = cut_v80.wrapping_add(backend_v82);
                        let x_v85: usize = ((backend_v84) as usize);
                        let s_v86: Rc<str> = Rc::<str>::from(&(backend_v1)[x_v83..x_v85]);
                        let m_v87: US9 = escape_18(s_v86);
                        let b_v88: Rc<str> = markup_text_22(m_v87);
                        let a_v90: Rc<str> = string_concat(&["<table><caption>", &*b_v88, "</caption>\n"]);
                        let v146: Rc<UH0> = match &t {
                            US11::US11_Files(_) => {
                                let v108: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file"); } LIT.with(|lit| lit.clone()) };
                                let v109: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("seconds"); } LIT.with(|lit| lit.clone()) };
                                let v110: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("exit_code"); } LIT.with(|lit| lit.clone()) };
                                let v111: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                                let v112: Rc<UH0> = Rc::new(UH0::UH0_Cons(v110, v111));
                                let v113: Rc<UH0> = Rc::new(UH0::UH0_Cons(v109, v112));
                                Rc::new(UH0::UH0_Cons(v108, v113))
                            }
                            US11::US11_Machines(_) => {
                                let v92: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("platform"); } LIT.with(|lit| lit.clone()) };
                                let v93: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("cpu"); } LIT.with(|lit| lit.clone()) };
                                let v94: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("logical_cores"); } LIT.with(|lit| lit.clone()) };
                                let v95: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("memory_gib"); } LIT.with(|lit| lit.clone()) };
                                let v96: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("wgsl_runner"); } LIT.with(|lit| lit.clone()) };
                                let v97: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("dx12_compiler"); } LIT.with(|lit| lit.clone()) };
                                let v98: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("adapter_request"); } LIT.with(|lit| lit.clone()) };
                                let v99: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                                let v100: Rc<UH0> = Rc::new(UH0::UH0_Cons(v98, v99));
                                let v101: Rc<UH0> = Rc::new(UH0::UH0_Cons(v97, v100));
                                let v102: Rc<UH0> = Rc::new(UH0::UH0_Cons(v96, v101));
                                let v103: Rc<UH0> = Rc::new(UH0::UH0_Cons(v95, v102));
                                let v104: Rc<UH0> = Rc::new(UH0::UH0_Cons(v94, v103));
                                let v105: Rc<UH0> = Rc::new(UH0::UH0_Cons(v93, v104));
                                Rc::new(UH0::UH0_Cons(v92, v105))
                            }
                            US11::US11_Tests(_) => {
                                let v116: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file"); } LIT.with(|lit| lit.clone()) };
                                let v117: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("test"); } LIT.with(|lit| lit.clone()) };
                                let v118: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("target"); } LIT.with(|lit| lit.clone()) };
                                let v119: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("status"); } LIT.with(|lit| lit.clone()) };
                                let v120: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("ms"); } LIT.with(|lit| lit.clone()) };
                                let v121: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("memo"); } LIT.with(|lit| lit.clone()) };
                                let v122: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                                let v123: Rc<UH0> = Rc::new(UH0::UH0_Cons(v121, v122));
                                let v124: Rc<UH0> = Rc::new(UH0::UH0_Cons(v120, v123));
                                let v125: Rc<UH0> = Rc::new(UH0::UH0_Cons(v119, v124));
                                let v126: Rc<UH0> = Rc::new(UH0::UH0_Cons(v118, v125));
                                let v127: Rc<UH0> = Rc::new(UH0::UH0_Cons(v117, v126));
                                Rc::new(UH0::UH0_Cons(v116, v127))
                            }
                            US11::US11_Wgsl(_) => {
                                let v130: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file"); } LIT.with(|lit| lit.clone()) };
                                let v131: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("shader"); } LIT.with(|lit| lit.clone()) };
                                let v132: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("bytes"); } LIT.with(|lit| lit.clone()) };
                                let v133: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("compile_ms"); } LIT.with(|lit| lit.clone()) };
                                let v134: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("run_ms"); } LIT.with(|lit| lit.clone()) };
                                let v135: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("adapter"); } LIT.with(|lit| lit.clone()) };
                                let v136: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                                let v137: Rc<UH0> = Rc::new(UH0::UH0_Cons(v135, v136));
                                let v138: Rc<UH0> = Rc::new(UH0::UH0_Cons(v134, v137));
                                let v139: Rc<UH0> = Rc::new(UH0::UH0_Cons(v133, v138));
                                let v140: Rc<UH0> = Rc::new(UH0::UH0_Cons(v132, v139));
                                let v141: Rc<UH0> = Rc::new(UH0::UH0_Cons(v131, v140));
                                Rc::new(UH0::UH0_Cons(v130, v141))
                            }
                        };
                        let s_v147: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                        let b_v148: Rc<str> = method23(v146, s_v147.clone());
                        let a_v151: Rc<str> = string_concat(&[&*a_v90, "<tr>", &*b_v148, "</tr>"]);
                        let v175: Rc<UH5> = match t {
                            US11::US11_Files(rs_v157) => {
                                let rs_v157: Rc<UH2> = rs_v157;
                                let s_v158: Rc<UH2> = { thread_local!{ static CASE: Rc<UH2> = Rc::new(UH2::UH2_Nil); } CASE.with(|case| case.clone()) };
                                let v159: Rc<UH2> = method24(rs_v157, s_v158);
                                let s_v160: Rc<UH5> = { thread_local!{ static CASE: Rc<UH5> = Rc::new(UH5::UH5_Nil); } CASE.with(|case| case.clone()) };
                                method25(v159, s_v160)
                            }
                            US11::US11_Machines(rs_v152) => {
                                let rs_v152: Rc<UH1> = rs_v152;
                                let s_v153: Rc<UH1> = { thread_local!{ static CASE: Rc<UH1> = Rc::new(UH1::UH1_Nil); } CASE.with(|case| case.clone()) };
                                let v154: Rc<UH1> = method33(rs_v152, s_v153);
                                let s_v155: Rc<UH5> = { thread_local!{ static CASE: Rc<UH5> = Rc::new(UH5::UH5_Nil); } CASE.with(|case| case.clone()) };
                                method34(v154, s_v155)
                            }
                            US11::US11_Tests(rs_v162) => {
                                let rs_v162: Rc<UH3> = rs_v162;
                                let s_v163: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
                                let v164: Rc<UH3> = method35(rs_v162, s_v163);
                                let s_v165: Rc<UH5> = { thread_local!{ static CASE: Rc<UH5> = Rc::new(UH5::UH5_Nil); } CASE.with(|case| case.clone()) };
                                method36(v164, s_v165)
                            }
                            US11::US11_Wgsl(rs_v167) => {
                                let rs_v167: Rc<UH4> = rs_v167;
                                let s_v168: Rc<UH4> = { thread_local!{ static CASE: Rc<UH4> = Rc::new(UH4::UH4_Nil); } CASE.with(|case| case.clone()) };
                                let v169: Rc<UH4> = method37(rs_v167, s_v168);
                                let s_v170: Rc<UH5> = { thread_local!{ static CASE: Rc<UH5> = Rc::new(UH5::UH5_Nil); } CASE.with(|case| case.clone()) };
                                method38(v169, s_v170)
                            }
                        };
                        let b_v176: Rc<str> = method39(v175, s_v147);
                        let v178: Rc<str> = string_concat(&[&*a_v151, &*b_v176, "\n</table>"]);
                        v178
                    }
                };
                println!("{}", backend_v203);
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
    let mut v0: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("<!DOCTYPE html>\n<html><head><meta charset=\"utf-8\"><title>run report</title></head><body>"); } LIT.with(|lit| lit.clone()) };
    println!("{}", v0);
    let mut index: i32 = 0i32;
    let mut v2: Rc<UH0> = arguments_from_0(index);
    method3(v2);
    let v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("</body></html>"); } LIT.with(|lit| lit.clone()) };
    println!("{}", v3);
    0i32
}
fn main() { #[cfg(target_arch = "wasm32")] { spiral_main(); return; }
    let main = std::thread::Builder::new().stack_size(1 << 30).spawn(spiral_main).unwrap();
    std::process::exit(match main.join() { Ok(code) => code, Err(_) => 1 });
}
