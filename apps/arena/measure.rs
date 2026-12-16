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
#[derive(Clone)]
enum US0 {
    US0_Some(i32),
    US0_None,
}
#[derive(Clone)]
enum UH0 {
    UH0_Nil,
    UH0_Cons(i32, Rc<UH0>),
}
struct Mut0 { l0: Rc<UH0> }
struct Mut1 { l0: i32 }
#[derive(Clone)]
enum US1 {
    US1_Some(any),
    US1_None,
}
struct Mut2 { l0: US1 }
#[derive(Clone)]
enum UH1 {
    UH1_Nil,
    UH1_Cons(Rc<str>, Rc<UH1>),
}
#[derive(Clone)]
enum US2 {
    US2_Took(i32),
    US2_Dealt(i32),
    US2_Other,
}
struct Mut3 { l0: Rc<str> }
#[derive(Clone)]
enum US3 {
    US3_Some(i32, i32),
    US3_None,
}
#[derive(Clone)]
enum US4 {
    US4_Some(i32, i32),
    US4_None,
}
fn get_environment_variable_1(mut x: Rc<str>) -> Rc<str> {
    let mut v1: Rc<str> = Rc::<str>::from(std::env::var(&*x).unwrap_or_default());
    v1
}
fn method2(mut v0: Option<i32>) -> Option<i32> {
    v0
}
fn closure0() -> Rc<dyn Fn((i32)) -> US0> {
    thread_local!{ static CLOSURE: Rc<dyn Fn((i32)) -> US0> = Rc::new(move |mut v0: (i32)| -> US0 {
        let mut v1: i32 = (v0);
        US0::US0_Some(v1)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn env_i32_0(mut var: Rc<str>, mut v1: i32) -> i32 {
    let mut backend_v2: Rc<str> = get_environment_variable_1(var);
    let backend_v3: Rc<str> = Rc::<str>::from((backend_v2).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
    let backend_v4: Option<i32> = (backend_v3).trim().parse::<i32>().ok();
    let x_v5: Option<i32> = method2(backend_v4);
    let mut v6: Rc<dyn Fn((i32)) -> US0> = closure0();
    let mut backend_v7: Option<US0> = x_v5.map(|x| v6(x));
    let mut v9: US0 = US0::US0_None;
    let mut value: US0 = v9.clone();
    let v11: US0 = backend_v7.unwrap_or(value);
    match v11 {
        US0::US0_None => {
            v1
        }
        US0::US0_Some(x_v12) => {
            let x_v12: i32 = x_v12;
            x_v12
        }
    }
}
fn env_text_3(mut var: Rc<str>, mut v1: Rc<str>) -> Rc<str> {
    let mut value: Rc<str> = get_environment_variable_1(var);
    let mut v3: bool = &*value == "";
    if v3 {
        v1
    } else {
        value
    }
}
fn mute_4() -> () {
    g_settings.set("enableAudio", false);
    let mut v0: bool = g_sounds ~= nil;
    if v0 {
        g_sounds.setAudioEnabled(false);
        g_sounds.stopAll();
        ()
    }
}
fn closure1() -> Rc<dyn Fn() -> ()> {
    thread_local!{ static CLOSURE: Rc<dyn Fn() -> ()> = Rc::new(move || -> () {
        let mut v0: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_GAUGE_HIDDEN"); } LIT.with(|lit| lit.clone()) };
        let mut v1: Rc<str> = get_environment_variable_1(v0);
        let mut v2: bool = &*v1 == "1";
        if v2 {
            g_window.move({ x = -32000, y = -32000 });
            g_window.hide();
            ()
        };
        mute_4()
    }); } CLOSURE.with(|closure| closure.clone())
}
fn file_exists_6(mut backend_v0: Rc<str>) -> bool {
    let x_v2: &str = &*backend_v0;
    let backend_v4: std::string::String = String::from(x_v2);
    let mut path_buf: std::path::PathBuf = std::path::PathBuf::from(backend_v4);
    let mut v8: bool = path_buf.clone().exists();
    if v8 {
        let v10: bool = path_buf.is_file();
        v10
    } else {
        false
    }
}
fn log_flush_8() -> () {
    let mut a: Rc<str> = table.concat(TibiaGaugeLog, string.char(10));
    let mut joined: Rc<str> = string_concat(&[&*a, "\n"]);
    g_resources.writeFileContents("/tibia-gauge.log", joined);
    ()
}
fn write_log_line_7(mut v0: Rc<str>) -> () {
    let mut v1: bool = TibiaGaugeLog == nil;
    if v1 {
        TibiaGaugeLog = {};
        ()
    };
    table.insert(TibiaGaugeLog, v0.clone());
    g_logger.info(v0);
    log_flush_8()
}
fn closure4() -> Rc<dyn Fn() -> ()> {
    thread_local!{ static CLOSURE: Rc<dyn Fn() -> ()> = Rc::new(move || -> () {
        g_app.exit();
        ()
    }); } CLOSURE.with(|closure| closure.clone())
}
fn typed_c3() -> Rc<dyn Fn(any) -> ()> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(any) -> ()> = Rc::new(move |mut v0: any| -> () {
        let mut v1: Rc<str> = tostring(v0);
        let mut v3: Rc<str> = string_concat(&["[tibia-gauge] game login error: ", &*v1]);
        write_log_line_7(v3);
        let mut v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: game login error"); } LIT.with(|lit| lit.clone()) };
        write_log_line_7(v4);
        let mut v5: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
        let mut v6: bool = g_game[v5]();
        if v6 {
            let mut v7: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("safeLogout"); } LIT.with(|lit| lit.clone()) };
            g_game[v7]();
            ()
        };
        let mut v8: Rc<dyn Fn() -> ()> = closure4();
        scheduleEvent(v8, 2000i32);
        ()
    }); } CLOSURE.with(|closure| closure.clone())
}
fn method10(mut v0: Option<usize>) -> Option<usize> {
    v0
}
fn digits_from_11(mut backend_v0: Rc<str>, mut backend_v1: i32, mut v2: i32) -> (i32, i32) {
    loop {
        let mut v3: i32 = (backend_v0.clone().len() as i32);
        let mut v4: bool = backend_v1 >= v3;
        let v18: US0 = if v4 {
            US0::US0_None
        } else {
            let x_v6: usize = ((backend_v1) as usize);
            let mut backend_v7: i32 = backend_v1.wrapping_add(1i32);
            let x_v8: usize = ((backend_v7) as usize);
            let backend_v9: Rc<str> = Rc::<str>::from(&(backend_v0)[x_v6..x_v8]);
            let backend_v10: Option<i32> = (backend_v9).trim().parse::<i32>().ok();
            let x_v11: Option<i32> = method2(backend_v10);
            let mut v12: Rc<dyn Fn((i32)) -> US0> = closure0();
            let mut backend_v13: Option<US0> = x_v11.map(|x| v12(x));
            let v15: US0 = US0::US0_None;
            let value_v16: US0 = v15.clone();
            let v17: US0 = backend_v13.unwrap_or(value_v16);
            v17
        };
        match v18 {
            US0::US0_None => {
                return (v2, backend_v1);
            }
            US0::US0_Some(d) => {
                let mut d: i32 = d;
                let mut at: i32 = backend_v1.wrapping_add(1i32);
                let v21: i32 = v2.wrapping_mul(10i32);
                let value_v22: i32 = v21.wrapping_add(d);
                (backend_v1, v2) = (at, value_v22);
                continue;
            }
        }
    }
}
fn method12(mut backend_v0: Rc<str>, mut v1: Rc<UH1>, mut v2: bool) -> bool {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH1::UH1_Cons(backend_v3, v4) => {
                let backend_v3: Rc<str> = backend_v3;
                let mut v4: Rc<UH1> = v4;
                let mut s: bool = if v2 {
                    true
                } else {
                    let mut v5: bool = backend_v0.starts_with(&*backend_v3);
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
fn closure7() -> Rc<dyn Fn((usize)) -> i32> {
    thread_local!{ static CLOSURE: Rc<dyn Fn((usize)) -> i32> = Rc::new(move |mut v0: (usize)| -> i32 {
        let mut v1: usize = (v0);
        let mut v2: i32 = ((v1) as i32);
        v2
    }); } CLOSURE.with(|closure| closure.clone())
}
fn number_between_9(mut backend_v0: Rc<str>, mut p: Rc<UH1>, mut backend_v2: Rc<str>) -> US0 {
    loop {
        let backend_v3: Option<usize> = backend_v2.find(&*backend_v0);
        let x_v4: Option<usize> = method10(backend_v3);
        let mut v5: Rc<dyn Fn((usize)) -> i32> = closure7();
        let mut v6: Option<i32> = x_v4.map(|x| v5(x));
        let mut at: i32 = v6.unwrap_or(-1i32);
        let mut v9: bool = at < 0i32;
        if v9 {
            return US0::US0_None;
        } else {
            let v11: i32 = (backend_v0.clone().len() as i32);
            let mut start: i32 = at.wrapping_add(v11);
            let mut value: i32 = 0i32;
            let (mut v14, mut backend_v15): (i32, i32) = digits_from_11(backend_v2.clone(), start, value);
            let v16: bool = backend_v15 > start;
            let v25: bool = if v16 {
                let v17: i32 = (backend_v2.clone().len() as i32);
                let backend_v18: i32 = v17.wrapping_sub(backend_v15);
                let x_v19: usize = ((backend_v15) as usize);
                let backend_v20: i32 = backend_v15.wrapping_add(backend_v18);
                let x_v21: usize = ((backend_v20) as usize);
                let v22: Rc<str> = Rc::<str>::from(&(backend_v2)[x_v19..x_v21]);
                let mut s: bool = false;
                method12(v22, p.clone(), s)
            } else {
                false
            };
            let v28: US0 = if v25 {
                US0::US0_Some(v14)
            } else {
                US0::US0_None
            };
            match v28 {
                US0::US0_None => {
                    let backend_v31: i32 = at.wrapping_add(1i32);
                    let v32: i32 = (backend_v2.clone().len() as i32);
                    let backend_v33: i32 = v32.wrapping_sub(backend_v31);
                    let x_v34: usize = ((backend_v31) as usize);
                    let backend_v35: i32 = backend_v31.wrapping_add(backend_v33);
                    let x_v36: usize = ((backend_v35) as usize);
                    let mut text: Rc<str> = Rc::<str>::from(&(backend_v2)[x_v34..x_v36]);
                    backend_v2 = text;
                    continue;
                }
                US0::US0_Some(n) => {
                    let mut n: i32 = n;
                    return US0::US0_Some(n);
                }
            }
        }
    }
}
fn player_present_13() -> bool {
    let mut v0: bool = g_game.getLocalPlayer() ~= nil;
    if v0 {
        let mut v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
        let mut v2: bool = g_game[v1]();
        v2
    } else {
        false
    }
}
fn method15(mut v0: &Rc<RefCell<Mut3>>, mut x: Rc<str>) -> () {
    let mut s: Rc<str> = v0.borrow().l0.clone();
    let mut v3: Rc<str> = string_concat(&[&*s, &*x]);
    v0.borrow_mut().l0 = v3;
    ()
}
fn format_real_14(mut x: i32) -> Rc<str> {
    let mut v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
    let mut result: Rc<RefCell<Mut3>> = Rc::new(RefCell::new(Mut3 { l0: v1 }));
    let s_v3: Rc<str> = Rc::<str>::from(format!("{}", x));
    method15(&result, s_v3);
    let mut v4: Rc<str> = result.borrow().l0.clone();
    v4
}
fn method16(mut v0: Rc<UH0>, mut v1: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(_, v3) => {
                let mut v3: Rc<UH0> = v3;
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
fn method17(mut v0: Rc<UH0>, mut v1: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(v2, v3) => {
                let mut v2: i32 = v2;
                let mut v3: Rc<UH0> = v3;
                let mut s: i32 = v1.wrapping_add(v2);
                (v0, v1) = (v3, s);
                continue;
            }
            UH0::UH0_Nil => {
                return v1;
            }
        }
    }
}
fn insert_sorted_19(mut value: i32, mut v1: Rc<UH0>) -> Rc<UH0> {
    match &*v1 {
        UH0::UH0_Cons(v4, xs) => {
            let mut v4: i32 = *v4;
            let mut xs: Rc<UH0> = xs.clone();
            let mut v6: bool = value <= v4;
            if v6 {
                Rc::new(UH0::UH0_Cons(value, v1))
            } else {
                let mut v8: Rc<UH0> = insert_sorted_19(value, xs);
                Rc::new(UH0::UH0_Cons(v4, v8))
            }
        }
        UH0::UH0_Nil => {
            let mut v2: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
            Rc::new(UH0::UH0_Cons(value, v2))
        }
    }
}
fn method18(mut v0: Rc<UH0>, mut xs: Rc<UH0>) -> Rc<UH0> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(value, v3) => {
                let mut value: i32 = value;
                let mut v3: Rc<UH0> = v3;
                let mut s: Rc<UH0> = insert_sorted_19(value, xs);
                (v0, xs) = (v3, s);
                continue;
            }
            UH0::UH0_Nil => {
                return xs;
            }
        }
    }
}
fn nth_20(mut v0: i32, mut v1: Rc<UH0>) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH0::UH0_Cons(v2, xs) => {
                let mut v2: i32 = v2;
                let mut xs: Rc<UH0> = xs;
                let mut v4: bool = v0 == 0i32;
                if v4 {
                    return v2;
                } else {
                    let mut index: i32 = v0.wrapping_sub(1i32);
                    (v0, v1) = (index, xs);
                    continue;
                }
            }
            UH0::UH0_Nil => {
                return 0i32;
            }
        }
    }
}
fn method21(mut v0: Rc<UH0>, mut v1: Rc<UH0>) -> Rc<UH0> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(v2, v3) => {
                let mut v2: i32 = v2;
                let mut v3: Rc<UH0> = v3;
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
fn method22(mut v0: Rc<UH0>, mut v1: Rc<UH0>) -> Rc<UH0> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(v2, v3) => {
                let mut v2: i32 = v2;
                let mut v3: Rc<UH0> = v3;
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
fn method23(mut v0: Rc<UH0>, mut v1: Rc<UH1>) -> Rc<UH1> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(x, v3) => {
                let mut x: i32 = x;
                let mut v3: Rc<UH0> = v3;
                let mut b: Rc<str> = format_real_14(x);
                let mut v5: Rc<str> = string_concat(&["", &*b]);
                let mut s: Rc<UH1> = Rc::new(UH1::UH1_Cons(v5, v1));
                (v0, v1) = (v3, s);
                continue;
            }
            UH0::UH0_Nil => {
                return v1;
            }
        }
    }
}
fn method24(mut v0: Rc<RefCell<Vec<Rc<str>>>>, mut v1: Rc<UH1>, mut v2: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH1::UH1_Cons(v3, v4) => {
                let mut v3: Rc<str> = v3;
                let mut v4: Rc<UH1> = v4;
                v0.borrow_mut().push(v3);
                let mut s: i32 = v2.wrapping_add(1i32);
                (v1, v2) = (v4, s);
                continue;
            }
            UH1::UH1_Nil => {
                return v2;
            }
        }
    }
}
fn method25(mut v0: Rc<UH0>, mut v1: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(v2, v3) => {
                let mut v2: i32 = v2;
                let mut v3: Rc<UH0> = v3;
                let mut v4: bool = v2 > v1;
                let mut s: i32 = if v4 {
                    v2
                } else {
                    v1
                };
                (v0, v1) = (v3, s);
                continue;
            }
            UH0::UH0_Nil => {
                return v1;
            }
        }
    }
}
fn closure8(mut v0: Rc<RefCell<Mut0>>, mut v1: Rc<RefCell<Mut0>>, mut v2: Rc<RefCell<Mut1>>, mut v3: Rc<RefCell<Mut1>>, mut v4: Rc<RefCell<Mut1>>, mut v5: Rc<RefCell<Mut1>>, mut v6: Rc<RefCell<Mut2>>, mut v7: Rc<RefCell<Mut1>>, mut v8: Rc<RefCell<Mut1>>, mut v9: Rc<RefCell<Mut1>>, mut v10: i32) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        let v11: i32 = v9.borrow().l0;
        let mut v12: bool = v11 == 0i32;
        if v12 {
            v9.borrow_mut().l0 = 1i32;
            let v13: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: death"); } LIT.with(|lit| lit.clone()) };
            write_log_line_7(v13);
            let v14: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
            let v15: bool = g_game[v14]();
            if v15 {
                let v16: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("safeLogout"); } LIT.with(|lit| lit.clone()) };
                g_game[v16]();
                ()
            };
            let v17: Rc<dyn Fn() -> ()> = closure4();
            scheduleEvent(v17, 2000i32);
            ()
        }
    })
}
fn closure6(mut v0: Rc<RefCell<Mut0>>, mut v1: Rc<RefCell<Mut0>>, mut v2: Rc<RefCell<Mut1>>, mut v3: Rc<RefCell<Mut1>>, mut v4: Rc<RefCell<Mut1>>, mut v5: Rc<RefCell<Mut1>>, mut v6: Rc<RefCell<Mut2>>, mut v7: Rc<RefCell<Mut1>>, mut v8: Rc<RefCell<Mut1>>, mut v9: Rc<RefCell<Mut1>>, mut v10: i32, mut v11: any) -> Rc<dyn Fn(any) -> ()> {
    Rc::new(move |mut v12: any| -> () {
        let v13: Rc<str> = tostring(v11.clone());
        let v14: Rc<str> = tostring(v12);
        let v15: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("You lose "); } LIT.with(|lit| lit.clone()) };
        let v16: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" hitpoints due to an attack"); } LIT.with(|lit| lit.clone()) };
        let v17: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" hitpoint due to an attack"); } LIT.with(|lit| lit.clone()) };
        let v18: Rc<UH1> = { thread_local!{ static CASE: Rc<UH1> = Rc::new(UH1::UH1_Nil); } CASE.with(|case| case.clone()) };
        let v19: Rc<UH1> = Rc::new(UH1::UH1_Cons(v17, v18));
        let v20: Rc<UH1> = Rc::new(UH1::UH1_Cons(v16, v19));
        let v21: US0 = number_between_9(v15, v20, v14.clone());
        let v37: US2 = match v21 {
            US0::US0_None => {
                let v24: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("loses "); } LIT.with(|lit| lit.clone()) };
                let v25: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" hitpoints due to your"); } LIT.with(|lit| lit.clone()) };
                let v26: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" hitpoint due to your"); } LIT.with(|lit| lit.clone()) };
                let v27: Rc<UH1> = { thread_local!{ static CASE: Rc<UH1> = Rc::new(UH1::UH1_Nil); } CASE.with(|case| case.clone()) };
                let v28: Rc<UH1> = Rc::new(UH1::UH1_Cons(v26, v27));
                let v29: Rc<UH1> = Rc::new(UH1::UH1_Cons(v25, v28));
                let v30: US0 = number_between_9(v24, v29, v14.clone());
                match v30 {
                    US0::US0_None => {
                        US2::US2_Other
                    }
                    US0::US0_Some(v31) => {
                        let v31: i32 = v31;
                        US2::US2_Dealt(v31)
                    }
                }
            }
            US0::US0_Some(v22) => {
                let v22: i32 = v22;
                US2::US2_Took(v22)
            }
        };
        match v37 {
            US2::US2_Dealt(v41) => {
                let v41: i32 = v41;
                let v42: Rc<UH0> = v0.borrow().l0.clone();
                let v43: Rc<UH0> = Rc::new(UH0::UH0_Cons(v41, v42));
                v0.borrow_mut().l0 = v43;
                v5.borrow_mut().l0 = 1i32;
                let v44: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("critical"); } LIT.with(|lit| lit.clone()) };
                let v45: bool = v14.contains(&*v44);
                if v45 {
                    let v47: Rc<str> = string_concat(&["[tibia-gauge] critical: ", &*v14]);
                    write_log_line_7(v47)
                }
            }
            US2::US2_Other => {
                let v48: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("You died"); } LIT.with(|lit| lit.clone()) };
                let v49: bool = v14.contains(&*v48);
                if v49 {
                    let v50: bool = player_present_13();
                    if v50 {
                        let v51: i32 = v4.borrow().l0;
                        let v52: Rc<str> = format_real_14(v51);
                        let v54: Rc<str> = string_concat(&["[tibia-gauge] potions ", &*v52]);
                        write_log_line_7(v54);
                        let v55: Rc<UH0> = v0.borrow().l0.clone();
                        let v56: i32 = 0i32;
                        let v57: i32 = method16(v55, v56);
                        let v58: Rc<UH0> = v0.borrow().l0.clone();
                        let v59: i32 = 0i32;
                        let v60: i32 = method17(v58, v59);
                        let v61: Rc<UH0> = v0.borrow().l0.clone();
                        let v62: i32 = 0i32;
                        let v63: i32 = method16(v61, v62);
                        let v64: bool = v63 == 0i32;
                        let v72: i32 = if v64 {
                            0i32
                        } else {
                            let v65: Rc<UH0> = v0.borrow().l0.clone();
                            let v66: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                            let v67: Rc<UH0> = method18(v65, v66);
                            let v68: i32 = v63.wrapping_add(1i32);
                            let v69: i32 = v68.wrapping_div(2i32);
                            let v70: i32 = v69.wrapping_sub(1i32);
                            nth_20(v70, v67)
                        };
                        let v73: i32 = v2.borrow().l0;
                        let v74: i32 = v3.borrow().l0;
                        let v75: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getExperience"); } LIT.with(|lit| lit.clone()) };
                        let v76: i32 = (function(p) return p[v75](p) end)(g_game.getLocalPlayer());
                        let v77: i32 = v7.borrow().l0;
                        let v78: i32 = v76.wrapping_sub(v77);
                        let v79: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getHealth"); } LIT.with(|lit| lit.clone()) };
                        let v80: i32 = (function(p) return p[v79](p) end)(g_game.getLocalPlayer());
                        let v81: i32 = v57.wrapping_add(v73);
                        let v82: Rc<str> = format_real_14(v81);
                        let v85: Rc<str> = format_real_14(v57);
                        let v87: Rc<str> = string_concat(&["death: swings ", &*v82, " landed ", &*v85, " ("]);
                        let v88: bool = v81 > 0i32;
                        let v93: f64 = if v88 {
                            let v89: f64 = (v57 as f64);
                            let v90: f64 = v89 * 100.0f64;
                            let v91: f64 = (v81 as f64);
                            let v92: f64 = v90 / v91;
                            v92
                        } else {
                            0.0f64
                        };
                        let v94: usize = ((1i32) as usize);
                        let v95: Rc<str> = Rc::<str>::from(format!("{:.*}", v94, v93).as_str());
                        let v97: Rc<str> = string_concat(&[&*v87, &*v95, "%)"]);
                        let v98: bool = v57 > 0i32;
                        let v102: f64 = if v98 {
                            let v99: f64 = (v60 as f64);
                            let v100: f64 = (v57 as f64);
                            let v101: f64 = v99 / v100;
                            v101
                        } else {
                            0.0f64
                        };
                        let v103: usize = ((2i32) as usize);
                        let v104: Rc<str> = Rc::<str>::from(format!("{:.*}", v103, v102).as_str());
                        let v107: Rc<str> = format_real_14(v72);
                        let v110: Rc<str> = format_real_14(v60);
                        let v113: Rc<str> = format_real_14(v74);
                        let v116: Rc<str> = format_real_14(v78);
                        let v119: Rc<str> = format_real_14(v80);
                        let v122: Rc<str> = string_concat(&["[tibia-gauge] ", &*v97, " mean landed ", &*v104, " median ", &*v107, " total ", &*v110, " kills ", &*v113, " experience +", &*v116, " health ", &*v119]);
                        write_log_line_7(v122);
                        let v123: Rc<UH0> = v0.borrow().l0.clone();
                        let v124: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                        let v125: Rc<UH0> = method21(v123, v124);
                        let v126: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                        let v127: Rc<UH0> = method22(v125, v126);
                        let v128: Rc<UH1> = { thread_local!{ static CASE: Rc<UH1> = Rc::new(UH1::UH1_Nil); } CASE.with(|case| case.clone()) };
                        let v129: Rc<UH1> = method23(v127, v128);
                        let v130: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
                        let v131: i32 = 0i32;
                        let v132: i32 = method24(v130.clone(), v129, v131);
                        let v133: Rc<Vec<Rc<str>>> = Rc::new(v130.borrow().clone());
                        let v134: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((v133).as_ref().clone());
                        let v135: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(","); } LIT.with(|lit| lit.clone()) };
                        let v136: Rc<str> = Rc::<str>::from((*v134.borrow()).join(&*v135));
                        let v138: Rc<str> = string_concat(&["[tibia-gauge] hits ", &*v136]);
                        write_log_line_7(v138);
                        let v139: Rc<UH0> = v1.borrow().l0.clone();
                        let v140: i32 = 0i32;
                        let v141: i32 = method16(v139, v140);
                        let v142: Rc<UH0> = v1.borrow().l0.clone();
                        let v143: i32 = 0i32;
                        let v144: i32 = method17(v142, v143);
                        let v145: Rc<UH0> = v1.borrow().l0.clone();
                        let v146: i32 = 0i32;
                        let v147: i32 = method16(v145, v146);
                        let v148: bool = v147 == 0i32;
                        let v156: i32 = if v148 {
                            0i32
                        } else {
                            let v149: Rc<UH0> = v1.borrow().l0.clone();
                            let v150: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                            let v151: Rc<UH0> = method18(v149, v150);
                            let v152: i32 = v147.wrapping_add(1i32);
                            let v153: i32 = v152.wrapping_div(2i32);
                            let v154: i32 = v153.wrapping_sub(1i32);
                            nth_20(v154, v151)
                        };
                        let v157: Rc<UH0> = v1.borrow().l0.clone();
                        let v158: i32 = 0i32;
                        let v159: i32 = method25(v157, v158);
                        let v160: Rc<str> = format_real_14(v141);
                        let v162: Rc<str> = string_concat(&["taken: count ", &*v160, " mean "]);
                        let v163: bool = v141 > 0i32;
                        let v167: f64 = if v163 {
                            let v164: f64 = (v144 as f64);
                            let v165: f64 = (v141 as f64);
                            let v166: f64 = v164 / v165;
                            v166
                        } else {
                            0.0f64
                        };
                        let v168: usize = ((2i32) as usize);
                        let v169: Rc<str> = Rc::<str>::from(format!("{:.*}", v168, v167).as_str());
                        let v172: Rc<str> = format_real_14(v156);
                        let v175: Rc<str> = format_real_14(v159);
                        let v178: Rc<str> = format_real_14(v144);
                        let v180: Rc<str> = string_concat(&["[tibia-gauge] ", &*v162, &*v169, " median ", &*v172, " max ", &*v175, " total ", &*v178]);
                        write_log_line_7(v180);
                        let v181: Rc<UH0> = v1.borrow().l0.clone();
                        let v182: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                        let v183: Rc<UH0> = method21(v181, v182);
                        let v184: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                        let v185: Rc<UH0> = method22(v183, v184);
                        let v186: Rc<UH1> = { thread_local!{ static CASE: Rc<UH1> = Rc::new(UH1::UH1_Nil); } CASE.with(|case| case.clone()) };
                        let v187: Rc<UH1> = method23(v185, v186);
                        let v188: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
                        let v189: i32 = 0i32;
                        let v190: i32 = method24(v188.clone(), v187, v189);
                        let v191: Rc<Vec<Rc<str>>> = Rc::new(v188.borrow().clone());
                        let v192: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((v191).as_ref().clone());
                        let v193: Rc<str> = Rc::<str>::from((*v192.borrow()).join(&*v135));
                        let v195: Rc<str> = string_concat(&["[tibia-gauge] taken ", &*v193]);
                        write_log_line_7(v195)
                    };
                    let v196: Rc<dyn Fn() -> ()> = closure8(v0.clone(), v1.clone(), v2.clone(), v3.clone(), v4.clone(), v5.clone(), v6.clone(), v7.clone(), v8.clone(), v9.clone(), v10);
                    scheduleEvent(v196, 500i32);
                    let v200: Rc<str> = string_concat(&["[tibia-gauge] server text [", &*v13, "]: ", &*v14]);
                    write_log_line_7(v200)
                } else {
                    let v201: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("You lose"); } LIT.with(|lit| lit.clone()) };
                    let v202: bool = v14.contains(&*v201);
                    let v203: bool = v202 == false;
                    if v203 {
                        let v207: Rc<str> = string_concat(&["[tibia-gauge] server text [", &*v13, "]: ", &*v14]);
                        write_log_line_7(v207)
                    }
                }
            }
            US2::US2_Took(v38) => {
                let v38: i32 = v38;
                let v39: Rc<UH0> = v1.borrow().l0.clone();
                let v40: Rc<UH0> = Rc::new(UH0::UH0_Cons(v38, v39));
                v1.borrow_mut().l0 = v40;
                ()
            }
        }
    })
}
fn typed_c5(mut v0: Rc<RefCell<Mut0>>, mut v1: Rc<RefCell<Mut0>>, mut v2: Rc<RefCell<Mut1>>, mut v3: Rc<RefCell<Mut1>>, mut v4: Rc<RefCell<Mut1>>, mut v5: Rc<RefCell<Mut1>>, mut v6: Rc<RefCell<Mut2>>, mut v7: Rc<RefCell<Mut1>>, mut v8: Rc<RefCell<Mut1>>, mut v9: Rc<RefCell<Mut1>>, mut v10: i32) -> Rc<dyn Fn(any) -> Rc<dyn Fn(any) -> ()>> {
    Rc::new(move |mut v11: any| -> Rc<dyn Fn(any) -> ()> {
        closure6(v0.clone(), v1.clone(), v2.clone(), v3.clone(), v4.clone(), v5.clone(), v6.clone(), v7.clone(), v8.clone(), v9.clone(), v10, v11)
    })
}
fn chasing_26(mut v0: bool) -> () {
    let mut wanted: i32 = if v0 {
        let mut v1: i32 = ChaseOpponent;
        v1
    } else {
        let mut v2: i32 = DontChase;
        v2
    };
    let mut v4: i32 = g_game.getChaseMode();
    let mut v5: bool = v4 != wanted;
    if v5 {
        g_game.setChaseMode(wanted);
        ()
    }
}
fn live_monster_29(mut v0: any) -> bool {
    let mut v1: bool = (v0.clone()):isMonster();
    let mut v4: bool = if v1 {
        let mut v2: bool = (v0.clone()):isDead();
        let mut v3: bool = v2 == false;
        v3
    } else {
        false
    };
    if v4 {
        let mut v5: bool = (v0):getPosition() ~= nil;
        v5
    } else {
        false
    }
}
fn scan_28(mut v0: i32, mut v1: i32, mut v2: i32, mut v3: any, mut v4: i32, mut v5: i32, mut v6: US3) -> US3 {
    loop {
        let mut v7: bool = v5 > v4;
        if v7 {
            return v6;
        } else {
            let mut index: i32 = v5.wrapping_add(1i32);
            let mut c: any = (v3)[v5];
            let v10: bool = live_monster_29(c.clone());
            let mut best: US3 = if v10 {
                let v11: any = (c):getPosition();
                let mut v12: i32 = v11.x;
                let v13: i32 = v11.y;
                let v14: i32 = v11.z;
                let v15: bool = v12 > v0;
                let mut dx: i32 = if v15 {
                    let v16: i32 = v12.wrapping_sub(v0);
                    v16
                } else {
                    let v17: i32 = v0.wrapping_sub(v12);
                    v17
                };
                let v19: bool = v13 > v1;
                let mut dy: i32 = if v19 {
                    let v20: i32 = v13.wrapping_sub(v1);
                    v20
                } else {
                    let v21: i32 = v1.wrapping_sub(v13);
                    v21
                };
                let v23: bool = dx > dy;
                let v24: i32 = if v23 {
                    dx
                } else {
                    dy
                };
                let v30: bool = match &v6 {
                    US3::US3_None => {
                        let v28: bool = v24 < 999i32;
                        v28
                    }
                    US3::US3_Some(_, b_v26) => {
                        let b_v26: i32 = *b_v26;
                        let v27: bool = v24 < b_v26;
                        v27
                    }
                };
                if v30 {
                    US3::US3_Some(v5, v24)
                } else {
                    v6
                }
            } else {
                v6
            };
            (v5, v6) = (index, best);
            continue;
        }
    }
}
fn closure11(mut v0: Rc<RefCell<Mut0>>, mut v1: Rc<RefCell<Mut0>>, mut v2: Rc<RefCell<Mut1>>, mut v3: Rc<RefCell<Mut1>>, mut v4: Rc<RefCell<Mut1>>, mut v5: Rc<RefCell<Mut1>>, mut v6: Rc<RefCell<Mut2>>, mut v7: Rc<RefCell<Mut1>>, mut v8: Rc<RefCell<Mut1>>, mut v9: Rc<RefCell<Mut1>>, mut v10: i32, mut v11: i32, mut v12: i32) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        ticked_27(v0.clone(), v1.clone(), v2.clone(), v3.clone(), v4.clone(), v5.clone(), v6.clone(), v7.clone(), v8.clone(), v9.clone(), v10, v11, v12)
    })
}
fn ticked_27(mut v0: Rc<RefCell<Mut0>>, mut v1: Rc<RefCell<Mut0>>, mut v2: Rc<RefCell<Mut1>>, mut v3: Rc<RefCell<Mut1>>, mut v4: Rc<RefCell<Mut1>>, mut v5: Rc<RefCell<Mut1>>, mut v6: Rc<RefCell<Mut2>>, mut v7: Rc<RefCell<Mut1>>, mut v8: Rc<RefCell<Mut1>>, mut v9: Rc<RefCell<Mut1>>, mut v10: i32, mut v11: i32, mut v12: i32) -> () {
    let v13: bool = player_present_13();
    let v14: bool = v13 == false;
    if v14 {
        let v15: i32 = v9.borrow().l0;
        let v16: bool = v15 == 0i32;
        if v16 {
            v9.borrow_mut().l0 = 1i32;
            let line_v17: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: offline"); } LIT.with(|lit| lit.clone()) };
            write_log_line_7(line_v17);
            let v18: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
            let v19: bool = g_game[v18]();
            if v19 {
                let v20: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("safeLogout"); } LIT.with(|lit| lit.clone()) };
                g_game[v20]();
                ()
            };
            let v21: Rc<dyn Fn() -> ()> = closure4();
            scheduleEvent(v21, 2000i32);
            ()
        }
    } else {
        let mut now: i32 = g_clock.millis();
        let v23: US1 = v6.borrow().l0.clone();
        let v26: bool = match v23 {
            US1::US1_None => {
                false
            }
            US1::US1_Some(_) => {
                true
            }
        };
        let v33: bool = if v26 {
            let v27: US1 = v6.borrow().l0.clone();
            let v31: any = match v27 {
                US1::US1_None => {
                    let v29: any = nil;
                    v29
                }
                US1::US1_Some(c_v28) => {
                    let c_v28: any = c_v28;
                    c_v28
                }
            };
            let v32: bool = (v31):isDead();
            v32
        } else {
            false
        };
        if v33 {
            let v34: i32 = v3.borrow().l0;
            let v35: i32 = v34.wrapping_add(1i32);
            v3.borrow_mut().l0 = v35;
            let x_v36: i32 = v3.borrow().l0;
            let v37: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getExperience"); } LIT.with(|lit| lit.clone()) };
            let v38: i32 = (function(p) return p[v37](p) end)(g_game.getLocalPlayer());
            let v39: i32 = v7.borrow().l0;
            let x_v40: i32 = v38.wrapping_sub(v39);
            let b_v41: Rc<str> = format_real_14(x_v36);
            let b_v44: Rc<str> = format_real_14(x_v40);
            let line_v46: Rc<str> = string_concat(&["[tibia-gauge] kill ", &*b_v41, " confirmed dead, experience +", &*b_v44]);
            write_log_line_7(line_v46);
            let v47: US1 = US1::US1_None;
            v6.borrow_mut().l0 = v47;
            ()
        };
        let v48: US1 = v6.borrow().l0.clone();
        let v51: bool = match v48 {
            US1::US1_None => {
                false
            }
            US1::US1_Some(_) => {
                true
            }
        };
        let v52: bool = v51 == false;
        let mut swing_at: i32 = if v52 {
            let v53: any = g_game.getLocalPlayer():getPosition();
            let here_v54: i32 = v53.x;
            let here_v55: i32 = v53.y;
            let here_v56: i32 = v53.z;
            let mut people: any = g_map.getSpectators({ x = here_v54, y = here_v55, z = here_v56 }, false);
            let v58: i32 = #(people.clone());
            let index_v59: i32 = 1i32;
            let mut best: US3 = US3::US3_None;
            let v61: US3 = scan_28(here_v54, here_v55, here_v56, people.clone(), v58, index_v59, best);
            let v69: US3 = match &v61 {
                US3::US3_None => {
                    US3::US3_None
                }
                US3::US3_Some(_, n_v63) => {
                    let n_v63: i32 = *n_v63;
                    let v64: bool = n_v63 <= 1i32;
                    if v64 {
                        v61
                    } else {
                        US3::US3_None
                    }
                }
            };
            match v69 {
                US3::US3_None => {
                    v11
                }
                US3::US3_Some(n_v70, _) => {
                    let n_v70: i32 = n_v70;
                    let v72: any = (people)[n_v70];
                    let v73: US1 = US1::US1_Some(v72.clone());
                    v6.borrow_mut().l0 = v73;
                    g_game.attack(v72);
                    v5.borrow_mut().l0 = 0i32;
                    now
                }
            }
        } else {
            let v76: i32 = now.wrapping_sub(v11);
            let v77: bool = v76 >= 2000i32;
            if v77 {
                let v78: US1 = v6.borrow().l0.clone();
                let v82: any = match v78 {
                    US1::US1_None => {
                        let v80: any = nil;
                        v80
                    }
                    US1::US1_Some(c_v79) => {
                        let c_v79: any = c_v79;
                        c_v79
                    }
                };
                let v83: bool = (v82.clone()):getPosition() ~= nil;
                let v103: bool = if v83 {
                    let v84: any = (v82):getPosition();
                    let v85: i32 = v84.x;
                    let v86: i32 = v84.y;
                    let v87: i32 = v84.z;
                    let v88: any = g_game.getLocalPlayer():getPosition();
                    let v89: i32 = v88.x;
                    let v90: i32 = v88.y;
                    let v91: i32 = v88.z;
                    let v92: bool = v85 > v89;
                    let mut dx: i32 = if v92 {
                        let v93: i32 = v85.wrapping_sub(v89);
                        v93
                    } else {
                        let v94: i32 = v89.wrapping_sub(v85);
                        v94
                    };
                    let v96: bool = v86 > v90;
                    let mut dy: i32 = if v96 {
                        let v97: i32 = v86.wrapping_sub(v90);
                        v97
                    } else {
                        let v98: i32 = v90.wrapping_sub(v86);
                        v98
                    };
                    let v100: bool = dx > dy;
                    let v101: i32 = if v100 {
                        dx
                    } else {
                        dy
                    };
                    let v102: bool = v101 <= 1i32;
                    v102
                } else {
                    false
                };
                let v110: bool = if v103 {
                    let v104: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getHealth"); } LIT.with(|lit| lit.clone()) };
                    let v105: i32 = (function(p) return p[v104](p) end)(g_game.getLocalPlayer());
                    let v106: bool = v105 > 0i32;
                    if v106 {
                        let v107: i32 = v5.borrow().l0;
                        let v108: bool = v107 == 0i32;
                        v108
                    } else {
                        false
                    }
                } else {
                    false
                };
                if v110 {
                    let v111: i32 = v2.borrow().l0;
                    let v112: i32 = v111.wrapping_add(1i32);
                    v2.borrow_mut().l0 = v112;
                    ()
                };
                v5.borrow_mut().l0 = 0i32;
                now
            } else {
                v11
            }
        };
        let v115: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getHealth"); } LIT.with(|lit| lit.clone()) };
        let v116: i32 = (function(p) return p[v115.clone()](p) end)(g_game.getLocalPlayer());
        let v117: bool = v116 < v10;
        let v120: bool = if v117 {
            let v118: i32 = now.wrapping_sub(v12);
            let v119: bool = v118 >= 1000i32;
            v119
        } else {
            false
        };
        let mut potion_at: i32 = if v120 {
            let v121: bool = g_game.useInventoryItemWith(266i32, g_game.getLocalPlayer()) ~= false;
            let v122: i32 = v4.borrow().l0;
            let v123: i32 = v122.wrapping_add(1i32);
            v4.borrow_mut().l0 = v123;
            now
        } else {
            v12
        };
        let v125: i32 = v8.borrow().l0;
        let v126: i32 = now.wrapping_sub(v125);
        let v127: bool = v126 > 200000i32;
        let v281: US4 = if v127 {
            let x_v128: i32 = v4.borrow().l0;
            let b_v129: Rc<str> = format_real_14(x_v128);
            let line_v131: Rc<str> = string_concat(&["[tibia-gauge] potions ", &*b_v129]);
            write_log_line_7(line_v131);
            let v132: Rc<UH0> = v0.borrow().l0.clone();
            let s_v133: i32 = 0i32;
            let x_v134: i32 = method16(v132, s_v133);
            let v135: Rc<UH0> = v0.borrow().l0.clone();
            let s_v136: i32 = 0i32;
            let x_v137: i32 = method17(v135, s_v136);
            let v138: Rc<UH0> = v0.borrow().l0.clone();
            let s_v139: i32 = 0i32;
            let n_v140: i32 = method16(v138, s_v139);
            let v141: bool = n_v140 == 0i32;
            let x_v149: i32 = if v141 {
                0i32
            } else {
                let v142: Rc<UH0> = v0.borrow().l0.clone();
                let s_v143: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                let xs_v144: Rc<UH0> = method18(v142, s_v143);
                let v145: i32 = n_v140.wrapping_add(1i32);
                let v146: i32 = v145.wrapping_div(2i32);
                let index_v147: i32 = v146.wrapping_sub(1i32);
                nth_20(index_v147, xs_v144)
            };
            let v150: i32 = v2.borrow().l0;
            let x_v151: i32 = v3.borrow().l0;
            let v152: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getExperience"); } LIT.with(|lit| lit.clone()) };
            let v153: i32 = (function(p) return p[v152](p) end)(g_game.getLocalPlayer());
            let v154: i32 = v7.borrow().l0;
            let x_v155: i32 = v153.wrapping_sub(v154);
            let x_v156: i32 = (function(p) return p[v115](p) end)(g_game.getLocalPlayer());
            let mut swings: i32 = x_v134.wrapping_add(v150);
            let b_v158: Rc<str> = format_real_14(swings);
            let b_v161: Rc<str> = format_real_14(x_v134);
            let a_v163: Rc<str> = string_concat(&["end: swings ", &*b_v158, " landed ", &*b_v161, " ("]);
            let v164: bool = swings > 0i32;
            let backend_v169: f64 = if v164 {
                let v165: f64 = (x_v134 as f64);
                let v166: f64 = v165 * 100.0f64;
                let v167: f64 = (swings as f64);
                let v168: f64 = v166 / v167;
                v168
            } else {
                0.0f64
            };
            let x_v170: usize = ((1i32) as usize);
            let b_v171: Rc<str> = Rc::<str>::from(format!("{:.*}", x_v170, backend_v169).as_str());
            let a_v173: Rc<str> = string_concat(&[&*a_v163, &*b_v171, "%)"]);
            let v174: bool = x_v134 > 0i32;
            let backend_v178: f64 = if v174 {
                let v175: f64 = (x_v137 as f64);
                let v176: f64 = (x_v134 as f64);
                let v177: f64 = v175 / v176;
                v177
            } else {
                0.0f64
            };
            let x_v179: usize = ((2i32) as usize);
            let b_v180: Rc<str> = Rc::<str>::from(format!("{:.*}", x_v179, backend_v178).as_str());
            let b_v183: Rc<str> = format_real_14(x_v149);
            let b_v186: Rc<str> = format_real_14(x_v137);
            let b_v189: Rc<str> = format_real_14(x_v151);
            let b_v192: Rc<str> = format_real_14(x_v155);
            let b_v195: Rc<str> = format_real_14(x_v156);
            let line_v198: Rc<str> = string_concat(&["[tibia-gauge] ", &*a_v173, " mean landed ", &*b_v180, " median ", &*b_v183, " total ", &*b_v186, " kills ", &*b_v189, " experience +", &*b_v192, " health ", &*b_v195]);
            write_log_line_7(line_v198);
            let v199: Rc<UH0> = v0.borrow().l0.clone();
            let s_v200: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
            let v201: Rc<UH0> = method21(v199, s_v200);
            let s_v202: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
            let v203: Rc<UH0> = method22(v201, s_v202);
            let s_v204: Rc<UH1> = { thread_local!{ static CASE: Rc<UH1> = Rc::new(UH1::UH1_Nil); } CASE.with(|case| case.clone()) };
            let backend_v205: Rc<UH1> = method23(v203, s_v204);
            let acc_v206: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
            let s_v207: i32 = 0i32;
            let v208: i32 = method24(acc_v206.clone(), backend_v205, s_v207);
            let backend_v209: Rc<Vec<Rc<str>>> = Rc::new(acc_v206.borrow().clone());
            let items_v210: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend_v209).as_ref().clone());
            let v211: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(","); } LIT.with(|lit| lit.clone()) };
            let b_v212: Rc<str> = Rc::<str>::from((*items_v210.borrow()).join(&*v211));
            let line_v214: Rc<str> = string_concat(&["[tibia-gauge] hits ", &*b_v212]);
            write_log_line_7(line_v214);
            let v215: Rc<UH0> = v1.borrow().l0.clone();
            let s_v216: i32 = 0i32;
            let x_v217: i32 = method16(v215, s_v216);
            let v218: Rc<UH0> = v1.borrow().l0.clone();
            let s_v219: i32 = 0i32;
            let x_v220: i32 = method17(v218, s_v219);
            let v221: Rc<UH0> = v1.borrow().l0.clone();
            let s_v222: i32 = 0i32;
            let n_v223: i32 = method16(v221, s_v222);
            let v224: bool = n_v223 == 0i32;
            let x_v232: i32 = if v224 {
                0i32
            } else {
                let v225: Rc<UH0> = v1.borrow().l0.clone();
                let s_v226: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                let xs_v227: Rc<UH0> = method18(v225, s_v226);
                let v228: i32 = n_v223.wrapping_add(1i32);
                let v229: i32 = v228.wrapping_div(2i32);
                let index_v230: i32 = v229.wrapping_sub(1i32);
                nth_20(index_v230, xs_v227)
            };
            let v233: Rc<UH0> = v1.borrow().l0.clone();
            let s_v234: i32 = 0i32;
            let x_v235: i32 = method25(v233, s_v234);
            let b_v236: Rc<str> = format_real_14(x_v217);
            let a_v238: Rc<str> = string_concat(&["taken: count ", &*b_v236, " mean "]);
            let v239: bool = x_v217 > 0i32;
            let backend_v243: f64 = if v239 {
                let v240: f64 = (x_v220 as f64);
                let v241: f64 = (x_v217 as f64);
                let v242: f64 = v240 / v241;
                v242
            } else {
                0.0f64
            };
            let x_v244: usize = ((2i32) as usize);
            let b_v245: Rc<str> = Rc::<str>::from(format!("{:.*}", x_v244, backend_v243).as_str());
            let b_v248: Rc<str> = format_real_14(x_v232);
            let b_v251: Rc<str> = format_real_14(x_v235);
            let b_v254: Rc<str> = format_real_14(x_v220);
            let line_v256: Rc<str> = string_concat(&["[tibia-gauge] ", &*a_v238, &*b_v245, " median ", &*b_v248, " max ", &*b_v251, " total ", &*b_v254]);
            write_log_line_7(line_v256);
            let v257: Rc<UH0> = v1.borrow().l0.clone();
            let s_v258: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
            let v259: Rc<UH0> = method21(v257, s_v258);
            let s_v260: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
            let v261: Rc<UH0> = method22(v259, s_v260);
            let s_v262: Rc<UH1> = { thread_local!{ static CASE: Rc<UH1> = Rc::new(UH1::UH1_Nil); } CASE.with(|case| case.clone()) };
            let backend_v263: Rc<UH1> = method23(v261, s_v262);
            let acc_v264: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
            let s_v265: i32 = 0i32;
            let v266: i32 = method24(acc_v264.clone(), backend_v263, s_v265);
            let backend_v267: Rc<Vec<Rc<str>>> = Rc::new(acc_v264.borrow().clone());
            let items_v268: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend_v267).as_ref().clone());
            let b_v269: Rc<str> = Rc::<str>::from((*items_v268.borrow()).join(&*v211));
            let line_v271: Rc<str> = string_concat(&["[tibia-gauge] taken ", &*b_v269]);
            write_log_line_7(line_v271);
            let v272: i32 = v9.borrow().l0;
            let v273: bool = v272 == 0i32;
            if v273 {
                v9.borrow_mut().l0 = 1i32;
                let line_v274: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: measure complete"); } LIT.with(|lit| lit.clone()) };
                write_log_line_7(line_v274);
                let v275: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
                let v276: bool = g_game[v275]();
                if v276 {
                    let v277: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("safeLogout"); } LIT.with(|lit| lit.clone()) };
                    g_game[v277]();
                    ()
                };
                let v278: Rc<dyn Fn() -> ()> = closure4();
                scheduleEvent(v278, 2000i32);
                ()
            };
            US4::US4_None
        } else {
            US4::US4_Some(swing_at, potion_at)
        };
        match v281 {
            US4::US4_None => {
                ()
            }
            US4::US4_Some(next_v282, next_v283) => {
                let next_v282: i32 = next_v282;
                let next_v283: i32 = next_v283;
                let v284: Rc<dyn Fn() -> ()> = closure11(v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, next_v282, next_v283);
                scheduleEvent(v284, 100i32);
                ()
            }
        }
    }
}
fn closure10(mut v0: Rc<RefCell<Mut0>>, mut v1: Rc<RefCell<Mut0>>, mut v2: Rc<RefCell<Mut1>>, mut v3: Rc<RefCell<Mut1>>, mut v4: Rc<RefCell<Mut1>>, mut v5: Rc<RefCell<Mut1>>, mut v6: Rc<RefCell<Mut2>>, mut v7: Rc<RefCell<Mut1>>, mut v8: Rc<RefCell<Mut1>>, mut v9: Rc<RefCell<Mut1>>, mut v10: i32) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        let v11: bool = false;
        chasing_26(v11);
        g_game.setFightMode(FightBalanced);
        let mut v12: any = g_game.getFightMode();
        let v13: Rc<str> = tostring(v12);
        let v14: any = g_game.getLocalPlayer():getPosition();
        let v15: i32 = v14.x;
        let v16: i32 = v14.y;
        let v17: i32 = v14.z;
        let v18: Rc<str> = format_real_14(v15);
        let v21: Rc<str> = format_real_14(v16);
        let v24: Rc<str> = format_real_14(v17);
        let v29: Rc<str> = string_concat(&["[tibia-gauge] fight mode ", &*v13, " at ", &*v18, ",", &*v21, ",", &*v24]);
        write_log_line_7(v29);
        let v30: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getExperience"); } LIT.with(|lit| lit.clone()) };
        let v31: i32 = (function(p) return p[v30](p) end)(g_game.getLocalPlayer());
        v7.borrow_mut().l0 = v31;
        let v32: i32 = g_clock.millis();
        v8.borrow_mut().l0 = v32;
        let v33: i32 = v8.borrow().l0;
        let v34: i32 = 0i32;
        ticked_27(v0.clone(), v1.clone(), v2.clone(), v3.clone(), v4.clone(), v5.clone(), v6.clone(), v7.clone(), v8.clone(), v9.clone(), v10, v33, v34)
    })
}
fn closure9(mut v0: Rc<RefCell<Mut0>>, mut v1: Rc<RefCell<Mut0>>, mut v2: Rc<RefCell<Mut1>>, mut v3: Rc<RefCell<Mut1>>, mut v4: Rc<RefCell<Mut1>>, mut v5: Rc<RefCell<Mut1>>, mut v6: Rc<RefCell<Mut2>>, mut v7: Rc<RefCell<Mut1>>, mut v8: Rc<RefCell<Mut1>>, mut v9: Rc<RefCell<Mut1>>, mut v10: i32) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        let v11: Rc<str> = g_game.getLocalPlayer():getName();
        let mut v12: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getHealth"); } LIT.with(|lit| lit.clone()) };
        let v13: i32 = (function(p) return p[v12](p) end)(g_game.getLocalPlayer());
        let v16: Rc<str> = format_real_14(v13);
        let v18: Rc<str> = string_concat(&["[tibia-gauge] in game as ", &*v11, " health ", &*v16]);
        write_log_line_7(v18);
        let v19: Rc<dyn Fn() -> ()> = closure10(v0.clone(), v1.clone(), v2.clone(), v3.clone(), v4.clone(), v5.clone(), v6.clone(), v7.clone(), v8.clone(), v9.clone(), v10);
        scheduleEvent(v19, 1000i32);
        ()
    })
}
fn closure12(mut v0: Rc<str>, mut v1: Rc<str>, mut v2: Rc<RefCell<Mut0>>, mut v3: Rc<RefCell<Mut0>>, mut v4: Rc<RefCell<Mut1>>, mut v5: Rc<RefCell<Mut1>>, mut v6: Rc<RefCell<Mut1>>, mut v7: Rc<RefCell<Mut1>>, mut v8: Rc<RefCell<Mut2>>, mut v9: Rc<RefCell<Mut1>>, mut v10: Rc<RefCell<Mut1>>, mut v11: Rc<RefCell<Mut1>>, mut v12: i32, mut v13: Rc<RefCell<Mut0>>, mut v14: Rc<RefCell<Mut0>>, mut v15: Rc<RefCell<Mut1>>, mut v16: Rc<RefCell<Mut1>>, mut v17: Rc<RefCell<Mut1>>, mut v18: Rc<RefCell<Mut1>>, mut v19: Rc<RefCell<Mut2>>, mut v20: Rc<RefCell<Mut1>>, mut v21: Rc<RefCell<Mut1>>, mut v22: Rc<RefCell<Mut1>>, mut v23: i32) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        poll_5(v0.clone(), v1.clone(), v2.clone(), v3.clone(), v4.clone(), v5.clone(), v6.clone(), v7.clone(), v8.clone(), v9.clone(), v10.clone(), v11.clone(), v12, v13.clone(), v14.clone(), v15.clone(), v16.clone(), v17.clone(), v18.clone(), v19.clone(), v20.clone(), v21.clone(), v22.clone(), v23)
    })
}
fn poll_5(mut path: Rc<str>, mut v1: Rc<str>, mut typed_v2: Rc<RefCell<Mut0>>, mut typed_v3: Rc<RefCell<Mut0>>, mut typed_v4: Rc<RefCell<Mut1>>, mut typed_v5: Rc<RefCell<Mut1>>, mut typed_v6: Rc<RefCell<Mut1>>, mut typed_v7: Rc<RefCell<Mut1>>, mut typed_v8: Rc<RefCell<Mut2>>, mut typed_v9: Rc<RefCell<Mut1>>, mut typed_v10: Rc<RefCell<Mut1>>, mut typed_v11: Rc<RefCell<Mut1>>, mut typed_v12: i32, mut v13: Rc<RefCell<Mut0>>, mut v14: Rc<RefCell<Mut0>>, mut v15: Rc<RefCell<Mut1>>, mut v16: Rc<RefCell<Mut1>>, mut v17: Rc<RefCell<Mut1>>, mut v18: Rc<RefCell<Mut1>>, mut v19: Rc<RefCell<Mut2>>, mut v20: Rc<RefCell<Mut1>>, mut v21: Rc<RefCell<Mut1>>, mut v22: Rc<RefCell<Mut1>>, mut v23: i32) -> () {
    let v24: bool = &*path == "";
    let v26: bool = if v24 {
        true
    } else {
        file_exists_6(path.clone())
    };
    if v26 {
        g_game.setClientVersion(1511);
        g_game.setProtocolVersion(g_game.getClientProtocolVersion(1511));
        g_game.chooseRsa("127.0.0.1");
        let v27: Rc<dyn Fn(any) -> ()> = typed_c3();
        let v28: any = function(message) (v27)(message) end;
        let v29: Rc<dyn Fn(any) -> Rc<dyn Fn(any) -> ()>> = typed_c5(typed_v2, typed_v3, typed_v4, typed_v5, typed_v6, typed_v7, typed_v8, typed_v9, typed_v10, typed_v11, typed_v12);
        let v30: any = function(mode, text) (v29)(mode)(text) end;
        let v31: Rc<dyn Fn() -> ()> = closure9(v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23);
        connect(g_game, { onGameStart = v31, onLoginError = v28, onTextMessage = v30 });
        let v32: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("@god"); } LIT.with(|lit| lit.clone()) };
        let v33: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("@god\ngod"); } LIT.with(|lit| lit.clone()) };
        g_game.loginWorld(v32, "god", "OTServBR-Global", "127.0.0.1", 7172, v1, "", v33);
        ()
    } else {
        let v34: Rc<dyn Fn() -> ()> = closure12(path, v1, typed_v2, typed_v3, typed_v4, typed_v5, typed_v6, typed_v7, typed_v8, typed_v9, typed_v10, typed_v11, typed_v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23);
        scheduleEvent(v34, 50i32);
        ()
    }
}
fn closure2(mut v0: Rc<str>, mut v1: Rc<RefCell<Mut0>>, mut v2: Rc<RefCell<Mut0>>, mut v3: Rc<RefCell<Mut1>>, mut v4: Rc<RefCell<Mut1>>, mut v5: Rc<RefCell<Mut1>>, mut v6: Rc<RefCell<Mut1>>, mut v7: Rc<RefCell<Mut2>>, mut v8: Rc<RefCell<Mut1>>, mut v9: Rc<RefCell<Mut1>>, mut v10: Rc<RefCell<Mut1>>, mut v11: i32, mut v12: Rc<RefCell<Mut0>>, mut v13: Rc<RefCell<Mut0>>, mut v14: Rc<RefCell<Mut1>>, mut v15: Rc<RefCell<Mut1>>, mut v16: Rc<RefCell<Mut1>>, mut v17: Rc<RefCell<Mut1>>, mut v18: Rc<RefCell<Mut2>>, mut v19: Rc<RefCell<Mut1>>, mut v20: Rc<RefCell<Mut1>>, mut v21: Rc<RefCell<Mut1>>, mut v22: i32) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        let v23: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_LOGIN_WAIT"); } LIT.with(|lit| lit.clone()) };
        let v24: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
        let v25: Rc<str> = env_text_3(v23, v24);
        poll_5(v25, v0.clone(), v1.clone(), v2.clone(), v3.clone(), v4.clone(), v5.clone(), v6.clone(), v7.clone(), v8.clone(), v9.clone(), v10.clone(), v11, v12.clone(), v13.clone(), v14.clone(), v15.clone(), v16.clone(), v17.clone(), v18.clone(), v19.clone(), v20.clone(), v21.clone(), v22)
    })
}
fn on_timeout_c13(mut v0: Rc<RefCell<Mut0>>, mut v1: Rc<RefCell<Mut0>>, mut v2: Rc<RefCell<Mut1>>, mut v3: Rc<RefCell<Mut1>>, mut v4: Rc<RefCell<Mut1>>, mut v5: Rc<RefCell<Mut1>>, mut v6: Rc<RefCell<Mut2>>, mut v7: Rc<RefCell<Mut1>>, mut v8: Rc<RefCell<Mut1>>, mut v9: Rc<RefCell<Mut1>>, mut v10: i32) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        let v11: i32 = v9.borrow().l0;
        let mut v12: bool = v11 == 0i32;
        if v12 {
            v9.borrow_mut().l0 = 1i32;
            let v13: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: timeout"); } LIT.with(|lit| lit.clone()) };
            write_log_line_7(v13);
            let v14: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
            let v15: bool = g_game[v14]();
            if v15 {
                let v16: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("safeLogout"); } LIT.with(|lit| lit.clone()) };
                g_game[v16]();
                ()
            };
            let v17: Rc<dyn Fn() -> ()> = closure4();
            scheduleEvent(v17, 2000i32);
            ()
        }
    })
}
fn spiral_main() -> i32 {
    let name_v0: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_MEASURE_POTION_BELOW"); } LIT.with(|lit| lit.clone()) };
    let fallback_v1: i32 = 90i32;
    let b_v2: i32 = env_i32_0(name_v0, fallback_v1);
    let mut v3: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let b_v4: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: v3 }));
    let mut v5: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let b_v6: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: v5 }));
    let b_v7: Rc<RefCell<Mut1>> = Rc::new(RefCell::new(Mut1 { l0: 0i32 }));
    let b_v8: Rc<RefCell<Mut1>> = Rc::new(RefCell::new(Mut1 { l0: 0i32 }));
    let b_v9: Rc<RefCell<Mut1>> = Rc::new(RefCell::new(Mut1 { l0: 0i32 }));
    let b_v10: Rc<RefCell<Mut1>> = Rc::new(RefCell::new(Mut1 { l0: 0i32 }));
    let v11: US1 = US1::US1_None;
    let b_v12: Rc<RefCell<Mut2>> = Rc::new(RefCell::new(Mut2 { l0: v11 }));
    let b_v13: Rc<RefCell<Mut1>> = Rc::new(RefCell::new(Mut1 { l0: 0i32 }));
    let b_v14: Rc<RefCell<Mut1>> = Rc::new(RefCell::new(Mut1 { l0: 0i32 }));
    let b_v15: Rc<RefCell<Mut1>> = Rc::new(RefCell::new(Mut1 { l0: 0i32 }));
    let name_v16: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_ARENA_CHARACTER"); } LIT.with(|lit| lit.clone()) };
    let fallback_v17: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Knight Sample"); } LIT.with(|lit| lit.clone()) };
    let v18: Rc<str> = env_text_3(name_v16, fallback_v17);
    let mut var: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_GAUGE_HIDDEN"); } LIT.with(|lit| lit.clone()) };
    let v20: Rc<str> = get_environment_variable_1(var);
    let v21: bool = &*v20 == "1";
    if v21 {
        g_window.move({ x = -32000, y = -32000 });
        g_window.hide();
        ()
    };
    mute_4();
    let v22: Rc<dyn Fn() -> ()> = closure1();
    scheduleEvent(v22.clone(), 200i32);
    scheduleEvent(v22, 1000i32);
    let v23: Rc<dyn Fn() -> ()> = closure2(v18, b_v4.clone(), b_v6.clone(), b_v7.clone(), b_v8.clone(), b_v9.clone(), b_v10.clone(), b_v12.clone(), b_v13.clone(), b_v14.clone(), b_v15.clone(), b_v2, b_v4.clone(), b_v6.clone(), b_v7.clone(), b_v8.clone(), b_v9.clone(), b_v10.clone(), b_v12.clone(), b_v13.clone(), b_v14.clone(), b_v15.clone(), b_v2);
    scheduleEvent(v23, 3000i32);
    let v24: Rc<dyn Fn() -> ()> = on_timeout_c13(b_v4, b_v6, b_v7, b_v8, b_v9, b_v10, b_v12, b_v13, b_v14, b_v15, b_v2);
    scheduleEvent(v24, 260000i32);
    0i32
}
fn main() { #[cfg(target_arch = "wasm32")] { spiral_main(); return; }
    let main = std::thread::Builder::new().stack_size(1 << 30).spawn(spiral_main).unwrap();
    std::process::exit(match main.join() { Ok(code) => code, Err(_) => 1 });
}
