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
struct Mut0 { l0: i32 }
#[derive(Clone)]
enum UH0 {
    UH0_Nil,
    UH0_Cons(Rc<str>, Rc<str>, Rc<str>, Rc<str>, Rc<str>, f64, Rc<UH0>),
}
struct Mut1 { l0: Rc<str> }
#[derive(Clone)]
enum UH1 {
    UH1_Nil,
    UH1_Cons(Rc<str>, Rc<str>, Rc<str>, Rc<UH1>),
}
#[derive(Clone)]
enum US1 {
    US1_OursC,
    US1_OursRust,
    US1_OursFsharp,
    US1_OursCuda,
    US1_OursWgsl,
    US1_Llama2C,
    US1_Llama2Mojo,
    US1_LlamaCpp,
    US1_MaxEngine,
}
#[derive(Clone)]
enum US2 {
    US2_S15m,
    US2_S42m,
    US2_S110m,
}
#[derive(Clone)]
enum US3 {
    US3_CpuThreads(i32),
    US3_RentedGpu,
}
#[derive(Clone)]
enum US5 {
    US5_Won,
    US5_Tie,
    US5_Lost,
    US5_Void,
}
#[derive(Clone)]
enum US4 {
    US4_Decided(US5),
    US4_Open(Rc<str>),
}
#[derive(Clone)]
enum US0 {
    US0_Some(US1, US2, US3, US4),
    US0_None,
}
#[derive(Clone)]
enum UH2 {
    UH2_Nil,
    UH2_Cons(US0, Rc<UH2>),
}
#[derive(Clone)]
enum UH3 {
    UH3_Nil,
    UH3_Cons(f64, Rc<UH3>),
}
#[derive(Clone)]
enum US6 {
    US6_Some(f64),
    US6_None,
}
#[derive(Clone)]
enum UH4 {
    UH4_Nil,
    UH4_Cons(Rc<str>, Rc<UH4>),
}
#[derive(Clone)]
enum UH5 {
    UH5_Nil,
    UH5_Cons(US5, Rc<str>, Rc<UH5>),
}
#[derive(Clone)]
enum US7 {
    US7_Some(Rc<str>, Rc<str>, f64, f64, f64, f64),
    US7_None,
}
#[derive(Clone)]
enum US8 {
    US8_Some(US2),
    US8_None,
}
#[derive(Clone)]
enum US9 {
    US9_Some(i32),
    US9_None,
}
#[derive(Clone)]
enum UH6 {
    UH6_Nil,
    UH6_Cons(US1, US2, US3, US4, Rc<UH6>),
}
fn method0(mut v0: i32, mut v1: &Rc<RefCell<Mut0>>) -> bool {
    let v2: i32 = v1.borrow().l0;
    let v3: bool = v2 < v0;
    v3
}
fn method3(mut v0: &Rc<RefCell<Mut1>>, mut x: Rc<str>) -> () {
    let mut s: Rc<str> = v0.borrow().l0.clone();
    let v3: Rc<str> = string_concat(&[&*s, &*x]);
    v0.borrow_mut().l0 = v3;
    ()
}
fn format_real_2(mut x: i32) -> Rc<str> {
    let mut v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
    let mut result: Rc<RefCell<Mut1>> = Rc::new(RefCell::new(Mut1 { l0: v1 }));
    let s_v3: Rc<str> = Rc::<str>::from(format!("{}", x));
    method3(&result, s_v3);
    let v4: Rc<str> = result.borrow().l0.clone();
    v4
}
fn series_from_1(mut pod: Rc<str>, mut s_v1: Rc<str>, mut s_v2: Rc<str>, mut s_v3: Rc<str>, mut s_v4: &Rc<Vec<std::cell::Cell<f64>>>, mut v5: i32, mut v6: Rc<UH0>) -> Rc<UH0> {
    loop {
        let v7: bool = v5 < 0i32;
        if v7 {
            return v6;
        } else {
            let mut i: i32 = v5.wrapping_sub(1i32);
            let mut x: i32 = v5.wrapping_add(1i32);
            let mut b: Rc<str> = format_real_2(x);
            let v11: Rc<str> = string_concat(&["", &*b]);
            let v12: f64 = s_v4[v5 as usize].get();
            let mut acc: Rc<UH0> = Rc::new(UH0::UH0_Cons(pod.clone(), s_v1.clone(), s_v2.clone(), v11, s_v3.clone(), v12, v6));
            (v5, v6) = (i, acc);
            continue;
        }
    }
}
fn method4(mut v0: Rc<UH0>, mut v1: Rc<UH0>) -> Rc<UH0> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(v2, v3, v4, v5, v6, v7, v8) => {
                let v2: Rc<str> = v2;
                let v3: Rc<str> = v3;
                let v4: Rc<str> = v4;
                let v5: Rc<str> = v5;
                let mut v6: Rc<str> = v6;
                let v7: f64 = v7;
                let v8: Rc<UH0> = v8;
                let mut s: Rc<UH0> = Rc::new(UH0::UH0_Cons(v2, v3, v4, v5, v6, v7, v1));
                (v0, v1) = (v8, s);
                continue;
            }
            UH0::UH0_Nil => {
                return v1;
            }
        }
    }
}
fn method5(mut v0: Rc<UH0>, mut v1: Rc<UH0>) -> Rc<UH0> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(v2, v3, v4, v5, v6, v7, v8) => {
                let v2: Rc<str> = v2;
                let v3: Rc<str> = v3;
                let v4: Rc<str> = v4;
                let v5: Rc<str> = v5;
                let mut v6: Rc<str> = v6;
                let v7: f64 = v7;
                let v8: Rc<UH0> = v8;
                let mut s: Rc<UH0> = Rc::new(UH0::UH0_Cons(v2, v3, v4, v5, v6, v7, v1));
                (v0, v1) = (v8, s);
                continue;
            }
            UH0::UH0_Nil => {
                return v1;
            }
        }
    }
}
fn method7(mut v0: &Rc<str>, mut v1: Rc<str>, mut v2: Rc<str>, mut v3: &Rc<str>, mut v4: &Rc<str>, mut v5: f64, mut v6: Rc<UH1>) -> bool {
    loop {
        match Rc::unwrap_or_clone(v6) {
            UH1::UH1_Cons(v7, v8, _, v10) => {
                let v7: Rc<str> = v7;
                let v8: Rc<str> = v8;
                let v10: Rc<UH1> = v10;
                let v11: bool = &*v7 == &*v1;
                let v13: bool = if v11 {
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
            UH1::UH1_Nil => {
                return false;
            }
        }
    }
}
fn method6(mut v0: Rc<UH0>, mut v1: Rc<UH1>) -> Rc<UH1> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(v2, v3, v4, v5, v6, v7, v8) => {
                let v2: Rc<str> = v2;
                let v3: Rc<str> = v3;
                let v4: Rc<str> = v4;
                let v5: Rc<str> = v5;
                let mut v6: Rc<str> = v6;
                let v7: f64 = v7;
                let v8: Rc<UH0> = v8;
                let v9: bool = &*v6 == "V17";
                let mut s: Rc<UH1> = if v9 {
                    let v10: bool = method7(&v2, v3.clone(), v4.clone(), &v5, &v6, v7, v1.clone());
                    if v10 {
                        v1
                    } else {
                        Rc::new(UH1::UH1_Cons(v3, v4, v6, v1))
                    }
                } else {
                    v1
                };
                (v0, v1) = (v8, s);
                continue;
            }
            UH0::UH0_Nil => {
                return v1;
            }
        }
    }
}
fn method8(mut v0: Rc<UH1>, mut v1: Rc<UH1>) -> Rc<UH1> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH1::UH1_Cons(v2, v3, v4, v5) => {
                let v2: Rc<str> = v2;
                let v3: Rc<str> = v3;
                let v4: Rc<str> = v4;
                let v5: Rc<UH1> = v5;
                let mut s: Rc<UH1> = Rc::new(UH1::UH1_Cons(v2, v3, v4, v1));
                (v0, v1) = (v5, s);
                continue;
            }
            UH1::UH1_Nil => {
                return v1;
            }
        }
    }
}
fn method9(mut v0: Rc<UH1>, mut v1: Rc<UH1>) -> Rc<UH1> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH1::UH1_Cons(v2, v3, v4, v5) => {
                let v2: Rc<str> = v2;
                let v3: Rc<str> = v3;
                let v4: Rc<str> = v4;
                let v5: Rc<UH1> = v5;
                let mut s: Rc<UH1> = Rc::new(UH1::UH1_Cons(v2, v3, v4, v1));
                (v0, v1) = (v5, s);
                continue;
            }
            UH1::UH1_Nil => {
                return v1;
            }
        }
    }
}
fn method12(mut v0: Rc<str>, mut v1: Rc<str>, mut v2: Rc<str>, mut v3: Rc<str>, mut v4: Rc<str>, mut v5: &Rc<str>, mut v6: f64, mut v7: Rc<UH0>, mut v8: US6) -> US6 {
    loop {
        match Rc::unwrap_or_clone(v7) {
            UH0::UH0_Cons(v9, v10, v11, v12, v13, v14, v15) => {
                let v9: Rc<str> = v9;
                let v10: Rc<str> = v10;
                let v11: Rc<str> = v11;
                let v12: Rc<str> = v12;
                let v13: Rc<str> = v13;
                let v14: f64 = v14;
                let v15: Rc<UH0> = v15;
                let mut s: US6 = match &v8 {
                    US6::US6_None => {
                        let v17: bool = &*v13 == &*v0;
                        let v25: bool = if v17 {
                            let v18: bool = &*v1 == &*v9;
                            let v20: bool = if v18 {
                                let v19: bool = &*v2 == &*v10;
                                v19
                            } else {
                                false
                            };
                            let v22: bool = if v20 {
                                let mut v21: bool = &*v3 == &*v11;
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
                            US6::US6_Some(v14)
                        } else {
                            US6::US6_None
                        }
                    }
                    US6::US6_Some(_) => {
                        v8
                    }
                };
                (v7, v8) = (v15, s);
                continue;
            }
            UH0::UH0_Nil => {
                return v8;
            }
        }
    }
}
fn method11(mut v0: Rc<str>, mut v1: Rc<str>, mut v2: Rc<str>, mut v3: Rc<str>, mut v4: Rc<UH0>, mut v5: Rc<UH0>, mut v6: Rc<UH3>) -> Rc<UH3> {
    loop {
        match Rc::unwrap_or_clone(v5) {
            UH0::UH0_Cons(v7, v8, v9, v10, v11, v12, v13) => {
                let v7: Rc<str> = v7;
                let v8: Rc<str> = v8;
                let v9: Rc<str> = v9;
                let v10: Rc<str> = v10;
                let v11: Rc<str> = v11;
                let v12: f64 = v12;
                let v13: Rc<UH0> = v13;
                let v14: bool = &*v11 == &*v2;
                let v18: bool = if v14 {
                    let v15: bool = &*v8 == &*v0;
                    if v15 {
                        let v16: bool = &*v9 == &*v1;
                        v16
                    } else {
                        false
                    }
                } else {
                    false
                };
                let s_v27: Rc<UH3> = if v18 {
                    let s_v19: US6 = US6::US6_None;
                    let v20: US6 = method12(v3.clone(), v7, v8, v9, v10, &v11, v12, v4.clone(), s_v19);
                    match v20 {
                        US6::US6_None => {
                            v6
                        }
                        US6::US6_Some(t) => {
                            let mut t: f64 = t;
                            let v22: f64 = t / v12;
                            let v23: f64 = (v22).ln();
                            Rc::new(UH3::UH3_Cons(v23, v6))
                        }
                    }
                } else {
                    v6
                };
                (v5, v6) = (v13, s_v27);
                continue;
            }
            UH0::UH0_Nil => {
                return v6;
            }
        }
    }
}
fn method13(mut v0: Rc<UH3>, mut v1: Rc<UH3>) -> Rc<UH3> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH3::UH3_Cons(v2, v3) => {
                let v2: f64 = v2;
                let v3: Rc<UH3> = v3;
                let mut s: Rc<UH3> = Rc::new(UH3::UH3_Cons(v2, v1));
                (v0, v1) = (v3, s);
                continue;
            }
            UH3::UH3_Nil => {
                return v1;
            }
        }
    }
}
fn method14(mut v0: Rc<UH3>, mut v1: Rc<UH3>) -> Rc<UH3> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH3::UH3_Cons(v2, v3) => {
                let v2: f64 = v2;
                let v3: Rc<UH3> = v3;
                let mut s: Rc<UH3> = Rc::new(UH3::UH3_Cons(v2, v1));
                (v0, v1) = (v3, s);
                continue;
            }
            UH3::UH3_Nil => {
                return v1;
            }
        }
    }
}
fn method15(mut v0: Rc<UH3>, mut v1: Rc<UH3>) -> Rc<UH3> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH3::UH3_Cons(v2, v3) => {
                let v2: f64 = v2;
                let v3: Rc<UH3> = v3;
                let v4: f64 = -(v2);
                let v5: bool = v2 >= v4;
                let mut v6: f64 = if v5 {
                    v2
                } else {
                    v4
                };
                let mut s: Rc<UH3> = Rc::new(UH3::UH3_Cons(v6, v1));
                (v0, v1) = (v3, s);
                continue;
            }
            UH3::UH3_Nil => {
                return v1;
            }
        }
    }
}
fn method16(mut v0: Rc<UH3>, mut v1: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH3::UH3_Cons(_, v3) => {
                let v3: Rc<UH3> = v3;
                let mut s: i32 = v1.wrapping_add(1i32);
                (v0, v1) = (v3, s);
                continue;
            }
            UH3::UH3_Nil => {
                return v1;
            }
        }
    }
}
fn insert_sorted_18(mut value: f64, mut v1: Rc<UH3>) -> Rc<UH3> {
    match &*v1 {
        UH3::UH3_Cons(v4, xs) => {
            let v4: f64 = *v4;
            let mut xs: Rc<UH3> = xs.clone();
            let mut v6: bool = value <= v4;
            if v6 {
                Rc::new(UH3::UH3_Cons(value, v1))
            } else {
                let v8: Rc<UH3> = insert_sorted_18(value, xs);
                Rc::new(UH3::UH3_Cons(v4, v8))
            }
        }
        UH3::UH3_Nil => {
            let v2: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
            Rc::new(UH3::UH3_Cons(value, v2))
        }
    }
}
fn method17(mut v0: Rc<UH3>, mut xs: Rc<UH3>) -> Rc<UH3> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH3::UH3_Cons(value, v3) => {
                let mut value: f64 = value;
                let v3: Rc<UH3> = v3;
                let mut s: Rc<UH3> = insert_sorted_18(value, xs);
                (v0, xs) = (v3, s);
                continue;
            }
            UH3::UH3_Nil => {
                return xs;
            }
        }
    }
}
fn nth_19(mut v0: i32, mut v1: Rc<UH3>) -> f64 {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH3::UH3_Cons(v2, xs) => {
                let v2: f64 = v2;
                let mut xs: Rc<UH3> = xs;
                let v4: bool = v0 == 0i32;
                if v4 {
                    return v2;
                } else {
                    let mut index: i32 = v0.wrapping_sub(1i32);
                    (v0, v1) = (index, xs);
                    continue;
                }
            }
            UH3::UH3_Nil => {
                return 0.0f64;
            }
        }
    }
}
fn method21(mut v0: Rc<str>, mut v1: Rc<str>, mut v2: Rc<str>, mut v3: Rc<str>, mut v4: &Rc<str>, mut v5: f64, mut v6: Rc<UH0>, mut v7: US6) -> US6 {
    loop {
        match Rc::unwrap_or_clone(v6) {
            UH0::UH0_Cons(v8, v9, v10, v11, v12, v13, v14) => {
                let v8: Rc<str> = v8;
                let v9: Rc<str> = v9;
                let v10: Rc<str> = v10;
                let v11: Rc<str> = v11;
                let v12: Rc<str> = v12;
                let v13: f64 = v13;
                let v14: Rc<UH0> = v14;
                let mut s: US6 = match &v7 {
                    US6::US6_None => {
                        let v16: bool = &*v12 == "RUNFASTW";
                        let v24: bool = if v16 {
                            let v17: bool = &*v0 == &*v8;
                            let v19: bool = if v17 {
                                let v18: bool = &*v1 == &*v9;
                                v18
                            } else {
                                false
                            };
                            let mut v21: bool = if v19 {
                                let v20: bool = &*v2 == &*v10;
                                v20
                            } else {
                                false
                            };
                            if v21 {
                                let v22: bool = &*v3 == &*v11;
                                v22
                            } else {
                                false
                            }
                        } else {
                            false
                        };
                        if v24 {
                            US6::US6_Some(v13)
                        } else {
                            US6::US6_None
                        }
                    }
                    US6::US6_Some(_) => {
                        v7
                    }
                };
                (v6, v7) = (v14, s);
                continue;
            }
            UH0::UH0_Nil => {
                return v7;
            }
        }
    }
}
fn method20(mut v0: Rc<str>, mut v1: Rc<str>, mut v2: Rc<str>, mut v3: Rc<UH0>, mut v4: Rc<UH0>, mut v5: Rc<UH3>) -> Rc<UH3> {
    loop {
        match Rc::unwrap_or_clone(v4) {
            UH0::UH0_Cons(v6, v7, v8, v9, v10, v11, v12) => {
                let mut v6: Rc<str> = v6;
                let v7: Rc<str> = v7;
                let v8: Rc<str> = v8;
                let v9: Rc<str> = v9;
                let v10: Rc<str> = v10;
                let v11: f64 = v11;
                let v12: Rc<UH0> = v12;
                let v13: bool = &*v10 == &*v2;
                let v17: bool = if v13 {
                    let v14: bool = &*v7 == &*v0;
                    if v14 {
                        let v15: bool = &*v8 == &*v1;
                        v15
                    } else {
                        false
                    }
                } else {
                    false
                };
                let s_v26: Rc<UH3> = if v17 {
                    let s_v18: US6 = US6::US6_None;
                    let v19: US6 = method21(v6, v7, v8, v9, &v10, v11, v3.clone(), s_v18);
                    match v19 {
                        US6::US6_None => {
                            v5
                        }
                        US6::US6_Some(t) => {
                            let mut t: f64 = t;
                            let mut v21: f64 = t / v11;
                            let v22: f64 = (v21).ln();
                            Rc::new(UH3::UH3_Cons(v22, v5))
                        }
                    }
                } else {
                    v5
                };
                (v4, v5) = (v12, s_v26);
                continue;
            }
            UH0::UH0_Nil => {
                return v5;
            }
        }
    }
}
fn method23(mut v0: Rc<str>, mut v1: Rc<str>, mut v2: Rc<str>, mut v3: Rc<str>, mut v4: &Rc<str>, mut v5: f64, mut v6: Rc<UH0>, mut v7: US6) -> US6 {
    loop {
        match Rc::unwrap_or_clone(v6) {
            UH0::UH0_Cons(v8, v9, v10, v11, v12, v13, v14) => {
                let v8: Rc<str> = v8;
                let v9: Rc<str> = v9;
                let v10: Rc<str> = v10;
                let v11: Rc<str> = v11;
                let v12: Rc<str> = v12;
                let v13: f64 = v13;
                let v14: Rc<UH0> = v14;
                let mut s: US6 = match &v7 {
                    US6::US6_None => {
                        let v16: bool = &*v12 == "RUNOMPW";
                        let v24: bool = if v16 {
                            let v17: bool = &*v0 == &*v8;
                            let v19: bool = if v17 {
                                let v18: bool = &*v1 == &*v9;
                                v18
                            } else {
                                false
                            };
                            let mut v21: bool = if v19 {
                                let v20: bool = &*v2 == &*v10;
                                v20
                            } else {
                                false
                            };
                            if v21 {
                                let v22: bool = &*v3 == &*v11;
                                v22
                            } else {
                                false
                            }
                        } else {
                            false
                        };
                        if v24 {
                            US6::US6_Some(v13)
                        } else {
                            US6::US6_None
                        }
                    }
                    US6::US6_Some(_) => {
                        v7
                    }
                };
                (v6, v7) = (v14, s);
                continue;
            }
            UH0::UH0_Nil => {
                return v7;
            }
        }
    }
}
fn method22(mut v0: Rc<str>, mut v1: Rc<str>, mut v2: Rc<str>, mut v3: Rc<UH0>, mut v4: Rc<UH0>, mut v5: Rc<UH3>) -> Rc<UH3> {
    loop {
        match Rc::unwrap_or_clone(v4) {
            UH0::UH0_Cons(v6, v7, v8, v9, v10, v11, v12) => {
                let mut v6: Rc<str> = v6;
                let v7: Rc<str> = v7;
                let v8: Rc<str> = v8;
                let v9: Rc<str> = v9;
                let v10: Rc<str> = v10;
                let v11: f64 = v11;
                let v12: Rc<UH0> = v12;
                let v13: bool = &*v10 == &*v2;
                let v17: bool = if v13 {
                    let v14: bool = &*v7 == &*v0;
                    if v14 {
                        let v15: bool = &*v8 == &*v1;
                        v15
                    } else {
                        false
                    }
                } else {
                    false
                };
                let s_v26: Rc<UH3> = if v17 {
                    let s_v18: US6 = US6::US6_None;
                    let v19: US6 = method23(v6, v7, v8, v9, &v10, v11, v3.clone(), s_v18);
                    match v19 {
                        US6::US6_None => {
                            v5
                        }
                        US6::US6_Some(t) => {
                            let mut t: f64 = t;
                            let mut v21: f64 = t / v11;
                            let v22: f64 = (v21).ln();
                            Rc::new(UH3::UH3_Cons(v22, v5))
                        }
                    }
                } else {
                    v5
                };
                (v4, v5) = (v12, s_v26);
                continue;
            }
            UH0::UH0_Nil => {
                return v5;
            }
        }
    }
}
fn method25(mut v0: Rc<str>, mut v1: Rc<str>, mut v2: Rc<str>, mut v3: Rc<str>, mut v4: &Rc<str>, mut v5: f64, mut v6: Rc<UH0>, mut v7: US6) -> US6 {
    loop {
        match Rc::unwrap_or_clone(v6) {
            UH0::UH0_Cons(v8, v9, v10, v11, v12, v13, v14) => {
                let v8: Rc<str> = v8;
                let v9: Rc<str> = v9;
                let v10: Rc<str> = v10;
                let v11: Rc<str> = v11;
                let v12: Rc<str> = v12;
                let v13: f64 = v13;
                let v14: Rc<UH0> = v14;
                let mut s: US6 = match &v7 {
                    US6::US6_None => {
                        let v16: bool = &*v12 == "MOJO";
                        let v24: bool = if v16 {
                            let v17: bool = &*v0 == &*v8;
                            let v19: bool = if v17 {
                                let v18: bool = &*v1 == &*v9;
                                v18
                            } else {
                                false
                            };
                            let mut v21: bool = if v19 {
                                let v20: bool = &*v2 == &*v10;
                                v20
                            } else {
                                false
                            };
                            if v21 {
                                let v22: bool = &*v3 == &*v11;
                                v22
                            } else {
                                false
                            }
                        } else {
                            false
                        };
                        if v24 {
                            US6::US6_Some(v13)
                        } else {
                            US6::US6_None
                        }
                    }
                    US6::US6_Some(_) => {
                        v7
                    }
                };
                (v6, v7) = (v14, s);
                continue;
            }
            UH0::UH0_Nil => {
                return v7;
            }
        }
    }
}
fn method24(mut v0: Rc<str>, mut v1: Rc<str>, mut v2: Rc<str>, mut v3: Rc<UH0>, mut v4: Rc<UH0>, mut v5: Rc<UH3>) -> Rc<UH3> {
    loop {
        match Rc::unwrap_or_clone(v4) {
            UH0::UH0_Cons(v6, v7, v8, v9, v10, v11, v12) => {
                let mut v6: Rc<str> = v6;
                let v7: Rc<str> = v7;
                let v8: Rc<str> = v8;
                let v9: Rc<str> = v9;
                let v10: Rc<str> = v10;
                let v11: f64 = v11;
                let v12: Rc<UH0> = v12;
                let v13: bool = &*v10 == &*v2;
                let v17: bool = if v13 {
                    let v14: bool = &*v7 == &*v0;
                    if v14 {
                        let v15: bool = &*v8 == &*v1;
                        v15
                    } else {
                        false
                    }
                } else {
                    false
                };
                let s_v26: Rc<UH3> = if v17 {
                    let s_v18: US6 = US6::US6_None;
                    let v19: US6 = method25(v6, v7, v8, v9, &v10, v11, v3.clone(), s_v18);
                    match v19 {
                        US6::US6_None => {
                            v5
                        }
                        US6::US6_Some(t) => {
                            let mut t: f64 = t;
                            let mut v21: f64 = t / v11;
                            let v22: f64 = (v21).ln();
                            Rc::new(UH3::UH3_Cons(v22, v5))
                        }
                    }
                } else {
                    v5
                };
                (v4, v5) = (v12, s_v26);
                continue;
            }
            UH0::UH0_Nil => {
                return v5;
            }
        }
    }
}
fn method26(mut v0: Rc<UH4>, mut v1: Rc<UH4>) -> Rc<UH4> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH4::UH4_Cons(v2, v3) => {
                let v2: Rc<str> = v2;
                let v3: Rc<UH4> = v3;
                let mut s: Rc<UH4> = Rc::new(UH4::UH4_Cons(v2, v1));
                (v0, v1) = (v3, s);
                continue;
            }
            UH4::UH4_Nil => {
                return v1;
            }
        }
    }
}
fn method27(mut v0: Rc<UH4>, mut v1: Rc<UH4>) -> Rc<UH4> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH4::UH4_Cons(v2, v3) => {
                let v2: Rc<str> = v2;
                let v3: Rc<UH4> = v3;
                let mut s: Rc<UH4> = Rc::new(UH4::UH4_Cons(v2, v1));
                (v0, v1) = (v3, s);
                continue;
            }
            UH4::UH4_Nil => {
                return v1;
            }
        }
    }
}
fn walsh_from_30(mut x: f64, mut v1: Rc<UH3>, mut v2: Rc<UH3>) -> Rc<UH3> {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH3::UH3_Cons(v3, rest) => {
                let v3: f64 = v3;
                let mut rest: Rc<UH3> = rest;
                let v5: f64 = x + v3;
                let mut v6: f64 = v5 / 2.0f64;
                let mut acc: Rc<UH3> = Rc::new(UH3::UH3_Cons(v6, v2));
                (v1, v2) = (rest, acc);
                continue;
            }
            UH3::UH3_Nil => {
                return v2;
            }
        }
    }
}
fn walsh_all_29(mut rest: Rc<UH3>, mut acc_v1: Rc<UH3>) -> Rc<UH3> {
    loop {
        match &*rest {
            UH3::UH3_Cons(x, xs) => {
                let mut x: f64 = *x;
                let mut xs: Rc<UH3> = xs.clone();
                let acc_v4: Rc<UH3> = walsh_from_30(x, rest, acc_v1);
                (rest, acc_v1) = (xs, acc_v4);
                continue;
            }
            UH3::UH3_Nil => {
                return acc_v1;
            }
        }
    }
}
fn method31(mut v0: Rc<UH3>, mut v1: f64) -> f64 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH3::UH3_Cons(v2, v3) => {
                let v2: f64 = v2;
                let v3: Rc<UH3> = v3;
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
            UH3::UH3_Nil => {
                return v1;
            }
        }
    }
}
fn method28(mut v0: Rc<str>, mut v1: Rc<str>, mut v2: Rc<str>, mut v3: f64, mut v4: Rc<UH0>, mut v5: Rc<UH4>, mut v6: Rc<UH5>) -> Rc<UH5> {
    loop {
        match Rc::unwrap_or_clone(v5) {
            UH4::UH4_Cons(b_v7, v8) => {
                let b_v7: Rc<str> = b_v7;
                let v8: Rc<UH4> = v8;
                let s_v9: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
                let v10: Rc<UH3> = method11(v0.clone(), v1.clone(), v2.clone(), b_v7.clone(), v4.clone(), v4.clone(), s_v9);
                let s_v11: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
                let xs_v12: Rc<UH3> = method13(v10, s_v11);
                let s_v13: i32 = 0i32;
                let mut n: i32 = method16(xs_v12.clone(), s_v13);
                let mut nf: f64 = (n as f64);
                let mut acc: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
                let v17: Rc<UH3> = walsh_all_29(xs_v12, acc);
                let s_v18: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
                let xs_v19: Rc<UH3> = method17(v17, s_v18);
                let v20: f64 = nf + 1.0f64;
                let mut v21: f64 = nf * v20;
                let v22: f64 = v21 / 4.0f64;
                let v23: f64 = 2.0f64 * nf;
                let v24: f64 = v23 + 1.0f64;
                let v25: f64 = v21 * v24;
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
                let mut plus: f64 = method31(xs_v19.clone(), s_v33);
                let v35: f64 = plus - v22;
                let t_v36: f64 = v35 / v27;
                let s_v37: i32 = 0i32;
                let mut m: i32 = method16(xs_v19.clone(), s_v37);
                let v39: i32 = m.wrapping_rem(2i32);
                let v40: bool = v39 == 1i32;
                let t_v49: f64 = if v40 {
                    let index_v41: i32 = m.wrapping_div(2i32);
                    nth_19(index_v41, xs_v19.clone())
                } else {
                    let index_v43: i32 = m.wrapping_div(2i32);
                    let index_v44: i32 = index_v43.wrapping_sub(1i32);
                    let v45: f64 = nth_19(index_v44, xs_v19.clone());
                    let v46: f64 = nth_19(index_v43, xs_v19.clone());
                    let v47: f64 = v45 + v46;
                    let v48: f64 = v47 / 2.0f64;
                    v48
                };
                let t_v50: f64 = nth_19(k, xs_v19.clone());
                let s_v51: i32 = 0i32;
                let v52: i32 = method16(xs_v19.clone(), s_v51);
                let v53: i32 = v52.wrapping_sub(1i32);
                let index_v54: i32 = v53.wrapping_sub(k);
                let t_v55: f64 = nth_19(index_v54, xs_v19);
                let v56: bool = n < 36i32;
                let mut v: US5 = if v56 {
                    US5::US5_Void
                } else {
                    let v58: bool = t_v36 >= 2.326f64;
                    let v60: bool = if v58 {
                        let v59: bool = t_v50 >= v3;
                        v59
                    } else {
                        false
                    };
                    if v60 {
                        US5::US5_Won
                    } else {
                        let v62: bool = t_v55 < 0.0f64;
                        if v62 {
                            US5::US5_Lost
                        } else {
                            US5::US5_Tie
                        }
                    }
                };
                let v68: f64 = t_v36 * 100.0f64;
                let mut z100: i32 = (v68 as i32);
                let b_v72: Rc<str> = format_real_2(n);
                let b_v75: Rc<str> = format_real_2(z100);
                let a_v77: Rc<str> = string_concat(&["  vs ", &*b_v7, ": n=", &*b_v72, " z*100=", &*b_v75, " hl="]);
                let v78: f64 = (t_v49).exp();
                let v79: f64 = v78 - 1.0f64;
                let v80: f64 = -(v79);
                let mut v81: bool = v79 >= v80;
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
                let b_v91: Rc<str> = format_real_2(x_v90);
                let x_v94: i32 = tenths_v85.wrapping_rem(10i32);
                let b_v95: Rc<str> = format_real_2(x_v94);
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
                let b_v113: Rc<str> = format_real_2(x_v112);
                let x_v116: i32 = tenths_v107.wrapping_rem(10i32);
                let b_v117: Rc<str> = format_real_2(x_v116);
                let a_v121: Rc<str> = string_concat(&[&*a_v99, &*a_v111, &*b_v113, ".", &*b_v117, "%, "]);
                let v122: f64 = (t_v55).exp();
                let v123: f64 = v122 - 1.0f64;
                let v124: f64 = -(v123);
                let v125: bool = v123 >= v124;
                let mut v126: f64 = if v125 {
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
                let b_v135: Rc<str> = format_real_2(x_v134);
                let x_v138: i32 = tenths_v129.wrapping_rem(10i32);
                let b_v139: Rc<str> = format_real_2(x_v138);
                let a_v143: Rc<str> = string_concat(&[&*a_v121, &*a_v133, &*b_v135, ".", &*b_v139, "%] -> "]);
                let b_v151: Rc<str> = match &v {
                    US5::US5_Lost => {
                        let v146: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("LOST"); } LIT.with(|lit| lit.clone()) };
                        v146
                    }
                    US5::US5_Tie => {
                        let v145: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIE"); } LIT.with(|lit| lit.clone()) };
                        v145
                    }
                    US5::US5_Void => {
                        let v147: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("VOID"); } LIT.with(|lit| lit.clone()) };
                        v147
                    }
                    US5::US5_Won => {
                        let v144: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("WON"); } LIT.with(|lit| lit.clone()) };
                        v144
                    }
                };
                let v152: Rc<str> = string_concat(&[&*a_v143, &*b_v151]);
                let s_v153: Rc<UH5> = Rc::new(UH5::UH5_Cons(v, v152, v6));
                (v5, v6) = (v8, s_v153);
                continue;
            }
            UH4::UH4_Nil => {
                return v6;
            }
        }
    }
}
fn method32(mut v0: Rc<str>, mut v1: Rc<str>, mut v2: Rc<str>, mut v3: Rc<UH0>, mut v4: Rc<UH3>) -> Rc<UH3> {
    loop {
        match Rc::unwrap_or_clone(v3) {
            UH0::UH0_Cons(_, v6, v7, _, v9, v10, v11) => {
                let mut v6: Rc<str> = v6;
                let v7: Rc<str> = v7;
                let v9: Rc<str> = v9;
                let v10: f64 = v10;
                let v11: Rc<UH0> = v11;
                let v12: bool = &*v9 == &*v2;
                let v16: bool = if v12 {
                    let v13: bool = &*v6 == &*v0;
                    if v13 {
                        let v14: bool = &*v7 == &*v1;
                        v14
                    } else {
                        false
                    }
                } else {
                    false
                };
                let mut s: Rc<UH3> = if v16 {
                    Rc::new(UH3::UH3_Cons(v10, v4))
                } else {
                    v4
                };
                (v3, v4) = (v11, s);
                continue;
            }
            UH0::UH0_Nil => {
                return v4;
            }
        }
    }
}
fn method34(mut v0: Rc<str>, mut v1: Rc<UH4>) -> bool {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH4::UH4_Cons(v2, v3) => {
                let v2: Rc<str> = v2;
                let v3: Rc<UH4> = v3;
                let v4: bool = &*v2 == &*v0;
                if v4 {
                    return true;
                } else {
                    v1 = v3;
                    continue;
                }
            }
            UH4::UH4_Nil => {
                return false;
            }
        }
    }
}
fn method33(mut v0: Rc<str>, mut v1: Rc<str>, mut v2: Rc<str>, mut v3: Rc<UH0>, mut v4: Rc<UH4>) -> Rc<UH4> {
    loop {
        match Rc::unwrap_or_clone(v3) {
            UH0::UH0_Cons(v5, v6, v7, _, v9, _, v11) => {
                let v5: Rc<str> = v5;
                let mut v6: Rc<str> = v6;
                let v7: Rc<str> = v7;
                let v9: Rc<str> = v9;
                let v11: Rc<UH0> = v11;
                let v12: bool = &*v9 == &*v2;
                let v16: bool = if v12 {
                    let v13: bool = &*v6 == &*v0;
                    if v13 {
                        let v14: bool = &*v7 == &*v1;
                        v14
                    } else {
                        false
                    }
                } else {
                    false
                };
                let mut s: Rc<UH4> = if v16 {
                    let v17: bool = method34(v5.clone(), v4.clone());
                    if v17 {
                        v4
                    } else {
                        Rc::new(UH4::UH4_Cons(v5, v4))
                    }
                } else {
                    v4
                };
                (v3, v4) = (v11, s);
                continue;
            }
            UH0::UH0_Nil => {
                return v4;
            }
        }
    }
}
fn method35(mut v0: Rc<UH4>, mut v1: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH4::UH4_Cons(_, v3) => {
                let v3: Rc<UH4> = v3;
                let mut s: i32 = v1.wrapping_add(1i32);
                (v0, v1) = (v3, s);
                continue;
            }
            UH4::UH4_Nil => {
                return v1;
            }
        }
    }
}
fn method36(mut v0: Rc<UH5>, mut v1: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH5::UH5_Cons(_, _, v4) => {
                let v4: Rc<UH5> = v4;
                let mut s: i32 = v1.wrapping_add(1i32);
                (v0, v1) = (v4, s);
                continue;
            }
            UH5::UH5_Nil => {
                return v1;
            }
        }
    }
}
fn method37(mut v0: Rc<UH5>, mut v1: US5) -> US5 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH5::UH5_Cons(v2, _, v4) => {
                let v2: US5 = v2;
                let v4: Rc<UH5> = v4;
                let mut s: US5 = match &v1 {
                    US5::US5_Lost => {
                        US5::US5_Lost
                    }
                    _ => {
                        match &v2 {
                            US5::US5_Lost => {
                                US5::US5_Lost
                            }
                            _ => {
                                match &v1 {
                                    US5::US5_Void => {
                                        US5::US5_Void
                                    }
                                    _ => {
                                        match &v2 {
                                            US5::US5_Void => {
                                                US5::US5_Void
                                            }
                                            _ => {
                                                match v1 {
                                                    US5::US5_Tie => {
                                                        US5::US5_Tie
                                                    }
                                                    _ => {
                                                        match v2 {
                                                            US5::US5_Tie => {
                                                                US5::US5_Tie
                                                            }
                                                            _ => {
                                                                US5::US5_Won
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
            UH5::UH5_Nil => {
                return v1;
            }
        }
    }
}
fn method38(mut v0: Rc<UH5>, mut v1: Rc<UH5>) -> Rc<UH5> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH5::UH5_Cons(v2, v3, v4) => {
                let v2: US5 = v2;
                let v3: Rc<str> = v3;
                let v4: Rc<UH5> = v4;
                let mut s: Rc<UH5> = Rc::new(UH5::UH5_Cons(v2, v3, v1));
                (v0, v1) = (v4, s);
                continue;
            }
            UH5::UH5_Nil => {
                return v1;
            }
        }
    }
}
fn method39(mut v0: Rc<UH5>, mut v1: Rc<UH4>) -> Rc<UH4> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH5::UH5_Cons(_, v3, v4) => {
                let v3: Rc<str> = v3;
                let v4: Rc<UH5> = v4;
                let mut s: Rc<UH4> = Rc::new(UH4::UH4_Cons(v3, v1));
                (v0, v1) = (v4, s);
                continue;
            }
            UH5::UH5_Nil => {
                return v1;
            }
        }
    }
}
fn method40(mut v0: Option<i32>) -> Option<i32> {
    v0
}
fn closure0() -> Rc<dyn Fn((i32)) -> US9> {
    thread_local!{ static CLOSURE: Rc<dyn Fn((i32)) -> US9> = Rc::new(move |mut v0: (i32)| -> US9 {
        let mut v1: i32 = (v0);
        US9::US9_Some(v1)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn method10(mut v0: Rc<UH0>, mut v1: Rc<UH1>, mut v2: Rc<UH2>) -> Rc<UH2> {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH1::UH1_Cons(v3, backend_v4, a_v5, v6) => {
                let v3: Rc<str> = v3;
                let backend_v4: Rc<str> = backend_v4;
                let a_v5: Rc<str> = a_v5;
                let mut v6: Rc<UH1> = v6;
                let b_v7: Rc<str> = string_concat(&[&*a_v5, ".aa"]);
                let s_v8: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
                let v9: Rc<UH3> = method11(v3.clone(), backend_v4.clone(), a_v5.clone(), b_v7.clone(), v0.clone(), v0.clone(), s_v8);
                let s_v10: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
                let v11: Rc<UH3> = method13(v9, s_v10);
                let s_v12: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
                let v13: Rc<UH3> = method14(v11, s_v12);
                let s_v14: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
                let mut d: Rc<UH3> = method15(v13, s_v14);
                let s_v16: i32 = 0i32;
                let v17: i32 = method16(d.clone(), s_v16);
                let v18: bool = v17 == 0i32;
                let mut v36: US6 = if v18 {
                    US6::US6_None
                } else {
                    let s_v20: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
                    let xs_v21: Rc<UH3> = method17(d, s_v20);
                    let s_v22: i32 = 0i32;
                    let m_v23: i32 = method16(xs_v21.clone(), s_v22);
                    let v24: i32 = m_v23.wrapping_rem(2i32);
                    let v25: bool = v24 == 1i32;
                    let v34: f64 = if v25 {
                        let index_v26: i32 = m_v23.wrapping_div(2i32);
                        nth_19(index_v26, xs_v21)
                    } else {
                        let index_v28: i32 = m_v23.wrapping_div(2i32);
                        let index_v29: i32 = index_v28.wrapping_sub(1i32);
                        let v30: f64 = nth_19(index_v29, xs_v21.clone());
                        let v31: f64 = nth_19(index_v28, xs_v21);
                        let v32: f64 = v30 + v31;
                        let v33: f64 = v32 / 2.0f64;
                        v33
                    };
                    US6::US6_Some(v34)
                };
                let (mut v341, mut v342): (US5, Rc<UH4>) = match v36 {
                    US6::US6_None => {
                        let v37: Rc<str> = string_concat(&["  VOID: no A/A twin rows for ", &*b_v7]);
                        let v38: US5 = US5::US5_Void;
                        let v39: Rc<UH4> = { thread_local!{ static CASE: Rc<UH4> = Rc::new(UH4::UH4_Nil); } CASE.with(|case| case.clone()) };
                        let v40: Rc<UH4> = Rc::new(UH4::UH4_Cons(v37, v39));
                        (v38, v40)
                    }
                    US6::US6_Some(aa) => {
                        let mut aa: f64 = aa;
                        let v42: f64 = 2.0f64 * aa;
                        let v43: bool = 0.02955880224154443f64 >= v42;
                        let v44: f64 = if v43 {
                            0.02955880224154443f64
                        } else {
                            v42
                        };
                        let s_v45: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
                        let v46: Rc<UH3> = method20(v3.clone(), backend_v4.clone(), a_v5.clone(), v0.clone(), v0.clone(), s_v45);
                        let s_v47: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
                        let v48: Rc<UH3> = method13(v46, s_v47);
                        let s_v49: i32 = 0i32;
                        let v50: i32 = method16(v48, s_v49);
                        let mut v51: bool = v50 > 0i32;
                        let v56: Rc<UH4> = if v51 {
                            let v52: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("RUNFASTW"); } LIT.with(|lit| lit.clone()) };
                            let v53: Rc<UH4> = { thread_local!{ static CASE: Rc<UH4> = Rc::new(UH4::UH4_Nil); } CASE.with(|case| case.clone()) };
                            Rc::new(UH4::UH4_Cons(v52, v53))
                        } else {
                            { thread_local!{ static CASE: Rc<UH4> = Rc::new(UH4::UH4_Nil); } CASE.with(|case| case.clone()) }
                        };
                        let s_v57: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
                        let v58: Rc<UH3> = method22(v3.clone(), backend_v4.clone(), a_v5.clone(), v0.clone(), v0.clone(), s_v57);
                        let s_v59: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
                        let v60: Rc<UH3> = method13(v58, s_v59);
                        let s_v61: i32 = 0i32;
                        let v62: i32 = method16(v60, s_v61);
                        let v63: bool = v62 > 0i32;
                        let mut v66: Rc<UH4> = if v63 {
                            let v64: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("RUNOMPW"); } LIT.with(|lit| lit.clone()) };
                            Rc::new(UH4::UH4_Cons(v64, v56))
                        } else {
                            v56
                        };
                        let s_v67: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
                        let v68: Rc<UH3> = method24(v3.clone(), backend_v4.clone(), a_v5.clone(), v0.clone(), v0.clone(), s_v67);
                        let s_v69: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
                        let v70: Rc<UH3> = method13(v68, s_v69);
                        let s_v71: i32 = 0i32;
                        let v72: i32 = method16(v70, s_v71);
                        let v73: bool = v72 > 0i32;
                        let v76: Rc<UH4> = if v73 {
                            let v74: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("MOJO"); } LIT.with(|lit| lit.clone()) };
                            Rc::new(UH4::UH4_Cons(v74, v66))
                        } else {
                            v66
                        };
                        let s_v77: Rc<UH4> = { thread_local!{ static CASE: Rc<UH4> = Rc::new(UH4::UH4_Nil); } CASE.with(|case| case.clone()) };
                        let v78: Rc<UH4> = method26(v76, s_v77);
                        let s_v79: Rc<UH4> = { thread_local!{ static CASE: Rc<UH4> = Rc::new(UH4::UH4_Nil); } CASE.with(|case| case.clone()) };
                        let v80: Rc<UH4> = method27(v78, s_v79);
                        let s_v81: Rc<UH5> = { thread_local!{ static CASE: Rc<UH5> = Rc::new(UH5::UH5_Nil); } CASE.with(|case| case.clone()) };
                        let mut refs: Rc<UH5> = method28(v3.clone(), backend_v4.clone(), a_v5.clone(), v44, v0.clone(), v80, s_v81);
                        let v83: bool = "s15M" == &*v3;
                        let v85: bool = if v83 {
                            let v84: bool = "1" == &*backend_v4;
                            v84
                        } else {
                            false
                        };
                        let v90: US7 = if v85 {
                            let v86: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("s15M"); } LIT.with(|lit| lit.clone()) };
                            let v87: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("1"); } LIT.with(|lit| lit.clone()) };
                            US7::US7_Some(v86, v87, 60816028.0f64, 14.85f64, 0.5f64, 256.0f64)
                        } else {
                            US7::US7_None
                        };
                        let v92: bool = if v83 {
                            let v91: bool = "4" == &*backend_v4;
                            v91
                        } else {
                            false
                        };
                        let mut v96: US7 = if v92 {
                            let v93: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("s15M"); } LIT.with(|lit| lit.clone()) };
                            let v94: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("4"); } LIT.with(|lit| lit.clone()) };
                            US7::US7_Some(v93, v94, 60816028.0f64, 10.29f64, 0.5f64, 256.0f64)
                        } else {
                            v90
                        };
                        let v97: bool = "s42M" == &*v3;
                        let v99: bool = if v97 {
                            let v98: bool = "1" == &*backend_v4;
                            v98
                        } else {
                            false
                        };
                        let v103: US7 = if v99 {
                            let v100: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("s42M"); } LIT.with(|lit| lit.clone()) };
                            let v101: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("1"); } LIT.with(|lit| lit.clone()) };
                            US7::US7_Some(v100, v101, 167020572.0f64, 12.95f64, 0.5f64, 256.0f64)
                        } else {
                            v96
                        };
                        let v105: bool = if v97 {
                            let v104: bool = "4" == &*backend_v4;
                            v104
                        } else {
                            false
                        };
                        let v109: US7 = if v105 {
                            let v106: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("s42M"); } LIT.with(|lit| lit.clone()) };
                            let v107: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("4"); } LIT.with(|lit| lit.clone()) };
                            US7::US7_Some(v106, v107, 167020572.0f64, 15.67f64, 0.5f64, 256.0f64)
                        } else {
                            v103
                        };
                        let v110: bool = "s110M" == &*v3;
                        let v112: bool = if v110 {
                            let mut v111: bool = "1" == &*backend_v4;
                            v111
                        } else {
                            false
                        };
                        let v116: US7 = if v112 {
                            let v113: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("s110M"); } LIT.with(|lit| lit.clone()) };
                            let v114: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("1"); } LIT.with(|lit| lit.clone()) };
                            US7::US7_Some(v113, v114, 438381596.0f64, 13.01f64, 0.5f64, 256.0f64)
                        } else {
                            v109
                        };
                        let v118: bool = if v110 {
                            let v117: bool = "4" == &*backend_v4;
                            v117
                        } else {
                            false
                        };
                        let v122: US7 = if v118 {
                            let v119: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("s110M"); } LIT.with(|lit| lit.clone()) };
                            let v120: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("4"); } LIT.with(|lit| lit.clone()) };
                            US7::US7_Some(v119, v120, 438381596.0f64, 47.38f64, 0.5f64, 256.0f64)
                        } else {
                            v116
                        };
                        let v124: bool = if v83 {
                            let v123: bool = "1" == &*backend_v4;
                            v123
                        } else {
                            false
                        };
                        let v128: US7 = if v124 {
                            let v125: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("s15M"); } LIT.with(|lit| lit.clone()) };
                            let mut v126: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("1"); } LIT.with(|lit| lit.clone()) };
                            US7::US7_Some(v125, v126, 60816028.0f64, 13.4f64, 0.5f64, 256.0f64)
                        } else {
                            v122
                        };
                        let v130: bool = if v83 {
                            let v129: bool = "4" == &*backend_v4;
                            v129
                        } else {
                            false
                        };
                        let v134: US7 = if v130 {
                            let v131: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("s15M"); } LIT.with(|lit| lit.clone()) };
                            let v132: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("4"); } LIT.with(|lit| lit.clone()) };
                            US7::US7_Some(v131, v132, 60816028.0f64, 52.56f64, 0.5f64, 256.0f64)
                        } else {
                            v128
                        };
                        let v136: bool = if v97 {
                            let v135: bool = "1" == &*backend_v4;
                            v135
                        } else {
                            false
                        };
                        let v140: US7 = if v136 {
                            let v137: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("s42M"); } LIT.with(|lit| lit.clone()) };
                            let v138: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("1"); } LIT.with(|lit| lit.clone()) };
                            US7::US7_Some(v137, v138, 167020572.0f64, 13.46f64, 0.5f64, 256.0f64)
                        } else {
                            v134
                        };
                        let v142: bool = if v97 {
                            let mut v141: bool = "4" == &*backend_v4;
                            v141
                        } else {
                            false
                        };
                        let v146: US7 = if v142 {
                            let v143: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("s42M"); } LIT.with(|lit| lit.clone()) };
                            let v144: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("4"); } LIT.with(|lit| lit.clone()) };
                            US7::US7_Some(v143, v144, 167020572.0f64, 49.0f64, 0.5f64, 256.0f64)
                        } else {
                            v140
                        };
                        let v148: bool = if v110 {
                            let v147: bool = "1" == &*backend_v4;
                            v147
                        } else {
                            false
                        };
                        let v152: US7 = if v148 {
                            let v149: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("s110M"); } LIT.with(|lit| lit.clone()) };
                            let v150: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("1"); } LIT.with(|lit| lit.clone()) };
                            US7::US7_Some(v149, v150, 438381596.0f64, 12.86f64, 0.5f64, 256.0f64)
                        } else {
                            v146
                        };
                        let v154: bool = if v110 {
                            let v153: bool = "4" == &*backend_v4;
                            v153
                        } else {
                            false
                        };
                        let v158: US7 = if v154 {
                            let v155: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("s110M"); } LIT.with(|lit| lit.clone()) };
                            let mut v156: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("4"); } LIT.with(|lit| lit.clone()) };
                            US7::US7_Some(v155, v156, 438381596.0f64, 47.41f64, 0.5f64, 256.0f64)
                        } else {
                            v152
                        };
                        let v160: bool = if v83 {
                            let v159: bool = "1" == &*backend_v4;
                            v159
                        } else {
                            false
                        };
                        let v164: US7 = if v160 {
                            let v161: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("s15M"); } LIT.with(|lit| lit.clone()) };
                            let v162: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("1"); } LIT.with(|lit| lit.clone()) };
                            US7::US7_Some(v161, v162, 60816028.0f64, 13.24f64, 0.5f64, 256.0f64)
                        } else {
                            v158
                        };
                        let v166: bool = if v83 {
                            let v165: bool = "4" == &*backend_v4;
                            v165
                        } else {
                            false
                        };
                        let v170: US7 = if v166 {
                            let v167: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("s15M"); } LIT.with(|lit| lit.clone()) };
                            let v168: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("4"); } LIT.with(|lit| lit.clone()) };
                            US7::US7_Some(v167, v168, 60816028.0f64, 45.59f64, 0.5f64, 256.0f64)
                        } else {
                            v164
                        };
                        let v172: bool = if v97 {
                            let mut v171: bool = "1" == &*backend_v4;
                            v171
                        } else {
                            false
                        };
                        let v176: US7 = if v172 {
                            let v173: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("s42M"); } LIT.with(|lit| lit.clone()) };
                            let v174: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("1"); } LIT.with(|lit| lit.clone()) };
                            US7::US7_Some(v173, v174, 167020572.0f64, 11.68f64, 0.5f64, 256.0f64)
                        } else {
                            v170
                        };
                        let v178: bool = if v97 {
                            let v177: bool = "4" == &*backend_v4;
                            v177
                        } else {
                            false
                        };
                        let v182: US7 = if v178 {
                            let v179: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("s42M"); } LIT.with(|lit| lit.clone()) };
                            let v180: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("4"); } LIT.with(|lit| lit.clone()) };
                            US7::US7_Some(v179, v180, 167020572.0f64, 42.18f64, 0.5f64, 256.0f64)
                        } else {
                            v176
                        };
                        let v184: bool = if v110 {
                            let v183: bool = "1" == &*backend_v4;
                            v183
                        } else {
                            false
                        };
                        let v188: US7 = if v184 {
                            let v185: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("s110M"); } LIT.with(|lit| lit.clone()) };
                            let mut v186: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("1"); } LIT.with(|lit| lit.clone()) };
                            US7::US7_Some(v185, v186, 438381596.0f64, 13.21f64, 0.5f64, 256.0f64)
                        } else {
                            v182
                        };
                        let v190: bool = if v110 {
                            let v189: bool = "4" == &*backend_v4;
                            v189
                        } else {
                            false
                        };
                        let v194: US7 = if v190 {
                            let v191: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("s110M"); } LIT.with(|lit| lit.clone()) };
                            let v192: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("4"); } LIT.with(|lit| lit.clone()) };
                            US7::US7_Some(v191, v192, 438381596.0f64, 46.49f64, 0.5f64, 256.0f64)
                        } else {
                            v188
                        };
                        let (mut v268, mut v269): (US5, Rc<str>) = match v194 {
                            US7::US7_None => {
                                let v195: US5 = US5::US5_Void;
                                let v196: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("  VOID: no roofline row (rule part 6) for this cell"); } LIT.with(|lit| lit.clone()) };
                                (v195, v196)
                            }
                            US7::US7_Some(_, _, r_v199, r_v200, r_v201, r_v202) => {
                                let r_v199: f64 = r_v199;
                                let r_v200: f64 = r_v200;
                                let r_v201: f64 = r_v201;
                                let r_v202: f64 = r_v202;
                                let v203: f64 = r_v202 * 1000.0f64;
                                let s_v204: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
                                let v205: Rc<UH3> = method32(v3.clone(), backend_v4.clone(), a_v5.clone(), v0.clone(), s_v204);
                                let s_v206: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
                                let xs_v207: Rc<UH3> = method17(v205, s_v206);
                                let s_v208: i32 = 0i32;
                                let m_v209: i32 = method16(xs_v207.clone(), s_v208);
                                let v210: i32 = m_v209.wrapping_rem(2i32);
                                let v211: bool = v210 == 1i32;
                                let v220: f64 = if v211 {
                                    let index_v212: i32 = m_v209.wrapping_div(2i32);
                                    nth_19(index_v212, xs_v207)
                                } else {
                                    let index_v214: i32 = m_v209.wrapping_div(2i32);
                                    let index_v215: i32 = index_v214.wrapping_sub(1i32);
                                    let mut v216: f64 = nth_19(index_v215, xs_v207.clone());
                                    let v217: f64 = nth_19(index_v214, xs_v207);
                                    let v218: f64 = v216 + v217;
                                    let v219: f64 = v218 / 2.0f64;
                                    v219
                                };
                                let mut tok_s: f64 = v203 / v220;
                                let v222: f64 = r_v201 * r_v200;
                                let v223: f64 = v222 * 1000000000.0f64;
                                let mut target: f64 = v223 / r_v199;
                                let v225: bool = tok_s >= target;
                                let mut v: US5 = if v225 {
                                    US5::US5_Won
                                } else {
                                    US5::US5_Tie
                                };
                                let x_v229: i32 = (tok_s as i32);
                                let x_v230: i32 = (target as i32);
                                let mut v231: f64 = -(r_v201);
                                let v232: bool = r_v201 >= v231;
                                let v233: f64 = if v232 {
                                    r_v201
                                } else {
                                    v231
                                };
                                let v234: f64 = v233 * 1000.0f64;
                                let v235: f64 = v234 + 0.5f64;
                                let tenths_v236: i32 = (v235 as i32);
                                let v237: bool = r_v201 < 0.0f64;
                                let a_v240: Rc<str> = if v237 {
                                    let v238: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
                                    v238
                                } else {
                                    let v239: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("+"); } LIT.with(|lit| lit.clone()) };
                                    v239
                                };
                                let x_v241: i32 = tenths_v236.wrapping_div(10i32);
                                let b_v242: Rc<str> = format_real_2(x_v241);
                                let x_v245: i32 = tenths_v236.wrapping_rem(10i32);
                                let b_v246: Rc<str> = format_real_2(x_v245);
                                let a_v250: Rc<str> = string_concat(&[" needed (", &*a_v240, &*b_v242, ".", &*b_v246, "% of measured bandwidth) -> "]);
                                let b_v258: Rc<str> = match &v {
                                    US5::US5_Lost => {
                                        let v253: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("LOST"); } LIT.with(|lit| lit.clone()) };
                                        v253
                                    }
                                    US5::US5_Tie => {
                                        let v252: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIE"); } LIT.with(|lit| lit.clone()) };
                                        v252
                                    }
                                    US5::US5_Void => {
                                        let v254: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("VOID"); } LIT.with(|lit| lit.clone()) };
                                        v254
                                    }
                                    US5::US5_Won => {
                                        let v251: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("WON"); } LIT.with(|lit| lit.clone()) };
                                        v251
                                    }
                                };
                                let b_v260: Rc<str> = format_real_2(x_v229);
                                let b_v263: Rc<str> = format_real_2(x_v230);
                                let v265: Rc<str> = string_concat(&["  roofline: ", &*b_v260, " tok/s vs ", &*b_v263, &*a_v250, &*b_v258]);
                                (v, v265)
                            }
                        };
                        let s_v270: Rc<UH4> = { thread_local!{ static CASE: Rc<UH4> = Rc::new(UH4::UH4_Nil); } CASE.with(|case| case.clone()) };
                        let v271: Rc<UH4> = method33(v3.clone(), backend_v4.clone(), a_v5.clone(), v0.clone(), s_v270);
                        let s_v272: i32 = 0i32;
                        let v273: i32 = method35(v271, s_v272);
                        let v274: bool = v273 < 3i32;
                        let v278: bool = if v274 {
                            true
                        } else {
                            let s_v275: i32 = 0i32;
                            let mut v276: i32 = method36(refs.clone(), s_v275);
                            let v277: bool = v276 == 0i32;
                            v277
                        };
                        let s_v280: US5 = if v278 {
                            US5::US5_Void
                        } else {
                            v268
                        };
                        let v281: US5 = method37(refs.clone(), s_v280);
                        let s_v282: Rc<UH4> = { thread_local!{ static CASE: Rc<UH4> = Rc::new(UH4::UH4_Nil); } CASE.with(|case| case.clone()) };
                        let v283: Rc<UH4> = method33(v3.clone(), backend_v4.clone(), a_v5, v0.clone(), s_v282);
                        let s_v284: i32 = 0i32;
                        let x_v285: i32 = method35(v283, s_v284);
                        let b_v286: Rc<str> = format_real_2(x_v285);
                        let a_v288: Rc<str> = string_concat(&["  pods=", &*b_v286, " aa="]);
                        let v289: f64 = (aa).exp();
                        let v290: f64 = v289 - 1.0f64;
                        let mut v291: f64 = -(v290);
                        let v292: bool = v290 >= v291;
                        let v293: f64 = if v292 {
                            v290
                        } else {
                            v291
                        };
                        let v294: f64 = v293 * 1000.0f64;
                        let v295: f64 = v294 + 0.5f64;
                        let tenths_v296: i32 = (v295 as i32);
                        let v297: bool = v290 < 0.0f64;
                        let a_v300: Rc<str> = if v297 {
                            let v298: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
                            v298
                        } else {
                            let v299: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("+"); } LIT.with(|lit| lit.clone()) };
                            v299
                        };
                        let x_v301: i32 = tenths_v296.wrapping_div(10i32);
                        let b_v302: Rc<str> = format_real_2(x_v301);
                        let x_v305: i32 = tenths_v296.wrapping_rem(10i32);
                        let b_v306: Rc<str> = format_real_2(x_v305);
                        let a_v310: Rc<str> = string_concat(&[&*a_v288, &*a_v300, &*b_v302, ".", &*b_v306, "% margin="]);
                        let v311: f64 = if v43 {
                            0.02955880224154443f64
                        } else {
                            v42
                        };
                        let v312: f64 = (v311).exp();
                        let v313: f64 = v312 - 1.0f64;
                        let v314: f64 = -(v313);
                        let v315: bool = v313 >= v314;
                        let v316: f64 = if v315 {
                            v313
                        } else {
                            v314
                        };
                        let v317: f64 = v316 * 1000.0f64;
                        let v318: f64 = v317 + 0.5f64;
                        let tenths_v319: i32 = (v318 as i32);
                        let v320: bool = v313 < 0.0f64;
                        let a_v323: Rc<str> = if v320 {
                            let mut v321: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
                            v321
                        } else {
                            let v322: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("+"); } LIT.with(|lit| lit.clone()) };
                            v322
                        };
                        let x_v324: i32 = tenths_v319.wrapping_div(10i32);
                        let b_v325: Rc<str> = format_real_2(x_v324);
                        let x_v328: i32 = tenths_v319.wrapping_rem(10i32);
                        let b_v329: Rc<str> = format_real_2(x_v328);
                        let v332: Rc<str> = string_concat(&[&*a_v310, &*a_v323, &*b_v325, ".", &*b_v329, "%"]);
                        let s_v333: Rc<UH5> = { thread_local!{ static CASE: Rc<UH5> = Rc::new(UH5::UH5_Nil); } CASE.with(|case| case.clone()) };
                        let v334: Rc<UH5> = method38(refs, s_v333);
                        let s_v335: Rc<UH4> = { thread_local!{ static CASE: Rc<UH4> = Rc::new(UH4::UH4_Nil); } CASE.with(|case| case.clone()) };
                        let mut v336: Rc<UH4> = method39(v334, s_v335);
                        let v337: Rc<UH4> = Rc::new(UH4::UH4_Cons(v269, v336));
                        let v338: Rc<UH4> = Rc::new(UH4::UH4_Cons(v332, v337));
                        (v281, v338)
                    }
                };
                let v343: bool = &*v3 == "s15M";
                let v355: US8 = if v343 {
                    let v344: US2 = US2::US2_S15m;
                    US8::US8_Some(v344)
                } else {
                    let v346: bool = &*v3 == "s42M";
                    if v346 {
                        let v347: US2 = US2::US2_S42m;
                        US8::US8_Some(v347)
                    } else {
                        let v349: bool = &*v3 == "s110M";
                        if v349 {
                            let v350: US2 = US2::US2_S110m;
                            US8::US8_Some(v350)
                        } else {
                            US8::US8_None
                        }
                    }
                };
                let backend_v356: Option<i32> = (backend_v4).trim().parse::<i32>().ok();
                let x_v357: Option<i32> = method40(backend_v356);
                let mut v358: Rc<dyn Fn((i32)) -> US9> = closure0();
                let mut backend_v359: Option<US9> = x_v357.map(|x| v358(x));
                let v361: US9 = US9::US9_None;
                let mut value: US9 = v361.clone();
                let v363: US9 = backend_v359.unwrap_or(value);
                let v373: US0 = match v355 {
                    US8::US8_Some(m_v364) => {
                        let m_v364: US2 = m_v364;
                        match v363 {
                            US9::US9_Some(t) => {
                                let mut t: i32 = t;
                                let mut v366: US1 = US1::US1_OursC;
                                let v367: US3 = US3::US3_CpuThreads(t);
                                let v368: US4 = US4::US4_Decided(v341);
                                US0::US0_Some(v366, m_v364, v367, v368)
                            }
                            _ => {
                                US0::US0_None
                            }
                        }
                    }
                    _ => {
                        US0::US0_None
                    }
                };
                let s_v374: Rc<UH2> = Rc::new(UH2::UH2_Cons(v373, v2));
                (v1, v2) = (v6, s_v374);
                continue;
            }
            UH1::UH1_Nil => {
                return v2;
            }
        }
    }
}
fn method41(mut v0: Rc<UH2>, mut v1: Rc<UH2>) -> Rc<UH2> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH2::UH2_Cons(v2, v3) => {
                let v2: US0 = v2;
                let v3: Rc<UH2> = v3;
                let mut s: Rc<UH2> = Rc::new(UH2::UH2_Cons(v2, v1));
                (v0, v1) = (v3, s);
                continue;
            }
            UH2::UH2_Nil => {
                return v1;
            }
        }
    }
}
fn method42(mut v0: Rc<UH2>, mut v1: Rc<UH6>) -> Rc<UH6> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH2::UH2_Cons(v2, v3) => {
                let v2: US0 = v2;
                let v3: Rc<UH2> = v3;
                let mut s: Rc<UH6> = match v2 {
                    US0::US0_None => {
                        v1
                    }
                    US0::US0_Some(y_v4, y_v5, y_v6, y_v7) => {
                        let y_v4: US1 = y_v4;
                        let y_v5: US2 = y_v5;
                        let y_v6: US3 = y_v6;
                        let y_v7: US4 = y_v7;
                        Rc::new(UH6::UH6_Cons(y_v4, y_v5, y_v6, y_v7, v1))
                    }
                };
                (v0, v1) = (v3, s);
                continue;
            }
            UH2::UH2_Nil => {
                return v1;
            }
        }
    }
}
fn method43(mut v0: Rc<UH6>, mut v1: Rc<UH6>) -> Rc<UH6> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH6::UH6_Cons(v2, v3, v4, v5, v6) => {
                let v2: US1 = v2;
                let v3: US2 = v3;
                let v4: US3 = v4;
                let v5: US4 = v5;
                let mut v6: Rc<UH6> = v6;
                let mut s: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2, v3, v4, v5, v1));
                (v0, v1) = (v6, s);
                continue;
            }
            UH6::UH6_Nil => {
                return v1;
            }
        }
    }
}
fn method44(mut v0: Rc<UH6>, mut v1: Rc<UH6>) -> Rc<UH6> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH6::UH6_Cons(v2, v3, v4, v5, v6) => {
                let v2: US1 = v2;
                let v3: US2 = v3;
                let v4: US3 = v4;
                let v5: US4 = v5;
                let mut v6: Rc<UH6> = v6;
                let mut s: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2, v3, v4, v5, v1));
                (v0, v1) = (v6, s);
                continue;
            }
            UH6::UH6_Nil => {
                return v1;
            }
        }
    }
}
fn method45(mut v0: Rc<UH6>, mut v1: Rc<UH4>) -> Rc<UH4> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH6::UH6_Cons(v2, v3, v4, v5, v6) => {
                let v2: US1 = v2;
                let v3: US2 = v3;
                let v4: US3 = v4;
                let v5: US4 = v5;
                let mut v6: Rc<UH6> = v6;
                let a_v24: Rc<str> = match v2 {
                    US1::US1_Llama2C => {
                        let v12: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("llama2.c"); } LIT.with(|lit| lit.clone()) };
                        v12
                    }
                    US1::US1_Llama2Mojo => {
                        let v13: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("llama2.mojo"); } LIT.with(|lit| lit.clone()) };
                        v13
                    }
                    US1::US1_LlamaCpp => {
                        let v14: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("llama.cpp"); } LIT.with(|lit| lit.clone()) };
                        v14
                    }
                    US1::US1_MaxEngine => {
                        let v15: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("MAX"); } LIT.with(|lit| lit.clone()) };
                        v15
                    }
                    US1::US1_OursC => {
                        let v7: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("ours C"); } LIT.with(|lit| lit.clone()) };
                        v7
                    }
                    US1::US1_OursCuda => {
                        let v10: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("ours CUDA"); } LIT.with(|lit| lit.clone()) };
                        v10
                    }
                    US1::US1_OursFsharp => {
                        let v9: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("ours F#"); } LIT.with(|lit| lit.clone()) };
                        v9
                    }
                    US1::US1_OursRust => {
                        let v8: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("ours Rust"); } LIT.with(|lit| lit.clone()) };
                        v8
                    }
                    US1::US1_OursWgsl => {
                        let v11: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("ours WGSL"); } LIT.with(|lit| lit.clone()) };
                        v11
                    }
                };
                let a_v25: Rc<str> = string_concat(&[&*a_v24, " "]);
                let b_v31: Rc<str> = match v3 {
                    US2::US2_S110m => {
                        let v28: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("110M"); } LIT.with(|lit| lit.clone()) };
                        v28
                    }
                    US2::US2_S15m => {
                        let v26: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("15M"); } LIT.with(|lit| lit.clone()) };
                        v26
                    }
                    US2::US2_S42m => {
                        let v27: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("42M"); } LIT.with(|lit| lit.clone()) };
                        v27
                    }
                };
                let a_v33: Rc<str> = string_concat(&[&*a_v25, &*b_v31, " "]);
                let b_v39: Rc<str> = match v4 {
                    US3::US3_CpuThreads(t) => {
                        let mut t: i32 = t;
                        let b_v35: Rc<str> = format_real_2(t);
                        let mut v36: Rc<str> = string_concat(&["cpu t=", &*b_v35]);
                        v36
                    }
                    US3::US3_RentedGpu => {
                        let v37: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("gpu"); } LIT.with(|lit| lit.clone()) };
                        v37
                    }
                };
                let a_v41: Rc<str> = string_concat(&[&*a_v33, &*b_v39, ": "]);
                let b_v55: Rc<str> = match v5 {
                    US4::US4_Decided(v) => {
                        let mut v: US5 = v;
                        match v {
                            US5::US5_Lost => {
                                let v45: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("LOST"); } LIT.with(|lit| lit.clone()) };
                                v45
                            }
                            US5::US5_Tie => {
                                let v44: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIE"); } LIT.with(|lit| lit.clone()) };
                                v44
                            }
                            US5::US5_Void => {
                                let v46: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("VOID"); } LIT.with(|lit| lit.clone()) };
                                v46
                            }
                            US5::US5_Won => {
                                let v43: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("WON"); } LIT.with(|lit| lit.clone()) };
                                v43
                            }
                        }
                    }
                    US4::US4_Open(why) => {
                        let mut why: Rc<str> = why;
                        let v53: Rc<str> = string_concat(&["OPEN (", &*why, ")"]);
                        v53
                    }
                };
                let v56: Rc<str> = string_concat(&[&*a_v41, &*b_v55]);
                let mut s: Rc<UH4> = Rc::new(UH4::UH4_Cons(v56, v1));
                (v0, v1) = (v6, s);
                continue;
            }
            UH6::UH6_Nil => {
                return v1;
            }
        }
    }
}
fn method46(mut v0: Rc<RefCell<Vec<Rc<str>>>>, mut v1: Rc<UH4>, mut v2: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH4::UH4_Cons(v3, v4) => {
                let v3: Rc<str> = v3;
                let v4: Rc<UH4> = v4;
                v0.borrow_mut().push(v3);
                let mut s: i32 = v2.wrapping_add(1i32);
                (v1, v2) = (v4, s);
                continue;
            }
            UH4::UH4_Nil => {
                return v2;
            }
        }
    }
}
fn spiral_main() -> i32 {
    let mut v0: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(891.0f64), std::cell::Cell::new(874.0f64), std::cell::Cell::new(894.0f64), std::cell::Cell::new(885.0f64), std::cell::Cell::new(888.0f64), std::cell::Cell::new(896.0f64)]);
    let mut v1: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(881.0f64), std::cell::Cell::new(876.0f64), std::cell::Cell::new(881.0f64), std::cell::Cell::new(882.0f64), std::cell::Cell::new(880.0f64), std::cell::Cell::new(879.0f64)]);
    let v2: i32 = (v0.len() as i32);
    let v3: i32 = (v1.len() as i32);
    let v4: i32 = v2.wrapping_add(v3);
    let v5: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v4 as usize]);
    let mut v6: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v4, &v6) {
        let v8: i32 = v6.borrow().l0;
        let v9: bool = v8 < v2;
        let v13: f64 = if v9 {
            let v10: f64 = v0[v8 as usize].get();
            v10
        } else {
            let v11: i32 = v8.wrapping_sub(v2);
            let v12: f64 = v1[v11 as usize].get();
            v12
        };
        v5[v8 as usize].set(v13);
        let v14: i32 = v8.wrapping_add(1i32);
        v6.borrow_mut().l0 = v14;
        ()
    };
    let v15: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(873.0f64), std::cell::Cell::new(879.0f64), std::cell::Cell::new(902.0f64), std::cell::Cell::new(876.0f64), std::cell::Cell::new(880.0f64), std::cell::Cell::new(886.0f64)]);
    let v16: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(880.0f64), std::cell::Cell::new(880.0f64), std::cell::Cell::new(882.0f64), std::cell::Cell::new(877.0f64), std::cell::Cell::new(885.0f64), std::cell::Cell::new(885.0f64)]);
    let v17: i32 = (v15.len() as i32);
    let v18: i32 = (v16.len() as i32);
    let v19: i32 = v17.wrapping_add(v18);
    let v20: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v19 as usize]);
    let mut v21: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v19, &v21) {
        let v23: i32 = v21.borrow().l0;
        let v24: bool = v23 < v17;
        let v28: f64 = if v24 {
            let v25: f64 = v15[v23 as usize].get();
            v25
        } else {
            let v26: i32 = v23.wrapping_sub(v17);
            let v27: f64 = v16[v26 as usize].get();
            v27
        };
        v20[v23 as usize].set(v28);
        let v29: i32 = v23.wrapping_add(1i32);
        v21.borrow_mut().l0 = v29;
        ()
    };
    let v30: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(1087.0f64), std::cell::Cell::new(1123.0f64), std::cell::Cell::new(1086.0f64), std::cell::Cell::new(1128.0f64), std::cell::Cell::new(1102.0f64), std::cell::Cell::new(1111.0f64)]);
    let v31: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(1090.0f64), std::cell::Cell::new(1094.0f64), std::cell::Cell::new(1099.0f64), std::cell::Cell::new(1128.0f64), std::cell::Cell::new(1101.0f64), std::cell::Cell::new(1123.0f64)]);
    let v32: i32 = (v30.len() as i32);
    let v33: i32 = (v31.len() as i32);
    let v34: i32 = v32.wrapping_add(v33);
    let v35: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v34 as usize]);
    let mut v36: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v34, &v36) {
        let v38: i32 = v36.borrow().l0;
        let v39: bool = v38 < v32;
        let v43: f64 = if v39 {
            let v40: f64 = v30[v38 as usize].get();
            v40
        } else {
            let v41: i32 = v38.wrapping_sub(v32);
            let v42: f64 = v31[v41 as usize].get();
            v42
        };
        v35[v38 as usize].set(v43);
        let v44: i32 = v38.wrapping_add(1i32);
        v36.borrow_mut().l0 = v44;
        ()
    };
    let v45: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(1077.0f64), std::cell::Cell::new(1080.0f64), std::cell::Cell::new(1079.0f64), std::cell::Cell::new(1101.0f64), std::cell::Cell::new(1094.0f64), std::cell::Cell::new(1099.0f64)]);
    let v46: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(1083.0f64), std::cell::Cell::new(1084.0f64), std::cell::Cell::new(1129.0f64), std::cell::Cell::new(1146.0f64), std::cell::Cell::new(1084.0f64), std::cell::Cell::new(1087.0f64)]);
    let v47: i32 = (v45.len() as i32);
    let v48: i32 = (v46.len() as i32);
    let v49: i32 = v47.wrapping_add(v48);
    let v50: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v49 as usize]);
    let mut v51: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v49, &v51) {
        let v53: i32 = v51.borrow().l0;
        let v54: bool = v53 < v47;
        let v58: f64 = if v54 {
            let v55: f64 = v45[v53 as usize].get();
            v55
        } else {
            let v56: i32 = v53.wrapping_sub(v47);
            let v57: f64 = v46[v56 as usize].get();
            v57
        };
        v50[v53 as usize].set(v58);
        let v59: i32 = v53.wrapping_add(1i32);
        v51.borrow_mut().l0 = v59;
        ()
    };
    let v60: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(945.0f64), std::cell::Cell::new(942.0f64), std::cell::Cell::new(968.0f64), std::cell::Cell::new(949.0f64), std::cell::Cell::new(962.0f64), std::cell::Cell::new(964.0f64)]);
    let v61: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(960.0f64), std::cell::Cell::new(947.0f64), std::cell::Cell::new(960.0f64), std::cell::Cell::new(963.0f64), std::cell::Cell::new(965.0f64), std::cell::Cell::new(950.0f64)]);
    let v62: i32 = (v60.len() as i32);
    let v63: i32 = (v61.len() as i32);
    let v64: i32 = v62.wrapping_add(v63);
    let v65: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v64 as usize]);
    let mut v66: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v64, &v66) {
        let v68: i32 = v66.borrow().l0;
        let v69: bool = v68 < v62;
        let v73: f64 = if v69 {
            let v70: f64 = v60[v68 as usize].get();
            v70
        } else {
            let v71: i32 = v68.wrapping_sub(v62);
            let v72: f64 = v61[v71 as usize].get();
            v72
        };
        v65[v68 as usize].set(v73);
        let v74: i32 = v68.wrapping_add(1i32);
        v66.borrow_mut().l0 = v74;
        ()
    };
    let v75: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(938.0f64), std::cell::Cell::new(941.0f64), std::cell::Cell::new(953.0f64), std::cell::Cell::new(970.0f64), std::cell::Cell::new(951.0f64), std::cell::Cell::new(954.0f64)]);
    let v76: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(949.0f64), std::cell::Cell::new(950.0f64), std::cell::Cell::new(952.0f64), std::cell::Cell::new(961.0f64), std::cell::Cell::new(949.0f64), std::cell::Cell::new(946.0f64)]);
    let v77: i32 = (v75.len() as i32);
    let v78: i32 = (v76.len() as i32);
    let v79: i32 = v77.wrapping_add(v78);
    let v80: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v79 as usize]);
    let mut v81: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v79, &v81) {
        let v83: i32 = v81.borrow().l0;
        let v84: bool = v83 < v77;
        let v88: f64 = if v84 {
            let v85: f64 = v75[v83 as usize].get();
            v85
        } else {
            let v86: i32 = v83.wrapping_sub(v77);
            let v87: f64 = v76[v86 as usize].get();
            v87
        };
        v80[v83 as usize].set(v88);
        let v89: i32 = v83.wrapping_add(1i32);
        v81.borrow_mut().l0 = v89;
        ()
    };
    let v90: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(291.0f64), std::cell::Cell::new(305.0f64), std::cell::Cell::new(288.0f64), std::cell::Cell::new(297.0f64), std::cell::Cell::new(297.0f64), std::cell::Cell::new(294.0f64)]);
    let v91: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(296.0f64), std::cell::Cell::new(305.0f64), std::cell::Cell::new(286.0f64), std::cell::Cell::new(294.0f64), std::cell::Cell::new(298.0f64), std::cell::Cell::new(298.0f64)]);
    let v92: i32 = (v90.len() as i32);
    let v93: i32 = (v91.len() as i32);
    let v94: i32 = v92.wrapping_add(v93);
    let v95: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v94 as usize]);
    let mut v96: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v94, &v96) {
        let v98: i32 = v96.borrow().l0;
        let v99: bool = v98 < v92;
        let v103: f64 = if v99 {
            let v100: f64 = v90[v98 as usize].get();
            v100
        } else {
            let v101: i32 = v98.wrapping_sub(v92);
            let v102: f64 = v91[v101 as usize].get();
            v102
        };
        v95[v98 as usize].set(v103);
        let v104: i32 = v98.wrapping_add(1i32);
        v96.borrow_mut().l0 = v104;
        ()
    };
    let v105: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(285.0f64), std::cell::Cell::new(286.0f64), std::cell::Cell::new(291.0f64), std::cell::Cell::new(285.0f64), std::cell::Cell::new(294.0f64), std::cell::Cell::new(298.0f64)]);
    let v106: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(287.0f64), std::cell::Cell::new(284.0f64), std::cell::Cell::new(292.0f64), std::cell::Cell::new(289.0f64), std::cell::Cell::new(288.0f64), std::cell::Cell::new(300.0f64)]);
    let v107: i32 = (v105.len() as i32);
    let v108: i32 = (v106.len() as i32);
    let v109: i32 = v107.wrapping_add(v108);
    let v110: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v109 as usize]);
    let mut v111: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v109, &v111) {
        let v113: i32 = v111.borrow().l0;
        let v114: bool = v113 < v107;
        let v118: f64 = if v114 {
            let v115: f64 = v105[v113 as usize].get();
            v115
        } else {
            let v116: i32 = v113.wrapping_sub(v107);
            let v117: f64 = v106[v116 as usize].get();
            v117
        };
        v110[v113 as usize].set(v118);
        let v119: i32 = v113.wrapping_add(1i32);
        v111.borrow_mut().l0 = v119;
        ()
    };
    let v120: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(341.0f64), std::cell::Cell::new(360.0f64), std::cell::Cell::new(341.0f64), std::cell::Cell::new(344.0f64), std::cell::Cell::new(345.0f64), std::cell::Cell::new(344.0f64)]);
    let v121: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(343.0f64), std::cell::Cell::new(344.0f64), std::cell::Cell::new(351.0f64), std::cell::Cell::new(339.0f64), std::cell::Cell::new(335.0f64), std::cell::Cell::new(345.0f64)]);
    let v122: i32 = (v120.len() as i32);
    let v123: i32 = (v121.len() as i32);
    let v124: i32 = v122.wrapping_add(v123);
    let v125: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v124 as usize]);
    let mut v126: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v124, &v126) {
        let v128: i32 = v126.borrow().l0;
        let v129: bool = v128 < v122;
        let v133: f64 = if v129 {
            let v130: f64 = v120[v128 as usize].get();
            v130
        } else {
            let v131: i32 = v128.wrapping_sub(v122);
            let v132: f64 = v121[v131 as usize].get();
            v132
        };
        v125[v128 as usize].set(v133);
        let v134: i32 = v128.wrapping_add(1i32);
        v126.borrow_mut().l0 = v134;
        ()
    };
    let v135: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(343.0f64), std::cell::Cell::new(1083.0f64), std::cell::Cell::new(338.0f64), std::cell::Cell::new(344.0f64), std::cell::Cell::new(345.0f64), std::cell::Cell::new(347.0f64)]);
    let v136: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(334.0f64), std::cell::Cell::new(432.0f64), std::cell::Cell::new(365.0f64), std::cell::Cell::new(344.0f64), std::cell::Cell::new(344.0f64), std::cell::Cell::new(338.0f64)]);
    let v137: i32 = (v135.len() as i32);
    let v138: i32 = (v136.len() as i32);
    let v139: i32 = v137.wrapping_add(v138);
    let v140: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v139 as usize]);
    let mut v141: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v139, &v141) {
        let v143: i32 = v141.borrow().l0;
        let v144: bool = v143 < v137;
        let v148: f64 = if v144 {
            let v145: f64 = v135[v143 as usize].get();
            v145
        } else {
            let v146: i32 = v143.wrapping_sub(v137);
            let v147: f64 = v136[v146 as usize].get();
            v147
        };
        v140[v143 as usize].set(v148);
        let v149: i32 = v143.wrapping_add(1i32);
        v141.borrow_mut().l0 = v149;
        ()
    };
    let v150: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(450.0f64), std::cell::Cell::new(481.0f64), std::cell::Cell::new(461.0f64), std::cell::Cell::new(481.0f64), std::cell::Cell::new(482.0f64), std::cell::Cell::new(478.0f64)]);
    let v151: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(479.0f64), std::cell::Cell::new(493.0f64), std::cell::Cell::new(513.0f64), std::cell::Cell::new(456.0f64), std::cell::Cell::new(512.0f64), std::cell::Cell::new(452.0f64)]);
    let v152: i32 = (v150.len() as i32);
    let v153: i32 = (v151.len() as i32);
    let v154: i32 = v152.wrapping_add(v153);
    let v155: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v154 as usize]);
    let mut v156: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v154, &v156) {
        let v158: i32 = v156.borrow().l0;
        let v159: bool = v158 < v152;
        let v163: f64 = if v159 {
            let v160: f64 = v150[v158 as usize].get();
            v160
        } else {
            let v161: i32 = v158.wrapping_sub(v152);
            let v162: f64 = v151[v161 as usize].get();
            v162
        };
        v155[v158 as usize].set(v163);
        let v164: i32 = v158.wrapping_add(1i32);
        v156.borrow_mut().l0 = v164;
        ()
    };
    let v165: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(511.0f64), std::cell::Cell::new(496.0f64), std::cell::Cell::new(483.0f64), std::cell::Cell::new(497.0f64), std::cell::Cell::new(518.0f64), std::cell::Cell::new(487.0f64)]);
    let v166: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(494.0f64), std::cell::Cell::new(479.0f64), std::cell::Cell::new(469.0f64), std::cell::Cell::new(501.0f64), std::cell::Cell::new(509.0f64), std::cell::Cell::new(453.0f64)]);
    let v167: i32 = (v165.len() as i32);
    let v168: i32 = (v166.len() as i32);
    let v169: i32 = v167.wrapping_add(v168);
    let v170: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v169 as usize]);
    let mut v171: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v169, &v171) {
        let v173: i32 = v171.borrow().l0;
        let v174: bool = v173 < v167;
        let v178: f64 = if v174 {
            let v175: f64 = v165[v173 as usize].get();
            v175
        } else {
            let v176: i32 = v173.wrapping_sub(v167);
            let v177: f64 = v166[v176 as usize].get();
            v177
        };
        v170[v173 as usize].set(v178);
        let v179: i32 = v173.wrapping_add(1i32);
        v171.borrow_mut().l0 = v179;
        ()
    };
    let v180: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2355.0f64), std::cell::Cell::new(2377.0f64), std::cell::Cell::new(2354.0f64), std::cell::Cell::new(2364.0f64), std::cell::Cell::new(2356.0f64), std::cell::Cell::new(2369.0f64)]);
    let v181: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2356.0f64), std::cell::Cell::new(2358.0f64), std::cell::Cell::new(2375.0f64), std::cell::Cell::new(2360.0f64), std::cell::Cell::new(2357.0f64), std::cell::Cell::new(2360.0f64)]);
    let v182: i32 = (v180.len() as i32);
    let v183: i32 = (v181.len() as i32);
    let v184: i32 = v182.wrapping_add(v183);
    let v185: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v184 as usize]);
    let mut v186: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v184, &v186) {
        let v188: i32 = v186.borrow().l0;
        let v189: bool = v188 < v182;
        let v193: f64 = if v189 {
            let v190: f64 = v180[v188 as usize].get();
            v190
        } else {
            let v191: i32 = v188.wrapping_sub(v182);
            let v192: f64 = v181[v191 as usize].get();
            v192
        };
        v185[v188 as usize].set(v193);
        let v194: i32 = v188.wrapping_add(1i32);
        v186.borrow_mut().l0 = v194;
        ()
    };
    let v195: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2358.0f64), std::cell::Cell::new(2356.0f64), std::cell::Cell::new(2364.0f64), std::cell::Cell::new(2357.0f64), std::cell::Cell::new(2354.0f64), std::cell::Cell::new(2369.0f64)]);
    let v196: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2359.0f64), std::cell::Cell::new(2363.0f64), std::cell::Cell::new(2375.0f64), std::cell::Cell::new(2356.0f64), std::cell::Cell::new(2355.0f64), std::cell::Cell::new(2386.0f64)]);
    let v197: i32 = (v195.len() as i32);
    let v198: i32 = (v196.len() as i32);
    let v199: i32 = v197.wrapping_add(v198);
    let v200: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v199 as usize]);
    let mut v201: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v199, &v201) {
        let v203: i32 = v201.borrow().l0;
        let v204: bool = v203 < v197;
        let v208: f64 = if v204 {
            let v205: f64 = v195[v203 as usize].get();
            v205
        } else {
            let v206: i32 = v203.wrapping_sub(v197);
            let v207: f64 = v196[v206 as usize].get();
            v207
        };
        v200[v203 as usize].set(v208);
        let v209: i32 = v203.wrapping_add(1i32);
        v201.borrow_mut().l0 = v209;
        ()
    };
    let v210: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(3475.0f64), std::cell::Cell::new(3472.0f64), std::cell::Cell::new(3475.0f64), std::cell::Cell::new(3474.0f64), std::cell::Cell::new(3471.0f64), std::cell::Cell::new(3486.0f64)]);
    let v211: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(3470.0f64), std::cell::Cell::new(3488.0f64), std::cell::Cell::new(3469.0f64), std::cell::Cell::new(3474.0f64), std::cell::Cell::new(3470.0f64), std::cell::Cell::new(3530.0f64)]);
    let v212: i32 = (v210.len() as i32);
    let v213: i32 = (v211.len() as i32);
    let v214: i32 = v212.wrapping_add(v213);
    let v215: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v214 as usize]);
    let mut v216: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v214, &v216) {
        let v218: i32 = v216.borrow().l0;
        let v219: bool = v218 < v212;
        let v223: f64 = if v219 {
            let v220: f64 = v210[v218 as usize].get();
            v220
        } else {
            let v221: i32 = v218.wrapping_sub(v212);
            let v222: f64 = v211[v221 as usize].get();
            v222
        };
        v215[v218 as usize].set(v223);
        let v224: i32 = v218.wrapping_add(1i32);
        v216.borrow_mut().l0 = v224;
        ()
    };
    let v225: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(3470.0f64), std::cell::Cell::new(3466.0f64), std::cell::Cell::new(3470.0f64), std::cell::Cell::new(3484.0f64), std::cell::Cell::new(3469.0f64), std::cell::Cell::new(3467.0f64)]);
    let v226: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(3474.0f64), std::cell::Cell::new(3477.0f64), std::cell::Cell::new(3465.0f64), std::cell::Cell::new(3477.0f64), std::cell::Cell::new(3487.0f64), std::cell::Cell::new(3506.0f64)]);
    let v227: i32 = (v225.len() as i32);
    let v228: i32 = (v226.len() as i32);
    let v229: i32 = v227.wrapping_add(v228);
    let v230: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v229 as usize]);
    let mut v231: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v229, &v231) {
        let v233: i32 = v231.borrow().l0;
        let v234: bool = v233 < v227;
        let v238: f64 = if v234 {
            let v235: f64 = v225[v233 as usize].get();
            v235
        } else {
            let v236: i32 = v233.wrapping_sub(v227);
            let v237: f64 = v226[v236 as usize].get();
            v237
        };
        v230[v233 as usize].set(v238);
        let v239: i32 = v233.wrapping_add(1i32);
        v231.borrow_mut().l0 = v239;
        ()
    };
    let v240: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2679.0f64), std::cell::Cell::new(2680.0f64), std::cell::Cell::new(2671.0f64), std::cell::Cell::new(2682.0f64), std::cell::Cell::new(2679.0f64), std::cell::Cell::new(2682.0f64)]);
    let v241: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2680.0f64), std::cell::Cell::new(2675.0f64), std::cell::Cell::new(2678.0f64), std::cell::Cell::new(2675.0f64), std::cell::Cell::new(2665.0f64), std::cell::Cell::new(2734.0f64)]);
    let v242: i32 = (v240.len() as i32);
    let v243: i32 = (v241.len() as i32);
    let v244: i32 = v242.wrapping_add(v243);
    let v245: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v244 as usize]);
    let mut v246: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v244, &v246) {
        let v248: i32 = v246.borrow().l0;
        let v249: bool = v248 < v242;
        let v253: f64 = if v249 {
            let v250: f64 = v240[v248 as usize].get();
            v250
        } else {
            let v251: i32 = v248.wrapping_sub(v242);
            let v252: f64 = v241[v251 as usize].get();
            v252
        };
        v245[v248 as usize].set(v253);
        let v254: i32 = v248.wrapping_add(1i32);
        v246.borrow_mut().l0 = v254;
        ()
    };
    let v255: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2671.0f64), std::cell::Cell::new(2704.0f64), std::cell::Cell::new(2662.0f64), std::cell::Cell::new(2680.0f64), std::cell::Cell::new(2670.0f64), std::cell::Cell::new(2677.0f64)]);
    let v256: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2676.0f64), std::cell::Cell::new(2667.0f64), std::cell::Cell::new(2665.0f64), std::cell::Cell::new(2668.0f64), std::cell::Cell::new(2678.0f64), std::cell::Cell::new(2671.0f64)]);
    let v257: i32 = (v255.len() as i32);
    let v258: i32 = (v256.len() as i32);
    let v259: i32 = v257.wrapping_add(v258);
    let v260: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v259 as usize]);
    let mut v261: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v259, &v261) {
        let v263: i32 = v261.borrow().l0;
        let v264: bool = v263 < v257;
        let v268: f64 = if v264 {
            let v265: f64 = v255[v263 as usize].get();
            v265
        } else {
            let v266: i32 = v263.wrapping_sub(v257);
            let v267: f64 = v256[v266 as usize].get();
            v267
        };
        v260[v263 as usize].set(v268);
        let v269: i32 = v263.wrapping_add(1i32);
        v261.borrow_mut().l0 = v269;
        ()
    };
    let v270: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(748.0f64), std::cell::Cell::new(739.0f64), std::cell::Cell::new(743.0f64), std::cell::Cell::new(732.0f64), std::cell::Cell::new(737.0f64), std::cell::Cell::new(739.0f64)]);
    let v271: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(731.0f64), std::cell::Cell::new(726.0f64), std::cell::Cell::new(722.0f64), std::cell::Cell::new(733.0f64), std::cell::Cell::new(734.0f64), std::cell::Cell::new(727.0f64)]);
    let v272: i32 = (v270.len() as i32);
    let v273: i32 = (v271.len() as i32);
    let v274: i32 = v272.wrapping_add(v273);
    let v275: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v274 as usize]);
    let mut v276: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v274, &v276) {
        let v278: i32 = v276.borrow().l0;
        let v279: bool = v278 < v272;
        let v283: f64 = if v279 {
            let v280: f64 = v270[v278 as usize].get();
            v280
        } else {
            let v281: i32 = v278.wrapping_sub(v272);
            let v282: f64 = v271[v281 as usize].get();
            v282
        };
        v275[v278 as usize].set(v283);
        let v284: i32 = v278.wrapping_add(1i32);
        v276.borrow_mut().l0 = v284;
        ()
    };
    let v285: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(736.0f64), std::cell::Cell::new(736.0f64), std::cell::Cell::new(741.0f64), std::cell::Cell::new(754.0f64), std::cell::Cell::new(754.0f64), std::cell::Cell::new(736.0f64)]);
    let v286: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(763.0f64), std::cell::Cell::new(739.0f64), std::cell::Cell::new(738.0f64), std::cell::Cell::new(719.0f64), std::cell::Cell::new(714.0f64), std::cell::Cell::new(723.0f64)]);
    let v287: i32 = (v285.len() as i32);
    let v288: i32 = (v286.len() as i32);
    let v289: i32 = v287.wrapping_add(v288);
    let v290: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v289 as usize]);
    let mut v291: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v289, &v291) {
        let v293: i32 = v291.borrow().l0;
        let v294: bool = v293 < v287;
        let v298: f64 = if v294 {
            let v295: f64 = v285[v293 as usize].get();
            v295
        } else {
            let v296: i32 = v293.wrapping_sub(v287);
            let v297: f64 = v286[v296 as usize].get();
            v297
        };
        v290[v293 as usize].set(v298);
        let v299: i32 = v293.wrapping_add(1i32);
        v291.borrow_mut().l0 = v299;
        ()
    };
    let v300: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(1014.0f64), std::cell::Cell::new(1009.0f64), std::cell::Cell::new(1009.0f64), std::cell::Cell::new(1012.0f64), std::cell::Cell::new(1007.0f64), std::cell::Cell::new(1006.0f64)]);
    let v301: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(1008.0f64), std::cell::Cell::new(1010.0f64), std::cell::Cell::new(1000.0f64), std::cell::Cell::new(1002.0f64), std::cell::Cell::new(1027.0f64), std::cell::Cell::new(1006.0f64)]);
    let v302: i32 = (v300.len() as i32);
    let v303: i32 = (v301.len() as i32);
    let v304: i32 = v302.wrapping_add(v303);
    let v305: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v304 as usize]);
    let mut v306: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v304, &v306) {
        let v308: i32 = v306.borrow().l0;
        let v309: bool = v308 < v302;
        let v313: f64 = if v309 {
            let v310: f64 = v300[v308 as usize].get();
            v310
        } else {
            let v311: i32 = v308.wrapping_sub(v302);
            let v312: f64 = v301[v311 as usize].get();
            v312
        };
        v305[v308 as usize].set(v313);
        let v314: i32 = v308.wrapping_add(1i32);
        v306.borrow_mut().l0 = v314;
        ()
    };
    let v315: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(1017.0f64), std::cell::Cell::new(1013.0f64), std::cell::Cell::new(1010.0f64), std::cell::Cell::new(1007.0f64), std::cell::Cell::new(1007.0f64), std::cell::Cell::new(1013.0f64)]);
    let v316: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(1012.0f64), std::cell::Cell::new(1005.0f64), std::cell::Cell::new(1001.0f64), std::cell::Cell::new(1000.0f64), std::cell::Cell::new(1004.0f64), std::cell::Cell::new(1005.0f64)]);
    let v317: i32 = (v315.len() as i32);
    let v318: i32 = (v316.len() as i32);
    let v319: i32 = v317.wrapping_add(v318);
    let v320: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v319 as usize]);
    let mut v321: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v319, &v321) {
        let v323: i32 = v321.borrow().l0;
        let v324: bool = v323 < v317;
        let v328: f64 = if v324 {
            let v325: f64 = v315[v323 as usize].get();
            v325
        } else {
            let v326: i32 = v323.wrapping_sub(v317);
            let v327: f64 = v316[v326 as usize].get();
            v327
        };
        v320[v323 as usize].set(v328);
        let v329: i32 = v323.wrapping_add(1i32);
        v321.borrow_mut().l0 = v329;
        ()
    };
    let v330: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(1038.0f64), std::cell::Cell::new(988.0f64), std::cell::Cell::new(1028.0f64), std::cell::Cell::new(1019.0f64), std::cell::Cell::new(1033.0f64), std::cell::Cell::new(977.0f64)]);
    let v331: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(1015.0f64), std::cell::Cell::new(956.0f64), std::cell::Cell::new(956.0f64), std::cell::Cell::new(952.0f64), std::cell::Cell::new(940.0f64), std::cell::Cell::new(977.0f64)]);
    let v332: i32 = (v330.len() as i32);
    let v333: i32 = (v331.len() as i32);
    let v334: i32 = v332.wrapping_add(v333);
    let v335: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v334 as usize]);
    let mut v336: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v334, &v336) {
        let v338: i32 = v336.borrow().l0;
        let v339: bool = v338 < v332;
        let v343: f64 = if v339 {
            let v340: f64 = v330[v338 as usize].get();
            v340
        } else {
            let v341: i32 = v338.wrapping_sub(v332);
            let v342: f64 = v331[v341 as usize].get();
            v342
        };
        v335[v338 as usize].set(v343);
        let v344: i32 = v338.wrapping_add(1i32);
        v336.borrow_mut().l0 = v344;
        ()
    };
    let v345: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(979.0f64), std::cell::Cell::new(976.0f64), std::cell::Cell::new(961.0f64), std::cell::Cell::new(1046.0f64), std::cell::Cell::new(1065.0f64), std::cell::Cell::new(1032.0f64)]);
    let v346: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(1044.0f64), std::cell::Cell::new(968.0f64), std::cell::Cell::new(915.0f64), std::cell::Cell::new(944.0f64), std::cell::Cell::new(962.0f64), std::cell::Cell::new(1015.0f64)]);
    let v347: i32 = (v345.len() as i32);
    let v348: i32 = (v346.len() as i32);
    let v349: i32 = v347.wrapping_add(v348);
    let v350: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v349 as usize]);
    let mut v351: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v349, &v351) {
        let v353: i32 = v351.borrow().l0;
        let v354: bool = v353 < v347;
        let mut v358: f64 = if v354 {
            let v355: f64 = v345[v353 as usize].get();
            v355
        } else {
            let v356: i32 = v353.wrapping_sub(v347);
            let v357: f64 = v346[v356 as usize].get();
            v357
        };
        v350[v353 as usize].set(v358);
        let v359: i32 = v353.wrapping_add(1i32);
        v351.borrow_mut().l0 = v359;
        ()
    };
    let v360: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(6970.0f64), std::cell::Cell::new(6976.0f64), std::cell::Cell::new(6970.0f64), std::cell::Cell::new(6965.0f64), std::cell::Cell::new(6972.0f64), std::cell::Cell::new(6991.0f64)]);
    let v361: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(6960.0f64), std::cell::Cell::new(6977.0f64), std::cell::Cell::new(6982.0f64), std::cell::Cell::new(6990.0f64), std::cell::Cell::new(7014.0f64), std::cell::Cell::new(6972.0f64)]);
    let v362: i32 = (v360.len() as i32);
    let v363: i32 = (v361.len() as i32);
    let v364: i32 = v362.wrapping_add(v363);
    let v365: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v364 as usize]);
    let mut v366: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v364, &v366) {
        let v368: i32 = v366.borrow().l0;
        let v369: bool = v368 < v362;
        let v373: f64 = if v369 {
            let v370: f64 = v360[v368 as usize].get();
            v370
        } else {
            let v371: i32 = v368.wrapping_sub(v362);
            let v372: f64 = v361[v371 as usize].get();
            v372
        };
        v365[v368 as usize].set(v373);
        let v374: i32 = v368.wrapping_add(1i32);
        v366.borrow_mut().l0 = v374;
        ()
    };
    let v375: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(6969.0f64), std::cell::Cell::new(6999.0f64), std::cell::Cell::new(6984.0f64), std::cell::Cell::new(6964.0f64), std::cell::Cell::new(7019.0f64), std::cell::Cell::new(6979.0f64)]);
    let v376: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(6969.0f64), std::cell::Cell::new(6978.0f64), std::cell::Cell::new(7194.0f64), std::cell::Cell::new(6973.0f64), std::cell::Cell::new(6991.0f64), std::cell::Cell::new(6962.0f64)]);
    let v377: i32 = (v375.len() as i32);
    let v378: i32 = (v376.len() as i32);
    let v379: i32 = v377.wrapping_add(v378);
    let v380: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v379 as usize]);
    let mut v381: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v379, &v381) {
        let v383: i32 = v381.borrow().l0;
        let v384: bool = v383 < v377;
        let v388: f64 = if v384 {
            let v385: f64 = v375[v383 as usize].get();
            v385
        } else {
            let v386: i32 = v383.wrapping_sub(v377);
            let v387: f64 = v376[v386 as usize].get();
            v387
        };
        v380[v383 as usize].set(v388);
        let v389: i32 = v383.wrapping_add(1i32);
        v381.borrow_mut().l0 = v389;
        ()
    };
    let v390: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(10562.0f64), std::cell::Cell::new(10558.0f64), std::cell::Cell::new(10553.0f64), std::cell::Cell::new(10546.0f64), std::cell::Cell::new(10594.0f64), std::cell::Cell::new(10530.0f64)]);
    let v391: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(10581.0f64), std::cell::Cell::new(10538.0f64), std::cell::Cell::new(10556.0f64), std::cell::Cell::new(10580.0f64), std::cell::Cell::new(10550.0f64), std::cell::Cell::new(10556.0f64)]);
    let v392: i32 = (v390.len() as i32);
    let v393: i32 = (v391.len() as i32);
    let v394: i32 = v392.wrapping_add(v393);
    let v395: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v394 as usize]);
    let mut v396: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v394, &v396) {
        let v398: i32 = v396.borrow().l0;
        let v399: bool = v398 < v392;
        let v403: f64 = if v399 {
            let v400: f64 = v390[v398 as usize].get();
            v400
        } else {
            let v401: i32 = v398.wrapping_sub(v392);
            let v402: f64 = v391[v401 as usize].get();
            v402
        };
        v395[v398 as usize].set(v403);
        let v404: i32 = v398.wrapping_add(1i32);
        v396.borrow_mut().l0 = v404;
        ()
    };
    let v405: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(10548.0f64), std::cell::Cell::new(10544.0f64), std::cell::Cell::new(10661.0f64), std::cell::Cell::new(10544.0f64), std::cell::Cell::new(10543.0f64), std::cell::Cell::new(10563.0f64)]);
    let v406: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(10539.0f64), std::cell::Cell::new(10594.0f64), std::cell::Cell::new(10547.0f64), std::cell::Cell::new(10690.0f64), std::cell::Cell::new(10537.0f64), std::cell::Cell::new(10535.0f64)]);
    let v407: i32 = (v405.len() as i32);
    let v408: i32 = (v406.len() as i32);
    let v409: i32 = v407.wrapping_add(v408);
    let v410: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v409 as usize]);
    let mut v411: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v409, &v411) {
        let v413: i32 = v411.borrow().l0;
        let v414: bool = v413 < v407;
        let v418: f64 = if v414 {
            let v415: f64 = v405[v413 as usize].get();
            v415
        } else {
            let v416: i32 = v413.wrapping_sub(v407);
            let v417: f64 = v406[v416 as usize].get();
            v417
        };
        v410[v413 as usize].set(v418);
        let v419: i32 = v413.wrapping_add(1i32);
        v411.borrow_mut().l0 = v419;
        ()
    };
    let v420: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(8175.0f64), std::cell::Cell::new(8173.0f64), std::cell::Cell::new(8172.0f64), std::cell::Cell::new(8176.0f64), std::cell::Cell::new(8190.0f64), std::cell::Cell::new(8156.0f64)]);
    let v421: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(8165.0f64), std::cell::Cell::new(8167.0f64), std::cell::Cell::new(8148.0f64), std::cell::Cell::new(8213.0f64), std::cell::Cell::new(8193.0f64), std::cell::Cell::new(8180.0f64)]);
    let v422: i32 = (v420.len() as i32);
    let v423: i32 = (v421.len() as i32);
    let v424: i32 = v422.wrapping_add(v423);
    let v425: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v424 as usize]);
    let mut v426: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v424, &v426) {
        let v428: i32 = v426.borrow().l0;
        let v429: bool = v428 < v422;
        let v433: f64 = if v429 {
            let v430: f64 = v420[v428 as usize].get();
            v430
        } else {
            let v431: i32 = v428.wrapping_sub(v422);
            let v432: f64 = v421[v431 as usize].get();
            v432
        };
        v425[v428 as usize].set(v433);
        let v434: i32 = v428.wrapping_add(1i32);
        v426.borrow_mut().l0 = v434;
        ()
    };
    let v435: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(8173.0f64), std::cell::Cell::new(8172.0f64), std::cell::Cell::new(8152.0f64), std::cell::Cell::new(8196.0f64), std::cell::Cell::new(8177.0f64), std::cell::Cell::new(8162.0f64)]);
    let v436: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(8199.0f64), std::cell::Cell::new(8168.0f64), std::cell::Cell::new(8152.0f64), std::cell::Cell::new(8182.0f64), std::cell::Cell::new(8164.0f64), std::cell::Cell::new(8168.0f64)]);
    let v437: i32 = (v435.len() as i32);
    let v438: i32 = (v436.len() as i32);
    let v439: i32 = v437.wrapping_add(v438);
    let v440: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v439 as usize]);
    let mut v441: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v439, &v441) {
        let v443: i32 = v441.borrow().l0;
        let v444: bool = v443 < v437;
        let v448: f64 = if v444 {
            let v445: f64 = v435[v443 as usize].get();
            v445
        } else {
            let v446: i32 = v443.wrapping_sub(v437);
            let v447: f64 = v436[v446 as usize].get();
            v447
        };
        v440[v443 as usize].set(v448);
        let v449: i32 = v443.wrapping_add(1i32);
        v441.borrow_mut().l0 = v449;
        ()
    };
    let v450: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2136.0f64), std::cell::Cell::new(2120.0f64), std::cell::Cell::new(2107.0f64), std::cell::Cell::new(2123.0f64), std::cell::Cell::new(2105.0f64), std::cell::Cell::new(2081.0f64)]);
    let v451: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2107.0f64), std::cell::Cell::new(2066.0f64), std::cell::Cell::new(2093.0f64), std::cell::Cell::new(2105.0f64), std::cell::Cell::new(2106.0f64), std::cell::Cell::new(2108.0f64)]);
    let v452: i32 = (v450.len() as i32);
    let v453: i32 = (v451.len() as i32);
    let v454: i32 = v452.wrapping_add(v453);
    let v455: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v454 as usize]);
    let mut v456: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v454, &v456) {
        let v458: i32 = v456.borrow().l0;
        let v459: bool = v458 < v452;
        let v463: f64 = if v459 {
            let v460: f64 = v450[v458 as usize].get();
            v460
        } else {
            let v461: i32 = v458.wrapping_sub(v452);
            let v462: f64 = v451[v461 as usize].get();
            v462
        };
        v455[v458 as usize].set(v463);
        let v464: i32 = v458.wrapping_add(1i32);
        v456.borrow_mut().l0 = v464;
        ()
    };
    let v465: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2105.0f64), std::cell::Cell::new(2095.0f64), std::cell::Cell::new(2071.0f64), std::cell::Cell::new(2088.0f64), std::cell::Cell::new(2071.0f64), std::cell::Cell::new(2096.0f64)]);
    let v466: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2088.0f64), std::cell::Cell::new(2068.0f64), std::cell::Cell::new(2113.0f64), std::cell::Cell::new(2132.0f64), std::cell::Cell::new(2131.0f64), std::cell::Cell::new(2076.0f64)]);
    let v467: i32 = (v465.len() as i32);
    let v468: i32 = (v466.len() as i32);
    let v469: i32 = v467.wrapping_add(v468);
    let v470: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v469 as usize]);
    let mut v471: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v469, &v471) {
        let v473: i32 = v471.borrow().l0;
        let v474: bool = v473 < v467;
        let v478: f64 = if v474 {
            let v475: f64 = v465[v473 as usize].get();
            v475
        } else {
            let v476: i32 = v473.wrapping_sub(v467);
            let v477: f64 = v466[v476 as usize].get();
            v477
        };
        v470[v473 as usize].set(v478);
        let v479: i32 = v473.wrapping_add(1i32);
        v471.borrow_mut().l0 = v479;
        ()
    };
    let v480: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2997.0f64), std::cell::Cell::new(3003.0f64), std::cell::Cell::new(2998.0f64), std::cell::Cell::new(2998.0f64), std::cell::Cell::new(2993.0f64), std::cell::Cell::new(2987.0f64)]);
    let v481: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2994.0f64), std::cell::Cell::new(2996.0f64), std::cell::Cell::new(2988.0f64), std::cell::Cell::new(3007.0f64), std::cell::Cell::new(2991.0f64), std::cell::Cell::new(2993.0f64)]);
    let v482: i32 = (v480.len() as i32);
    let v483: i32 = (v481.len() as i32);
    let v484: i32 = v482.wrapping_add(v483);
    let v485: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v484 as usize]);
    let mut v486: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v484, &v486) {
        let v488: i32 = v486.borrow().l0;
        let v489: bool = v488 < v482;
        let v493: f64 = if v489 {
            let v490: f64 = v480[v488 as usize].get();
            v490
        } else {
            let v491: i32 = v488.wrapping_sub(v482);
            let v492: f64 = v481[v491 as usize].get();
            v492
        };
        v485[v488 as usize].set(v493);
        let v494: i32 = v488.wrapping_add(1i32);
        v486.borrow_mut().l0 = v494;
        ()
    };
    let v495: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2991.0f64), std::cell::Cell::new(3010.0f64), std::cell::Cell::new(2994.0f64), std::cell::Cell::new(3000.0f64), std::cell::Cell::new(3001.0f64), std::cell::Cell::new(2993.0f64)]);
    let v496: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2994.0f64), std::cell::Cell::new(3001.0f64), std::cell::Cell::new(2999.0f64), std::cell::Cell::new(3012.0f64), std::cell::Cell::new(2997.0f64), std::cell::Cell::new(2992.0f64)]);
    let v497: i32 = (v495.len() as i32);
    let v498: i32 = (v496.len() as i32);
    let v499: i32 = v497.wrapping_add(v498);
    let v500: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v499 as usize]);
    let mut v501: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v499, &v501) {
        let v503: i32 = v501.borrow().l0;
        let v504: bool = v503 < v497;
        let v508: f64 = if v504 {
            let v505: f64 = v495[v503 as usize].get();
            v505
        } else {
            let v506: i32 = v503.wrapping_sub(v497);
            let v507: f64 = v496[v506 as usize].get();
            v507
        };
        v500[v503 as usize].set(v508);
        let v509: i32 = v503.wrapping_add(1i32);
        v501.borrow_mut().l0 = v509;
        ()
    };
    let v510: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2522.0f64), std::cell::Cell::new(2663.0f64), std::cell::Cell::new(2672.0f64), std::cell::Cell::new(2665.0f64), std::cell::Cell::new(2643.0f64), std::cell::Cell::new(2768.0f64)]);
    let v511: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2549.0f64), std::cell::Cell::new(2615.0f64), std::cell::Cell::new(2681.0f64), std::cell::Cell::new(2660.0f64), std::cell::Cell::new(2728.0f64), std::cell::Cell::new(2571.0f64)]);
    let v512: i32 = (v510.len() as i32);
    let v513: i32 = (v511.len() as i32);
    let v514: i32 = v512.wrapping_add(v513);
    let v515: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v514 as usize]);
    let mut v516: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v514, &v516) {
        let v518: i32 = v516.borrow().l0;
        let v519: bool = v518 < v512;
        let v523: f64 = if v519 {
            let v520: f64 = v510[v518 as usize].get();
            v520
        } else {
            let v521: i32 = v518.wrapping_sub(v512);
            let v522: f64 = v511[v521 as usize].get();
            v522
        };
        v515[v518 as usize].set(v523);
        let v524: i32 = v518.wrapping_add(1i32);
        v516.borrow_mut().l0 = v524;
        ()
    };
    let v525: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2693.0f64), std::cell::Cell::new(2682.0f64), std::cell::Cell::new(2640.0f64), std::cell::Cell::new(2716.0f64), std::cell::Cell::new(2683.0f64), std::cell::Cell::new(2701.0f64)]);
    let v526: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2664.0f64), std::cell::Cell::new(2658.0f64), std::cell::Cell::new(2794.0f64), std::cell::Cell::new(2612.0f64), std::cell::Cell::new(2673.0f64), std::cell::Cell::new(2567.0f64)]);
    let v527: i32 = (v525.len() as i32);
    let v528: i32 = (v526.len() as i32);
    let v529: i32 = v527.wrapping_add(v528);
    let v530: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v529 as usize]);
    let mut v531: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v529, &v531) {
        let v533: i32 = v531.borrow().l0;
        let v534: bool = v533 < v527;
        let v538: f64 = if v534 {
            let v535: f64 = v525[v533 as usize].get();
            v535
        } else {
            let v536: i32 = v533.wrapping_sub(v527);
            let v537: f64 = v526[v536 as usize].get();
            v537
        };
        v530[v533 as usize].set(v538);
        let v539: i32 = v533.wrapping_add(1i32);
        v531.borrow_mut().l0 = v539;
        ()
    };
    let v540: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(900.0f64), std::cell::Cell::new(874.0f64), std::cell::Cell::new(896.0f64), std::cell::Cell::new(925.0f64), std::cell::Cell::new(891.0f64), std::cell::Cell::new(902.0f64)]);
    let v541: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(891.0f64), std::cell::Cell::new(888.0f64), std::cell::Cell::new(886.0f64), std::cell::Cell::new(915.0f64), std::cell::Cell::new(891.0f64), std::cell::Cell::new(887.0f64)]);
    let v542: i32 = (v540.len() as i32);
    let v543: i32 = (v541.len() as i32);
    let v544: i32 = v542.wrapping_add(v543);
    let v545: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v544 as usize]);
    let mut v546: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v544, &v546) {
        let v548: i32 = v546.borrow().l0;
        let v549: bool = v548 < v542;
        let v553: f64 = if v549 {
            let v550: f64 = v540[v548 as usize].get();
            v550
        } else {
            let v551: i32 = v548.wrapping_sub(v542);
            let v552: f64 = v541[v551 as usize].get();
            v552
        };
        v545[v548 as usize].set(v553);
        let v554: i32 = v548.wrapping_add(1i32);
        v546.borrow_mut().l0 = v554;
        ()
    };
    let v555: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(901.0f64), std::cell::Cell::new(894.0f64), std::cell::Cell::new(900.0f64), std::cell::Cell::new(895.0f64), std::cell::Cell::new(893.0f64), std::cell::Cell::new(879.0f64)]);
    let v556: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(888.0f64), std::cell::Cell::new(880.0f64), std::cell::Cell::new(895.0f64), std::cell::Cell::new(893.0f64), std::cell::Cell::new(887.0f64), std::cell::Cell::new(894.0f64)]);
    let v557: i32 = (v555.len() as i32);
    let v558: i32 = (v556.len() as i32);
    let v559: i32 = v557.wrapping_add(v558);
    let v560: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v559 as usize]);
    let mut v561: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v559, &v561) {
        let v563: i32 = v561.borrow().l0;
        let v564: bool = v563 < v557;
        let v568: f64 = if v564 {
            let v565: f64 = v555[v563 as usize].get();
            v565
        } else {
            let v566: i32 = v563.wrapping_sub(v557);
            let v567: f64 = v556[v566 as usize].get();
            v567
        };
        v560[v563 as usize].set(v568);
        let v569: i32 = v563.wrapping_add(1i32);
        v561.borrow_mut().l0 = v569;
        ()
    };
    let v570: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(1239.0f64), std::cell::Cell::new(1131.0f64), std::cell::Cell::new(1116.0f64), std::cell::Cell::new(1128.0f64), std::cell::Cell::new(1139.0f64), std::cell::Cell::new(1156.0f64)]);
    let v571: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(1143.0f64), std::cell::Cell::new(1153.0f64), std::cell::Cell::new(1139.0f64), std::cell::Cell::new(1148.0f64), std::cell::Cell::new(1126.0f64), std::cell::Cell::new(1180.0f64)]);
    let v572: i32 = (v570.len() as i32);
    let v573: i32 = (v571.len() as i32);
    let v574: i32 = v572.wrapping_add(v573);
    let v575: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v574 as usize]);
    let mut v576: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v574, &v576) {
        let v578: i32 = v576.borrow().l0;
        let v579: bool = v578 < v572;
        let v583: f64 = if v579 {
            let v580: f64 = v570[v578 as usize].get();
            v580
        } else {
            let v581: i32 = v578.wrapping_sub(v572);
            let v582: f64 = v571[v581 as usize].get();
            v582
        };
        v575[v578 as usize].set(v583);
        let v584: i32 = v578.wrapping_add(1i32);
        v576.borrow_mut().l0 = v584;
        ()
    };
    let v585: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(1139.0f64), std::cell::Cell::new(1117.0f64), std::cell::Cell::new(1121.0f64), std::cell::Cell::new(1162.0f64), std::cell::Cell::new(1157.0f64), std::cell::Cell::new(1130.0f64)]);
    let v586: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(1136.0f64), std::cell::Cell::new(1133.0f64), std::cell::Cell::new(1135.0f64), std::cell::Cell::new(1163.0f64), std::cell::Cell::new(1138.0f64), std::cell::Cell::new(1153.0f64)]);
    let v587: i32 = (v585.len() as i32);
    let v588: i32 = (v586.len() as i32);
    let v589: i32 = v587.wrapping_add(v588);
    let v590: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v589 as usize]);
    let mut v591: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v589, &v591) {
        let v593: i32 = v591.borrow().l0;
        let v594: bool = v593 < v587;
        let v598: f64 = if v594 {
            let v595: f64 = v585[v593 as usize].get();
            v595
        } else {
            let v596: i32 = v593.wrapping_sub(v587);
            let v597: f64 = v586[v596 as usize].get();
            v597
        };
        v590[v593 as usize].set(v598);
        let v599: i32 = v593.wrapping_add(1i32);
        v591.borrow_mut().l0 = v599;
        ()
    };
    let v600: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(949.0f64), std::cell::Cell::new(934.0f64), std::cell::Cell::new(966.0f64), std::cell::Cell::new(967.0f64), std::cell::Cell::new(968.0f64), std::cell::Cell::new(959.0f64)]);
    let v601: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(957.0f64), std::cell::Cell::new(956.0f64), std::cell::Cell::new(1005.0f64), std::cell::Cell::new(975.0f64), std::cell::Cell::new(964.0f64), std::cell::Cell::new(970.0f64)]);
    let v602: i32 = (v600.len() as i32);
    let v603: i32 = (v601.len() as i32);
    let v604: i32 = v602.wrapping_add(v603);
    let v605: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v604 as usize]);
    let mut v606: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v604, &v606) {
        let v608: i32 = v606.borrow().l0;
        let v609: bool = v608 < v602;
        let v613: f64 = if v609 {
            let v610: f64 = v600[v608 as usize].get();
            v610
        } else {
            let v611: i32 = v608.wrapping_sub(v602);
            let v612: f64 = v601[v611 as usize].get();
            v612
        };
        v605[v608 as usize].set(v613);
        let v614: i32 = v608.wrapping_add(1i32);
        v606.borrow_mut().l0 = v614;
        ()
    };
    let v615: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(949.0f64), std::cell::Cell::new(937.0f64), std::cell::Cell::new(965.0f64), std::cell::Cell::new(963.0f64), std::cell::Cell::new(950.0f64), std::cell::Cell::new(1027.0f64)]);
    let v616: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(958.0f64), std::cell::Cell::new(960.0f64), std::cell::Cell::new(1015.0f64), std::cell::Cell::new(998.0f64), std::cell::Cell::new(955.0f64), std::cell::Cell::new(961.0f64)]);
    let v617: i32 = (v615.len() as i32);
    let v618: i32 = (v616.len() as i32);
    let v619: i32 = v617.wrapping_add(v618);
    let v620: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v619 as usize]);
    let mut v621: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v619, &v621) {
        let v623: i32 = v621.borrow().l0;
        let v624: bool = v623 < v617;
        let v628: f64 = if v624 {
            let v625: f64 = v615[v623 as usize].get();
            v625
        } else {
            let v626: i32 = v623.wrapping_sub(v617);
            let v627: f64 = v616[v626 as usize].get();
            v627
        };
        v620[v623 as usize].set(v628);
        let v629: i32 = v623.wrapping_add(1i32);
        v621.borrow_mut().l0 = v629;
        ()
    };
    let v630: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(305.0f64), std::cell::Cell::new(296.0f64), std::cell::Cell::new(298.0f64), std::cell::Cell::new(295.0f64), std::cell::Cell::new(303.0f64), std::cell::Cell::new(379.0f64)]);
    let v631: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(305.0f64), std::cell::Cell::new(297.0f64), std::cell::Cell::new(305.0f64), std::cell::Cell::new(312.0f64), std::cell::Cell::new(321.0f64), std::cell::Cell::new(289.0f64)]);
    let v632: i32 = (v630.len() as i32);
    let v633: i32 = (v631.len() as i32);
    let v634: i32 = v632.wrapping_add(v633);
    let v635: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v634 as usize]);
    let mut v636: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v634, &v636) {
        let v638: i32 = v636.borrow().l0;
        let v639: bool = v638 < v632;
        let v643: f64 = if v639 {
            let v640: f64 = v630[v638 as usize].get();
            v640
        } else {
            let v641: i32 = v638.wrapping_sub(v632);
            let v642: f64 = v631[v641 as usize].get();
            v642
        };
        v635[v638 as usize].set(v643);
        let v644: i32 = v638.wrapping_add(1i32);
        v636.borrow_mut().l0 = v644;
        ()
    };
    let v645: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(303.0f64), std::cell::Cell::new(304.0f64), std::cell::Cell::new(292.0f64), std::cell::Cell::new(295.0f64), std::cell::Cell::new(474.0f64), std::cell::Cell::new(309.0f64)]);
    let v646: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(294.0f64), std::cell::Cell::new(301.0f64), std::cell::Cell::new(305.0f64), std::cell::Cell::new(303.0f64), std::cell::Cell::new(318.0f64), std::cell::Cell::new(298.0f64)]);
    let v647: i32 = (v645.len() as i32);
    let v648: i32 = (v646.len() as i32);
    let v649: i32 = v647.wrapping_add(v648);
    let v650: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v649 as usize]);
    let mut v651: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v649, &v651) {
        let v653: i32 = v651.borrow().l0;
        let v654: bool = v653 < v647;
        let v658: f64 = if v654 {
            let v655: f64 = v645[v653 as usize].get();
            v655
        } else {
            let v656: i32 = v653.wrapping_sub(v647);
            let v657: f64 = v646[v656 as usize].get();
            v657
        };
        v650[v653 as usize].set(v658);
        let v659: i32 = v653.wrapping_add(1i32);
        v651.borrow_mut().l0 = v659;
        ()
    };
    let v660: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(399.0f64), std::cell::Cell::new(402.0f64), std::cell::Cell::new(393.0f64), std::cell::Cell::new(392.0f64), std::cell::Cell::new(430.0f64), std::cell::Cell::new(396.0f64)]);
    let v661: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(410.0f64), std::cell::Cell::new(390.0f64), std::cell::Cell::new(402.0f64), std::cell::Cell::new(411.0f64), std::cell::Cell::new(395.0f64), std::cell::Cell::new(348.0f64)]);
    let v662: i32 = (v660.len() as i32);
    let v663: i32 = (v661.len() as i32);
    let v664: i32 = v662.wrapping_add(v663);
    let v665: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v664 as usize]);
    let mut v666: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v664, &v666) {
        let v668: i32 = v666.borrow().l0;
        let v669: bool = v668 < v662;
        let v673: f64 = if v669 {
            let v670: f64 = v660[v668 as usize].get();
            v670
        } else {
            let v671: i32 = v668.wrapping_sub(v662);
            let v672: f64 = v661[v671 as usize].get();
            v672
        };
        v665[v668 as usize].set(v673);
        let v674: i32 = v668.wrapping_add(1i32);
        v666.borrow_mut().l0 = v674;
        ()
    };
    let v675: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(393.0f64), std::cell::Cell::new(387.0f64), std::cell::Cell::new(398.0f64), std::cell::Cell::new(382.0f64), std::cell::Cell::new(419.0f64), std::cell::Cell::new(392.0f64)]);
    let v676: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(401.0f64), std::cell::Cell::new(391.0f64), std::cell::Cell::new(407.0f64), std::cell::Cell::new(401.0f64), std::cell::Cell::new(363.0f64), std::cell::Cell::new(376.0f64)]);
    let v677: i32 = (v675.len() as i32);
    let v678: i32 = (v676.len() as i32);
    let v679: i32 = v677.wrapping_add(v678);
    let v680: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v679 as usize]);
    let mut v681: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v679, &v681) {
        let v683: i32 = v681.borrow().l0;
        let v684: bool = v683 < v677;
        let v688: f64 = if v684 {
            let v685: f64 = v675[v683 as usize].get();
            v685
        } else {
            let v686: i32 = v683.wrapping_sub(v677);
            let v687: f64 = v676[v686 as usize].get();
            v687
        };
        v680[v683 as usize].set(v688);
        let v689: i32 = v683.wrapping_add(1i32);
        v681.borrow_mut().l0 = v689;
        ()
    };
    let v690: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(490.0f64), std::cell::Cell::new(461.0f64), std::cell::Cell::new(510.0f64), std::cell::Cell::new(480.0f64), std::cell::Cell::new(518.0f64), std::cell::Cell::new(564.0f64)]);
    let v691: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(444.0f64), std::cell::Cell::new(534.0f64), std::cell::Cell::new(561.0f64), std::cell::Cell::new(467.0f64), std::cell::Cell::new(496.0f64), std::cell::Cell::new(460.0f64)]);
    let v692: i32 = (v690.len() as i32);
    let v693: i32 = (v691.len() as i32);
    let v694: i32 = v692.wrapping_add(v693);
    let v695: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v694 as usize]);
    let mut v696: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v694, &v696) {
        let v698: i32 = v696.borrow().l0;
        let v699: bool = v698 < v692;
        let v703: f64 = if v699 {
            let v700: f64 = v690[v698 as usize].get();
            v700
        } else {
            let v701: i32 = v698.wrapping_sub(v692);
            let v702: f64 = v691[v701 as usize].get();
            v702
        };
        v695[v698 as usize].set(v703);
        let v704: i32 = v698.wrapping_add(1i32);
        v696.borrow_mut().l0 = v704;
        ()
    };
    let v705: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(511.0f64), std::cell::Cell::new(503.0f64), std::cell::Cell::new(514.0f64), std::cell::Cell::new(425.0f64), std::cell::Cell::new(534.0f64), std::cell::Cell::new(508.0f64)]);
    let v706: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(513.0f64), std::cell::Cell::new(498.0f64), std::cell::Cell::new(518.0f64), std::cell::Cell::new(536.0f64), std::cell::Cell::new(525.0f64), std::cell::Cell::new(465.0f64)]);
    let v707: i32 = (v705.len() as i32);
    let v708: i32 = (v706.len() as i32);
    let v709: i32 = v707.wrapping_add(v708);
    let v710: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v709 as usize]);
    let mut v711: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v709, &v711) {
        let v713: i32 = v711.borrow().l0;
        let v714: bool = v713 < v707;
        let v718: f64 = if v714 {
            let v715: f64 = v705[v713 as usize].get();
            v715
        } else {
            let v716: i32 = v713.wrapping_sub(v707);
            let v717: f64 = v706[v716 as usize].get();
            v717
        };
        v710[v713 as usize].set(v718);
        let v719: i32 = v713.wrapping_add(1i32);
        v711.borrow_mut().l0 = v719;
        ()
    };
    let v720: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2388.0f64), std::cell::Cell::new(2377.0f64), std::cell::Cell::new(2400.0f64), std::cell::Cell::new(2404.0f64), std::cell::Cell::new(2385.0f64), std::cell::Cell::new(2377.0f64)]);
    let v721: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2379.0f64), std::cell::Cell::new(2371.0f64), std::cell::Cell::new(2386.0f64), std::cell::Cell::new(2383.0f64), std::cell::Cell::new(2380.0f64), std::cell::Cell::new(2375.0f64)]);
    let v722: i32 = (v720.len() as i32);
    let v723: i32 = (v721.len() as i32);
    let v724: i32 = v722.wrapping_add(v723);
    let v725: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v724 as usize]);
    let mut v726: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v724, &v726) {
        let v728: i32 = v726.borrow().l0;
        let v729: bool = v728 < v722;
        let v733: f64 = if v729 {
            let v730: f64 = v720[v728 as usize].get();
            v730
        } else {
            let v731: i32 = v728.wrapping_sub(v722);
            let v732: f64 = v721[v731 as usize].get();
            v732
        };
        v725[v728 as usize].set(v733);
        let v734: i32 = v728.wrapping_add(1i32);
        v726.borrow_mut().l0 = v734;
        ()
    };
    let v735: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2424.0f64), std::cell::Cell::new(2390.0f64), std::cell::Cell::new(2377.0f64), std::cell::Cell::new(2403.0f64), std::cell::Cell::new(2370.0f64), std::cell::Cell::new(2408.0f64)]);
    let v736: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2391.0f64), std::cell::Cell::new(2420.0f64), std::cell::Cell::new(2383.0f64), std::cell::Cell::new(2384.0f64), std::cell::Cell::new(2366.0f64), std::cell::Cell::new(2377.0f64)]);
    let v737: i32 = (v735.len() as i32);
    let v738: i32 = (v736.len() as i32);
    let v739: i32 = v737.wrapping_add(v738);
    let v740: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v739 as usize]);
    let mut v741: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v739, &v741) {
        let v743: i32 = v741.borrow().l0;
        let v744: bool = v743 < v737;
        let v748: f64 = if v744 {
            let v745: f64 = v735[v743 as usize].get();
            v745
        } else {
            let v746: i32 = v743.wrapping_sub(v737);
            let v747: f64 = v736[v746 as usize].get();
            v747
        };
        v740[v743 as usize].set(v748);
        let v749: i32 = v743.wrapping_add(1i32);
        v741.borrow_mut().l0 = v749;
        ()
    };
    let v750: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2586.0f64), std::cell::Cell::new(2582.0f64), std::cell::Cell::new(2583.0f64), std::cell::Cell::new(2575.0f64), std::cell::Cell::new(2560.0f64), std::cell::Cell::new(2586.0f64)]);
    let v751: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2561.0f64), std::cell::Cell::new(2601.0f64), std::cell::Cell::new(2576.0f64), std::cell::Cell::new(2582.0f64), std::cell::Cell::new(2576.0f64), std::cell::Cell::new(2576.0f64)]);
    let v752: i32 = (v750.len() as i32);
    let v753: i32 = (v751.len() as i32);
    let v754: i32 = v752.wrapping_add(v753);
    let v755: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v754 as usize]);
    let mut v756: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v754, &v756) {
        let v758: i32 = v756.borrow().l0;
        let v759: bool = v758 < v752;
        let v763: f64 = if v759 {
            let v760: f64 = v750[v758 as usize].get();
            v760
        } else {
            let v761: i32 = v758.wrapping_sub(v752);
            let v762: f64 = v751[v761 as usize].get();
            v762
        };
        v755[v758 as usize].set(v763);
        let v764: i32 = v758.wrapping_add(1i32);
        v756.borrow_mut().l0 = v764;
        ()
    };
    let v765: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2561.0f64), std::cell::Cell::new(2558.0f64), std::cell::Cell::new(2563.0f64), std::cell::Cell::new(2592.0f64), std::cell::Cell::new(2577.0f64), std::cell::Cell::new(2581.0f64)]);
    let v766: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2560.0f64), std::cell::Cell::new(2583.0f64), std::cell::Cell::new(2569.0f64), std::cell::Cell::new(2574.0f64), std::cell::Cell::new(2599.0f64), std::cell::Cell::new(2566.0f64)]);
    let v767: i32 = (v765.len() as i32);
    let v768: i32 = (v766.len() as i32);
    let v769: i32 = v767.wrapping_add(v768);
    let v770: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v769 as usize]);
    let mut v771: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v769, &v771) {
        let v773: i32 = v771.borrow().l0;
        let v774: bool = v773 < v767;
        let v778: f64 = if v774 {
            let v775: f64 = v765[v773 as usize].get();
            v775
        } else {
            let v776: i32 = v773.wrapping_sub(v767);
            let v777: f64 = v766[v776 as usize].get();
            v777
        };
        v770[v773 as usize].set(v778);
        let v779: i32 = v773.wrapping_add(1i32);
        v771.borrow_mut().l0 = v779;
        ()
    };
    let v780: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2716.0f64), std::cell::Cell::new(2717.0f64), std::cell::Cell::new(2708.0f64), std::cell::Cell::new(2729.0f64), std::cell::Cell::new(2705.0f64), std::cell::Cell::new(2701.0f64)]);
    let v781: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2705.0f64), std::cell::Cell::new(2737.0f64), std::cell::Cell::new(2709.0f64), std::cell::Cell::new(2755.0f64), std::cell::Cell::new(2769.0f64), std::cell::Cell::new(2715.0f64)]);
    let v782: i32 = (v780.len() as i32);
    let v783: i32 = (v781.len() as i32);
    let v784: i32 = v782.wrapping_add(v783);
    let v785: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v784 as usize]);
    let mut v786: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v784, &v786) {
        let v788: i32 = v786.borrow().l0;
        let v789: bool = v788 < v782;
        let v793: f64 = if v789 {
            let v790: f64 = v780[v788 as usize].get();
            v790
        } else {
            let v791: i32 = v788.wrapping_sub(v782);
            let v792: f64 = v781[v791 as usize].get();
            v792
        };
        v785[v788 as usize].set(v793);
        let v794: i32 = v788.wrapping_add(1i32);
        v786.borrow_mut().l0 = v794;
        ()
    };
    let v795: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2757.0f64), std::cell::Cell::new(2700.0f64), std::cell::Cell::new(2711.0f64), std::cell::Cell::new(2756.0f64), std::cell::Cell::new(2741.0f64), std::cell::Cell::new(2766.0f64)]);
    let v796: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2729.0f64), std::cell::Cell::new(2710.0f64), std::cell::Cell::new(2699.0f64), std::cell::Cell::new(2726.0f64), std::cell::Cell::new(2697.0f64), std::cell::Cell::new(2793.0f64)]);
    let v797: i32 = (v795.len() as i32);
    let v798: i32 = (v796.len() as i32);
    let v799: i32 = v797.wrapping_add(v798);
    let v800: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v799 as usize]);
    let mut v801: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v799, &v801) {
        let v803: i32 = v801.borrow().l0;
        let v804: bool = v803 < v797;
        let v808: f64 = if v804 {
            let v805: f64 = v795[v803 as usize].get();
            v805
        } else {
            let v806: i32 = v803.wrapping_sub(v797);
            let v807: f64 = v796[v806 as usize].get();
            v807
        };
        v800[v803 as usize].set(v808);
        let v809: i32 = v803.wrapping_add(1i32);
        v801.borrow_mut().l0 = v809;
        ()
    };
    let v810: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(731.0f64), std::cell::Cell::new(741.0f64), std::cell::Cell::new(747.0f64), std::cell::Cell::new(734.0f64), std::cell::Cell::new(735.0f64), std::cell::Cell::new(733.0f64)]);
    let v811: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(728.0f64), std::cell::Cell::new(739.0f64), std::cell::Cell::new(748.0f64), std::cell::Cell::new(733.0f64), std::cell::Cell::new(743.0f64), std::cell::Cell::new(744.0f64)]);
    let v812: i32 = (v810.len() as i32);
    let v813: i32 = (v811.len() as i32);
    let v814: i32 = v812.wrapping_add(v813);
    let v815: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v814 as usize]);
    let mut v816: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v814, &v816) {
        let v818: i32 = v816.borrow().l0;
        let v819: bool = v818 < v812;
        let v823: f64 = if v819 {
            let v820: f64 = v810[v818 as usize].get();
            v820
        } else {
            let v821: i32 = v818.wrapping_sub(v812);
            let v822: f64 = v811[v821 as usize].get();
            v822
        };
        v815[v818 as usize].set(v823);
        let v824: i32 = v818.wrapping_add(1i32);
        v816.borrow_mut().l0 = v824;
        ()
    };
    let v825: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(722.0f64), std::cell::Cell::new(732.0f64), std::cell::Cell::new(748.0f64), std::cell::Cell::new(730.0f64), std::cell::Cell::new(717.0f64), std::cell::Cell::new(723.0f64)]);
    let v826: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(739.0f64), std::cell::Cell::new(730.0f64), std::cell::Cell::new(733.0f64), std::cell::Cell::new(734.0f64), std::cell::Cell::new(768.0f64), std::cell::Cell::new(740.0f64)]);
    let v827: i32 = (v825.len() as i32);
    let v828: i32 = (v826.len() as i32);
    let v829: i32 = v827.wrapping_add(v828);
    let v830: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v829 as usize]);
    let mut v831: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v829, &v831) {
        let v833: i32 = v831.borrow().l0;
        let v834: bool = v833 < v827;
        let v838: f64 = if v834 {
            let v835: f64 = v825[v833 as usize].get();
            v835
        } else {
            let v836: i32 = v833.wrapping_sub(v827);
            let v837: f64 = v826[v836 as usize].get();
            v837
        };
        v830[v833 as usize].set(v838);
        let v839: i32 = v833.wrapping_add(1i32);
        v831.borrow_mut().l0 = v839;
        ()
    };
    let v840: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(746.0f64), std::cell::Cell::new(755.0f64), std::cell::Cell::new(750.0f64), std::cell::Cell::new(746.0f64), std::cell::Cell::new(756.0f64), std::cell::Cell::new(743.0f64)]);
    let v841: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(745.0f64), std::cell::Cell::new(756.0f64), std::cell::Cell::new(747.0f64), std::cell::Cell::new(757.0f64), std::cell::Cell::new(745.0f64), std::cell::Cell::new(747.0f64)]);
    let v842: i32 = (v840.len() as i32);
    let v843: i32 = (v841.len() as i32);
    let v844: i32 = v842.wrapping_add(v843);
    let v845: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v844 as usize]);
    let mut v846: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v844, &v846) {
        let v848: i32 = v846.borrow().l0;
        let v849: bool = v848 < v842;
        let v853: f64 = if v849 {
            let v850: f64 = v840[v848 as usize].get();
            v850
        } else {
            let v851: i32 = v848.wrapping_sub(v842);
            let v852: f64 = v841[v851 as usize].get();
            v852
        };
        v845[v848 as usize].set(v853);
        let v854: i32 = v848.wrapping_add(1i32);
        v846.borrow_mut().l0 = v854;
        ()
    };
    let v855: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(742.0f64), std::cell::Cell::new(752.0f64), std::cell::Cell::new(750.0f64), std::cell::Cell::new(761.0f64), std::cell::Cell::new(767.0f64), std::cell::Cell::new(753.0f64)]);
    let v856: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(749.0f64), std::cell::Cell::new(753.0f64), std::cell::Cell::new(752.0f64), std::cell::Cell::new(750.0f64), std::cell::Cell::new(746.0f64), std::cell::Cell::new(760.0f64)]);
    let v857: i32 = (v855.len() as i32);
    let v858: i32 = (v856.len() as i32);
    let v859: i32 = v857.wrapping_add(v858);
    let v860: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v859 as usize]);
    let mut v861: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v859, &v861) {
        let v863: i32 = v861.borrow().l0;
        let v864: bool = v863 < v857;
        let v868: f64 = if v864 {
            let v865: f64 = v855[v863 as usize].get();
            v865
        } else {
            let v866: i32 = v863.wrapping_sub(v857);
            let v867: f64 = v856[v866 as usize].get();
            v867
        };
        v860[v863 as usize].set(v868);
        let v869: i32 = v863.wrapping_add(1i32);
        v861.borrow_mut().l0 = v869;
        ()
    };
    let v870: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(933.0f64), std::cell::Cell::new(991.0f64), std::cell::Cell::new(958.0f64), std::cell::Cell::new(928.0f64), std::cell::Cell::new(970.0f64), std::cell::Cell::new(955.0f64)]);
    let v871: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(1007.0f64), std::cell::Cell::new(967.0f64), std::cell::Cell::new(1017.0f64), std::cell::Cell::new(921.0f64), std::cell::Cell::new(956.0f64), std::cell::Cell::new(1046.0f64)]);
    let v872: i32 = (v870.len() as i32);
    let v873: i32 = (v871.len() as i32);
    let v874: i32 = v872.wrapping_add(v873);
    let v875: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v874 as usize]);
    let mut v876: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v874, &v876) {
        let v878: i32 = v876.borrow().l0;
        let v879: bool = v878 < v872;
        let v883: f64 = if v879 {
            let v880: f64 = v870[v878 as usize].get();
            v880
        } else {
            let v881: i32 = v878.wrapping_sub(v872);
            let v882: f64 = v871[v881 as usize].get();
            v882
        };
        v875[v878 as usize].set(v883);
        let v884: i32 = v878.wrapping_add(1i32);
        v876.borrow_mut().l0 = v884;
        ()
    };
    let v885: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(976.0f64), std::cell::Cell::new(921.0f64), std::cell::Cell::new(992.0f64), std::cell::Cell::new(937.0f64), std::cell::Cell::new(986.0f64), std::cell::Cell::new(1004.0f64)]);
    let v886: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(984.0f64), std::cell::Cell::new(1039.0f64), std::cell::Cell::new(998.0f64), std::cell::Cell::new(996.0f64), std::cell::Cell::new(1015.0f64), std::cell::Cell::new(959.0f64)]);
    let v887: i32 = (v885.len() as i32);
    let v888: i32 = (v886.len() as i32);
    let v889: i32 = v887.wrapping_add(v888);
    let v890: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v889 as usize]);
    let mut v891: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v889, &v891) {
        let v893: i32 = v891.borrow().l0;
        let v894: bool = v893 < v887;
        let v898: f64 = if v894 {
            let v895: f64 = v885[v893 as usize].get();
            v895
        } else {
            let v896: i32 = v893.wrapping_sub(v887);
            let v897: f64 = v886[v896 as usize].get();
            v897
        };
        v890[v893 as usize].set(v898);
        let v899: i32 = v893.wrapping_add(1i32);
        v891.borrow_mut().l0 = v899;
        ()
    };
    let v900: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(7091.0f64), std::cell::Cell::new(7066.0f64), std::cell::Cell::new(7021.0f64), std::cell::Cell::new(7071.0f64), std::cell::Cell::new(7019.0f64), std::cell::Cell::new(7027.0f64)]);
    let v901: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(7434.0f64), std::cell::Cell::new(6990.0f64), std::cell::Cell::new(7415.0f64), std::cell::Cell::new(7111.0f64), std::cell::Cell::new(7007.0f64), std::cell::Cell::new(7206.0f64)]);
    let v902: i32 = (v900.len() as i32);
    let v903: i32 = (v901.len() as i32);
    let v904: i32 = v902.wrapping_add(v903);
    let v905: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v904 as usize]);
    let mut v906: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v904, &v906) {
        let v908: i32 = v906.borrow().l0;
        let v909: bool = v908 < v902;
        let v913: f64 = if v909 {
            let v910: f64 = v900[v908 as usize].get();
            v910
        } else {
            let v911: i32 = v908.wrapping_sub(v902);
            let v912: f64 = v901[v911 as usize].get();
            v912
        };
        v905[v908 as usize].set(v913);
        let v914: i32 = v908.wrapping_add(1i32);
        v906.borrow_mut().l0 = v914;
        ()
    };
    let v915: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(7059.0f64), std::cell::Cell::new(7060.0f64), std::cell::Cell::new(7054.0f64), std::cell::Cell::new(7122.0f64), std::cell::Cell::new(7118.0f64), std::cell::Cell::new(7128.0f64)]);
    let v916: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(7227.0f64), std::cell::Cell::new(6985.0f64), std::cell::Cell::new(7349.0f64), std::cell::Cell::new(7122.0f64), std::cell::Cell::new(7055.0f64), std::cell::Cell::new(7304.0f64)]);
    let v917: i32 = (v915.len() as i32);
    let v918: i32 = (v916.len() as i32);
    let v919: i32 = v917.wrapping_add(v918);
    let v920: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v919 as usize]);
    let mut v921: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v919, &v921) {
        let v923: i32 = v921.borrow().l0;
        let v924: bool = v923 < v917;
        let v928: f64 = if v924 {
            let v925: f64 = v915[v923 as usize].get();
            v925
        } else {
            let v926: i32 = v923.wrapping_sub(v917);
            let v927: f64 = v916[v926 as usize].get();
            v927
        };
        v920[v923 as usize].set(v928);
        let v929: i32 = v923.wrapping_add(1i32);
        v921.borrow_mut().l0 = v929;
        ()
    };
    let v930: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(10597.0f64), std::cell::Cell::new(10676.0f64), std::cell::Cell::new(10622.0f64), std::cell::Cell::new(10600.0f64), std::cell::Cell::new(10574.0f64), std::cell::Cell::new(10571.0f64)]);
    let v931: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(10630.0f64), std::cell::Cell::new(10623.0f64), std::cell::Cell::new(10635.0f64), std::cell::Cell::new(11129.0f64), std::cell::Cell::new(10603.0f64), std::cell::Cell::new(10615.0f64)]);
    let v932: i32 = (v930.len() as i32);
    let v933: i32 = (v931.len() as i32);
    let v934: i32 = v932.wrapping_add(v933);
    let v935: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v934 as usize]);
    let mut v936: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v934, &v936) {
        let v938: i32 = v936.borrow().l0;
        let v939: bool = v938 < v932;
        let v943: f64 = if v939 {
            let v940: f64 = v930[v938 as usize].get();
            v940
        } else {
            let v941: i32 = v938.wrapping_sub(v932);
            let v942: f64 = v931[v941 as usize].get();
            v942
        };
        v935[v938 as usize].set(v943);
        let v944: i32 = v938.wrapping_add(1i32);
        v936.borrow_mut().l0 = v944;
        ()
    };
    let v945: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(10599.0f64), std::cell::Cell::new(10698.0f64), std::cell::Cell::new(10631.0f64), std::cell::Cell::new(10662.0f64), std::cell::Cell::new(10635.0f64), std::cell::Cell::new(10619.0f64)]);
    let v946: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(10637.0f64), std::cell::Cell::new(10984.0f64), std::cell::Cell::new(10628.0f64), std::cell::Cell::new(11085.0f64), std::cell::Cell::new(10613.0f64), std::cell::Cell::new(10635.0f64)]);
    let v947: i32 = (v945.len() as i32);
    let v948: i32 = (v946.len() as i32);
    let v949: i32 = v947.wrapping_add(v948);
    let v950: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v949 as usize]);
    let mut v951: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v949, &v951) {
        let v953: i32 = v951.borrow().l0;
        let v954: bool = v953 < v947;
        let v958: f64 = if v954 {
            let v955: f64 = v945[v953 as usize].get();
            v955
        } else {
            let v956: i32 = v953.wrapping_sub(v947);
            let v957: f64 = v946[v956 as usize].get();
            v957
        };
        v950[v953 as usize].set(v958);
        let v959: i32 = v953.wrapping_add(1i32);
        v951.borrow_mut().l0 = v959;
        ()
    };
    let v960: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(8264.0f64), std::cell::Cell::new(8150.0f64), std::cell::Cell::new(8267.0f64), std::cell::Cell::new(8192.0f64), std::cell::Cell::new(8103.0f64), std::cell::Cell::new(8286.0f64)]);
    let v961: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(7946.0f64), std::cell::Cell::new(8189.0f64), std::cell::Cell::new(7904.0f64), std::cell::Cell::new(8144.0f64), std::cell::Cell::new(7798.0f64), std::cell::Cell::new(8195.0f64)]);
    let v962: i32 = (v960.len() as i32);
    let v963: i32 = (v961.len() as i32);
    let v964: i32 = v962.wrapping_add(v963);
    let v965: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v964 as usize]);
    let mut v966: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v964, &v966) {
        let v968: i32 = v966.borrow().l0;
        let v969: bool = v968 < v962;
        let v973: f64 = if v969 {
            let v970: f64 = v960[v968 as usize].get();
            v970
        } else {
            let v971: i32 = v968.wrapping_sub(v962);
            let v972: f64 = v961[v971 as usize].get();
            v972
        };
        v965[v968 as usize].set(v973);
        let v974: i32 = v968.wrapping_add(1i32);
        v966.borrow_mut().l0 = v974;
        ()
    };
    let v975: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(8278.0f64), std::cell::Cell::new(8128.0f64), std::cell::Cell::new(8210.0f64), std::cell::Cell::new(8164.0f64), std::cell::Cell::new(8174.0f64), std::cell::Cell::new(8223.0f64)]);
    let v976: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(7910.0f64), std::cell::Cell::new(8122.0f64), std::cell::Cell::new(8215.0f64), std::cell::Cell::new(8177.0f64), std::cell::Cell::new(7786.0f64), std::cell::Cell::new(8192.0f64)]);
    let v977: i32 = (v975.len() as i32);
    let v978: i32 = (v976.len() as i32);
    let v979: i32 = v977.wrapping_add(v978);
    let v980: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v979 as usize]);
    let mut v981: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v979, &v981) {
        let v983: i32 = v981.borrow().l0;
        let v984: bool = v983 < v977;
        let v988: f64 = if v984 {
            let v985: f64 = v975[v983 as usize].get();
            v985
        } else {
            let v986: i32 = v983.wrapping_sub(v977);
            let v987: f64 = v976[v986 as usize].get();
            v987
        };
        v980[v983 as usize].set(v988);
        let v989: i32 = v983.wrapping_add(1i32);
        v981.borrow_mut().l0 = v989;
        ()
    };
    let v990: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2094.0f64), std::cell::Cell::new(2076.0f64), std::cell::Cell::new(2122.0f64), std::cell::Cell::new(2085.0f64), std::cell::Cell::new(2098.0f64), std::cell::Cell::new(2106.0f64)]);
    let v991: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2127.0f64), std::cell::Cell::new(2137.0f64), std::cell::Cell::new(2062.0f64), std::cell::Cell::new(2094.0f64), std::cell::Cell::new(2089.0f64), std::cell::Cell::new(2088.0f64)]);
    let v992: i32 = (v990.len() as i32);
    let v993: i32 = (v991.len() as i32);
    let v994: i32 = v992.wrapping_add(v993);
    let v995: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v994 as usize]);
    let mut v996: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v994, &v996) {
        let v998: i32 = v996.borrow().l0;
        let v999: bool = v998 < v992;
        let v1003: f64 = if v999 {
            let v1000: f64 = v990[v998 as usize].get();
            v1000
        } else {
            let v1001: i32 = v998.wrapping_sub(v992);
            let v1002: f64 = v991[v1001 as usize].get();
            v1002
        };
        v995[v998 as usize].set(v1003);
        let v1004: i32 = v998.wrapping_add(1i32);
        v996.borrow_mut().l0 = v1004;
        ()
    };
    let v1005: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2084.0f64), std::cell::Cell::new(2075.0f64), std::cell::Cell::new(2085.0f64), std::cell::Cell::new(2092.0f64), std::cell::Cell::new(2066.0f64), std::cell::Cell::new(2072.0f64)]);
    let v1006: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2095.0f64), std::cell::Cell::new(2096.0f64), std::cell::Cell::new(2103.0f64), std::cell::Cell::new(2130.0f64), std::cell::Cell::new(2103.0f64), std::cell::Cell::new(2138.0f64)]);
    let v1007: i32 = (v1005.len() as i32);
    let v1008: i32 = (v1006.len() as i32);
    let v1009: i32 = v1007.wrapping_add(v1008);
    let v1010: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1009 as usize]);
    let mut v1011: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1009, &v1011) {
        let v1013: i32 = v1011.borrow().l0;
        let v1014: bool = v1013 < v1007;
        let v1018: f64 = if v1014 {
            let v1015: f64 = v1005[v1013 as usize].get();
            v1015
        } else {
            let v1016: i32 = v1013.wrapping_sub(v1007);
            let v1017: f64 = v1006[v1016 as usize].get();
            v1017
        };
        v1010[v1013 as usize].set(v1018);
        let v1019: i32 = v1013.wrapping_add(1i32);
        v1011.borrow_mut().l0 = v1019;
        ()
    };
    let v1020: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(3019.0f64), std::cell::Cell::new(3090.0f64), std::cell::Cell::new(3013.0f64), std::cell::Cell::new(3028.0f64), std::cell::Cell::new(3050.0f64), std::cell::Cell::new(3112.0f64)]);
    let v1021: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(3056.0f64), std::cell::Cell::new(3022.0f64), std::cell::Cell::new(3042.0f64), std::cell::Cell::new(3105.0f64), std::cell::Cell::new(3034.0f64), std::cell::Cell::new(3024.0f64)]);
    let v1022: i32 = (v1020.len() as i32);
    let v1023: i32 = (v1021.len() as i32);
    let v1024: i32 = v1022.wrapping_add(v1023);
    let v1025: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1024 as usize]);
    let mut v1026: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1024, &v1026) {
        let v1028: i32 = v1026.borrow().l0;
        let v1029: bool = v1028 < v1022;
        let v1033: f64 = if v1029 {
            let v1030: f64 = v1020[v1028 as usize].get();
            v1030
        } else {
            let v1031: i32 = v1028.wrapping_sub(v1022);
            let v1032: f64 = v1021[v1031 as usize].get();
            v1032
        };
        v1025[v1028 as usize].set(v1033);
        let v1034: i32 = v1028.wrapping_add(1i32);
        v1026.borrow_mut().l0 = v1034;
        ()
    };
    let v1035: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(3004.0f64), std::cell::Cell::new(3045.0f64), std::cell::Cell::new(3035.0f64), std::cell::Cell::new(3005.0f64), std::cell::Cell::new(3046.0f64), std::cell::Cell::new(3227.0f64)]);
    let v1036: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(3021.0f64), std::cell::Cell::new(3008.0f64), std::cell::Cell::new(3039.0f64), std::cell::Cell::new(3045.0f64), std::cell::Cell::new(3040.0f64), std::cell::Cell::new(3028.0f64)]);
    let v1037: i32 = (v1035.len() as i32);
    let v1038: i32 = (v1036.len() as i32);
    let v1039: i32 = v1037.wrapping_add(v1038);
    let v1040: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1039 as usize]);
    let mut v1041: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1039, &v1041) {
        let v1043: i32 = v1041.borrow().l0;
        let v1044: bool = v1043 < v1037;
        let v1048: f64 = if v1044 {
            let v1045: f64 = v1035[v1043 as usize].get();
            v1045
        } else {
            let v1046: i32 = v1043.wrapping_sub(v1037);
            let v1047: f64 = v1036[v1046 as usize].get();
            v1047
        };
        v1040[v1043 as usize].set(v1048);
        let v1049: i32 = v1043.wrapping_add(1i32);
        v1041.borrow_mut().l0 = v1049;
        ()
    };
    let v1050: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2465.0f64), std::cell::Cell::new(2453.0f64), std::cell::Cell::new(2478.0f64), std::cell::Cell::new(2585.0f64), std::cell::Cell::new(2553.0f64), std::cell::Cell::new(2714.0f64)]);
    let v1051: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2628.0f64), std::cell::Cell::new(2695.0f64), std::cell::Cell::new(2710.0f64), std::cell::Cell::new(2688.0f64), std::cell::Cell::new(2494.0f64), std::cell::Cell::new(2662.0f64)]);
    let v1052: i32 = (v1050.len() as i32);
    let v1053: i32 = (v1051.len() as i32);
    let v1054: i32 = v1052.wrapping_add(v1053);
    let v1055: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1054 as usize]);
    let mut v1056: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1054, &v1056) {
        let v1058: i32 = v1056.borrow().l0;
        let v1059: bool = v1058 < v1052;
        let v1063: f64 = if v1059 {
            let v1060: f64 = v1050[v1058 as usize].get();
            v1060
        } else {
            let v1061: i32 = v1058.wrapping_sub(v1052);
            let v1062: f64 = v1051[v1061 as usize].get();
            v1062
        };
        v1055[v1058 as usize].set(v1063);
        let v1064: i32 = v1058.wrapping_add(1i32);
        v1056.borrow_mut().l0 = v1064;
        ()
    };
    let v1065: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2509.0f64), std::cell::Cell::new(2589.0f64), std::cell::Cell::new(2637.0f64), std::cell::Cell::new(2626.0f64), std::cell::Cell::new(2519.0f64), std::cell::Cell::new(2591.0f64)]);
    let v1066: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2693.0f64), std::cell::Cell::new(2562.0f64), std::cell::Cell::new(2549.0f64), std::cell::Cell::new(2696.0f64), std::cell::Cell::new(2520.0f64), std::cell::Cell::new(2568.0f64)]);
    let v1067: i32 = (v1065.len() as i32);
    let v1068: i32 = (v1066.len() as i32);
    let v1069: i32 = v1067.wrapping_add(v1068);
    let v1070: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1069 as usize]);
    let mut v1071: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1069, &v1071) {
        let v1073: i32 = v1071.borrow().l0;
        let v1074: bool = v1073 < v1067;
        let v1078: f64 = if v1074 {
            let v1075: f64 = v1065[v1073 as usize].get();
            v1075
        } else {
            let v1076: i32 = v1073.wrapping_sub(v1067);
            let v1077: f64 = v1066[v1076 as usize].get();
            v1077
        };
        v1070[v1073 as usize].set(v1078);
        let v1079: i32 = v1073.wrapping_add(1i32);
        v1071.borrow_mut().l0 = v1079;
        ()
    };
    let v1080: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(1012.0f64), std::cell::Cell::new(910.0f64), std::cell::Cell::new(916.0f64), std::cell::Cell::new(926.0f64), std::cell::Cell::new(904.0f64), std::cell::Cell::new(919.0f64)]);
    let v1081: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(916.0f64), std::cell::Cell::new(909.0f64), std::cell::Cell::new(907.0f64), std::cell::Cell::new(901.0f64), std::cell::Cell::new(904.0f64), std::cell::Cell::new(907.0f64)]);
    let v1082: i32 = (v1080.len() as i32);
    let v1083: i32 = (v1081.len() as i32);
    let v1084: i32 = v1082.wrapping_add(v1083);
    let v1085: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1084 as usize]);
    let mut v1086: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1084, &v1086) {
        let v1088: i32 = v1086.borrow().l0;
        let v1089: bool = v1088 < v1082;
        let v1093: f64 = if v1089 {
            let v1090: f64 = v1080[v1088 as usize].get();
            v1090
        } else {
            let v1091: i32 = v1088.wrapping_sub(v1082);
            let v1092: f64 = v1081[v1091 as usize].get();
            v1092
        };
        v1085[v1088 as usize].set(v1093);
        let v1094: i32 = v1088.wrapping_add(1i32);
        v1086.borrow_mut().l0 = v1094;
        ()
    };
    let v1095: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(919.0f64), std::cell::Cell::new(907.0f64), std::cell::Cell::new(924.0f64), std::cell::Cell::new(914.0f64), std::cell::Cell::new(913.0f64), std::cell::Cell::new(914.0f64)]);
    let v1096: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(916.0f64), std::cell::Cell::new(899.0f64), std::cell::Cell::new(905.0f64), std::cell::Cell::new(895.0f64), std::cell::Cell::new(931.0f64), std::cell::Cell::new(906.0f64)]);
    let v1097: i32 = (v1095.len() as i32);
    let v1098: i32 = (v1096.len() as i32);
    let v1099: i32 = v1097.wrapping_add(v1098);
    let v1100: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1099 as usize]);
    let mut v1101: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1099, &v1101) {
        let v1103: i32 = v1101.borrow().l0;
        let v1104: bool = v1103 < v1097;
        let v1108: f64 = if v1104 {
            let v1105: f64 = v1095[v1103 as usize].get();
            v1105
        } else {
            let v1106: i32 = v1103.wrapping_sub(v1097);
            let v1107: f64 = v1096[v1106 as usize].get();
            v1107
        };
        v1100[v1103 as usize].set(v1108);
        let v1109: i32 = v1103.wrapping_add(1i32);
        v1101.borrow_mut().l0 = v1109;
        ()
    };
    let v1110: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(1269.0f64), std::cell::Cell::new(1207.0f64), std::cell::Cell::new(1197.0f64), std::cell::Cell::new(1200.0f64), std::cell::Cell::new(1191.0f64), std::cell::Cell::new(1188.0f64)]);
    let v1111: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(1188.0f64), std::cell::Cell::new(1142.0f64), std::cell::Cell::new(1160.0f64), std::cell::Cell::new(1165.0f64), std::cell::Cell::new(1163.0f64), std::cell::Cell::new(1176.0f64)]);
    let v1112: i32 = (v1110.len() as i32);
    let v1113: i32 = (v1111.len() as i32);
    let v1114: i32 = v1112.wrapping_add(v1113);
    let v1115: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1114 as usize]);
    let mut v1116: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1114, &v1116) {
        let v1118: i32 = v1116.borrow().l0;
        let v1119: bool = v1118 < v1112;
        let v1123: f64 = if v1119 {
            let v1120: f64 = v1110[v1118 as usize].get();
            v1120
        } else {
            let v1121: i32 = v1118.wrapping_sub(v1112);
            let v1122: f64 = v1111[v1121 as usize].get();
            v1122
        };
        v1115[v1118 as usize].set(v1123);
        let v1124: i32 = v1118.wrapping_add(1i32);
        v1116.borrow_mut().l0 = v1124;
        ()
    };
    let v1125: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(1258.0f64), std::cell::Cell::new(1208.0f64), std::cell::Cell::new(1198.0f64), std::cell::Cell::new(1221.0f64), std::cell::Cell::new(1169.0f64), std::cell::Cell::new(1192.0f64)]);
    let v1126: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(1139.0f64), std::cell::Cell::new(1142.0f64), std::cell::Cell::new(1161.0f64), std::cell::Cell::new(1220.0f64), std::cell::Cell::new(1174.0f64), std::cell::Cell::new(1298.0f64)]);
    let v1127: i32 = (v1125.len() as i32);
    let v1128: i32 = (v1126.len() as i32);
    let v1129: i32 = v1127.wrapping_add(v1128);
    let v1130: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1129 as usize]);
    let mut v1131: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1129, &v1131) {
        let v1133: i32 = v1131.borrow().l0;
        let v1134: bool = v1133 < v1127;
        let v1138: f64 = if v1134 {
            let v1135: f64 = v1125[v1133 as usize].get();
            v1135
        } else {
            let v1136: i32 = v1133.wrapping_sub(v1127);
            let v1137: f64 = v1126[v1136 as usize].get();
            v1137
        };
        v1130[v1133 as usize].set(v1138);
        let v1139: i32 = v1133.wrapping_add(1i32);
        v1131.borrow_mut().l0 = v1139;
        ()
    };
    let v1140: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(1030.0f64), std::cell::Cell::new(1014.0f64), std::cell::Cell::new(995.0f64), std::cell::Cell::new(997.0f64), std::cell::Cell::new(971.0f64), std::cell::Cell::new(1004.0f64)]);
    let v1141: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(967.0f64), std::cell::Cell::new(969.0f64), std::cell::Cell::new(992.0f64), std::cell::Cell::new(1050.0f64), std::cell::Cell::new(952.0f64), std::cell::Cell::new(1060.0f64)]);
    let v1142: i32 = (v1140.len() as i32);
    let v1143: i32 = (v1141.len() as i32);
    let v1144: i32 = v1142.wrapping_add(v1143);
    let v1145: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1144 as usize]);
    let mut v1146: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1144, &v1146) {
        let v1148: i32 = v1146.borrow().l0;
        let v1149: bool = v1148 < v1142;
        let v1153: f64 = if v1149 {
            let v1150: f64 = v1140[v1148 as usize].get();
            v1150
        } else {
            let v1151: i32 = v1148.wrapping_sub(v1142);
            let v1152: f64 = v1141[v1151 as usize].get();
            v1152
        };
        v1145[v1148 as usize].set(v1153);
        let v1154: i32 = v1148.wrapping_add(1i32);
        v1146.borrow_mut().l0 = v1154;
        ()
    };
    let v1155: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(976.0f64), std::cell::Cell::new(985.0f64), std::cell::Cell::new(1020.0f64), std::cell::Cell::new(1034.0f64), std::cell::Cell::new(966.0f64), std::cell::Cell::new(1037.0f64)]);
    let v1156: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(974.0f64), std::cell::Cell::new(983.0f64), std::cell::Cell::new(985.0f64), std::cell::Cell::new(971.0f64), std::cell::Cell::new(1003.0f64), std::cell::Cell::new(1042.0f64)]);
    let v1157: i32 = (v1155.len() as i32);
    let v1158: i32 = (v1156.len() as i32);
    let v1159: i32 = v1157.wrapping_add(v1158);
    let v1160: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1159 as usize]);
    let mut v1161: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1159, &v1161) {
        let v1163: i32 = v1161.borrow().l0;
        let v1164: bool = v1163 < v1157;
        let v1168: f64 = if v1164 {
            let v1165: f64 = v1155[v1163 as usize].get();
            v1165
        } else {
            let v1166: i32 = v1163.wrapping_sub(v1157);
            let v1167: f64 = v1156[v1166 as usize].get();
            v1167
        };
        v1160[v1163 as usize].set(v1168);
        let v1169: i32 = v1163.wrapping_add(1i32);
        v1161.borrow_mut().l0 = v1169;
        ()
    };
    let v1170: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(1663.0f64), std::cell::Cell::new(400.0f64), std::cell::Cell::new(292.0f64), std::cell::Cell::new(292.0f64), std::cell::Cell::new(286.0f64), std::cell::Cell::new(301.0f64)]);
    let v1171: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(296.0f64), std::cell::Cell::new(289.0f64), std::cell::Cell::new(304.0f64), std::cell::Cell::new(299.0f64), std::cell::Cell::new(293.0f64), std::cell::Cell::new(320.0f64)]);
    let v1172: i32 = (v1170.len() as i32);
    let v1173: i32 = (v1171.len() as i32);
    let v1174: i32 = v1172.wrapping_add(v1173);
    let v1175: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1174 as usize]);
    let mut v1176: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1174, &v1176) {
        let v1178: i32 = v1176.borrow().l0;
        let v1179: bool = v1178 < v1172;
        let v1183: f64 = if v1179 {
            let v1180: f64 = v1170[v1178 as usize].get();
            v1180
        } else {
            let v1181: i32 = v1178.wrapping_sub(v1172);
            let v1182: f64 = v1171[v1181 as usize].get();
            v1182
        };
        v1175[v1178 as usize].set(v1183);
        let v1184: i32 = v1178.wrapping_add(1i32);
        v1176.borrow_mut().l0 = v1184;
        ()
    };
    let v1185: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(316.0f64), std::cell::Cell::new(315.0f64), std::cell::Cell::new(306.0f64), std::cell::Cell::new(285.0f64), std::cell::Cell::new(301.0f64), std::cell::Cell::new(300.0f64)]);
    let v1186: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(293.0f64), std::cell::Cell::new(304.0f64), std::cell::Cell::new(287.0f64), std::cell::Cell::new(301.0f64), std::cell::Cell::new(322.0f64), std::cell::Cell::new(323.0f64)]);
    let v1187: i32 = (v1185.len() as i32);
    let v1188: i32 = (v1186.len() as i32);
    let v1189: i32 = v1187.wrapping_add(v1188);
    let v1190: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1189 as usize]);
    let mut v1191: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1189, &v1191) {
        let v1193: i32 = v1191.borrow().l0;
        let v1194: bool = v1193 < v1187;
        let v1198: f64 = if v1194 {
            let v1195: f64 = v1185[v1193 as usize].get();
            v1195
        } else {
            let v1196: i32 = v1193.wrapping_sub(v1187);
            let v1197: f64 = v1186[v1196 as usize].get();
            v1197
        };
        v1190[v1193 as usize].set(v1198);
        let v1199: i32 = v1193.wrapping_add(1i32);
        v1191.borrow_mut().l0 = v1199;
        ()
    };
    let v1200: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(398.0f64), std::cell::Cell::new(1479.0f64), std::cell::Cell::new(417.0f64), std::cell::Cell::new(369.0f64), std::cell::Cell::new(348.0f64), std::cell::Cell::new(344.0f64)]);
    let v1201: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(358.0f64), std::cell::Cell::new(423.0f64), std::cell::Cell::new(370.0f64), std::cell::Cell::new(353.0f64), std::cell::Cell::new(412.0f64), std::cell::Cell::new(2267.0f64)]);
    let v1202: i32 = (v1200.len() as i32);
    let v1203: i32 = (v1201.len() as i32);
    let v1204: i32 = v1202.wrapping_add(v1203);
    let v1205: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1204 as usize]);
    let mut v1206: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1204, &v1206) {
        let v1208: i32 = v1206.borrow().l0;
        let v1209: bool = v1208 < v1202;
        let v1213: f64 = if v1209 {
            let v1210: f64 = v1200[v1208 as usize].get();
            v1210
        } else {
            let v1211: i32 = v1208.wrapping_sub(v1202);
            let v1212: f64 = v1201[v1211 as usize].get();
            v1212
        };
        v1205[v1208 as usize].set(v1213);
        let v1214: i32 = v1208.wrapping_add(1i32);
        v1206.borrow_mut().l0 = v1214;
        ()
    };
    let v1215: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(1349.0f64), std::cell::Cell::new(556.0f64), std::cell::Cell::new(369.0f64), std::cell::Cell::new(440.0f64), std::cell::Cell::new(370.0f64), std::cell::Cell::new(369.0f64)]);
    let v1216: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(517.0f64), std::cell::Cell::new(358.0f64), std::cell::Cell::new(348.0f64), std::cell::Cell::new(363.0f64), std::cell::Cell::new(579.0f64), std::cell::Cell::new(755.0f64)]);
    let v1217: i32 = (v1215.len() as i32);
    let v1218: i32 = (v1216.len() as i32);
    let v1219: i32 = v1217.wrapping_add(v1218);
    let v1220: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1219 as usize]);
    let mut v1221: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1219, &v1221) {
        let v1223: i32 = v1221.borrow().l0;
        let v1224: bool = v1223 < v1217;
        let v1228: f64 = if v1224 {
            let v1225: f64 = v1215[v1223 as usize].get();
            v1225
        } else {
            let v1226: i32 = v1223.wrapping_sub(v1217);
            let v1227: f64 = v1216[v1226 as usize].get();
            v1227
        };
        v1220[v1223 as usize].set(v1228);
        let v1229: i32 = v1223.wrapping_add(1i32);
        v1221.borrow_mut().l0 = v1229;
        ()
    };
    let v1230: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(509.0f64), std::cell::Cell::new(470.0f64), std::cell::Cell::new(517.0f64), std::cell::Cell::new(489.0f64), std::cell::Cell::new(498.0f64), std::cell::Cell::new(535.0f64)]);
    let v1231: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(556.0f64), std::cell::Cell::new(500.0f64), std::cell::Cell::new(538.0f64), std::cell::Cell::new(520.0f64), std::cell::Cell::new(537.0f64), std::cell::Cell::new(456.0f64)]);
    let v1232: i32 = (v1230.len() as i32);
    let v1233: i32 = (v1231.len() as i32);
    let v1234: i32 = v1232.wrapping_add(v1233);
    let v1235: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1234 as usize]);
    let mut v1236: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1234, &v1236) {
        let v1238: i32 = v1236.borrow().l0;
        let v1239: bool = v1238 < v1232;
        let v1243: f64 = if v1239 {
            let v1240: f64 = v1230[v1238 as usize].get();
            v1240
        } else {
            let v1241: i32 = v1238.wrapping_sub(v1232);
            let v1242: f64 = v1231[v1241 as usize].get();
            v1242
        };
        v1235[v1238 as usize].set(v1243);
        let v1244: i32 = v1238.wrapping_add(1i32);
        v1236.borrow_mut().l0 = v1244;
        ()
    };
    let v1245: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(478.0f64), std::cell::Cell::new(577.0f64), std::cell::Cell::new(536.0f64), std::cell::Cell::new(497.0f64), std::cell::Cell::new(478.0f64), std::cell::Cell::new(467.0f64)]);
    let v1246: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(508.0f64), std::cell::Cell::new(534.0f64), std::cell::Cell::new(517.0f64), std::cell::Cell::new(512.0f64), std::cell::Cell::new(514.0f64), std::cell::Cell::new(517.0f64)]);
    let v1247: i32 = (v1245.len() as i32);
    let v1248: i32 = (v1246.len() as i32);
    let v1249: i32 = v1247.wrapping_add(v1248);
    let v1250: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1249 as usize]);
    let mut v1251: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1249, &v1251) {
        let v1253: i32 = v1251.borrow().l0;
        let v1254: bool = v1253 < v1247;
        let v1258: f64 = if v1254 {
            let v1255: f64 = v1245[v1253 as usize].get();
            v1255
        } else {
            let v1256: i32 = v1253.wrapping_sub(v1247);
            let v1257: f64 = v1246[v1256 as usize].get();
            v1257
        };
        v1250[v1253 as usize].set(v1258);
        let v1259: i32 = v1253.wrapping_add(1i32);
        v1251.borrow_mut().l0 = v1259;
        ()
    };
    let v1260: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2429.0f64), std::cell::Cell::new(2454.0f64), std::cell::Cell::new(2461.0f64), std::cell::Cell::new(3200.0f64), std::cell::Cell::new(2887.0f64), std::cell::Cell::new(2612.0f64)]);
    let v1261: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2398.0f64), std::cell::Cell::new(2396.0f64), std::cell::Cell::new(2401.0f64), std::cell::Cell::new(2552.0f64), std::cell::Cell::new(2440.0f64), std::cell::Cell::new(2382.0f64)]);
    let v1262: i32 = (v1260.len() as i32);
    let v1263: i32 = (v1261.len() as i32);
    let v1264: i32 = v1262.wrapping_add(v1263);
    let v1265: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1264 as usize]);
    let mut v1266: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1264, &v1266) {
        let v1268: i32 = v1266.borrow().l0;
        let v1269: bool = v1268 < v1262;
        let v1273: f64 = if v1269 {
            let v1270: f64 = v1260[v1268 as usize].get();
            v1270
        } else {
            let v1271: i32 = v1268.wrapping_sub(v1262);
            let v1272: f64 = v1261[v1271 as usize].get();
            v1272
        };
        v1265[v1268 as usize].set(v1273);
        let v1274: i32 = v1268.wrapping_add(1i32);
        v1266.borrow_mut().l0 = v1274;
        ()
    };
    let v1275: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2408.0f64), std::cell::Cell::new(2460.0f64), std::cell::Cell::new(2454.0f64), std::cell::Cell::new(2881.0f64), std::cell::Cell::new(2906.0f64), std::cell::Cell::new(2632.0f64)]);
    let v1276: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2402.0f64), std::cell::Cell::new(2389.0f64), std::cell::Cell::new(2410.0f64), std::cell::Cell::new(2419.0f64), std::cell::Cell::new(2403.0f64), std::cell::Cell::new(2383.0f64)]);
    let v1277: i32 = (v1275.len() as i32);
    let v1278: i32 = (v1276.len() as i32);
    let v1279: i32 = v1277.wrapping_add(v1278);
    let v1280: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1279 as usize]);
    let mut v1281: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1279, &v1281) {
        let v1283: i32 = v1281.borrow().l0;
        let v1284: bool = v1283 < v1277;
        let v1288: f64 = if v1284 {
            let v1285: f64 = v1275[v1283 as usize].get();
            v1285
        } else {
            let v1286: i32 = v1283.wrapping_sub(v1277);
            let v1287: f64 = v1276[v1286 as usize].get();
            v1287
        };
        v1280[v1283 as usize].set(v1288);
        let v1289: i32 = v1283.wrapping_add(1i32);
        v1281.borrow_mut().l0 = v1289;
        ()
    };
    let v1290: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(3526.0f64), std::cell::Cell::new(3626.0f64), std::cell::Cell::new(3658.0f64), std::cell::Cell::new(3978.0f64), std::cell::Cell::new(4176.0f64), std::cell::Cell::new(3811.0f64)]);
    let v1291: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(3913.0f64), std::cell::Cell::new(3747.0f64), std::cell::Cell::new(3614.0f64), std::cell::Cell::new(3726.0f64), std::cell::Cell::new(3727.0f64), std::cell::Cell::new(3622.0f64)]);
    let v1292: i32 = (v1290.len() as i32);
    let v1293: i32 = (v1291.len() as i32);
    let v1294: i32 = v1292.wrapping_add(v1293);
    let v1295: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1294 as usize]);
    let mut v1296: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1294, &v1296) {
        let v1298: i32 = v1296.borrow().l0;
        let v1299: bool = v1298 < v1292;
        let v1303: f64 = if v1299 {
            let v1300: f64 = v1290[v1298 as usize].get();
            v1300
        } else {
            let v1301: i32 = v1298.wrapping_sub(v1292);
            let v1302: f64 = v1291[v1301 as usize].get();
            v1302
        };
        v1295[v1298 as usize].set(v1303);
        let v1304: i32 = v1298.wrapping_add(1i32);
        v1296.borrow_mut().l0 = v1304;
        ()
    };
    let v1305: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(3584.0f64), std::cell::Cell::new(3668.0f64), std::cell::Cell::new(3639.0f64), std::cell::Cell::new(3823.0f64), std::cell::Cell::new(4186.0f64), std::cell::Cell::new(3800.0f64)]);
    let v1306: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(3735.0f64), std::cell::Cell::new(3723.0f64), std::cell::Cell::new(3600.0f64), std::cell::Cell::new(3674.0f64), std::cell::Cell::new(3715.0f64), std::cell::Cell::new(3577.0f64)]);
    let v1307: i32 = (v1305.len() as i32);
    let v1308: i32 = (v1306.len() as i32);
    let v1309: i32 = v1307.wrapping_add(v1308);
    let v1310: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1309 as usize]);
    let mut v1311: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1309, &v1311) {
        let v1313: i32 = v1311.borrow().l0;
        let v1314: bool = v1313 < v1307;
        let v1318: f64 = if v1314 {
            let v1315: f64 = v1305[v1313 as usize].get();
            v1315
        } else {
            let v1316: i32 = v1313.wrapping_sub(v1307);
            let v1317: f64 = v1306[v1316 as usize].get();
            v1317
        };
        v1310[v1313 as usize].set(v1318);
        let v1319: i32 = v1313.wrapping_add(1i32);
        v1311.borrow_mut().l0 = v1319;
        ()
    };
    let v1320: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2827.0f64), std::cell::Cell::new(2837.0f64), std::cell::Cell::new(2752.0f64), std::cell::Cell::new(3258.0f64), std::cell::Cell::new(3297.0f64), std::cell::Cell::new(2831.0f64)]);
    let v1321: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2944.0f64), std::cell::Cell::new(2754.0f64), std::cell::Cell::new(2799.0f64), std::cell::Cell::new(2837.0f64), std::cell::Cell::new(2729.0f64), std::cell::Cell::new(2630.0f64)]);
    let v1322: i32 = (v1320.len() as i32);
    let v1323: i32 = (v1321.len() as i32);
    let v1324: i32 = v1322.wrapping_add(v1323);
    let v1325: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1324 as usize]);
    let mut v1326: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1324, &v1326) {
        let v1328: i32 = v1326.borrow().l0;
        let v1329: bool = v1328 < v1322;
        let v1333: f64 = if v1329 {
            let v1330: f64 = v1320[v1328 as usize].get();
            v1330
        } else {
            let v1331: i32 = v1328.wrapping_sub(v1322);
            let v1332: f64 = v1321[v1331 as usize].get();
            v1332
        };
        v1325[v1328 as usize].set(v1333);
        let v1334: i32 = v1328.wrapping_add(1i32);
        v1326.borrow_mut().l0 = v1334;
        ()
    };
    let v1335: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2841.0f64), std::cell::Cell::new(2853.0f64), std::cell::Cell::new(2825.0f64), std::cell::Cell::new(3258.0f64), std::cell::Cell::new(3255.0f64), std::cell::Cell::new(2973.0f64)]);
    let v1336: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2875.0f64), std::cell::Cell::new(2753.0f64), std::cell::Cell::new(2797.0f64), std::cell::Cell::new(2821.0f64), std::cell::Cell::new(2782.0f64), std::cell::Cell::new(2673.0f64)]);
    let v1337: i32 = (v1335.len() as i32);
    let v1338: i32 = (v1336.len() as i32);
    let v1339: i32 = v1337.wrapping_add(v1338);
    let v1340: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1339 as usize]);
    let mut v1341: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1339, &v1341) {
        let v1343: i32 = v1341.borrow().l0;
        let v1344: bool = v1343 < v1337;
        let v1348: f64 = if v1344 {
            let v1345: f64 = v1335[v1343 as usize].get();
            v1345
        } else {
            let v1346: i32 = v1343.wrapping_sub(v1337);
            let v1347: f64 = v1336[v1346 as usize].get();
            v1347
        };
        v1340[v1343 as usize].set(v1348);
        let v1349: i32 = v1343.wrapping_add(1i32);
        v1341.borrow_mut().l0 = v1349;
        ()
    };
    let v1350: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(849.0f64), std::cell::Cell::new(746.0f64), std::cell::Cell::new(799.0f64), std::cell::Cell::new(863.0f64), std::cell::Cell::new(794.0f64), std::cell::Cell::new(818.0f64)]);
    let v1351: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(829.0f64), std::cell::Cell::new(794.0f64), std::cell::Cell::new(804.0f64), std::cell::Cell::new(793.0f64), std::cell::Cell::new(815.0f64), std::cell::Cell::new(807.0f64)]);
    let v1352: i32 = (v1350.len() as i32);
    let v1353: i32 = (v1351.len() as i32);
    let v1354: i32 = v1352.wrapping_add(v1353);
    let v1355: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1354 as usize]);
    let mut v1356: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1354, &v1356) {
        let v1358: i32 = v1356.borrow().l0;
        let v1359: bool = v1358 < v1352;
        let v1363: f64 = if v1359 {
            let v1360: f64 = v1350[v1358 as usize].get();
            v1360
        } else {
            let v1361: i32 = v1358.wrapping_sub(v1352);
            let v1362: f64 = v1351[v1361 as usize].get();
            v1362
        };
        v1355[v1358 as usize].set(v1363);
        let v1364: i32 = v1358.wrapping_add(1i32);
        v1356.borrow_mut().l0 = v1364;
        ()
    };
    let v1365: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(811.0f64), std::cell::Cell::new(765.0f64), std::cell::Cell::new(843.0f64), std::cell::Cell::new(855.0f64), std::cell::Cell::new(785.0f64), std::cell::Cell::new(802.0f64)]);
    let v1366: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(816.0f64), std::cell::Cell::new(810.0f64), std::cell::Cell::new(774.0f64), std::cell::Cell::new(985.0f64), std::cell::Cell::new(817.0f64), std::cell::Cell::new(808.0f64)]);
    let v1367: i32 = (v1365.len() as i32);
    let v1368: i32 = (v1366.len() as i32);
    let v1369: i32 = v1367.wrapping_add(v1368);
    let v1370: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1369 as usize]);
    let mut v1371: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1369, &v1371) {
        let v1373: i32 = v1371.borrow().l0;
        let v1374: bool = v1373 < v1367;
        let v1378: f64 = if v1374 {
            let v1375: f64 = v1365[v1373 as usize].get();
            v1375
        } else {
            let v1376: i32 = v1373.wrapping_sub(v1367);
            let v1377: f64 = v1366[v1376 as usize].get();
            v1377
        };
        v1370[v1373 as usize].set(v1378);
        let v1379: i32 = v1373.wrapping_add(1i32);
        v1371.borrow_mut().l0 = v1379;
        ()
    };
    let v1380: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(1099.0f64), std::cell::Cell::new(1463.0f64), std::cell::Cell::new(1056.0f64), std::cell::Cell::new(1167.0f64), std::cell::Cell::new(1025.0f64), std::cell::Cell::new(1052.0f64)]);
    let v1381: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(1014.0f64), std::cell::Cell::new(1214.0f64), std::cell::Cell::new(1207.0f64), std::cell::Cell::new(1184.0f64), std::cell::Cell::new(1016.0f64), std::cell::Cell::new(1467.0f64)]);
    let v1382: i32 = (v1380.len() as i32);
    let v1383: i32 = (v1381.len() as i32);
    let v1384: i32 = v1382.wrapping_add(v1383);
    let v1385: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1384 as usize]);
    let mut v1386: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1384, &v1386) {
        let v1388: i32 = v1386.borrow().l0;
        let v1389: bool = v1388 < v1382;
        let v1393: f64 = if v1389 {
            let v1390: f64 = v1380[v1388 as usize].get();
            v1390
        } else {
            let v1391: i32 = v1388.wrapping_sub(v1382);
            let v1392: f64 = v1381[v1391 as usize].get();
            v1392
        };
        v1385[v1388 as usize].set(v1393);
        let v1394: i32 = v1388.wrapping_add(1i32);
        v1386.borrow_mut().l0 = v1394;
        ()
    };
    let v1395: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(1113.0f64), std::cell::Cell::new(1049.0f64), std::cell::Cell::new(1092.0f64), std::cell::Cell::new(1578.0f64), std::cell::Cell::new(1154.0f64), std::cell::Cell::new(1140.0f64)]);
    let v1396: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(1099.0f64), std::cell::Cell::new(1094.0f64), std::cell::Cell::new(1074.0f64), std::cell::Cell::new(1017.0f64), std::cell::Cell::new(1100.0f64), std::cell::Cell::new(1123.0f64)]);
    let v1397: i32 = (v1395.len() as i32);
    let v1398: i32 = (v1396.len() as i32);
    let v1399: i32 = v1397.wrapping_add(v1398);
    let v1400: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1399 as usize]);
    let mut v1401: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1399, &v1401) {
        let v1403: i32 = v1401.borrow().l0;
        let v1404: bool = v1403 < v1397;
        let v1408: f64 = if v1404 {
            let v1405: f64 = v1395[v1403 as usize].get();
            v1405
        } else {
            let v1406: i32 = v1403.wrapping_sub(v1397);
            let v1407: f64 = v1396[v1406 as usize].get();
            v1407
        };
        v1400[v1403 as usize].set(v1408);
        let v1409: i32 = v1403.wrapping_add(1i32);
        v1401.borrow_mut().l0 = v1409;
        ()
    };
    let v1410: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(984.0f64), std::cell::Cell::new(1046.0f64), std::cell::Cell::new(1035.0f64), std::cell::Cell::new(1058.0f64), std::cell::Cell::new(1019.0f64), std::cell::Cell::new(1202.0f64)]);
    let v1411: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(980.0f64), std::cell::Cell::new(1051.0f64), std::cell::Cell::new(1077.0f64), std::cell::Cell::new(1018.0f64), std::cell::Cell::new(973.0f64), std::cell::Cell::new(1028.0f64)]);
    let v1412: i32 = (v1410.len() as i32);
    let v1413: i32 = (v1411.len() as i32);
    let v1414: i32 = v1412.wrapping_add(v1413);
    let v1415: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1414 as usize]);
    let mut v1416: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1414, &v1416) {
        let v1418: i32 = v1416.borrow().l0;
        let v1419: bool = v1418 < v1412;
        let v1423: f64 = if v1419 {
            let v1420: f64 = v1410[v1418 as usize].get();
            v1420
        } else {
            let v1421: i32 = v1418.wrapping_sub(v1412);
            let v1422: f64 = v1411[v1421 as usize].get();
            v1422
        };
        v1415[v1418 as usize].set(v1423);
        let v1424: i32 = v1418.wrapping_add(1i32);
        v1416.borrow_mut().l0 = v1424;
        ()
    };
    let v1425: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(984.0f64), std::cell::Cell::new(1024.0f64), std::cell::Cell::new(1030.0f64), std::cell::Cell::new(1008.0f64), std::cell::Cell::new(1187.0f64), std::cell::Cell::new(1052.0f64)]);
    let v1426: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(968.0f64), std::cell::Cell::new(1055.0f64), std::cell::Cell::new(979.0f64), std::cell::Cell::new(1099.0f64), std::cell::Cell::new(1244.0f64), std::cell::Cell::new(1070.0f64)]);
    let v1427: i32 = (v1425.len() as i32);
    let v1428: i32 = (v1426.len() as i32);
    let v1429: i32 = v1427.wrapping_add(v1428);
    let v1430: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1429 as usize]);
    let mut v1431: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1429, &v1431) {
        let v1433: i32 = v1431.borrow().l0;
        let v1434: bool = v1433 < v1427;
        let v1438: f64 = if v1434 {
            let v1435: f64 = v1425[v1433 as usize].get();
            v1435
        } else {
            let v1436: i32 = v1433.wrapping_sub(v1427);
            let v1437: f64 = v1426[v1436 as usize].get();
            v1437
        };
        v1430[v1433 as usize].set(v1438);
        let v1439: i32 = v1433.wrapping_add(1i32);
        v1431.borrow_mut().l0 = v1439;
        ()
    };
    let v1440: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(7067.0f64), std::cell::Cell::new(7207.0f64), std::cell::Cell::new(7346.0f64), std::cell::Cell::new(7378.0f64), std::cell::Cell::new(7568.0f64), std::cell::Cell::new(8349.0f64)]);
    let v1441: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(7693.0f64), std::cell::Cell::new(7252.0f64), std::cell::Cell::new(7085.0f64), std::cell::Cell::new(7366.0f64), std::cell::Cell::new(7957.0f64), std::cell::Cell::new(7325.0f64)]);
    let v1442: i32 = (v1440.len() as i32);
    let v1443: i32 = (v1441.len() as i32);
    let v1444: i32 = v1442.wrapping_add(v1443);
    let v1445: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1444 as usize]);
    let mut v1446: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1444, &v1446) {
        let v1448: i32 = v1446.borrow().l0;
        let v1449: bool = v1448 < v1442;
        let v1453: f64 = if v1449 {
            let v1450: f64 = v1440[v1448 as usize].get();
            v1450
        } else {
            let v1451: i32 = v1448.wrapping_sub(v1442);
            let v1452: f64 = v1441[v1451 as usize].get();
            v1452
        };
        v1445[v1448 as usize].set(v1453);
        let v1454: i32 = v1448.wrapping_add(1i32);
        v1446.borrow_mut().l0 = v1454;
        ()
    };
    let v1455: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(7096.0f64), std::cell::Cell::new(7177.0f64), std::cell::Cell::new(7518.0f64), std::cell::Cell::new(7526.0f64), std::cell::Cell::new(7664.0f64), std::cell::Cell::new(8445.0f64)]);
    let v1456: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(7359.0f64), std::cell::Cell::new(7182.0f64), std::cell::Cell::new(7140.0f64), std::cell::Cell::new(7514.0f64), std::cell::Cell::new(7790.0f64), std::cell::Cell::new(7347.0f64)]);
    let v1457: i32 = (v1455.len() as i32);
    let v1458: i32 = (v1456.len() as i32);
    let v1459: i32 = v1457.wrapping_add(v1458);
    let v1460: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1459 as usize]);
    let mut v1461: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1459, &v1461) {
        let v1463: i32 = v1461.borrow().l0;
        let v1464: bool = v1463 < v1457;
        let v1468: f64 = if v1464 {
            let v1465: f64 = v1455[v1463 as usize].get();
            v1465
        } else {
            let v1466: i32 = v1463.wrapping_sub(v1457);
            let v1467: f64 = v1456[v1466 as usize].get();
            v1467
        };
        v1460[v1463 as usize].set(v1468);
        let v1469: i32 = v1463.wrapping_add(1i32);
        v1461.borrow_mut().l0 = v1469;
        ()
    };
    let v1470: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(10640.0f64), std::cell::Cell::new(10811.0f64), std::cell::Cell::new(10722.0f64), std::cell::Cell::new(11186.0f64), std::cell::Cell::new(11237.0f64), std::cell::Cell::new(11911.0f64)]);
    let v1471: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(10764.0f64), std::cell::Cell::new(10896.0f64), std::cell::Cell::new(10841.0f64), std::cell::Cell::new(11105.0f64), std::cell::Cell::new(11422.0f64), std::cell::Cell::new(11024.0f64)]);
    let v1472: i32 = (v1470.len() as i32);
    let v1473: i32 = (v1471.len() as i32);
    let v1474: i32 = v1472.wrapping_add(v1473);
    let v1475: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1474 as usize]);
    let mut v1476: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1474, &v1476) {
        let v1478: i32 = v1476.borrow().l0;
        let v1479: bool = v1478 < v1472;
        let v1483: f64 = if v1479 {
            let v1480: f64 = v1470[v1478 as usize].get();
            v1480
        } else {
            let v1481: i32 = v1478.wrapping_sub(v1472);
            let v1482: f64 = v1471[v1481 as usize].get();
            v1482
        };
        v1475[v1478 as usize].set(v1483);
        let v1484: i32 = v1478.wrapping_add(1i32);
        v1476.borrow_mut().l0 = v1484;
        ()
    };
    let v1485: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(10677.0f64), std::cell::Cell::new(11215.0f64), std::cell::Cell::new(10693.0f64), std::cell::Cell::new(11071.0f64), std::cell::Cell::new(12014.0f64), std::cell::Cell::new(11065.0f64)]);
    let v1486: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(10734.0f64), std::cell::Cell::new(10751.0f64), std::cell::Cell::new(11054.0f64), std::cell::Cell::new(10867.0f64), std::cell::Cell::new(11178.0f64), std::cell::Cell::new(11095.0f64)]);
    let v1487: i32 = (v1485.len() as i32);
    let v1488: i32 = (v1486.len() as i32);
    let v1489: i32 = v1487.wrapping_add(v1488);
    let v1490: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1489 as usize]);
    let mut v1491: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1489, &v1491) {
        let v1493: i32 = v1491.borrow().l0;
        let v1494: bool = v1493 < v1487;
        let v1498: f64 = if v1494 {
            let v1495: f64 = v1485[v1493 as usize].get();
            v1495
        } else {
            let v1496: i32 = v1493.wrapping_sub(v1487);
            let v1497: f64 = v1486[v1496 as usize].get();
            v1497
        };
        v1490[v1493 as usize].set(v1498);
        let v1499: i32 = v1493.wrapping_add(1i32);
        v1491.borrow_mut().l0 = v1499;
        ()
    };
    let v1500: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(7731.0f64), std::cell::Cell::new(8830.0f64), std::cell::Cell::new(8016.0f64), std::cell::Cell::new(7880.0f64), std::cell::Cell::new(8134.0f64), std::cell::Cell::new(8023.0f64)]);
    let v1501: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(8172.0f64), std::cell::Cell::new(8394.0f64), std::cell::Cell::new(8337.0f64), std::cell::Cell::new(8428.0f64), std::cell::Cell::new(8063.0f64), std::cell::Cell::new(8415.0f64)]);
    let v1502: i32 = (v1500.len() as i32);
    let v1503: i32 = (v1501.len() as i32);
    let v1504: i32 = v1502.wrapping_add(v1503);
    let v1505: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1504 as usize]);
    let mut v1506: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1504, &v1506) {
        let v1508: i32 = v1506.borrow().l0;
        let v1509: bool = v1508 < v1502;
        let v1513: f64 = if v1509 {
            let v1510: f64 = v1500[v1508 as usize].get();
            v1510
        } else {
            let v1511: i32 = v1508.wrapping_sub(v1502);
            let v1512: f64 = v1501[v1511 as usize].get();
            v1512
        };
        v1505[v1508 as usize].set(v1513);
        let v1514: i32 = v1508.wrapping_add(1i32);
        v1506.borrow_mut().l0 = v1514;
        ()
    };
    let v1515: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(7876.0f64), std::cell::Cell::new(8426.0f64), std::cell::Cell::new(8098.0f64), std::cell::Cell::new(8005.0f64), std::cell::Cell::new(8053.0f64), std::cell::Cell::new(9086.0f64)]);
    let v1516: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(8193.0f64), std::cell::Cell::new(8471.0f64), std::cell::Cell::new(8299.0f64), std::cell::Cell::new(8482.0f64), std::cell::Cell::new(8549.0f64), std::cell::Cell::new(8335.0f64)]);
    let v1517: i32 = (v1515.len() as i32);
    let v1518: i32 = (v1516.len() as i32);
    let v1519: i32 = v1517.wrapping_add(v1518);
    let v1520: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1519 as usize]);
    let mut v1521: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1519, &v1521) {
        let v1523: i32 = v1521.borrow().l0;
        let v1524: bool = v1523 < v1517;
        let v1528: f64 = if v1524 {
            let v1525: f64 = v1515[v1523 as usize].get();
            v1525
        } else {
            let v1526: i32 = v1523.wrapping_sub(v1517);
            let v1527: f64 = v1516[v1526 as usize].get();
            v1527
        };
        v1520[v1523 as usize].set(v1528);
        let v1529: i32 = v1523.wrapping_add(1i32);
        v1521.borrow_mut().l0 = v1529;
        ()
    };
    let v1530: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2205.0f64), std::cell::Cell::new(2202.0f64), std::cell::Cell::new(2310.0f64), std::cell::Cell::new(2216.0f64), std::cell::Cell::new(2233.0f64), std::cell::Cell::new(2271.0f64)]);
    let v1531: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2215.0f64), std::cell::Cell::new(2192.0f64), std::cell::Cell::new(2263.0f64), std::cell::Cell::new(2183.0f64), std::cell::Cell::new(2195.0f64), std::cell::Cell::new(2219.0f64)]);
    let v1532: i32 = (v1530.len() as i32);
    let v1533: i32 = (v1531.len() as i32);
    let v1534: i32 = v1532.wrapping_add(v1533);
    let v1535: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1534 as usize]);
    let mut v1536: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1534, &v1536) {
        let v1538: i32 = v1536.borrow().l0;
        let v1539: bool = v1538 < v1532;
        let v1543: f64 = if v1539 {
            let v1540: f64 = v1530[v1538 as usize].get();
            v1540
        } else {
            let v1541: i32 = v1538.wrapping_sub(v1532);
            let v1542: f64 = v1531[v1541 as usize].get();
            v1542
        };
        v1535[v1538 as usize].set(v1543);
        let v1544: i32 = v1538.wrapping_add(1i32);
        v1536.borrow_mut().l0 = v1544;
        ()
    };
    let v1545: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2191.0f64), std::cell::Cell::new(2256.0f64), std::cell::Cell::new(2192.0f64), std::cell::Cell::new(2229.0f64), std::cell::Cell::new(2205.0f64), std::cell::Cell::new(2189.0f64)]);
    let v1546: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2209.0f64), std::cell::Cell::new(2709.0f64), std::cell::Cell::new(2203.0f64), std::cell::Cell::new(3222.0f64), std::cell::Cell::new(2241.0f64), std::cell::Cell::new(2197.0f64)]);
    let v1547: i32 = (v1545.len() as i32);
    let v1548: i32 = (v1546.len() as i32);
    let v1549: i32 = v1547.wrapping_add(v1548);
    let v1550: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1549 as usize]);
    let mut v1551: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1549, &v1551) {
        let v1553: i32 = v1551.borrow().l0;
        let v1554: bool = v1553 < v1547;
        let v1558: f64 = if v1554 {
            let v1555: f64 = v1545[v1553 as usize].get();
            v1555
        } else {
            let v1556: i32 = v1553.wrapping_sub(v1547);
            let v1557: f64 = v1546[v1556 as usize].get();
            v1557
        };
        v1550[v1553 as usize].set(v1558);
        let v1559: i32 = v1553.wrapping_add(1i32);
        v1551.borrow_mut().l0 = v1559;
        ()
    };
    let v1560: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(3126.0f64), std::cell::Cell::new(3176.0f64), std::cell::Cell::new(3121.0f64), std::cell::Cell::new(3143.0f64), std::cell::Cell::new(3213.0f64), std::cell::Cell::new(3118.0f64)]);
    let v1561: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(3140.0f64), std::cell::Cell::new(3145.0f64), std::cell::Cell::new(3169.0f64), std::cell::Cell::new(3236.0f64), std::cell::Cell::new(3269.0f64), std::cell::Cell::new(3175.0f64)]);
    let v1562: i32 = (v1560.len() as i32);
    let v1563: i32 = (v1561.len() as i32);
    let v1564: i32 = v1562.wrapping_add(v1563);
    let v1565: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1564 as usize]);
    let mut v1566: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1564, &v1566) {
        let v1568: i32 = v1566.borrow().l0;
        let v1569: bool = v1568 < v1562;
        let v1573: f64 = if v1569 {
            let v1570: f64 = v1560[v1568 as usize].get();
            v1570
        } else {
            let v1571: i32 = v1568.wrapping_sub(v1562);
            let v1572: f64 = v1561[v1571 as usize].get();
            v1572
        };
        v1565[v1568 as usize].set(v1573);
        let v1574: i32 = v1568.wrapping_add(1i32);
        v1566.borrow_mut().l0 = v1574;
        ()
    };
    let v1575: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(3167.0f64), std::cell::Cell::new(3122.0f64), std::cell::Cell::new(3688.0f64), std::cell::Cell::new(3151.0f64), std::cell::Cell::new(3190.0f64), std::cell::Cell::new(3127.0f64)]);
    let v1576: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(3114.0f64), std::cell::Cell::new(3122.0f64), std::cell::Cell::new(3187.0f64), std::cell::Cell::new(3110.0f64), std::cell::Cell::new(3369.0f64), std::cell::Cell::new(3232.0f64)]);
    let v1577: i32 = (v1575.len() as i32);
    let v1578: i32 = (v1576.len() as i32);
    let v1579: i32 = v1577.wrapping_add(v1578);
    let v1580: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1579 as usize]);
    let mut v1581: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1579, &v1581) {
        let v1583: i32 = v1581.borrow().l0;
        let v1584: bool = v1583 < v1577;
        let v1588: f64 = if v1584 {
            let v1585: f64 = v1575[v1583 as usize].get();
            v1585
        } else {
            let v1586: i32 = v1583.wrapping_sub(v1577);
            let v1587: f64 = v1576[v1586 as usize].get();
            v1587
        };
        v1580[v1583 as usize].set(v1588);
        let v1589: i32 = v1583.wrapping_add(1i32);
        v1581.borrow_mut().l0 = v1589;
        ()
    };
    let v1590: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(2946.0f64), std::cell::Cell::new(2918.0f64), std::cell::Cell::new(3207.0f64), std::cell::Cell::new(3901.0f64), std::cell::Cell::new(2975.0f64), std::cell::Cell::new(2847.0f64)]);
    let v1591: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(3501.0f64), std::cell::Cell::new(3247.0f64), std::cell::Cell::new(3029.0f64), std::cell::Cell::new(2715.0f64), std::cell::Cell::new(3323.0f64), std::cell::Cell::new(2864.0f64)]);
    let v1592: i32 = (v1590.len() as i32);
    let v1593: i32 = (v1591.len() as i32);
    let v1594: i32 = v1592.wrapping_add(v1593);
    let v1595: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1594 as usize]);
    let mut v1596: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1594, &v1596) {
        let v1598: i32 = v1596.borrow().l0;
        let v1599: bool = v1598 < v1592;
        let v1603: f64 = if v1599 {
            let v1600: f64 = v1590[v1598 as usize].get();
            v1600
        } else {
            let v1601: i32 = v1598.wrapping_sub(v1592);
            let v1602: f64 = v1591[v1601 as usize].get();
            v1602
        };
        v1595[v1598 as usize].set(v1603);
        let v1604: i32 = v1598.wrapping_add(1i32);
        v1596.borrow_mut().l0 = v1604;
        ()
    };
    let v1605: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(4092.0f64), std::cell::Cell::new(2929.0f64), std::cell::Cell::new(3444.0f64), std::cell::Cell::new(2923.0f64), std::cell::Cell::new(2973.0f64), std::cell::Cell::new(3059.0f64)]);
    let v1606: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(3021.0f64), std::cell::Cell::new(3101.0f64), std::cell::Cell::new(3291.0f64), std::cell::Cell::new(2883.0f64), std::cell::Cell::new(2908.0f64), std::cell::Cell::new(3253.0f64)]);
    let v1607: i32 = (v1605.len() as i32);
    let v1608: i32 = (v1606.len() as i32);
    let v1609: i32 = v1607.wrapping_add(v1608);
    let v1610: Rc<Vec<std::cell::Cell<f64>>> = Rc::new(vec![std::cell::Cell::new(<f64>::default()); v1609 as usize]);
    let mut v1611: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    while method0(v1609, &v1611) {
        let v1613: i32 = v1611.borrow().l0;
        let v1614: bool = v1613 < v1607;
        let v1618: f64 = if v1614 {
            let v1615: f64 = v1605[v1613 as usize].get();
            v1615
        } else {
            let v1616: i32 = v1613.wrapping_sub(v1607);
            let v1617: f64 = v1606[v1616 as usize].get();
            v1617
        };
        v1610[v1613 as usize].set(v1618);
        let v1619: i32 = v1613.wrapping_add(1i32);
        v1611.borrow_mut().l0 = v1619;
        ()
    };
    let v1620: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("pod3"); } LIT.with(|lit| lit.clone()) };
    let v1621: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("s110M"); } LIT.with(|lit| lit.clone()) };
    let v1622: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("4"); } LIT.with(|lit| lit.clone()) };
    let v1623: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("MOJO.aa"); } LIT.with(|lit| lit.clone()) };
    let v1624: i32 = (v1610.len() as i32);
    let v1625: i32 = v1624.wrapping_sub(1i32);
    let v1626: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1627: Rc<UH0> = series_from_1(v1620.clone(), v1621.clone(), v1622.clone(), v1623.clone(), &v1610, v1625, v1626);
    let v1628: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("MOJO"); } LIT.with(|lit| lit.clone()) };
    let v1629: i32 = (v1595.len() as i32);
    let v1630: i32 = v1629.wrapping_sub(1i32);
    let v1631: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1632: Rc<UH0> = series_from_1(v1620.clone(), v1621.clone(), v1622.clone(), v1628.clone(), &v1595, v1630, v1631);
    let v1633: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("RUNOMPW.aa"); } LIT.with(|lit| lit.clone()) };
    let v1634: i32 = (v1580.len() as i32);
    let v1635: i32 = v1634.wrapping_sub(1i32);
    let v1636: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1637: Rc<UH0> = series_from_1(v1620.clone(), v1621.clone(), v1622.clone(), v1633.clone(), &v1580, v1635, v1636);
    let v1638: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("RUNOMPW"); } LIT.with(|lit| lit.clone()) };
    let v1639: i32 = (v1565.len() as i32);
    let v1640: i32 = v1639.wrapping_sub(1i32);
    let v1641: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1642: Rc<UH0> = series_from_1(v1620.clone(), v1621.clone(), v1622.clone(), v1638.clone(), &v1565, v1640, v1641);
    let v1643: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("V17.aa"); } LIT.with(|lit| lit.clone()) };
    let v1644: i32 = (v1550.len() as i32);
    let v1645: i32 = v1644.wrapping_sub(1i32);
    let v1646: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1647: Rc<UH0> = series_from_1(v1620.clone(), v1621.clone(), v1622.clone(), v1643.clone(), &v1550, v1645, v1646);
    let v1648: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("V17"); } LIT.with(|lit| lit.clone()) };
    let v1649: i32 = (v1535.len() as i32);
    let v1650: i32 = v1649.wrapping_sub(1i32);
    let v1651: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1652: Rc<UH0> = series_from_1(v1620.clone(), v1621.clone(), v1622.clone(), v1648.clone(), &v1535, v1650, v1651);
    let v1653: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("1"); } LIT.with(|lit| lit.clone()) };
    let v1654: i32 = (v1520.len() as i32);
    let v1655: i32 = v1654.wrapping_sub(1i32);
    let v1656: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1657: Rc<UH0> = series_from_1(v1620.clone(), v1621.clone(), v1653.clone(), v1623.clone(), &v1520, v1655, v1656);
    let v1658: i32 = (v1505.len() as i32);
    let v1659: i32 = v1658.wrapping_sub(1i32);
    let v1660: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1661: Rc<UH0> = series_from_1(v1620.clone(), v1621.clone(), v1653.clone(), v1628.clone(), &v1505, v1659, v1660);
    let v1662: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("RUNFASTW.aa"); } LIT.with(|lit| lit.clone()) };
    let v1663: i32 = (v1490.len() as i32);
    let v1664: i32 = v1663.wrapping_sub(1i32);
    let v1665: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1666: Rc<UH0> = series_from_1(v1620.clone(), v1621.clone(), v1653.clone(), v1662.clone(), &v1490, v1664, v1665);
    let v1667: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("RUNFASTW"); } LIT.with(|lit| lit.clone()) };
    let v1668: i32 = (v1475.len() as i32);
    let v1669: i32 = v1668.wrapping_sub(1i32);
    let v1670: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1671: Rc<UH0> = series_from_1(v1620.clone(), v1621.clone(), v1653.clone(), v1667.clone(), &v1475, v1669, v1670);
    let v1672: i32 = (v1460.len() as i32);
    let v1673: i32 = v1672.wrapping_sub(1i32);
    let v1674: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1675: Rc<UH0> = series_from_1(v1620.clone(), v1621.clone(), v1653.clone(), v1643.clone(), &v1460, v1673, v1674);
    let v1676: i32 = (v1445.len() as i32);
    let v1677: i32 = v1676.wrapping_sub(1i32);
    let v1678: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1679: Rc<UH0> = series_from_1(v1620.clone(), v1621.clone(), v1653.clone(), v1648.clone(), &v1445, v1677, v1678);
    let v1680: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("s42M"); } LIT.with(|lit| lit.clone()) };
    let v1681: i32 = (v1430.len() as i32);
    let v1682: i32 = v1681.wrapping_sub(1i32);
    let v1683: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1684: Rc<UH0> = series_from_1(v1620.clone(), v1680.clone(), v1622.clone(), v1623.clone(), &v1430, v1682, v1683);
    let v1685: i32 = (v1415.len() as i32);
    let v1686: i32 = v1685.wrapping_sub(1i32);
    let v1687: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1688: Rc<UH0> = series_from_1(v1620.clone(), v1680.clone(), v1622.clone(), v1628.clone(), &v1415, v1686, v1687);
    let v1689: i32 = (v1400.len() as i32);
    let v1690: i32 = v1689.wrapping_sub(1i32);
    let v1691: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1692: Rc<UH0> = series_from_1(v1620.clone(), v1680.clone(), v1622.clone(), v1633.clone(), &v1400, v1690, v1691);
    let v1693: i32 = (v1385.len() as i32);
    let v1694: i32 = v1693.wrapping_sub(1i32);
    let v1695: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1696: Rc<UH0> = series_from_1(v1620.clone(), v1680.clone(), v1622.clone(), v1638.clone(), &v1385, v1694, v1695);
    let v1697: i32 = (v1370.len() as i32);
    let v1698: i32 = v1697.wrapping_sub(1i32);
    let v1699: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1700: Rc<UH0> = series_from_1(v1620.clone(), v1680.clone(), v1622.clone(), v1643.clone(), &v1370, v1698, v1699);
    let v1701: i32 = (v1355.len() as i32);
    let v1702: i32 = v1701.wrapping_sub(1i32);
    let v1703: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1704: Rc<UH0> = series_from_1(v1620.clone(), v1680.clone(), v1622.clone(), v1648.clone(), &v1355, v1702, v1703);
    let v1705: i32 = (v1340.len() as i32);
    let v1706: i32 = v1705.wrapping_sub(1i32);
    let v1707: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1708: Rc<UH0> = series_from_1(v1620.clone(), v1680.clone(), v1653.clone(), v1623.clone(), &v1340, v1706, v1707);
    let v1709: i32 = (v1325.len() as i32);
    let v1710: i32 = v1709.wrapping_sub(1i32);
    let v1711: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1712: Rc<UH0> = series_from_1(v1620.clone(), v1680.clone(), v1653.clone(), v1628.clone(), &v1325, v1710, v1711);
    let v1713: i32 = (v1310.len() as i32);
    let v1714: i32 = v1713.wrapping_sub(1i32);
    let v1715: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1716: Rc<UH0> = series_from_1(v1620.clone(), v1680.clone(), v1653.clone(), v1662.clone(), &v1310, v1714, v1715);
    let v1717: i32 = (v1295.len() as i32);
    let v1718: i32 = v1717.wrapping_sub(1i32);
    let v1719: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1720: Rc<UH0> = series_from_1(v1620.clone(), v1680.clone(), v1653.clone(), v1667.clone(), &v1295, v1718, v1719);
    let v1721: i32 = (v1280.len() as i32);
    let v1722: i32 = v1721.wrapping_sub(1i32);
    let v1723: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1724: Rc<UH0> = series_from_1(v1620.clone(), v1680.clone(), v1653.clone(), v1643.clone(), &v1280, v1722, v1723);
    let v1725: i32 = (v1265.len() as i32);
    let v1726: i32 = v1725.wrapping_sub(1i32);
    let v1727: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1728: Rc<UH0> = series_from_1(v1620.clone(), v1680.clone(), v1653.clone(), v1648.clone(), &v1265, v1726, v1727);
    let v1729: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("s15M"); } LIT.with(|lit| lit.clone()) };
    let v1730: i32 = (v1250.len() as i32);
    let v1731: i32 = v1730.wrapping_sub(1i32);
    let v1732: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1733: Rc<UH0> = series_from_1(v1620.clone(), v1729.clone(), v1622.clone(), v1623.clone(), &v1250, v1731, v1732);
    let v1734: i32 = (v1235.len() as i32);
    let v1735: i32 = v1734.wrapping_sub(1i32);
    let v1736: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1737: Rc<UH0> = series_from_1(v1620.clone(), v1729.clone(), v1622.clone(), v1628.clone(), &v1235, v1735, v1736);
    let v1738: i32 = (v1220.len() as i32);
    let v1739: i32 = v1738.wrapping_sub(1i32);
    let v1740: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1741: Rc<UH0> = series_from_1(v1620.clone(), v1729.clone(), v1622.clone(), v1633.clone(), &v1220, v1739, v1740);
    let v1742: i32 = (v1205.len() as i32);
    let v1743: i32 = v1742.wrapping_sub(1i32);
    let v1744: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1745: Rc<UH0> = series_from_1(v1620.clone(), v1729.clone(), v1622.clone(), v1638.clone(), &v1205, v1743, v1744);
    let v1746: i32 = (v1190.len() as i32);
    let v1747: i32 = v1746.wrapping_sub(1i32);
    let v1748: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1749: Rc<UH0> = series_from_1(v1620.clone(), v1729.clone(), v1622.clone(), v1643.clone(), &v1190, v1747, v1748);
    let v1750: i32 = (v1175.len() as i32);
    let v1751: i32 = v1750.wrapping_sub(1i32);
    let v1752: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1753: Rc<UH0> = series_from_1(v1620.clone(), v1729.clone(), v1622.clone(), v1648.clone(), &v1175, v1751, v1752);
    let v1754: i32 = (v1160.len() as i32);
    let v1755: i32 = v1754.wrapping_sub(1i32);
    let v1756: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1757: Rc<UH0> = series_from_1(v1620.clone(), v1729.clone(), v1653.clone(), v1623.clone(), &v1160, v1755, v1756);
    let v1758: i32 = (v1145.len() as i32);
    let v1759: i32 = v1758.wrapping_sub(1i32);
    let v1760: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1761: Rc<UH0> = series_from_1(v1620.clone(), v1729.clone(), v1653.clone(), v1628.clone(), &v1145, v1759, v1760);
    let v1762: i32 = (v1130.len() as i32);
    let v1763: i32 = v1762.wrapping_sub(1i32);
    let v1764: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1765: Rc<UH0> = series_from_1(v1620.clone(), v1729.clone(), v1653.clone(), v1662.clone(), &v1130, v1763, v1764);
    let v1766: i32 = (v1115.len() as i32);
    let v1767: i32 = v1766.wrapping_sub(1i32);
    let v1768: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1769: Rc<UH0> = series_from_1(v1620.clone(), v1729.clone(), v1653.clone(), v1667.clone(), &v1115, v1767, v1768);
    let v1770: i32 = (v1100.len() as i32);
    let v1771: i32 = v1770.wrapping_sub(1i32);
    let v1772: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1773: Rc<UH0> = series_from_1(v1620.clone(), v1729.clone(), v1653.clone(), v1643.clone(), &v1100, v1771, v1772);
    let v1774: i32 = (v1085.len() as i32);
    let v1775: i32 = v1774.wrapping_sub(1i32);
    let v1776: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1777: Rc<UH0> = series_from_1(v1620, v1729.clone(), v1653.clone(), v1648.clone(), &v1085, v1775, v1776);
    let v1778: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1779: Rc<UH0> = method4(v1627, v1778);
    let v1780: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1781: Rc<UH0> = method5(v1779, v1780);
    let v1782: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1783: Rc<UH0> = method4(v1632, v1782);
    let v1784: Rc<UH0> = method5(v1783, v1781);
    let v1785: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1786: Rc<UH0> = method4(v1637, v1785);
    let v1787: Rc<UH0> = method5(v1786, v1784);
    let v1788: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1789: Rc<UH0> = method4(v1642, v1788);
    let v1790: Rc<UH0> = method5(v1789, v1787);
    let v1791: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1792: Rc<UH0> = method4(v1647, v1791);
    let v1793: Rc<UH0> = method5(v1792, v1790);
    let v1794: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1795: Rc<UH0> = method4(v1652, v1794);
    let v1796: Rc<UH0> = method5(v1795, v1793);
    let v1797: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1798: Rc<UH0> = method4(v1657, v1797);
    let v1799: Rc<UH0> = method5(v1798, v1796);
    let v1800: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1801: Rc<UH0> = method4(v1661, v1800);
    let v1802: Rc<UH0> = method5(v1801, v1799);
    let v1803: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1804: Rc<UH0> = method4(v1666, v1803);
    let v1805: Rc<UH0> = method5(v1804, v1802);
    let v1806: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1807: Rc<UH0> = method4(v1671, v1806);
    let v1808: Rc<UH0> = method5(v1807, v1805);
    let v1809: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1810: Rc<UH0> = method4(v1675, v1809);
    let v1811: Rc<UH0> = method5(v1810, v1808);
    let v1812: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1813: Rc<UH0> = method4(v1679, v1812);
    let v1814: Rc<UH0> = method5(v1813, v1811);
    let v1815: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1816: Rc<UH0> = method4(v1684, v1815);
    let v1817: Rc<UH0> = method5(v1816, v1814);
    let v1818: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1819: Rc<UH0> = method4(v1688, v1818);
    let v1820: Rc<UH0> = method5(v1819, v1817);
    let v1821: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1822: Rc<UH0> = method4(v1692, v1821);
    let v1823: Rc<UH0> = method5(v1822, v1820);
    let v1824: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1825: Rc<UH0> = method4(v1696, v1824);
    let v1826: Rc<UH0> = method5(v1825, v1823);
    let v1827: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1828: Rc<UH0> = method4(v1700, v1827);
    let v1829: Rc<UH0> = method5(v1828, v1826);
    let v1830: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1831: Rc<UH0> = method4(v1704, v1830);
    let v1832: Rc<UH0> = method5(v1831, v1829);
    let v1833: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1834: Rc<UH0> = method4(v1708, v1833);
    let v1835: Rc<UH0> = method5(v1834, v1832);
    let v1836: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1837: Rc<UH0> = method4(v1712, v1836);
    let v1838: Rc<UH0> = method5(v1837, v1835);
    let v1839: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1840: Rc<UH0> = method4(v1716, v1839);
    let v1841: Rc<UH0> = method5(v1840, v1838);
    let v1842: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1843: Rc<UH0> = method4(v1720, v1842);
    let v1844: Rc<UH0> = method5(v1843, v1841);
    let v1845: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1846: Rc<UH0> = method4(v1724, v1845);
    let v1847: Rc<UH0> = method5(v1846, v1844);
    let v1848: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1849: Rc<UH0> = method4(v1728, v1848);
    let v1850: Rc<UH0> = method5(v1849, v1847);
    let v1851: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1852: Rc<UH0> = method4(v1733, v1851);
    let v1853: Rc<UH0> = method5(v1852, v1850);
    let v1854: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1855: Rc<UH0> = method4(v1737, v1854);
    let v1856: Rc<UH0> = method5(v1855, v1853);
    let v1857: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1858: Rc<UH0> = method4(v1741, v1857);
    let v1859: Rc<UH0> = method5(v1858, v1856);
    let v1860: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1861: Rc<UH0> = method4(v1745, v1860);
    let v1862: Rc<UH0> = method5(v1861, v1859);
    let v1863: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1864: Rc<UH0> = method4(v1749, v1863);
    let v1865: Rc<UH0> = method5(v1864, v1862);
    let v1866: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1867: Rc<UH0> = method4(v1753, v1866);
    let v1868: Rc<UH0> = method5(v1867, v1865);
    let v1869: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1870: Rc<UH0> = method4(v1757, v1869);
    let v1871: Rc<UH0> = method5(v1870, v1868);
    let v1872: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1873: Rc<UH0> = method4(v1761, v1872);
    let v1874: Rc<UH0> = method5(v1873, v1871);
    let v1875: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1876: Rc<UH0> = method4(v1765, v1875);
    let v1877: Rc<UH0> = method5(v1876, v1874);
    let v1878: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1879: Rc<UH0> = method4(v1769, v1878);
    let v1880: Rc<UH0> = method5(v1879, v1877);
    let v1881: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1882: Rc<UH0> = method4(v1773, v1881);
    let v1883: Rc<UH0> = method5(v1882, v1880);
    let v1884: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1885: Rc<UH0> = method4(v1777, v1884);
    let v1886: Rc<UH0> = method5(v1885, v1883);
    let v1887: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("pod2"); } LIT.with(|lit| lit.clone()) };
    let v1888: i32 = (v1070.len() as i32);
    let v1889: i32 = v1888.wrapping_sub(1i32);
    let v1890: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1891: Rc<UH0> = series_from_1(v1887.clone(), v1621.clone(), v1622.clone(), v1623.clone(), &v1070, v1889, v1890);
    let v1892: i32 = (v1055.len() as i32);
    let v1893: i32 = v1892.wrapping_sub(1i32);
    let v1894: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1895: Rc<UH0> = series_from_1(v1887.clone(), v1621.clone(), v1622.clone(), v1628.clone(), &v1055, v1893, v1894);
    let v1896: i32 = (v1040.len() as i32);
    let v1897: i32 = v1896.wrapping_sub(1i32);
    let v1898: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1899: Rc<UH0> = series_from_1(v1887.clone(), v1621.clone(), v1622.clone(), v1633.clone(), &v1040, v1897, v1898);
    let v1900: i32 = (v1025.len() as i32);
    let v1901: i32 = v1900.wrapping_sub(1i32);
    let v1902: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1903: Rc<UH0> = series_from_1(v1887.clone(), v1621.clone(), v1622.clone(), v1638.clone(), &v1025, v1901, v1902);
    let v1904: i32 = (v1010.len() as i32);
    let v1905: i32 = v1904.wrapping_sub(1i32);
    let v1906: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1907: Rc<UH0> = series_from_1(v1887.clone(), v1621.clone(), v1622.clone(), v1643.clone(), &v1010, v1905, v1906);
    let v1908: i32 = (v995.len() as i32);
    let v1909: i32 = v1908.wrapping_sub(1i32);
    let v1910: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1911: Rc<UH0> = series_from_1(v1887.clone(), v1621.clone(), v1622.clone(), v1648.clone(), &v995, v1909, v1910);
    let v1912: i32 = (v980.len() as i32);
    let v1913: i32 = v1912.wrapping_sub(1i32);
    let v1914: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1915: Rc<UH0> = series_from_1(v1887.clone(), v1621.clone(), v1653.clone(), v1623.clone(), &v980, v1913, v1914);
    let v1916: i32 = (v965.len() as i32);
    let v1917: i32 = v1916.wrapping_sub(1i32);
    let v1918: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1919: Rc<UH0> = series_from_1(v1887.clone(), v1621.clone(), v1653.clone(), v1628.clone(), &v965, v1917, v1918);
    let v1920: i32 = (v950.len() as i32);
    let v1921: i32 = v1920.wrapping_sub(1i32);
    let v1922: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1923: Rc<UH0> = series_from_1(v1887.clone(), v1621.clone(), v1653.clone(), v1662.clone(), &v950, v1921, v1922);
    let v1924: i32 = (v935.len() as i32);
    let v1925: i32 = v1924.wrapping_sub(1i32);
    let v1926: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1927: Rc<UH0> = series_from_1(v1887.clone(), v1621.clone(), v1653.clone(), v1667.clone(), &v935, v1925, v1926);
    let v1928: i32 = (v920.len() as i32);
    let v1929: i32 = v1928.wrapping_sub(1i32);
    let v1930: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1931: Rc<UH0> = series_from_1(v1887.clone(), v1621.clone(), v1653.clone(), v1643.clone(), &v920, v1929, v1930);
    let v1932: i32 = (v905.len() as i32);
    let v1933: i32 = v1932.wrapping_sub(1i32);
    let v1934: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1935: Rc<UH0> = series_from_1(v1887.clone(), v1621.clone(), v1653.clone(), v1648.clone(), &v905, v1933, v1934);
    let v1936: i32 = (v890.len() as i32);
    let v1937: i32 = v1936.wrapping_sub(1i32);
    let v1938: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1939: Rc<UH0> = series_from_1(v1887.clone(), v1680.clone(), v1622.clone(), v1623.clone(), &v890, v1937, v1938);
    let v1940: i32 = (v875.len() as i32);
    let v1941: i32 = v1940.wrapping_sub(1i32);
    let v1942: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1943: Rc<UH0> = series_from_1(v1887.clone(), v1680.clone(), v1622.clone(), v1628.clone(), &v875, v1941, v1942);
    let v1944: i32 = (v860.len() as i32);
    let v1945: i32 = v1944.wrapping_sub(1i32);
    let v1946: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1947: Rc<UH0> = series_from_1(v1887.clone(), v1680.clone(), v1622.clone(), v1633.clone(), &v860, v1945, v1946);
    let v1948: i32 = (v845.len() as i32);
    let v1949: i32 = v1948.wrapping_sub(1i32);
    let v1950: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1951: Rc<UH0> = series_from_1(v1887.clone(), v1680.clone(), v1622.clone(), v1638.clone(), &v845, v1949, v1950);
    let v1952: i32 = (v830.len() as i32);
    let v1953: i32 = v1952.wrapping_sub(1i32);
    let v1954: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1955: Rc<UH0> = series_from_1(v1887.clone(), v1680.clone(), v1622.clone(), v1643.clone(), &v830, v1953, v1954);
    let v1956: i32 = (v815.len() as i32);
    let v1957: i32 = v1956.wrapping_sub(1i32);
    let v1958: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1959: Rc<UH0> = series_from_1(v1887.clone(), v1680.clone(), v1622.clone(), v1648.clone(), &v815, v1957, v1958);
    let v1960: i32 = (v800.len() as i32);
    let v1961: i32 = v1960.wrapping_sub(1i32);
    let v1962: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1963: Rc<UH0> = series_from_1(v1887.clone(), v1680.clone(), v1653.clone(), v1623.clone(), &v800, v1961, v1962);
    let v1964: i32 = (v785.len() as i32);
    let v1965: i32 = v1964.wrapping_sub(1i32);
    let v1966: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1967: Rc<UH0> = series_from_1(v1887.clone(), v1680.clone(), v1653.clone(), v1628.clone(), &v785, v1965, v1966);
    let v1968: i32 = (v770.len() as i32);
    let v1969: i32 = v1968.wrapping_sub(1i32);
    let v1970: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1971: Rc<UH0> = series_from_1(v1887.clone(), v1680.clone(), v1653.clone(), v1662.clone(), &v770, v1969, v1970);
    let v1972: i32 = (v755.len() as i32);
    let v1973: i32 = v1972.wrapping_sub(1i32);
    let v1974: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1975: Rc<UH0> = series_from_1(v1887.clone(), v1680.clone(), v1653.clone(), v1667.clone(), &v755, v1973, v1974);
    let v1976: i32 = (v740.len() as i32);
    let v1977: i32 = v1976.wrapping_sub(1i32);
    let v1978: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1979: Rc<UH0> = series_from_1(v1887.clone(), v1680.clone(), v1653.clone(), v1643.clone(), &v740, v1977, v1978);
    let v1980: i32 = (v725.len() as i32);
    let v1981: i32 = v1980.wrapping_sub(1i32);
    let v1982: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1983: Rc<UH0> = series_from_1(v1887.clone(), v1680.clone(), v1653.clone(), v1648.clone(), &v725, v1981, v1982);
    let v1984: i32 = (v710.len() as i32);
    let v1985: i32 = v1984.wrapping_sub(1i32);
    let v1986: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1987: Rc<UH0> = series_from_1(v1887.clone(), v1729.clone(), v1622.clone(), v1623.clone(), &v710, v1985, v1986);
    let v1988: i32 = (v695.len() as i32);
    let v1989: i32 = v1988.wrapping_sub(1i32);
    let v1990: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1991: Rc<UH0> = series_from_1(v1887.clone(), v1729.clone(), v1622.clone(), v1628.clone(), &v695, v1989, v1990);
    let v1992: i32 = (v680.len() as i32);
    let v1993: i32 = v1992.wrapping_sub(1i32);
    let v1994: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1995: Rc<UH0> = series_from_1(v1887.clone(), v1729.clone(), v1622.clone(), v1633.clone(), &v680, v1993, v1994);
    let v1996: i32 = (v665.len() as i32);
    let v1997: i32 = v1996.wrapping_sub(1i32);
    let v1998: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v1999: Rc<UH0> = series_from_1(v1887.clone(), v1729.clone(), v1622.clone(), v1638.clone(), &v665, v1997, v1998);
    let v2000: i32 = (v650.len() as i32);
    let v2001: i32 = v2000.wrapping_sub(1i32);
    let v2002: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2003: Rc<UH0> = series_from_1(v1887.clone(), v1729.clone(), v1622.clone(), v1643.clone(), &v650, v2001, v2002);
    let v2004: i32 = (v635.len() as i32);
    let v2005: i32 = v2004.wrapping_sub(1i32);
    let v2006: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2007: Rc<UH0> = series_from_1(v1887.clone(), v1729.clone(), v1622.clone(), v1648.clone(), &v635, v2005, v2006);
    let v2008: i32 = (v620.len() as i32);
    let v2009: i32 = v2008.wrapping_sub(1i32);
    let v2010: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2011: Rc<UH0> = series_from_1(v1887.clone(), v1729.clone(), v1653.clone(), v1623.clone(), &v620, v2009, v2010);
    let v2012: i32 = (v605.len() as i32);
    let v2013: i32 = v2012.wrapping_sub(1i32);
    let v2014: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2015: Rc<UH0> = series_from_1(v1887.clone(), v1729.clone(), v1653.clone(), v1628.clone(), &v605, v2013, v2014);
    let v2016: i32 = (v590.len() as i32);
    let v2017: i32 = v2016.wrapping_sub(1i32);
    let v2018: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2019: Rc<UH0> = series_from_1(v1887.clone(), v1729.clone(), v1653.clone(), v1662.clone(), &v590, v2017, v2018);
    let v2020: i32 = (v575.len() as i32);
    let v2021: i32 = v2020.wrapping_sub(1i32);
    let v2022: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2023: Rc<UH0> = series_from_1(v1887.clone(), v1729.clone(), v1653.clone(), v1667.clone(), &v575, v2021, v2022);
    let v2024: i32 = (v560.len() as i32);
    let v2025: i32 = v2024.wrapping_sub(1i32);
    let v2026: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2027: Rc<UH0> = series_from_1(v1887.clone(), v1729.clone(), v1653.clone(), v1643.clone(), &v560, v2025, v2026);
    let v2028: i32 = (v545.len() as i32);
    let v2029: i32 = v2028.wrapping_sub(1i32);
    let v2030: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2031: Rc<UH0> = series_from_1(v1887, v1729.clone(), v1653.clone(), v1648.clone(), &v545, v2029, v2030);
    let v2032: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2033: Rc<UH0> = method4(v1891, v2032);
    let v2034: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2035: Rc<UH0> = method5(v2033, v2034);
    let v2036: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2037: Rc<UH0> = method4(v1895, v2036);
    let v2038: Rc<UH0> = method5(v2037, v2035);
    let v2039: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2040: Rc<UH0> = method4(v1899, v2039);
    let v2041: Rc<UH0> = method5(v2040, v2038);
    let v2042: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2043: Rc<UH0> = method4(v1903, v2042);
    let v2044: Rc<UH0> = method5(v2043, v2041);
    let v2045: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2046: Rc<UH0> = method4(v1907, v2045);
    let v2047: Rc<UH0> = method5(v2046, v2044);
    let v2048: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2049: Rc<UH0> = method4(v1911, v2048);
    let v2050: Rc<UH0> = method5(v2049, v2047);
    let v2051: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2052: Rc<UH0> = method4(v1915, v2051);
    let v2053: Rc<UH0> = method5(v2052, v2050);
    let v2054: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2055: Rc<UH0> = method4(v1919, v2054);
    let v2056: Rc<UH0> = method5(v2055, v2053);
    let v2057: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2058: Rc<UH0> = method4(v1923, v2057);
    let v2059: Rc<UH0> = method5(v2058, v2056);
    let v2060: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2061: Rc<UH0> = method4(v1927, v2060);
    let v2062: Rc<UH0> = method5(v2061, v2059);
    let v2063: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2064: Rc<UH0> = method4(v1931, v2063);
    let v2065: Rc<UH0> = method5(v2064, v2062);
    let v2066: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2067: Rc<UH0> = method4(v1935, v2066);
    let v2068: Rc<UH0> = method5(v2067, v2065);
    let v2069: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2070: Rc<UH0> = method4(v1939, v2069);
    let v2071: Rc<UH0> = method5(v2070, v2068);
    let v2072: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2073: Rc<UH0> = method4(v1943, v2072);
    let v2074: Rc<UH0> = method5(v2073, v2071);
    let v2075: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2076: Rc<UH0> = method4(v1947, v2075);
    let v2077: Rc<UH0> = method5(v2076, v2074);
    let v2078: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2079: Rc<UH0> = method4(v1951, v2078);
    let v2080: Rc<UH0> = method5(v2079, v2077);
    let v2081: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2082: Rc<UH0> = method4(v1955, v2081);
    let v2083: Rc<UH0> = method5(v2082, v2080);
    let v2084: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2085: Rc<UH0> = method4(v1959, v2084);
    let v2086: Rc<UH0> = method5(v2085, v2083);
    let v2087: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2088: Rc<UH0> = method4(v1963, v2087);
    let v2089: Rc<UH0> = method5(v2088, v2086);
    let v2090: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2091: Rc<UH0> = method4(v1967, v2090);
    let v2092: Rc<UH0> = method5(v2091, v2089);
    let v2093: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2094: Rc<UH0> = method4(v1971, v2093);
    let v2095: Rc<UH0> = method5(v2094, v2092);
    let v2096: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2097: Rc<UH0> = method4(v1975, v2096);
    let v2098: Rc<UH0> = method5(v2097, v2095);
    let v2099: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2100: Rc<UH0> = method4(v1979, v2099);
    let v2101: Rc<UH0> = method5(v2100, v2098);
    let v2102: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2103: Rc<UH0> = method4(v1983, v2102);
    let v2104: Rc<UH0> = method5(v2103, v2101);
    let v2105: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2106: Rc<UH0> = method4(v1987, v2105);
    let v2107: Rc<UH0> = method5(v2106, v2104);
    let v2108: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2109: Rc<UH0> = method4(v1991, v2108);
    let v2110: Rc<UH0> = method5(v2109, v2107);
    let v2111: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2112: Rc<UH0> = method4(v1995, v2111);
    let v2113: Rc<UH0> = method5(v2112, v2110);
    let v2114: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2115: Rc<UH0> = method4(v1999, v2114);
    let v2116: Rc<UH0> = method5(v2115, v2113);
    let v2117: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2118: Rc<UH0> = method4(v2003, v2117);
    let v2119: Rc<UH0> = method5(v2118, v2116);
    let v2120: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2121: Rc<UH0> = method4(v2007, v2120);
    let v2122: Rc<UH0> = method5(v2121, v2119);
    let v2123: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2124: Rc<UH0> = method4(v2011, v2123);
    let v2125: Rc<UH0> = method5(v2124, v2122);
    let v2126: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2127: Rc<UH0> = method4(v2015, v2126);
    let v2128: Rc<UH0> = method5(v2127, v2125);
    let v2129: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2130: Rc<UH0> = method4(v2019, v2129);
    let v2131: Rc<UH0> = method5(v2130, v2128);
    let v2132: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2133: Rc<UH0> = method4(v2023, v2132);
    let v2134: Rc<UH0> = method5(v2133, v2131);
    let v2135: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2136: Rc<UH0> = method4(v2027, v2135);
    let v2137: Rc<UH0> = method5(v2136, v2134);
    let v2138: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2139: Rc<UH0> = method4(v2031, v2138);
    let v2140: Rc<UH0> = method5(v2139, v2137);
    let v2141: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("pod1"); } LIT.with(|lit| lit.clone()) };
    let v2142: i32 = (v530.len() as i32);
    let v2143: i32 = v2142.wrapping_sub(1i32);
    let v2144: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2145: Rc<UH0> = series_from_1(v2141.clone(), v1621.clone(), v1622.clone(), v1623.clone(), &v530, v2143, v2144);
    let v2146: i32 = (v515.len() as i32);
    let v2147: i32 = v2146.wrapping_sub(1i32);
    let v2148: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2149: Rc<UH0> = series_from_1(v2141.clone(), v1621.clone(), v1622.clone(), v1628.clone(), &v515, v2147, v2148);
    let v2150: i32 = (v500.len() as i32);
    let v2151: i32 = v2150.wrapping_sub(1i32);
    let v2152: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2153: Rc<UH0> = series_from_1(v2141.clone(), v1621.clone(), v1622.clone(), v1633.clone(), &v500, v2151, v2152);
    let v2154: i32 = (v485.len() as i32);
    let v2155: i32 = v2154.wrapping_sub(1i32);
    let v2156: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2157: Rc<UH0> = series_from_1(v2141.clone(), v1621.clone(), v1622.clone(), v1638.clone(), &v485, v2155, v2156);
    let v2158: i32 = (v470.len() as i32);
    let v2159: i32 = v2158.wrapping_sub(1i32);
    let v2160: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2161: Rc<UH0> = series_from_1(v2141.clone(), v1621.clone(), v1622.clone(), v1643.clone(), &v470, v2159, v2160);
    let v2162: i32 = (v455.len() as i32);
    let v2163: i32 = v2162.wrapping_sub(1i32);
    let v2164: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2165: Rc<UH0> = series_from_1(v2141.clone(), v1621.clone(), v1622.clone(), v1648.clone(), &v455, v2163, v2164);
    let v2166: i32 = (v440.len() as i32);
    let v2167: i32 = v2166.wrapping_sub(1i32);
    let v2168: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2169: Rc<UH0> = series_from_1(v2141.clone(), v1621.clone(), v1653.clone(), v1623.clone(), &v440, v2167, v2168);
    let v2170: i32 = (v425.len() as i32);
    let v2171: i32 = v2170.wrapping_sub(1i32);
    let v2172: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2173: Rc<UH0> = series_from_1(v2141.clone(), v1621.clone(), v1653.clone(), v1628.clone(), &v425, v2171, v2172);
    let v2174: i32 = (v410.len() as i32);
    let v2175: i32 = v2174.wrapping_sub(1i32);
    let v2176: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2177: Rc<UH0> = series_from_1(v2141.clone(), v1621.clone(), v1653.clone(), v1662.clone(), &v410, v2175, v2176);
    let v2178: i32 = (v395.len() as i32);
    let v2179: i32 = v2178.wrapping_sub(1i32);
    let v2180: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2181: Rc<UH0> = series_from_1(v2141.clone(), v1621.clone(), v1653.clone(), v1667.clone(), &v395, v2179, v2180);
    let v2182: i32 = (v380.len() as i32);
    let v2183: i32 = v2182.wrapping_sub(1i32);
    let v2184: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2185: Rc<UH0> = series_from_1(v2141.clone(), v1621.clone(), v1653.clone(), v1643.clone(), &v380, v2183, v2184);
    let v2186: i32 = (v365.len() as i32);
    let v2187: i32 = v2186.wrapping_sub(1i32);
    let v2188: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2189: Rc<UH0> = series_from_1(v2141.clone(), v1621, v1653.clone(), v1648.clone(), &v365, v2187, v2188);
    let v2190: i32 = (v350.len() as i32);
    let v2191: i32 = v2190.wrapping_sub(1i32);
    let v2192: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2193: Rc<UH0> = series_from_1(v2141.clone(), v1680.clone(), v1622.clone(), v1623.clone(), &v350, v2191, v2192);
    let v2194: i32 = (v335.len() as i32);
    let v2195: i32 = v2194.wrapping_sub(1i32);
    let v2196: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2197: Rc<UH0> = series_from_1(v2141.clone(), v1680.clone(), v1622.clone(), v1628.clone(), &v335, v2195, v2196);
    let v2198: i32 = (v320.len() as i32);
    let v2199: i32 = v2198.wrapping_sub(1i32);
    let v2200: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2201: Rc<UH0> = series_from_1(v2141.clone(), v1680.clone(), v1622.clone(), v1633.clone(), &v320, v2199, v2200);
    let v2202: i32 = (v305.len() as i32);
    let v2203: i32 = v2202.wrapping_sub(1i32);
    let v2204: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2205: Rc<UH0> = series_from_1(v2141.clone(), v1680.clone(), v1622.clone(), v1638.clone(), &v305, v2203, v2204);
    let v2206: i32 = (v290.len() as i32);
    let v2207: i32 = v2206.wrapping_sub(1i32);
    let v2208: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2209: Rc<UH0> = series_from_1(v2141.clone(), v1680.clone(), v1622.clone(), v1643.clone(), &v290, v2207, v2208);
    let v2210: i32 = (v275.len() as i32);
    let v2211: i32 = v2210.wrapping_sub(1i32);
    let v2212: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2213: Rc<UH0> = series_from_1(v2141.clone(), v1680.clone(), v1622.clone(), v1648.clone(), &v275, v2211, v2212);
    let v2214: i32 = (v260.len() as i32);
    let v2215: i32 = v2214.wrapping_sub(1i32);
    let v2216: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2217: Rc<UH0> = series_from_1(v2141.clone(), v1680.clone(), v1653.clone(), v1623.clone(), &v260, v2215, v2216);
    let v2218: i32 = (v245.len() as i32);
    let v2219: i32 = v2218.wrapping_sub(1i32);
    let v2220: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2221: Rc<UH0> = series_from_1(v2141.clone(), v1680.clone(), v1653.clone(), v1628.clone(), &v245, v2219, v2220);
    let v2222: i32 = (v230.len() as i32);
    let v2223: i32 = v2222.wrapping_sub(1i32);
    let v2224: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2225: Rc<UH0> = series_from_1(v2141.clone(), v1680.clone(), v1653.clone(), v1662.clone(), &v230, v2223, v2224);
    let v2226: i32 = (v215.len() as i32);
    let v2227: i32 = v2226.wrapping_sub(1i32);
    let v2228: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2229: Rc<UH0> = series_from_1(v2141.clone(), v1680.clone(), v1653.clone(), v1667.clone(), &v215, v2227, v2228);
    let v2230: i32 = (v200.len() as i32);
    let v2231: i32 = v2230.wrapping_sub(1i32);
    let v2232: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2233: Rc<UH0> = series_from_1(v2141.clone(), v1680.clone(), v1653.clone(), v1643.clone(), &v200, v2231, v2232);
    let v2234: i32 = (v185.len() as i32);
    let v2235: i32 = v2234.wrapping_sub(1i32);
    let v2236: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2237: Rc<UH0> = series_from_1(v2141.clone(), v1680, v1653.clone(), v1648.clone(), &v185, v2235, v2236);
    let v2238: i32 = (v170.len() as i32);
    let v2239: i32 = v2238.wrapping_sub(1i32);
    let v2240: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2241: Rc<UH0> = series_from_1(v2141.clone(), v1729.clone(), v1622.clone(), v1623.clone(), &v170, v2239, v2240);
    let v2242: i32 = (v155.len() as i32);
    let v2243: i32 = v2242.wrapping_sub(1i32);
    let v2244: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2245: Rc<UH0> = series_from_1(v2141.clone(), v1729.clone(), v1622.clone(), v1628.clone(), &v155, v2243, v2244);
    let v2246: i32 = (v140.len() as i32);
    let v2247: i32 = v2246.wrapping_sub(1i32);
    let v2248: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2249: Rc<UH0> = series_from_1(v2141.clone(), v1729.clone(), v1622.clone(), v1633, &v140, v2247, v2248);
    let v2250: i32 = (v125.len() as i32);
    let v2251: i32 = v2250.wrapping_sub(1i32);
    let v2252: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2253: Rc<UH0> = series_from_1(v2141.clone(), v1729.clone(), v1622.clone(), v1638, &v125, v2251, v2252);
    let v2254: i32 = (v110.len() as i32);
    let v2255: i32 = v2254.wrapping_sub(1i32);
    let v2256: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2257: Rc<UH0> = series_from_1(v2141.clone(), v1729.clone(), v1622.clone(), v1643.clone(), &v110, v2255, v2256);
    let v2258: i32 = (v95.len() as i32);
    let v2259: i32 = v2258.wrapping_sub(1i32);
    let v2260: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2261: Rc<UH0> = series_from_1(v2141.clone(), v1729.clone(), v1622, v1648.clone(), &v95, v2259, v2260);
    let v2262: i32 = (v80.len() as i32);
    let v2263: i32 = v2262.wrapping_sub(1i32);
    let v2264: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2265: Rc<UH0> = series_from_1(v2141.clone(), v1729.clone(), v1653.clone(), v1623, &v80, v2263, v2264);
    let v2266: i32 = (v65.len() as i32);
    let v2267: i32 = v2266.wrapping_sub(1i32);
    let v2268: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2269: Rc<UH0> = series_from_1(v2141.clone(), v1729.clone(), v1653.clone(), v1628, &v65, v2267, v2268);
    let v2270: i32 = (v50.len() as i32);
    let v2271: i32 = v2270.wrapping_sub(1i32);
    let v2272: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2273: Rc<UH0> = series_from_1(v2141.clone(), v1729.clone(), v1653.clone(), v1662, &v50, v2271, v2272);
    let v2274: i32 = (v35.len() as i32);
    let v2275: i32 = v2274.wrapping_sub(1i32);
    let v2276: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2277: Rc<UH0> = series_from_1(v2141.clone(), v1729.clone(), v1653.clone(), v1667, &v35, v2275, v2276);
    let v2278: i32 = (v20.len() as i32);
    let v2279: i32 = v2278.wrapping_sub(1i32);
    let v2280: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2281: Rc<UH0> = series_from_1(v2141.clone(), v1729.clone(), v1653.clone(), v1643, &v20, v2279, v2280);
    let v2282: i32 = (v5.len() as i32);
    let v2283: i32 = v2282.wrapping_sub(1i32);
    let v2284: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2285: Rc<UH0> = series_from_1(v2141, v1729, v1653, v1648, &v5, v2283, v2284);
    let v2286: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2287: Rc<UH0> = method4(v2145, v2286);
    let v2288: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2289: Rc<UH0> = method5(v2287, v2288);
    let v2290: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2291: Rc<UH0> = method4(v2149, v2290);
    let v2292: Rc<UH0> = method5(v2291, v2289);
    let v2293: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2294: Rc<UH0> = method4(v2153, v2293);
    let v2295: Rc<UH0> = method5(v2294, v2292);
    let v2296: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2297: Rc<UH0> = method4(v2157, v2296);
    let v2298: Rc<UH0> = method5(v2297, v2295);
    let v2299: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2300: Rc<UH0> = method4(v2161, v2299);
    let v2301: Rc<UH0> = method5(v2300, v2298);
    let v2302: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2303: Rc<UH0> = method4(v2165, v2302);
    let v2304: Rc<UH0> = method5(v2303, v2301);
    let v2305: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2306: Rc<UH0> = method4(v2169, v2305);
    let v2307: Rc<UH0> = method5(v2306, v2304);
    let v2308: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2309: Rc<UH0> = method4(v2173, v2308);
    let v2310: Rc<UH0> = method5(v2309, v2307);
    let v2311: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2312: Rc<UH0> = method4(v2177, v2311);
    let v2313: Rc<UH0> = method5(v2312, v2310);
    let v2314: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2315: Rc<UH0> = method4(v2181, v2314);
    let v2316: Rc<UH0> = method5(v2315, v2313);
    let v2317: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2318: Rc<UH0> = method4(v2185, v2317);
    let v2319: Rc<UH0> = method5(v2318, v2316);
    let v2320: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2321: Rc<UH0> = method4(v2189, v2320);
    let v2322: Rc<UH0> = method5(v2321, v2319);
    let v2323: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2324: Rc<UH0> = method4(v2193, v2323);
    let v2325: Rc<UH0> = method5(v2324, v2322);
    let v2326: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2327: Rc<UH0> = method4(v2197, v2326);
    let v2328: Rc<UH0> = method5(v2327, v2325);
    let v2329: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2330: Rc<UH0> = method4(v2201, v2329);
    let v2331: Rc<UH0> = method5(v2330, v2328);
    let v2332: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2333: Rc<UH0> = method4(v2205, v2332);
    let v2334: Rc<UH0> = method5(v2333, v2331);
    let v2335: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2336: Rc<UH0> = method4(v2209, v2335);
    let v2337: Rc<UH0> = method5(v2336, v2334);
    let v2338: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2339: Rc<UH0> = method4(v2213, v2338);
    let v2340: Rc<UH0> = method5(v2339, v2337);
    let v2341: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2342: Rc<UH0> = method4(v2217, v2341);
    let v2343: Rc<UH0> = method5(v2342, v2340);
    let v2344: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2345: Rc<UH0> = method4(v2221, v2344);
    let v2346: Rc<UH0> = method5(v2345, v2343);
    let v2347: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2348: Rc<UH0> = method4(v2225, v2347);
    let v2349: Rc<UH0> = method5(v2348, v2346);
    let v2350: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2351: Rc<UH0> = method4(v2229, v2350);
    let v2352: Rc<UH0> = method5(v2351, v2349);
    let v2353: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2354: Rc<UH0> = method4(v2233, v2353);
    let v2355: Rc<UH0> = method5(v2354, v2352);
    let v2356: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2357: Rc<UH0> = method4(v2237, v2356);
    let v2358: Rc<UH0> = method5(v2357, v2355);
    let v2359: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2360: Rc<UH0> = method4(v2241, v2359);
    let v2361: Rc<UH0> = method5(v2360, v2358);
    let v2362: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2363: Rc<UH0> = method4(v2245, v2362);
    let v2364: Rc<UH0> = method5(v2363, v2361);
    let v2365: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2366: Rc<UH0> = method4(v2249, v2365);
    let v2367: Rc<UH0> = method5(v2366, v2364);
    let v2368: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2369: Rc<UH0> = method4(v2253, v2368);
    let v2370: Rc<UH0> = method5(v2369, v2367);
    let v2371: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2372: Rc<UH0> = method4(v2257, v2371);
    let v2373: Rc<UH0> = method5(v2372, v2370);
    let v2374: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2375: Rc<UH0> = method4(v2261, v2374);
    let v2376: Rc<UH0> = method5(v2375, v2373);
    let v2377: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2378: Rc<UH0> = method4(v2265, v2377);
    let v2379: Rc<UH0> = method5(v2378, v2376);
    let v2380: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2381: Rc<UH0> = method4(v2269, v2380);
    let v2382: Rc<UH0> = method5(v2381, v2379);
    let v2383: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2384: Rc<UH0> = method4(v2273, v2383);
    let v2385: Rc<UH0> = method5(v2384, v2382);
    let v2386: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2387: Rc<UH0> = method4(v2277, v2386);
    let v2388: Rc<UH0> = method5(v2387, v2385);
    let v2389: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2390: Rc<UH0> = method4(v2281, v2389);
    let v2391: Rc<UH0> = method5(v2390, v2388);
    let v2392: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2393: Rc<UH0> = method4(v2285, v2392);
    let v2394: Rc<UH0> = method5(v2393, v2391);
    let v2395: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2396: Rc<UH0> = method4(v1886, v2395);
    let v2397: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2398: Rc<UH0> = method5(v2396, v2397);
    let v2399: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2400: Rc<UH0> = method4(v2140, v2399);
    let v2401: Rc<UH0> = method5(v2400, v2398);
    let v2402: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v2403: Rc<UH0> = method4(v2394, v2402);
    let v2404: Rc<UH0> = method5(v2403, v2401);
    let v2405: Rc<UH1> = { thread_local!{ static CASE: Rc<UH1> = Rc::new(UH1::UH1_Nil); } CASE.with(|case| case.clone()) };
    let v2406: Rc<UH1> = method6(v2404.clone(), v2405);
    let v2407: Rc<UH1> = { thread_local!{ static CASE: Rc<UH1> = Rc::new(UH1::UH1_Nil); } CASE.with(|case| case.clone()) };
    let v2408: Rc<UH1> = method8(v2406, v2407);
    let v2409: Rc<UH1> = { thread_local!{ static CASE: Rc<UH1> = Rc::new(UH1::UH1_Nil); } CASE.with(|case| case.clone()) };
    let v2410: Rc<UH1> = method9(v2408, v2409);
    let v2411: Rc<UH2> = { thread_local!{ static CASE: Rc<UH2> = Rc::new(UH2::UH2_Nil); } CASE.with(|case| case.clone()) };
    let v2412: Rc<UH2> = method10(v2404, v2410, v2411);
    let v2413: Rc<UH2> = { thread_local!{ static CASE: Rc<UH2> = Rc::new(UH2::UH2_Nil); } CASE.with(|case| case.clone()) };
    let v2414: Rc<UH2> = method41(v2412, v2413);
    let v2415: Rc<UH6> = { thread_local!{ static CASE: Rc<UH6> = Rc::new(UH6::UH6_Nil); } CASE.with(|case| case.clone()) };
    let v2416: Rc<UH6> = method42(v2414, v2415);
    let v2417: Rc<UH6> = { thread_local!{ static CASE: Rc<UH6> = Rc::new(UH6::UH6_Nil); } CASE.with(|case| case.clone()) };
    let v2418: Rc<UH6> = method43(v2416, v2417);
    let v2419: US1 = US1::US1_OursRust;
    let v2420: US2 = US2::US2_S15m;
    let v2421: i32 = 1i32;
    let v2422: US3 = US3::US3_CpuThreads(v2421);
    let v2423: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("not measured under the 11-14 rule on CPU pods"); } LIT.with(|lit| lit.clone()) };
    let v2424: US4 = US4::US4_Open(v2423.clone());
    let v2425: US2 = US2::US2_S42m;
    let v2426: US4 = US4::US4_Open(v2423.clone());
    let v2427: US2 = US2::US2_S110m;
    let v2428: US4 = US4::US4_Open(v2423.clone());
    let v2429: US2 = US2::US2_S15m;
    let v2430: i32 = 4i32;
    let v2431: US3 = US3::US3_CpuThreads(v2430);
    let v2432: US4 = US4::US4_Open(v2423.clone());
    let v2433: US2 = US2::US2_S42m;
    let v2434: US4 = US4::US4_Open(v2423.clone());
    let v2435: US2 = US2::US2_S110m;
    let v2436: US4 = US4::US4_Open(v2423.clone());
    let v2437: US1 = US1::US1_OursFsharp;
    let v2438: US2 = US2::US2_S15m;
    let v2439: i32 = 1i32;
    let v2440: US3 = US3::US3_CpuThreads(v2439);
    let v2441: US4 = US4::US4_Open(v2423.clone());
    let v2442: US2 = US2::US2_S42m;
    let v2443: US4 = US4::US4_Open(v2423.clone());
    let v2444: US2 = US2::US2_S110m;
    let v2445: US4 = US4::US4_Open(v2423.clone());
    let v2446: US2 = US2::US2_S15m;
    let v2447: i32 = 4i32;
    let v2448: US3 = US3::US3_CpuThreads(v2447);
    let v2449: US4 = US4::US4_Open(v2423.clone());
    let v2450: US2 = US2::US2_S42m;
    let v2451: US4 = US4::US4_Open(v2423.clone());
    let v2452: US2 = US2::US2_S110m;
    let v2453: US4 = US4::US4_Open(v2423.clone());
    let v2454: US1 = US1::US1_Llama2C;
    let v2455: US2 = US2::US2_S15m;
    let v2456: i32 = 1i32;
    let v2457: US3 = US3::US3_CpuThreads(v2456);
    let v2458: US4 = US4::US4_Open(v2423.clone());
    let v2459: US2 = US2::US2_S42m;
    let v2460: US4 = US4::US4_Open(v2423.clone());
    let v2461: US2 = US2::US2_S110m;
    let v2462: US4 = US4::US4_Open(v2423.clone());
    let v2463: US2 = US2::US2_S15m;
    let v2464: i32 = 4i32;
    let v2465: US3 = US3::US3_CpuThreads(v2464);
    let v2466: US4 = US4::US4_Open(v2423.clone());
    let v2467: US2 = US2::US2_S42m;
    let v2468: US4 = US4::US4_Open(v2423.clone());
    let v2469: US2 = US2::US2_S110m;
    let v2470: US4 = US4::US4_Open(v2423.clone());
    let v2471: US1 = US1::US1_Llama2Mojo;
    let v2472: US2 = US2::US2_S15m;
    let v2473: i32 = 1i32;
    let v2474: US3 = US3::US3_CpuThreads(v2473);
    let v2475: US4 = US4::US4_Open(v2423.clone());
    let v2476: US2 = US2::US2_S42m;
    let v2477: US4 = US4::US4_Open(v2423.clone());
    let v2478: US2 = US2::US2_S110m;
    let v2479: US4 = US4::US4_Open(v2423.clone());
    let v2480: US2 = US2::US2_S15m;
    let v2481: i32 = 4i32;
    let v2482: US3 = US3::US3_CpuThreads(v2481);
    let v2483: US4 = US4::US4_Open(v2423.clone());
    let v2484: US2 = US2::US2_S42m;
    let v2485: US4 = US4::US4_Open(v2423.clone());
    let v2486: US2 = US2::US2_S110m;
    let v2487: US4 = US4::US4_Open(v2423.clone());
    let v2488: US1 = US1::US1_LlamaCpp;
    let v2489: US2 = US2::US2_S15m;
    let v2490: i32 = 1i32;
    let v2491: US3 = US3::US3_CpuThreads(v2490);
    let v2492: US4 = US4::US4_Open(v2423.clone());
    let v2493: US2 = US2::US2_S42m;
    let v2494: US4 = US4::US4_Open(v2423.clone());
    let v2495: US2 = US2::US2_S110m;
    let v2496: US4 = US4::US4_Open(v2423.clone());
    let v2497: US2 = US2::US2_S15m;
    let v2498: i32 = 4i32;
    let v2499: US3 = US3::US3_CpuThreads(v2498);
    let v2500: US4 = US4::US4_Open(v2423.clone());
    let v2501: US2 = US2::US2_S42m;
    let v2502: US4 = US4::US4_Open(v2423.clone());
    let v2503: US2 = US2::US2_S110m;
    let v2504: US4 = US4::US4_Open(v2423);
    let v2505: US1 = US1::US1_OursCuda;
    let v2506: US2 = US2::US2_S15m;
    let v2507: US3 = US3::US3_RentedGpu;
    let v2508: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("needs a rented GPU window under the 11-14 rule"); } LIT.with(|lit| lit.clone()) };
    let v2509: US4 = US4::US4_Open(v2508.clone());
    let v2510: US2 = US2::US2_S42m;
    let v2511: US4 = US4::US4_Open(v2508.clone());
    let v2512: US2 = US2::US2_S110m;
    let v2513: US4 = US4::US4_Open(v2508.clone());
    let v2514: US1 = US1::US1_OursWgsl;
    let v2515: US2 = US2::US2_S15m;
    let v2516: US3 = US3::US3_RentedGpu;
    let v2517: US4 = US4::US4_Open(v2508.clone());
    let v2518: US2 = US2::US2_S42m;
    let v2519: US4 = US4::US4_Open(v2508.clone());
    let v2520: US2 = US2::US2_S110m;
    let v2521: US4 = US4::US4_Open(v2508.clone());
    let v2522: US1 = US1::US1_LlamaCpp;
    let v2523: US2 = US2::US2_S15m;
    let v2524: US3 = US3::US3_RentedGpu;
    let v2525: US4 = US4::US4_Open(v2508.clone());
    let v2526: US2 = US2::US2_S42m;
    let v2527: US4 = US4::US4_Open(v2508.clone());
    let v2528: US2 = US2::US2_S110m;
    let v2529: US4 = US4::US4_Open(v2508.clone());
    let v2530: US1 = US1::US1_MaxEngine;
    let v2531: US2 = US2::US2_S15m;
    let v2532: US3 = US3::US3_RentedGpu;
    let v2533: US4 = US4::US4_Open(v2508.clone());
    let v2534: US2 = US2::US2_S42m;
    let v2535: US4 = US4::US4_Open(v2508.clone());
    let v2536: US2 = US2::US2_S110m;
    let v2537: US4 = US4::US4_Open(v2508);
    let v2538: Rc<UH6> = { thread_local!{ static CASE: Rc<UH6> = Rc::new(UH6::UH6_Nil); } CASE.with(|case| case.clone()) };
    let v2539: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2530.clone(), v2536, v2532.clone(), v2537, v2538));
    let v2540: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2530.clone(), v2534, v2532.clone(), v2535, v2539));
    let v2541: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2530, v2531, v2532, v2533, v2540));
    let v2542: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2522.clone(), v2528, v2524.clone(), v2529, v2541));
    let v2543: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2522.clone(), v2526, v2524.clone(), v2527, v2542));
    let v2544: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2522, v2523, v2524, v2525, v2543));
    let v2545: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2514.clone(), v2520, v2516.clone(), v2521, v2544));
    let v2546: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2514.clone(), v2518, v2516.clone(), v2519, v2545));
    let v2547: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2514, v2515, v2516, v2517, v2546));
    let v2548: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2505.clone(), v2512, v2507.clone(), v2513, v2547));
    let v2549: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2505.clone(), v2510, v2507.clone(), v2511, v2548));
    let v2550: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2505, v2506, v2507, v2509, v2549));
    let v2551: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2488.clone(), v2503, v2499.clone(), v2504, v2550));
    let v2552: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2488.clone(), v2501, v2499.clone(), v2502, v2551));
    let v2553: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2488.clone(), v2497, v2499, v2500, v2552));
    let v2554: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2488.clone(), v2495, v2491.clone(), v2496, v2553));
    let v2555: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2488.clone(), v2493, v2491.clone(), v2494, v2554));
    let v2556: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2488, v2489, v2491, v2492, v2555));
    let v2557: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2471.clone(), v2486, v2482.clone(), v2487, v2556));
    let v2558: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2471.clone(), v2484, v2482.clone(), v2485, v2557));
    let v2559: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2471.clone(), v2480, v2482, v2483, v2558));
    let v2560: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2471.clone(), v2478, v2474.clone(), v2479, v2559));
    let v2561: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2471.clone(), v2476, v2474.clone(), v2477, v2560));
    let v2562: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2471, v2472, v2474, v2475, v2561));
    let v2563: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2454.clone(), v2469, v2465.clone(), v2470, v2562));
    let v2564: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2454.clone(), v2467, v2465.clone(), v2468, v2563));
    let v2565: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2454.clone(), v2463, v2465, v2466, v2564));
    let v2566: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2454.clone(), v2461, v2457.clone(), v2462, v2565));
    let v2567: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2454.clone(), v2459, v2457.clone(), v2460, v2566));
    let v2568: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2454, v2455, v2457, v2458, v2567));
    let v2569: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2437.clone(), v2452, v2448.clone(), v2453, v2568));
    let v2570: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2437.clone(), v2450, v2448.clone(), v2451, v2569));
    let v2571: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2437.clone(), v2446, v2448, v2449, v2570));
    let v2572: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2437.clone(), v2444, v2440.clone(), v2445, v2571));
    let v2573: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2437.clone(), v2442, v2440.clone(), v2443, v2572));
    let v2574: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2437, v2438, v2440, v2441, v2573));
    let v2575: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2419.clone(), v2435, v2431.clone(), v2436, v2574));
    let v2576: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2419.clone(), v2433, v2431.clone(), v2434, v2575));
    let v2577: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2419.clone(), v2429, v2431, v2432, v2576));
    let v2578: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2419.clone(), v2427, v2422.clone(), v2428, v2577));
    let v2579: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2419.clone(), v2425, v2422.clone(), v2426, v2578));
    let v2580: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2419, v2420, v2422, v2424, v2579));
    let v2581: Rc<UH6> = method44(v2418, v2580);
    let v2582: Rc<UH6> = { thread_local!{ static CASE: Rc<UH6> = Rc::new(UH6::UH6_Nil); } CASE.with(|case| case.clone()) };
    let v2583: Rc<UH6> = method43(v2581, v2582);
    let v2584: Rc<UH4> = { thread_local!{ static CASE: Rc<UH4> = Rc::new(UH4::UH4_Nil); } CASE.with(|case| case.clone()) };
    let v2585: Rc<UH4> = method45(v2583, v2584);
    let v2586: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    let v2587: i32 = 0i32;
    let v2588: i32 = method46(v2586.clone(), v2585, v2587);
    let v2589: Rc<Vec<Rc<str>>> = Rc::new(v2586.borrow().clone());
    let v2590: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((v2589).as_ref().clone());
    let v2591: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\n"); } LIT.with(|lit| lit.clone()) };
    let v2592: Rc<str> = Rc::<str>::from((*v2590.borrow()).join(&*v2591));
    println!("{}", v2592);
    0
}
fn main() { #[cfg(target_arch = "wasm32")] { spiral_main(); return; }
    let main = std::thread::Builder::new().stack_size(1 << 30).spawn(spiral_main).unwrap();
    std::process::exit(match main.join() { Ok(code) => code, Err(_) => 1 });
}
