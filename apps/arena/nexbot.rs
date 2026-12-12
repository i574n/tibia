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
    UH0_Cons(Rc<str>, Rc<RefCell<Mut0>>, Rc<UH0>),
}
struct Mut1 { l0: Rc<str> }
#[derive(Clone)]
enum US0 {
    US0_Some(i32),
    US0_None,
}
#[derive(Clone)]
enum UH1 {
    UH1_Nil,
    UH1_Cons(Rc<str>, Rc<UH1>),
}
fn fresh_counts_1() -> (Rc<RefCell<Mut0>>, Rc<RefCell<Mut0>>, Rc<RefCell<Mut0>>, Rc<UH0>) {
    let other_v0: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    let other_v1: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    let other_v2: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    let other_v3: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    let other_v4: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    let other_v5: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    let other_v6: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    let other_v7: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    let other_v8: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    let other_v9: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    let other_v10: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    let other_v11: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    let other_v12: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    let other_v13: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    let other_v14: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    let v15: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    let v16: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    let v17: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    let v18: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("autoWalk"); } LIT.with(|lit| lit.clone()) };
    let v19: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("cancelFollow"); } LIT.with(|lit| lit.clone()) };
    let v20: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("equipItem"); } LIT.with(|lit| lit.clone()) };
    let v21: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("follow"); } LIT.with(|lit| lit.clone()) };
    let v22: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("forceWalk"); } LIT.with(|lit| lit.clone()) };
    let v23: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("look"); } LIT.with(|lit| lit.clone()) };
    let v24: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("move"); } LIT.with(|lit| lit.clone()) };
    let v25: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("setChaseMode"); } LIT.with(|lit| lit.clone()) };
    let v26: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("setFightMode"); } LIT.with(|lit| lit.clone()) };
    let v27: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("stop"); } LIT.with(|lit| lit.clone()) };
    let v28: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("talk"); } LIT.with(|lit| lit.clone()) };
    let v29: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("turn"); } LIT.with(|lit| lit.clone()) };
    let v30: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("useInventoryItemWith"); } LIT.with(|lit| lit.clone()) };
    let v31: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("useWith"); } LIT.with(|lit| lit.clone()) };
    let v32: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("walk"); } LIT.with(|lit| lit.clone()) };
    let v33: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v34: Rc<UH0> = Rc::new(UH0::UH0_Cons(v32, other_v0, v33));
    let v35: Rc<UH0> = Rc::new(UH0::UH0_Cons(v31, other_v1, v34));
    let v36: Rc<UH0> = Rc::new(UH0::UH0_Cons(v30, other_v2, v35));
    let v37: Rc<UH0> = Rc::new(UH0::UH0_Cons(v29, other_v3, v36));
    let v38: Rc<UH0> = Rc::new(UH0::UH0_Cons(v28, other_v4, v37));
    let v39: Rc<UH0> = Rc::new(UH0::UH0_Cons(v27, other_v5, v38));
    let v40: Rc<UH0> = Rc::new(UH0::UH0_Cons(v26, other_v6, v39));
    let v41: Rc<UH0> = Rc::new(UH0::UH0_Cons(v25, other_v7, v40));
    let v42: Rc<UH0> = Rc::new(UH0::UH0_Cons(v24, other_v8, v41));
    let v43: Rc<UH0> = Rc::new(UH0::UH0_Cons(v23, other_v9, v42));
    let v44: Rc<UH0> = Rc::new(UH0::UH0_Cons(v22, other_v10, v43));
    let v45: Rc<UH0> = Rc::new(UH0::UH0_Cons(v21, other_v11, v44));
    let v46: Rc<UH0> = Rc::new(UH0::UH0_Cons(v20, other_v12, v45));
    let v47: Rc<UH0> = Rc::new(UH0::UH0_Cons(v19, other_v13, v46));
    let v48: Rc<UH0> = Rc::new(UH0::UH0_Cons(v18, other_v14, v47));
    (v15, v16, v17, v48)
}
fn guarded_pick_4(mut v0: &Rc<RefCell<Mut0>>, mut v1: any) -> any {
    let v2: bool = g_game.getFollowingCreature() ~= nil;
    if v2 {
        v1
    } else {
        let mut v3: any = function() end;
        let mut v4: i32 = v0.borrow().l0;
        let mut v5: i32 = v4.wrapping_add(1i32);
        v0.borrow_mut().l0 = v5;
        v3
    }
}
fn closure0(mut v0: Rc<RefCell<Mut0>>, mut v1: any) -> Rc<dyn Fn() -> any> {
    Rc::new(move || -> any {
        guarded_pick_4(&v0, v1.clone())
    })
}
fn guarding_cancel_follow_3(mut v0: Rc<RefCell<Mut0>>) -> () {
    let v1: any = g_game;
    let v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("cancelFollow"); } LIT.with(|lit| lit.clone()) };
    let mut native: any = (v1)[v2.clone()];
    let mut v4: any = g_game;
    let mut v5: Rc<dyn Fn() -> any> = closure0(v0, native);
    (v4)[v2] = function(...) return (v5)()(...) end;
    ()
}
fn closure1(mut v0: Rc<RefCell<Mut0>>, mut v1: any) -> Rc<dyn Fn() -> any> {
    Rc::new(move || -> any {
        let v2: i32 = v0.borrow().l0;
        let mut v3: i32 = v2.wrapping_add(1i32);
        v0.borrow_mut().l0 = v3;
        v1.clone()
    })
}
fn counting_5(mut v0: Rc<str>, mut v1: Rc<RefCell<Mut0>>) -> () {
    let v2: any = g_game;
    let mut native: any = (v2)[v0.clone()];
    let mut v4: any = g_game;
    let mut v5: Rc<dyn Fn() -> any> = closure1(v1, native);
    (v4)[v0] = function(...) return (v5)()(...) end;
    ()
}
fn counting_if_present_6(mut name: Rc<str>, mut cell: Rc<RefCell<Mut0>>) -> () {
    let v2: any = g_game;
    let mut v3: any = (v2)[name.clone()];
    let mut v4: bool = type(v3) == "function";
    if v4 {
        counting_5(name, cell)
    }
}
fn wrapped_attack_calls_2(mut cell_v0: Rc<RefCell<Mut0>>, mut cell_v1: Rc<RefCell<Mut0>>, mut cell_v2: Rc<RefCell<Mut0>>, mut v3: &Rc<UH0>) -> () {
    let name_v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("attack"); } LIT.with(|lit| lit.clone()) };
    counting_5(name_v4, cell_v0);
    let name_v5: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("cancelAttack"); } LIT.with(|lit| lit.clone()) };
    counting_if_present_6(name_v5, cell_v1.clone());
    let name_v6: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("cancelAttackAndFollow"); } LIT.with(|lit| lit.clone()) };
    counting_if_present_6(name_v6, cell_v1);
    guarding_cancel_follow_3(cell_v2)
}
fn method7(mut v0: Rc<UH0>) -> () {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(name, cell, v3) => {
                let mut name: Rc<str> = name;
                let mut cell: Rc<RefCell<Mut0>> = cell;
                let mut v3: Rc<UH0> = v3;
                counting_if_present_6(name, cell);
                v0 = v3;
                continue;
            }
            UH0::UH0_Nil => {
                return ();
            }
        }
        return ();
    }
}
fn instrument_0() -> (Rc<RefCell<Mut0>>, Rc<RefCell<Mut0>>, Rc<RefCell<Mut0>>, Rc<UH0>) {
    let (mut s_v0, mut s_v1, mut s_v2, mut s_v3): (Rc<RefCell<Mut0>>, Rc<RefCell<Mut0>>, Rc<RefCell<Mut0>>, Rc<UH0>) = fresh_counts_1();
    wrapped_attack_calls_2(s_v0.clone(), s_v1.clone(), s_v2.clone(), &s_v3);
    method7(s_v3.clone());
    (s_v0, s_v1, s_v2, s_v3)
}
fn get_environment_variable_9(mut x: Rc<str>) -> Rc<str> {
    let v1: Rc<str> = Rc::<str>::from(std::env::var(&*x).unwrap_or_default());
    v1
}
fn env_text_8(mut var: Rc<str>, mut v1: Rc<str>) -> Rc<str> {
    let mut value: Rc<str> = get_environment_variable_9(var);
    let mut v3: bool = &*value == "";
    if v3 {
        v1
    } else {
        value
    }
}
fn disable_client_bot_10(mut v0: Rc<str>) -> () {
    let s_v1: any = g_settings.getNode("bot");
    let v2: bool = (s_v1.clone()) ~= nil;
    let s_v4: any = if v2 {
        s_v1
    } else {
        let mut v3: any = {};
        v3
    };
    (s_v4)[v0] = { enabled = false };
    g_settings.setNode("bot", s_v4);
    g_settings.save();
    ()
}
fn mute_11() -> () {
    g_settings.set("enableAudio", false);
    let mut v0: bool = g_sounds ~= nil;
    if v0 {
        g_sounds.setAudioEnabled(false);
        g_sounds.stopAll();
        ()
    }
}
fn closure2() -> Rc<dyn Fn() -> ()> {
    thread_local!{ static CLOSURE: Rc<dyn Fn() -> ()> = Rc::new(move || -> () {
        let mut v0: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_GAUGE_HIDDEN"); } LIT.with(|lit| lit.clone()) };
        let v1: Rc<str> = get_environment_variable_9(v0);
        let v2: bool = &*v1 == "1";
        if v2 {
            g_window.move({ x = -32000, y = -32000 });
            g_window.hide();
            ()
        };
        mute_11()
    }); } CLOSURE.with(|closure| closure.clone())
}
fn file_exists_13(mut backend_v0: Rc<str>) -> bool {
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
fn log_flush_15() -> () {
    let mut a: Rc<str> = table.concat(TibiaGaugeLog, string.char(10));
    let mut joined: Rc<str> = string_concat(&[&*a, "\n"]);
    g_resources.writeFileContents("/tibia-gauge.log", joined);
    ()
}
fn write_log_line_14(mut v0: Rc<str>) -> () {
    let v1: bool = TibiaGaugeLog == nil;
    if v1 {
        TibiaGaugeLog = {};
        ()
    };
    table.insert(TibiaGaugeLog, v0.clone());
    g_logger.info(v0);
    log_flush_15()
}
fn closure5() -> Rc<dyn Fn() -> ()> {
    thread_local!{ static CLOSURE: Rc<dyn Fn() -> ()> = Rc::new(move || -> () {
        g_app.exit();
        ()
    }); } CLOSURE.with(|closure| closure.clone())
}
fn typed_c4() -> Rc<dyn Fn(any) -> ()> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(any) -> ()> = Rc::new(move |mut v0: any| -> () {
        let v1: Rc<str> = tostring(v0);
        let mut v3: Rc<str> = string_concat(&["[tibia-gauge] game login error: ", &*v1]);
        write_log_line_14(v3);
        let mut v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: game login error"); } LIT.with(|lit| lit.clone()) };
        write_log_line_14(v4);
        let mut v5: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
        let mut v6: bool = g_game[v5]();
        if v6 {
            let mut v7: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("safeLogout"); } LIT.with(|lit| lit.clone()) };
            g_game[v7]();
            ()
        };
        let mut v8: Rc<dyn Fn() -> ()> = closure5();
        scheduleEvent(v8, 2000i32);
        ()
    }); } CLOSURE.with(|closure| closure.clone())
}
fn method17(mut v0: &Rc<RefCell<Mut1>>, mut x: Rc<str>) -> () {
    let mut s: Rc<str> = v0.borrow().l0.clone();
    let mut v3: Rc<str> = string_concat(&[&*s, &*x]);
    v0.borrow_mut().l0 = v3;
    ()
}
fn format_real_16(mut x: i32) -> Rc<str> {
    let v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
    let mut result: Rc<RefCell<Mut1>> = Rc::new(RefCell::new(Mut1 { l0: v1 }));
    let s_v3: Rc<str> = Rc::<str>::from(format!("{}", x));
    method17(&result, s_v3);
    let mut v4: Rc<str> = result.borrow().l0.clone();
    v4
}
fn closure7(mut v0: Rc<RefCell<Mut0>>, mut v1: Rc<RefCell<Mut0>>, mut v2: any) -> Rc<dyn Fn(any) -> ()> {
    Rc::new(move |mut v3: any| -> () {
        let mut v4: Rc<str> = tostring(v2.clone());
        let mut v5: Rc<str> = tostring(v3);
        let mut v6: i32 = g_clock.millis();
        let mut v7: i32 = v1.borrow().l0;
        let mut v8: i32 = v6.wrapping_sub(v7);
        let mut v9: i32 = v0.borrow().l0;
        let v10: bool = v9 == 1i32;
        let v13: bool = if v10 {
            let v11: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("health potion"); } LIT.with(|lit| lit.clone()) };
            let v12: bool = v5.contains(&*v11);
            v12
        } else {
            false
        };
        if v13 {
            let v16: Rc<str> = format_real_16(v8);
            let v18: Rc<str> = string_concat(&["[tibia-gauge] server text after finish (potion not counted) [", &*v4, "] @t+", &*v16]);
            write_log_line_14(v18)
        } else {
            let v23: Rc<str> = format_real_16(v8);
            let v25: Rc<str> = string_concat(&["[tibia-gauge] server text [", &*v4, "]: ", &*v5, " @t+", &*v23]);
            write_log_line_14(v25)
        }
    })
}
fn typed_c6(mut v0: Rc<RefCell<Mut0>>, mut v1: Rc<RefCell<Mut0>>) -> Rc<dyn Fn(any) -> Rc<dyn Fn(any) -> ()>> {
    Rc::new(move |mut v2: any| -> Rc<dyn Fn(any) -> ()> {
        closure7(v0.clone(), v1.clone(), v2)
    })
}
fn enable_client_bot_18(mut v0: Rc<str>, mut v1: Rc<str>) -> () {
    let s_v2: any = g_settings.getNode("bot");
    let mut v3: bool = (s_v2.clone()) ~= nil;
    let s_v5: any = if v3 {
        s_v2
    } else {
        let mut v4: any = {};
        v4
    };
    (s_v5)[v0] = { enabled = true, config = v1 };
    g_settings.setNode("bot", s_v5);
    g_settings.save();
    ()
}
fn method20(mut v0: Option<i32>) -> Option<i32> {
    v0
}
fn closure10() -> Rc<dyn Fn((i32)) -> US0> {
    thread_local!{ static CLOSURE: Rc<dyn Fn((i32)) -> US0> = Rc::new(move |mut v0: (i32)| -> US0 {
        let v1: i32 = (v0);
        US0::US0_Some(v1)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn env_i32_19(mut var: Rc<str>, mut v1: i32) -> i32 {
    let backend_v2: Rc<str> = get_environment_variable_9(var);
    let backend_v3: Rc<str> = Rc::<str>::from((backend_v2).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
    let backend_v4: Option<i32> = (backend_v3).trim().parse::<i32>().ok();
    let x_v5: Option<i32> = method20(backend_v4);
    let mut v6: Rc<dyn Fn((i32)) -> US0> = closure10();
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
fn player_present_22() -> bool {
    let mut v0: bool = g_game.getLocalPlayer() ~= nil;
    if v0 {
        let v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
        let v2: bool = g_game[v1]();
        v2
    } else {
        false
    }
}
fn parity_summary_23() -> Rc<str> {
    let mut v0: bool = ArenaParity ~= nil;
    if v0 {
        let v1: Rc<str> = ArenaParity.summary();
        v1
    } else {
        let v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
        v2
    }
}
fn closure11(mut v0: i32, mut v1: i32, mut v2: i32, mut v3: Rc<RefCell<Mut0>>, mut v4: Rc<RefCell<Mut0>>, mut v5: Rc<RefCell<Mut0>>) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        go_21(v0, v1, v2, v3.clone(), v4.clone(), v5.clone())
    })
}
fn go_21(mut v0: i32, mut v1: i32, mut v2: i32, mut v3: Rc<RefCell<Mut0>>, mut v4: Rc<RefCell<Mut0>>, mut v5: Rc<RefCell<Mut0>>) -> () {
    let mut v6: i32 = v5.borrow().l0;
    let mut v7: bool = v6 == 0i32;
    let mut v9: bool = if v7 {
        player_present_22()
    } else {
        false
    };
    if v9 {
        let v10: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getHealth"); } LIT.with(|lit| lit.clone()) };
        let mut health: i32 = (function(p) return p[v10](p) end)(g_game.getLocalPlayer());
        let v12: i32 = v3.borrow().l0;
        let v13: bool = health < v12;
        if v13 {
            v3.borrow_mut().l0 = health;
            ()
        };
        let v14: i32 = g_clock.millis();
        let x_v15: i32 = v14.wrapping_sub(v1);
        let v16: i32 = v4.borrow().l0;
        let v17: bool = v16 == 0i32;
        let v22: bool = if v17 {
            let v18: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getExperience"); } LIT.with(|lit| lit.clone()) };
            let v19: i32 = (function(p) return p[v18](p) end)(g_game.getLocalPlayer());
            let v20: i32 = v19.wrapping_sub(v0);
            let v21: bool = v20 >= v2;
            v21
        } else {
            false
        };
        let v50: bool = if v22 {
            v4.borrow_mut().l0 = 1i32;
            let v23: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getExperience"); } LIT.with(|lit| lit.clone()) };
            let v24: i32 = (function(p) return p[v23](p) end)(g_game.getLocalPlayer());
            let x_v25: i32 = v24.wrapping_sub(v0);
            let x_v26: i32 = v3.borrow().l0;
            let b_v27: Rc<str> = format_real_16(x_v15);
            let line_v30: Rc<str> = string_concat(&["[tibia-gauge] cleared at ", &*b_v27, " ms"]);
            write_log_line_14(line_v30);
            let b_v31: Rc<str> = format_real_16(x_v25);
            let b_v34: Rc<str> = format_real_16(health);
            let b_v37: Rc<str> = format_real_16(x_v26);
            let line_v39: Rc<str> = string_concat(&["[tibia-gauge] cleared: experience +", &*b_v31, " health ", &*b_v34, " lowest health ", &*b_v37]);
            write_log_line_14(line_v39);
            let v40: i32 = v5.borrow().l0;
            let v41: bool = v40 == 0i32;
            if v41 {
                v5.borrow_mut().l0 = 1i32;
                let mut parity: Rc<str> = parity_summary_23();
                let v43: bool = &*parity != "";
                if v43 {
                    let line_v44: Rc<str> = string_concat(&["[tibia-gauge] ", &*parity]);
                    write_log_line_14(line_v44)
                };
                let line_v45: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: cleared"); } LIT.with(|lit| lit.clone()) };
                write_log_line_14(line_v45);
                let v46: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
                let v47: bool = g_game[v46]();
                if v47 {
                    let v48: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("safeLogout"); } LIT.with(|lit| lit.clone()) };
                    g_game[v48]();
                    ()
                };
                let v49: Rc<dyn Fn() -> ()> = closure5();
                scheduleEvent(v49, 2000i32);
                ()
            };
            true
        } else {
            false
        };
        let v51: bool = v50 == false;
        if v51 {
            let v52: Rc<dyn Fn() -> ()> = closure11(v0, v1, v2, v3, v4, v5);
            scheduleEvent(v52, 100i32);
            ()
        }
    }
}
fn attacking_short_25() -> Rc<str> {
    let a_v0: any = g_game.getAttackingCreature();
    let v1: bool = (a_v0.clone()) ~= nil;
    if v1 {
        let a_v2: Rc<str> = (a_v0.clone()):getName();
        let mut x: i32 = (a_v0):getHealthPercent();
        let mut b: Rc<str> = format_real_16(x);
        let mut v7: Rc<str> = string_concat(&[&*a_v2, " ", &*b, "%"]);
        v7
    } else {
        let mut v8: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("nothing"); } LIT.with(|lit| lit.clone()) };
        v8
    }
}
fn held_text_28(mut v0: i32) -> Rc<str> {
    let v1: any = g_game.getLocalPlayer();
    let mut i: any = (v1):getInventoryItem(v0);
    let mut v3: bool = (i.clone()) ~= nil;
    if v3 {
        let mut x: i32 = (i):getId();
        let mut b: Rc<str> = format_real_16(x);
        let mut v6: Rc<str> = string_concat(&["", &*b]);
        v6
    } else {
        let mut v7: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
        v7
    }
}
fn calls_head_27(mut v0: &Rc<RefCell<Mut0>>, mut v1: &Rc<RefCell<Mut0>>, mut v2: &Rc<RefCell<Mut0>>, mut v3: &Rc<UH0>) -> Rc<str> {
    let slot_v4: i32 = InventorySlotLeft;
    let a_v5: Rc<str> = held_text_28(slot_v4);
    let slot_v7: i32 = InventorySlotRight;
    let b_v8: Rc<str> = held_text_28(slot_v7);
    let x_v10: i32 = v0.borrow().l0;
    let b_v11: Rc<str> = format_real_16(x_v10);
    let x_v14: i32 = v1.borrow().l0;
    let b_v15: Rc<str> = format_real_16(x_v14);
    let v18: Rc<str> = string_concat(&["diag attack calls ", &*b_v11, " cancels ", &*b_v15, " hands ", &*a_v5, "/", &*b_v8]);
    v18
}
fn modes_text_29() -> Rc<str> {
    let mut x: i32 = g_game.getChaseMode();
    let b_v1: Rc<str> = format_real_16(x);
    let mut v4: any = g_game.getFightMode();
    let b_v5: Rc<str> = tostring(v4);
    let mut v6: Rc<str> = string_concat(&[" chase ", &*b_v1, " fight ", &*b_v5]);
    v6
}
fn method31(mut v0: Rc<UH0>, mut v1: Rc<UH1>) -> Rc<UH1> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(a_v2, v3, v4) => {
                let a_v2: Rc<str> = a_v2;
                let mut v3: Rc<RefCell<Mut0>> = v3;
                let mut v4: Rc<UH0> = v4;
                let mut v5: i32 = v3.borrow().l0;
                let mut v6: bool = v5 > 0i32;
                let mut s: Rc<UH1> = if v6 {
                    let mut x: i32 = v3.borrow().l0;
                    let mut b: Rc<str> = format_real_16(x);
                    let v10: Rc<str> = string_concat(&[&*a_v2, "=", &*b]);
                    Rc::new(UH1::UH1_Cons(v10, v1))
                } else {
                    v1
                };
                (v0, v1) = (v4, s);
                continue;
            }
            UH0::UH0_Nil => {
                return v1;
            }
        }
    }
}
fn method32(mut v0: Rc<UH1>, mut v1: Rc<UH1>) -> Rc<UH1> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH1::UH1_Cons(v2, v3) => {
                let v2: Rc<str> = v2;
                let mut v3: Rc<UH1> = v3;
                let mut s: Rc<UH1> = Rc::new(UH1::UH1_Cons(v2, v1));
                (v0, v1) = (v3, s);
                continue;
            }
            UH1::UH1_Nil => {
                return v1;
            }
        }
    }
}
fn method33(mut v0: Rc<RefCell<Vec<Rc<str>>>>, mut v1: Rc<UH1>, mut v2: i32) -> i32 {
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
fn called_text_30(mut v0: &Rc<RefCell<Mut0>>, mut v1: &Rc<RefCell<Mut0>>, mut v2: &Rc<RefCell<Mut0>>, mut v3: Rc<UH0>) -> Rc<str> {
    let s_v4: Rc<UH1> = { thread_local!{ static CASE: Rc<UH1> = Rc::new(UH1::UH1_Nil); } CASE.with(|case| case.clone()) };
    let mut parts: Rc<UH1> = method31(v3, s_v4);
    let s_v6: Rc<UH1> = { thread_local!{ static CASE: Rc<UH1> = Rc::new(UH1::UH1_Nil); } CASE.with(|case| case.clone()) };
    let mut backend_v7: Rc<UH1> = method32(parts, s_v6);
    let mut acc: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    let s_v9: i32 = 0i32;
    let v10: i32 = method33(acc.clone(), backend_v7, s_v9);
    let backend_v11: Rc<Vec<Rc<str>>> = Rc::new(acc.borrow().clone());
    let mut items: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend_v11).as_ref().clone());
    let v13: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" "); } LIT.with(|lit| lit.clone()) };
    let v14: Rc<str> = Rc::<str>::from((*items.borrow()).join(&*v13));
    v14
}
fn target_distance_text_34() -> Rc<str> {
    let mut a: any = g_game.getAttackingCreature();
    let v1: bool = (a.clone()) ~= nil;
    if v1 {
        let v2: any = (a):getPosition();
        let mut v3: i32 = v2.x;
        let mut v4: i32 = v2.y;
        let mut v5: i32 = v2.z;
        let mut v6: any = g_game.getLocalPlayer():getPosition();
        let mut v7: i32 = v6.x;
        let mut v8: i32 = v6.y;
        let mut v9: i32 = v6.z;
        let v10: bool = v3 > v7;
        let mut dx: i32 = if v10 {
            let v11: i32 = v3.wrapping_sub(v7);
            v11
        } else {
            let v12: i32 = v7.wrapping_sub(v3);
            v12
        };
        let v14: bool = v4 > v8;
        let mut dy: i32 = if v14 {
            let v15: i32 = v4.wrapping_sub(v8);
            v15
        } else {
            let v16: i32 = v8.wrapping_sub(v4);
            v16
        };
        let v18: bool = dx > dy;
        let mut x: i32 = if v18 {
            dx
        } else {
            dy
        };
        let mut b: Rc<str> = format_real_16(x);
        let v21: Rc<str> = string_concat(&["", &*b]);
        v21
    } else {
        let v22: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
        v22
    }
}
fn report_26(mut s_v0: &Rc<RefCell<Mut0>>, mut s_v1: &Rc<RefCell<Mut0>>, mut s_v2: &Rc<RefCell<Mut0>>, mut s_v3: Rc<UH0>) -> Rc<str> {
    let a_v4: Rc<str> = calls_head_27(s_v0, s_v1, s_v2, &s_v3);
    let b_v5: Rc<str> = modes_text_29();
    let b_v6: Rc<str> = called_text_30(s_v0, s_v1, s_v2, s_v3);
    let mut x: i32 = s_v2.borrow().l0;
    let b_v10: Rc<str> = format_real_16(x);
    let b_v13: Rc<str> = target_distance_text_34();
    let v16: Rc<str> = string_concat(&[&*a_v4, " target distance ", &*b_v13, &*b_v5, " calls ", &*b_v6, " guarded cancelFollow ", &*b_v10]);
    v16
}
fn closure12(mut v0: Rc<RefCell<Mut0>>, mut v1: Rc<RefCell<Mut0>>, mut v2: Rc<RefCell<Mut0>>, mut v3: Rc<UH0>, mut v4: i32, mut v5: i32, mut v6: i32, mut v7: Rc<RefCell<Mut0>>, mut v8: Rc<RefCell<Mut0>>, mut v9: Rc<RefCell<Mut0>>) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        go_24(v0.clone(), v1.clone(), v2.clone(), v3.clone(), v4, v5, v6, v7.clone(), v8.clone(), v9.clone())
    })
}
fn go_24(mut s_v0: Rc<RefCell<Mut0>>, mut s_v1: Rc<RefCell<Mut0>>, mut s_v2: Rc<RefCell<Mut0>>, mut s_v3: Rc<UH0>, mut v4: i32, mut v5: i32, mut v6: i32, mut v7: Rc<RefCell<Mut0>>, mut v8: Rc<RefCell<Mut0>>, mut v9: Rc<RefCell<Mut0>>) -> () {
    let v10: i32 = v9.borrow().l0;
    let v11: bool = v10 == 0i32;
    if v11 {
        let v12: bool = player_present_22();
        let v13: bool = v12 == false;
        if v13 {
            let v14: i32 = v9.borrow().l0;
            let v15: bool = v14 == 0i32;
            if v15 {
                v9.borrow_mut().l0 = 1i32;
                let parity_v16: Rc<str> = parity_summary_23();
                let v17: bool = &*parity_v16 != "";
                if v17 {
                    let line_v18: Rc<str> = string_concat(&["[tibia-gauge] ", &*parity_v16]);
                    write_log_line_14(line_v18)
                };
                let line_v19: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: offline"); } LIT.with(|lit| lit.clone()) };
                write_log_line_14(line_v19);
                let v20: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
                let v21: bool = g_game[v20]();
                if v21 {
                    let v22: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("safeLogout"); } LIT.with(|lit| lit.clone()) };
                    g_game[v22]();
                    ()
                };
                let v23: Rc<dyn Fn() -> ()> = closure5();
                scheduleEvent(v23, 2000i32);
                ()
            }
        } else {
            let v24: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getHealth"); } LIT.with(|lit| lit.clone()) };
            let mut health: i32 = (function(p) return p[v24](p) end)(g_game.getLocalPlayer());
            let v26: i32 = v7.borrow().l0;
            let v27: bool = health < v26;
            if v27 {
                v7.borrow_mut().l0 = health;
                ()
            };
            let v28: i32 = g_clock.millis();
            let mut elapsed: i32 = v28.wrapping_sub(v5);
            let v30: i32 = v8.borrow().l0;
            let v31: bool = v30 == 0i32;
            let v36: bool = if v31 {
                let v32: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getExperience"); } LIT.with(|lit| lit.clone()) };
                let v33: i32 = (function(p) return p[v32](p) end)(g_game.getLocalPlayer());
                let v34: i32 = v33.wrapping_sub(v4);
                let v35: bool = v34 >= v6;
                v35
            } else {
                false
            };
            let v64: bool = if v36 {
                v8.borrow_mut().l0 = 1i32;
                let v37: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getExperience"); } LIT.with(|lit| lit.clone()) };
                let v38: i32 = (function(p) return p[v37](p) end)(g_game.getLocalPlayer());
                let x_v39: i32 = v38.wrapping_sub(v4);
                let x_v40: i32 = v7.borrow().l0;
                let b_v41: Rc<str> = format_real_16(elapsed);
                let line_v44: Rc<str> = string_concat(&["[tibia-gauge] cleared at ", &*b_v41, " ms"]);
                write_log_line_14(line_v44);
                let b_v45: Rc<str> = format_real_16(x_v39);
                let b_v48: Rc<str> = format_real_16(health);
                let b_v51: Rc<str> = format_real_16(x_v40);
                let line_v53: Rc<str> = string_concat(&["[tibia-gauge] cleared: experience +", &*b_v45, " health ", &*b_v48, " lowest health ", &*b_v51]);
                write_log_line_14(line_v53);
                let v54: i32 = v9.borrow().l0;
                let v55: bool = v54 == 0i32;
                if v55 {
                    v9.borrow_mut().l0 = 1i32;
                    let parity_v56: Rc<str> = parity_summary_23();
                    let v57: bool = &*parity_v56 != "";
                    if v57 {
                        let line_v58: Rc<str> = string_concat(&["[tibia-gauge] ", &*parity_v56]);
                        write_log_line_14(line_v58)
                    };
                    let line_v59: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: cleared"); } LIT.with(|lit| lit.clone()) };
                    write_log_line_14(line_v59);
                    let v60: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
                    let v61: bool = g_game[v60]();
                    if v61 {
                        let v62: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("safeLogout"); } LIT.with(|lit| lit.clone()) };
                        g_game[v62]();
                        ()
                    };
                    let v63: Rc<dyn Fn() -> ()> = closure5();
                    scheduleEvent(v63, 2000i32);
                    ()
                };
                true
            } else {
                false
            };
            let v65: bool = v64 == false;
            if v65 {
                let v66: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getExperience"); } LIT.with(|lit| lit.clone()) };
                let v67: i32 = (function(p) return p[v66](p) end)(g_game.getLocalPlayer());
                let x_v68: i32 = v67.wrapping_sub(v4);
                let x_v69: i32 = v7.borrow().l0;
                let b_v70: Rc<str> = attacking_short_25();
                let v71: any = g_game.getLocalPlayer():getPosition();
                let x_v72: i32 = v71.x;
                let x_v73: i32 = v71.y;
                let x_v74: i32 = v71.z;
                let b_v75: Rc<str> = format_real_16(x_v72);
                let b_v78: Rc<str> = format_real_16(x_v73);
                let b_v81: Rc<str> = format_real_16(x_v74);
                let x_v83: i32 = elapsed.wrapping_div(1000i32);
                let b_v84: Rc<str> = format_real_16(x_v83);
                let b_v87: Rc<str> = format_real_16(x_v68);
                let b_v90: Rc<str> = format_real_16(health);
                let b_v93: Rc<str> = format_real_16(x_v69);
                let line_v99: Rc<str> = string_concat(&["[tibia-gauge] t=", &*b_v84, "s experience +", &*b_v87, " health ", &*b_v90, " lowest ", &*b_v93, " attacking ", &*b_v70, " at ", &*b_v75, ",", &*b_v78, ",", &*b_v81]);
                write_log_line_14(line_v99);
                let mut diagnostics: Rc<str> = report_26(&s_v0, &s_v1, &s_v2, s_v3.clone());
                let v101: bool = &*diagnostics != "";
                if v101 {
                    let line_v102: Rc<str> = string_concat(&["[tibia-gauge] ", &*diagnostics]);
                    write_log_line_14(line_v102)
                };
                let v103: bool = elapsed > 150000i32;
                if v103 {
                    let b_v104: Rc<str> = format_real_16(x_v68);
                    let b_v107: Rc<str> = format_real_16(x_v69);
                    let line_v109: Rc<str> = string_concat(&["[tibia-gauge] end: experience +", &*b_v104, " lowest health ", &*b_v107]);
                    write_log_line_14(line_v109);
                    let v110: i32 = v9.borrow().l0;
                    let v111: bool = v110 == 0i32;
                    if v111 {
                        v9.borrow_mut().l0 = 1i32;
                        let parity_v112: Rc<str> = parity_summary_23();
                        let v113: bool = &*parity_v112 != "";
                        if v113 {
                            let line_v114: Rc<str> = string_concat(&["[tibia-gauge] ", &*parity_v112]);
                            write_log_line_14(line_v114)
                        };
                        let line_v115: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: run complete"); } LIT.with(|lit| lit.clone()) };
                        write_log_line_14(line_v115);
                        let v116: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
                        let v117: bool = g_game[v116]();
                        if v117 {
                            let v118: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("safeLogout"); } LIT.with(|lit| lit.clone()) };
                            g_game[v118]();
                            ()
                        };
                        let v119: Rc<dyn Fn() -> ()> = closure5();
                        scheduleEvent(v119, 2000i32);
                        ()
                    }
                } else {
                    let v120: Rc<dyn Fn() -> ()> = closure12(s_v0, s_v1, s_v2, s_v3, v4, v5, v6, v7, v8, v9);
                    scheduleEvent(v120, 10000i32);
                    ()
                }
            }
        }
    }
}
fn closure9(mut v0: Rc<RefCell<Mut0>>, mut v1: Rc<RefCell<Mut0>>, mut v2: Rc<RefCell<Mut0>>, mut v3: Rc<UH0>, mut v4: Rc<RefCell<Mut0>>, mut v5: Rc<RefCell<Mut0>>) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        g_game.setFightMode(FightBalanced);
        let mut v6: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_ARENA_CHARACTER"); } LIT.with(|lit| lit.clone()) };
        let mut v7: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Knight Sample"); } LIT.with(|lit| lit.clone()) };
        let mut v8: Rc<str> = env_text_8(v6, v7);
        let mut v9: Rc<str> = string_concat(&[&*v8, "_1511"]);
        let v10: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("nExBot"); } LIT.with(|lit| lit.clone()) };
        enable_client_bot_18(v9, v10);
        modules.game_bot.refresh();
        let v11: i32 = g_clock.millis();
        let v12: i32 = v5.borrow().l0;
        let v13: i32 = v11.wrapping_sub(v12);
        let v14: Rc<str> = format_real_16(v13);
        let v16: Rc<str> = string_concat(&["[tibia-gauge] client bot starts @t+", &*v14]);
        write_log_line_14(v16);
        let v17: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getExperience"); } LIT.with(|lit| lit.clone()) };
        let v18: i32 = (function(p) return p[v17](p) end)(g_game.getLocalPlayer());
        let v19: i32 = g_clock.millis();
        let v20: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_ARENA_FULL_EXPERIENCE"); } LIT.with(|lit| lit.clone()) };
        let v21: i32 = 90i32;
        let v22: i32 = env_i32_19(v20, v21);
        let v23: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 999i32 }));
        let v24: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
        go_21(v18, v19, v22, v23.clone(), v24.clone(), v4.clone());
        go_24(v0.clone(), v1.clone(), v2.clone(), v3.clone(), v18, v19, v22, v23, v24, v4.clone())
    })
}
fn ready_c8(mut v0: Rc<RefCell<Mut0>>, mut v1: Rc<RefCell<Mut0>>, mut v2: Rc<RefCell<Mut0>>, mut v3: Rc<UH0>, mut v4: Rc<RefCell<Mut0>>, mut v5: Rc<RefCell<Mut0>>) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        let mut v6: Rc<str> = g_game.getLocalPlayer():getName();
        let mut v7: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getHealth"); } LIT.with(|lit| lit.clone()) };
        let mut v8: i32 = (function(p) return p[v7](p) end)(g_game.getLocalPlayer());
        let v11: Rc<str> = format_real_16(v8);
        let v15: Rc<str> = string_concat(&["[tibia-gauge] in game as ", &*v6, " health ", &*v11, " (nExBot 4.0.4 at 19632d4, TargetBot arena config)"]);
        write_log_line_14(v15);
        let v16: i32 = g_clock.millis();
        v4.borrow_mut().l0 = v16;
        let v17: Rc<dyn Fn() -> ()> = closure9(v0.clone(), v1.clone(), v2.clone(), v3.clone(), v5.clone(), v4.clone());
        scheduleEvent(v17, 2500i32);
        ()
    })
}
fn closure13(mut v0: Rc<str>, mut v1: Rc<str>, mut v2: Rc<RefCell<Mut0>>, mut v3: Rc<RefCell<Mut0>>, mut v4: Rc<RefCell<Mut0>>, mut v5: Rc<RefCell<Mut0>>, mut v6: Rc<RefCell<Mut0>>, mut v7: Rc<UH0>, mut v8: Rc<RefCell<Mut0>>, mut v9: Rc<RefCell<Mut0>>) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        poll_12(v0.clone(), v1.clone(), v2.clone(), v3.clone(), v4.clone(), v5.clone(), v6.clone(), v7.clone(), v8.clone(), v9.clone())
    })
}
fn poll_12(mut path: Rc<str>, mut v1: Rc<str>, mut typed_v2: Rc<RefCell<Mut0>>, mut typed_v3: Rc<RefCell<Mut0>>, mut v4: Rc<RefCell<Mut0>>, mut v5: Rc<RefCell<Mut0>>, mut v6: Rc<RefCell<Mut0>>, mut v7: Rc<UH0>, mut v8: Rc<RefCell<Mut0>>, mut v9: Rc<RefCell<Mut0>>) -> () {
    let v10: bool = &*path == "";
    let v12: bool = if v10 {
        true
    } else {
        file_exists_13(path.clone())
    };
    if v12 {
        g_game.setClientVersion(1511);
        g_game.setProtocolVersion(g_game.getClientProtocolVersion(1511));
        g_game.chooseRsa("127.0.0.1");
        let v13: Rc<dyn Fn(any) -> ()> = typed_c4();
        let v14: any = function(message) (v13)(message) end;
        let v15: Rc<dyn Fn(any) -> Rc<dyn Fn(any) -> ()>> = typed_c6(typed_v2, typed_v3);
        let v16: any = function(mode, text) (v15)(mode)(text) end;
        let v17: Rc<dyn Fn() -> ()> = ready_c8(v4, v5, v6, v7, v8, v9);
        connect(g_game, { onGameStart = v17, onLoginError = v14, onTextMessage = v16 });
        let v18: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("@god"); } LIT.with(|lit| lit.clone()) };
        let v19: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("@god\ngod"); } LIT.with(|lit| lit.clone()) };
        g_game.loginWorld(v18, "god", "OTServBR-Global", "127.0.0.1", 7172, v1, "", v19);
        ()
    } else {
        let v20: Rc<dyn Fn() -> ()> = closure13(path, v1, typed_v2, typed_v3, v4, v5, v6, v7, v8, v9);
        scheduleEvent(v20, 50i32);
        ()
    }
}
fn closure3(mut v0: Rc<str>, mut v1: Rc<RefCell<Mut0>>, mut v2: Rc<RefCell<Mut0>>, mut v3: Rc<RefCell<Mut0>>, mut v4: Rc<RefCell<Mut0>>, mut v5: Rc<RefCell<Mut0>>, mut v6: Rc<UH0>, mut v7: Rc<RefCell<Mut0>>, mut v8: Rc<RefCell<Mut0>>) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        let mut v9: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_LOGIN_WAIT"); } LIT.with(|lit| lit.clone()) };
        let v10: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
        let v11: Rc<str> = env_text_8(v9, v10);
        poll_12(v11, v0.clone(), v1.clone(), v2.clone(), v3.clone(), v4.clone(), v5.clone(), v6.clone(), v7.clone(), v8.clone())
    })
}
fn closure14(mut v0: Rc<RefCell<Mut0>>) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        let v1: i32 = v0.borrow().l0;
        let v2: bool = v1 == 0i32;
        if v2 {
            v0.borrow_mut().l0 = 1i32;
            let mut v3: Rc<str> = parity_summary_23();
            let mut v4: bool = &*v3 != "";
            if v4 {
                let mut v5: Rc<str> = string_concat(&["[tibia-gauge] ", &*v3]);
                write_log_line_14(v5)
            };
            let mut v6: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: timeout"); } LIT.with(|lit| lit.clone()) };
            write_log_line_14(v6);
            let mut v7: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
            let mut v8: bool = g_game[v7]();
            if v8 {
                let mut v9: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("safeLogout"); } LIT.with(|lit| lit.clone()) };
                g_game[v9]();
                ()
            };
            let v10: Rc<dyn Fn() -> ()> = closure5();
            scheduleEvent(v10, 2000i32);
            ()
        }
    })
}
fn spiral_main() -> i32 {
    let (mut calls_v0, mut calls_v1, mut calls_v2, mut calls_v3): (Rc<RefCell<Mut0>>, Rc<RefCell<Mut0>>, Rc<RefCell<Mut0>>, Rc<UH0>) = instrument_0();
    let ready_v4: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    let ready_v5: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    let mut name: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_ARENA_CHARACTER"); } LIT.with(|lit| lit.clone()) };
    let mut fallback: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Knight Sample"); } LIT.with(|lit| lit.clone()) };
    let mut a: Rc<str> = env_text_8(name.clone(), fallback.clone());
    let mut character_key: Rc<str> = string_concat(&[&*a, "_1511"]);
    disable_client_bot_10(character_key);
    let v10: Rc<str> = env_text_8(name, fallback);
    let mut var: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_GAUGE_HIDDEN"); } LIT.with(|lit| lit.clone()) };
    let v12: Rc<str> = get_environment_variable_9(var);
    let v13: bool = &*v12 == "1";
    if v13 {
        g_window.move({ x = -32000, y = -32000 });
        g_window.hide();
        ()
    };
    mute_11();
    let v14: Rc<dyn Fn() -> ()> = closure2();
    scheduleEvent(v14.clone(), 200i32);
    scheduleEvent(v14, 1000i32);
    let v15: Rc<dyn Fn() -> ()> = closure3(v10, ready_v4.clone(), ready_v5.clone(), calls_v0, calls_v1, calls_v2, calls_v3, ready_v5, ready_v4.clone());
    scheduleEvent(v15, 3000i32);
    let v16: Rc<dyn Fn() -> ()> = closure14(ready_v4);
    scheduleEvent(v16, 200000i32);
    0i32
}
fn main() { #[cfg(target_arch = "wasm32")] { spiral_main(); return; }
    let main = std::thread::Builder::new().stack_size(1 << 30).spawn(spiral_main).unwrap();
    std::process::exit(match main.join() { Ok(code) => code, Err(_) => 1 });
}
