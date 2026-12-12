#![allow(unused_mut, unused_variables, unused_imports, unused_parens, unused_braces, unused_assignments, dead_code, non_snake_case, non_camel_case_types, unreachable_code, while_true)]
use std::cell::RefCell;
use std::rc::Rc;
static SPIRAL_NATIVE_RNG: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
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
    UH0_Cons(i32, any, Rc<UH0>),
}
struct Mut1 { l0: Rc<UH0> }
struct Mut2 { l0: Rc<str> }
#[derive(Clone)]
enum US0 {
    US0_Some(i32),
    US0_None,
}
#[derive(Clone)]
enum US1 {
    US1_Some(i32, i32, i32, i32, i32, i32, i32, i32, i32, i32),
    US1_None,
}
#[derive(Clone)]
enum US2 {
    US2_Drink,
    US2_Engage,
    US2_StepSomewhere,
    US2_Stand,
}
#[derive(Clone)]
enum US3 {
    US3_Some(i32, i32),
    US3_None,
}
fn get_environment_variable_1(mut x: Rc<str>) -> Rc<str> {
    let v1: Rc<str> = Rc::<str>::from(std::env::var(&*x).unwrap_or_default());
    v1
}
fn env_text_0(mut var: Rc<str>, mut v1: Rc<str>) -> Rc<str> {
    let mut value: Rc<str> = get_environment_variable_1(var);
    let v3: bool = &*value == "";
    if v3 {
        v1
    } else {
        value
    }
}
fn disable_client_bot_2(mut v0: Rc<str>) -> () {
    let s_v1: any = g_settings.getNode("bot");
    let v2: bool = (s_v1.clone()) ~= nil;
    let s_v4: any = if v2 {
        s_v1
    } else {
        let v3: any = {};
        v3
    };
    (s_v4)[v0] = { enabled = false };
    g_settings.setNode("bot", s_v4);
    g_settings.save();
    ()
}
fn mute_3() -> () {
    g_settings.set("enableAudio", false);
    let mut v0: bool = g_sounds ~= nil;
    if v0 {
        g_sounds.setAudioEnabled(false);
        g_sounds.stopAll();
        ()
    }
}
fn closure0() -> Rc<dyn Fn() -> ()> {
    thread_local!{ static CLOSURE: Rc<dyn Fn() -> ()> = Rc::new(move || -> () {
        let mut v0: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_GAUGE_HIDDEN"); } LIT.with(|lit| lit.clone()) };
        let v1: Rc<str> = get_environment_variable_1(v0);
        let v2: bool = &*v1 == "1";
        if v2 {
            g_window.move({ x = -32000, y = -32000 });
            g_window.hide();
            ()
        };
        mute_3()
    }); } CLOSURE.with(|closure| closure.clone())
}
fn file_exists_5(mut backend_v0: Rc<str>) -> bool {
    let x_v2: &str = &*backend_v0;
    let backend_v4: std::string::String = String::from(x_v2);
    let mut path_buf: std::path::PathBuf = std::path::PathBuf::from(backend_v4);
    let v8: bool = path_buf.clone().exists();
    if v8 {
        let v10: bool = path_buf.is_file();
        v10
    } else {
        false
    }
}
fn log_flush_7() -> () {
    let mut a: Rc<str> = table.concat(TibiaGaugeLog, string.char(10));
    let mut joined: Rc<str> = string_concat(&[&*a, "\n"]);
    g_resources.writeFileContents("/tibia-gauge.log", joined);
    ()
}
fn write_log_line_6(mut v0: Rc<str>) -> () {
    let v1: bool = TibiaGaugeLog == nil;
    if v1 {
        TibiaGaugeLog = {};
        ()
    };
    table.insert(TibiaGaugeLog, v0.clone());
    g_logger.info(v0);
    log_flush_7()
}
fn closure3() -> Rc<dyn Fn() -> ()> {
    thread_local!{ static CLOSURE: Rc<dyn Fn() -> ()> = Rc::new(move || -> () {
        g_app.exit();
        ()
    }); } CLOSURE.with(|closure| closure.clone())
}
fn typed_c2() -> Rc<dyn Fn(any) -> ()> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(any) -> ()> = Rc::new(move |mut v0: any| -> () {
        let v1: Rc<str> = tostring(v0);
        let v3: Rc<str> = string_concat(&["[tibia-gauge] game login error: ", &*v1]);
        write_log_line_6(v3);
        let v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: game login error"); } LIT.with(|lit| lit.clone()) };
        write_log_line_6(v4);
        let v5: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
        let mut v6: bool = g_game[v5]();
        if v6 {
            let v7: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("safeLogout"); } LIT.with(|lit| lit.clone()) };
            g_game[v7]();
            ()
        };
        let v8: Rc<dyn Fn() -> ()> = closure3();
        scheduleEvent(v8, 2000i32);
        ()
    }); } CLOSURE.with(|closure| closure.clone())
}
fn method9(mut v0: &Rc<RefCell<Mut2>>, mut x: Rc<str>) -> () {
    let mut s: Rc<str> = v0.borrow().l0.clone();
    let v3: Rc<str> = string_concat(&[&*s, &*x]);
    v0.borrow_mut().l0 = v3;
    ()
}
fn format_real_8(mut x: i32) -> Rc<str> {
    let v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
    let mut result: Rc<RefCell<Mut2>> = Rc::new(RefCell::new(Mut2 { l0: v1 }));
    let s_v3: Rc<str> = Rc::<str>::from(format!("{}", x));
    method9(&result, s_v3);
    let v4: Rc<str> = result.borrow().l0.clone();
    v4
}
fn closure5(mut v0: Rc<RefCell<Mut0>>, mut v1: Rc<RefCell<Mut1>>, mut v2: any) -> Rc<dyn Fn(any) -> ()> {
    Rc::new(move |mut v3: any| -> () {
        let v4: Rc<str> = tostring(v2.clone());
        let v5: Rc<str> = tostring(v3);
        let mut v6: i32 = g_clock.millis();
        let v7: i32 = v0.borrow().l0;
        let v8: i32 = v6.wrapping_sub(v7);
        let v11: Rc<str> = format_real_8(v8);
        let v15: Rc<str> = string_concat(&["[tibia-gauge] server text [", &*v4, "] t=", &*v11, ": ", &*v5]);
        write_log_line_6(v15)
    })
}
fn typed_c4(mut v0: Rc<RefCell<Mut0>>, mut v1: Rc<RefCell<Mut1>>) -> Rc<dyn Fn(any) -> Rc<dyn Fn(any) -> ()>> {
    Rc::new(move |mut v2: any| -> Rc<dyn Fn(any) -> ()> {
        closure5(v0.clone(), v1.clone(), v2)
    })
}
fn chasing_10(mut v0: bool) -> () {
    let mut wanted: i32 = if v0 {
        let v1: i32 = ChaseOpponent;
        v1
    } else {
        let v2: i32 = DontChase;
        v2
    };
    let v4: i32 = g_game.getChaseMode();
    let v5: bool = v4 != wanted;
    if v5 {
        g_game.setChaseMode(wanted);
        ()
    }
}
fn method12(mut v0: Option<i32>) -> Option<i32> {
    v0
}
fn closure9() -> Rc<dyn Fn((i32)) -> US0> {
    thread_local!{ static CLOSURE: Rc<dyn Fn((i32)) -> US0> = Rc::new(move |mut v0: (i32)| -> US0 {
        let v1: i32 = (v0);
        US0::US0_Some(v1)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn env_i32_11(mut var: Rc<str>, mut v1: i32) -> i32 {
    let backend_v2: Rc<str> = get_environment_variable_1(var);
    let backend_v3: Rc<str> = Rc::<str>::from((backend_v2).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
    let backend_v4: Option<i32> = (backend_v3).trim().parse::<i32>().ok();
    let x_v5: Option<i32> = method12(backend_v4);
    let mut v6: Rc<dyn Fn((i32)) -> US0> = closure9();
    let mut backend_v7: Option<US0> = x_v5.map(|x| v6(x));
    let v9: US0 = US0::US0_None;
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
fn player_present_14() -> bool {
    let mut v0: bool = g_game.getLocalPlayer() ~= nil;
    if v0 {
        let v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
        let v2: bool = g_game[v1]();
        v2
    } else {
        false
    }
}
fn parity_summary_15() -> Rc<str> {
    let mut v0: bool = ArenaParity ~= nil;
    if v0 {
        let v1: Rc<str> = ArenaParity.summary();
        v1
    } else {
        let v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
        v2
    }
}
fn method17(mut v0: Rc<UH0>, mut v1: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(_, _, v4) => {
                let v4: Rc<UH0> = v4;
                let mut s: i32 = v1.wrapping_add(1i32);
                (v0, v1) = (v4, s);
                continue;
            }
            UH0::UH0_Nil => {
                return v1;
            }
        }
    }
}
fn method18(mut v0: Rc<UH0>, mut v1: Rc<UH0>) -> Rc<UH0> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(v2, v3, v4) => {
                let v2: i32 = v2;
                let v3: any = v3;
                let v4: Rc<UH0> = v4;
                let mut s: Rc<UH0> = Rc::new(UH0::UH0_Cons(v2, v3, v1));
                (v0, v1) = (v4, s);
                continue;
            }
            UH0::UH0_Nil => {
                return v1;
            }
        }
    }
}
fn method19(mut v0: Rc<UH0>, mut v1: Rc<UH0>) -> Rc<UH0> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(v2, v3, v4) => {
                let v2: i32 = v2;
                let v3: any = v3;
                let v4: Rc<UH0> = v4;
                let v5: bool = (v3.clone()):isDead();
                let mut s: Rc<UH0> = if v5 {
                    Rc::new(UH0::UH0_Cons(v2, v3, v1))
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
fn method20(mut v0: Rc<UH0>, mut v1: Rc<UH0>) -> Rc<UH0> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(v2, v3, v4) => {
                let v2: i32 = v2;
                let v3: any = v3;
                let v4: Rc<UH0> = v4;
                let v5: bool = (v3.clone()):isDead();
                let mut v6: bool = v5 == false;
                let mut s: Rc<UH0> = if v6 {
                    Rc::new(UH0::UH0_Cons(v2, v3, v1))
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
fn forget_dead_16(mut v0: &Rc<RefCell<Mut1>>) -> i32 {
    let v1: Rc<UH0> = v0.borrow().l0.clone();
    let s_v2: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v3: Rc<UH0> = method18(v1, s_v2);
    let s_v4: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let mut dead: Rc<UH0> = method19(v3, s_v4);
    let mut v6: Rc<UH0> = v0.borrow().l0.clone();
    let s_v7: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v8: Rc<UH0> = method18(v6, s_v7);
    let s_v9: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v10: Rc<UH0> = method20(v8, s_v9);
    v0.borrow_mut().l0 = v10;
    let s_v11: i32 = 0i32;
    method17(dead, s_v11)
}
fn live_monster_22(mut v0: any) -> bool {
    let v1: bool = (v0.clone()):isMonster();
    let v4: bool = if v1 {
        let v2: bool = (v0.clone()):isDead();
        let v3: bool = v2 == false;
        v3
    } else {
        false
    };
    if v4 {
        let v5: bool = (v0):getPosition() ~= nil;
        v5
    } else {
        false
    }
}
fn scan_21(mut v0: i32, mut v1: i32, mut v2: i32, mut v3: any, mut v4: i32, mut v5: i32, mut v6: US3) -> US3 {
    loop {
        let v7: bool = v5 > v4;
        if v7 {
            return v6;
        } else {
            let mut index: i32 = v5.wrapping_add(1i32);
            let mut c: any = (v3)[v5];
            let v10: bool = live_monster_22(c.clone());
            let mut best: US3 = if v10 {
                let v11: any = (c):getPosition();
                let v12: i32 = v11.x;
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
fn method24(mut v0: i32, mut v1: Rc<UH0>, mut v2: Rc<UH0>) -> Rc<UH0> {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH0::UH0_Cons(v3, v4, v5) => {
                let v3: i32 = v3;
                let v4: any = v4;
                let v5: Rc<UH0> = v5;
                let mut v6: bool = v3 != v0;
                let mut s: Rc<UH0> = if v6 {
                    Rc::new(UH0::UH0_Cons(v3, v4, v2))
                } else {
                    v2
                };
                (v1, v2) = (v5, s);
                continue;
            }
            UH0::UH0_Nil => {
                return v2;
            }
        }
    }
}
fn remember_23(mut v0: &Rc<RefCell<Mut1>>, mut v1: any) -> () {
    let mut id: i32 = (v1.clone()):getId();
    let v3: Rc<UH0> = v0.borrow().l0.clone();
    let s_v4: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v5: Rc<UH0> = method18(v3, s_v4);
    let s_v6: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v7: Rc<UH0> = method24(id, v5, s_v6);
    let v8: Rc<UH0> = Rc::new(UH0::UH0_Cons(id, v1, v7));
    v0.borrow_mut().l0 = v8;
    ()
}
fn diagonal_south_28(mut v0: i32, mut v1: i32) -> bool {
    let v2: bool = v0 == 1i32;
    let v4: bool = if v2 {
        let v3: bool = v1 == 1i32;
        v3
    } else {
        false
    };
    if v4 {
        let v5: any = SouthEast;
        let mut v6: bool = g_game.walk(v5) ~= false;
        v6
    } else {
        let v7: bool = v0 == -1i32;
        let v9: bool = if v7 {
            let v8: bool = v1 == 1i32;
            v8
        } else {
            false
        };
        if v9 {
            let v10: any = SouthWest;
            let v11: bool = g_game.walk(v10) ~= false;
            v11
        } else {
            false
        }
    }
}
fn diagonal_step_27(mut dx: i32, mut dy: i32) -> bool {
    let v2: bool = dx == 1i32;
    let v4: bool = if v2 {
        let v3: bool = dy == -1i32;
        v3
    } else {
        false
    };
    if v4 {
        let v5: any = NorthEast;
        let mut v6: bool = g_game.walk(v5) ~= false;
        v6
    } else {
        let v7: bool = dx == -1i32;
        let v9: bool = if v7 {
            let v8: bool = dy == -1i32;
            v8
        } else {
            false
        };
        if v9 {
            let v10: any = NorthWest;
            let v11: bool = g_game.walk(v10) ~= false;
            v11
        } else {
            diagonal_south_28(dx, dy)
        }
    }
}
fn south_or_west_step_26(mut dx: i32, mut dy: i32) -> bool {
    let v2: bool = dx == 0i32;
    let v4: bool = if v2 {
        let v3: bool = dy == 1i32;
        v3
    } else {
        false
    };
    if v4 {
        let v5: any = South;
        let mut v6: bool = g_game.walk(v5) ~= false;
        v6
    } else {
        let v7: bool = dx == -1i32;
        let v9: bool = if v7 {
            let v8: bool = dy == 0i32;
            v8
        } else {
            false
        };
        if v9 {
            let v10: any = West;
            let v11: bool = g_game.walk(v10) ~= false;
            v11
        } else {
            diagonal_step_27(dx, dy)
        }
    }
}
fn step_25(mut dx: i32, mut dy: i32) -> bool {
    let v2: bool = dx == 0i32;
    let v4: bool = if v2 {
        let v3: bool = dy == -1i32;
        v3
    } else {
        false
    };
    if v4 {
        let v5: any = North;
        let mut v6: bool = g_game.walk(v5) ~= false;
        v6
    } else {
        let v7: bool = dx == 1i32;
        let v9: bool = if v7 {
            let v8: bool = dy == 0i32;
            v8
        } else {
            false
        };
        if v9 {
            let v10: any = East;
            let v11: bool = g_game.walk(v10) ~= false;
            v11
        } else {
            south_or_west_step_26(dx, dy)
        }
    }
}
fn closure10(mut v0: i32, mut v1: Rc<RefCell<Mut0>>, mut v2: i32, mut v3: Rc<RefCell<Mut1>>, mut v4: i32, mut v5: i32, mut v6: i32, mut v7: i32, mut v8: i32, mut v9: i32, mut v10: i32, mut v11: i32, mut v12: i32, mut v13: i32) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        ticked_13(v0, v1.clone(), v2, v3.clone(), v5, v6, v7, v8, v9, v10, v11, v12, v13, v4)
    })
}
fn ticked_13(mut v0: i32, mut v1: Rc<RefCell<Mut0>>, mut v2: i32, mut t_v3: Rc<RefCell<Mut1>>, mut v4: i32, mut t_v5: i32, mut t_v6: i32, mut t_v7: i32, mut t_v8: i32, mut t_v9: i32, mut t_v10: i32, mut t_v11: i32, mut v12: i32, mut v13: i32) -> () {
    let v14: bool = player_present_14();
    let v15: bool = v14 == false;
    let v404: US1 = if v15 {
        let parity_v16: Rc<str> = parity_summary_15();
        let v17: bool = &*parity_v16 != "";
        if v17 {
            let line_v18: Rc<str> = string_concat(&["[tibia-gauge] ", &*parity_v16]);
            write_log_line_6(line_v18)
        };
        let line_v19: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: offline"); } LIT.with(|lit| lit.clone()) };
        write_log_line_6(line_v19);
        let v20: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
        let v21: bool = g_game[v20]();
        if v21 {
            let v22: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("safeLogout"); } LIT.with(|lit| lit.clone()) };
            g_game[v22]();
            ()
        };
        let v23: Rc<dyn Fn() -> ()> = closure3();
        scheduleEvent(v23, 2000i32);
        US1::US1_None
    } else {
        let mut now: i32 = g_clock.millis();
        let v26: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getHealth"); } LIT.with(|lit| lit.clone()) };
        let mut health: i32 = (function(p) return p[v26.clone()](p) end)(g_game.getLocalPlayer());
        let t_v28: i32 = v4.wrapping_add(1i32);
        let v29: bool = health < v12;
        let t_v30: i32 = if v29 {
            health
        } else {
            v12
        };
        let v31: bool = health <= 0i32;
        if v31 {
            let x_v32: i32 = (function(p) return p[v26](p) end)(g_game.getLocalPlayer());
            let v33: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getExperience"); } LIT.with(|lit| lit.clone()) };
            let v34: i32 = (function(p) return p[v33](p) end)(g_game.getLocalPlayer());
            let x_v35: i32 = v34.wrapping_sub(v0);
            let b_v36: Rc<str> = format_real_8(t_v28);
            let b_v39: Rc<str> = format_real_8(t_v5);
            let b_v42: Rc<str> = format_real_8(t_v6);
            let b_v45: Rc<str> = format_real_8(t_v7);
            let b_v47: Rc<str> = format_real_8(t_v9);
            let b_v50: Rc<str> = format_real_8(t_v10);
            let b_v53: Rc<str> = format_real_8(t_v11);
            let b_v56: Rc<str> = format_real_8(t_v8);
            let b_v59: Rc<str> = format_real_8(x_v32);
            let b_v62: Rc<str> = format_real_8(t_v30);
            let b_v65: Rc<str> = format_real_8(x_v35);
            let line_v69: Rc<str> = string_concat(&["[tibia-gauge] dead: ticks ", &*b_v36, " heals ", &*b_v39, " strikes ", &*b_v42, " holds ", &*b_v45, " retreats ", &*b_v47, " cornered ", &*b_v50, " throttled ", &*b_v53, " kills ", &*b_v56, " health ", &*b_v59, " lowest ", &*b_v62, " experience +", &*b_v65]);
            write_log_line_6(line_v69);
            let parity_v70: Rc<str> = parity_summary_15();
            let v71: bool = &*parity_v70 != "";
            if v71 {
                let line_v72: Rc<str> = string_concat(&["[tibia-gauge] ", &*parity_v70]);
                write_log_line_6(line_v72)
            };
            let line_v73: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: death"); } LIT.with(|lit| lit.clone()) };
            write_log_line_6(line_v73);
            let v74: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
            let v75: bool = g_game[v74]();
            if v75 {
                let v76: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("safeLogout"); } LIT.with(|lit| lit.clone()) };
                g_game[v76]();
                ()
            };
            let v77: Rc<dyn Fn() -> ()> = closure3();
            scheduleEvent(v77, 2000i32);
            US1::US1_None
        } else {
            let v79: i32 = forget_dead_16(&t_v3);
            let t_v80: i32 = t_v8.wrapping_add(v79);
            let y_v81: i64 = (0i32 as i64);
            let y_v82: i64 = (4i32 as i64);
            let current_v83: u64 = SPIRAL_NATIVE_RNG.load(std::sync::atomic::Ordering::Relaxed);
            let v84: bool = current_v83 == 0u64;
            let v99: u64 = if v84 {
                let mut hasher_v85: std::collections::hash_map::DefaultHasher = std::hash::BuildHasher::build_hasher(&std::collections::hash_map::RandomState::new());
                let v87: bool = true; // 1;
                let mut hasher_v85 = hasher_v85;
                let mut v89: std::time::SystemTime = std::time::SystemTime::now();
                let mut v90: std::time::Duration = v89.duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
                let v91: u64 = v90.as_secs();
                let v92: u64 = v91.wrapping_mul(1000000000u64);
                let v93: u32 = v90.subsec_nanos();
                let v94: u64 = (v93 as u64);
                let ns_v95: u64 = v92.wrapping_add(v94);
                std::hash::Hasher::write_u64(&mut hasher_v85, ns_v95);
                let a_v96: u64 = std::hash::Hasher::finish(&hasher_v85);
                std::hash::Hasher::write_u64(&mut hasher_v85, a_v96);
                let b_v97: u64 = std::hash::Hasher::finish(&hasher_v85);
                let v98: u64 = a_v96 | 1u64;
                v98
            } else {
                current_v83
            };
            let v100: u64 = v99.wrapping_shl((13i32) as u32);
            let x_v101: u64 = v99 ^ v100;
            let v102: u64 = x_v101.wrapping_shr((7i32) as u32);
            let x_v103: u64 = x_v101 ^ v102;
            let v104: u64 = x_v103.wrapping_shl((17i32) as u32);
            let next_v105: u64 = x_v103 ^ v104;
            SPIRAL_NATIVE_RNG.store(next_v105, std::sync::atomic::Ordering::Relaxed);
            let span_v106: i64 = y_v82.wrapping_sub(y_v81);
            let v107: bool = span_v106 <= 0i64;
            let backend_v112: i64 = if v107 {
                y_v81
            } else {
                let v108: u64 = (span_v106 as u64);
                let backend_v109: u64 = next_v105.wrapping_rem(v108);
                let y_v110: i64 = (backend_v109 as i64);
                let v111: i64 = y_v81.wrapping_add(y_v110);
                v111
            };
            let x_v113: i32 = ((backend_v112) as i32);
            let v114: bool = x_v113 == 0i32;
            let v123: US2 = if v114 {
                US2::US2_Drink
            } else {
                let v116: bool = x_v113 == 1i32;
                if v116 {
                    US2::US2_Engage
                } else {
                    let v118: bool = x_v113 == 2i32;
                    if v118 {
                        US2::US2_StepSomewhere
                    } else {
                        US2::US2_Stand
                    }
                }
            };
            let (mut x_v339, mut x_v340, mut x_v341, mut x_v342, mut x_v343, mut x_v344, mut x_v345, mut x_v346, mut x_v347, mut v348): (i32, i32, i32, i32, i32, i32, i32, i32, i32, i32) = match v123 {
                US2::US2_Drink => {
                    let v124: i32 = g_clock.millis();
                    let v125: i32 = v1.borrow().l0;
                    let at_v126: i32 = v124.wrapping_sub(v125);
                    let mut drunk: bool = g_game.useInventoryItemWith(266i32, g_game.getLocalPlayer()) ~= false;
                    if drunk {
                        let b_v128: Rc<str> = format_real_8(health);
                        let b_v131: Rc<str> = format_real_8(at_v126);
                        let line_v133: Rc<str> = string_concat(&["[tibia-gauge] heal (potion) at health ", &*b_v128, " t=", &*b_v131]);
                        write_log_line_6(line_v133)
                    } else {
                        let b_v134: Rc<str> = format_real_8(health);
                        let line_v136: Rc<str> = string_concat(&["[tibia-gauge] heal dropped by the action throttle at health ", &*b_v134]);
                        write_log_line_6(line_v136)
                    };
                    if drunk {
                        let v137: i32 = t_v5.wrapping_add(1i32);
                        (t_v28, v137, t_v6, t_v7, t_v80, t_v9, t_v10, t_v11, t_v30, v13)
                    } else {
                        (t_v28, t_v5, t_v6, t_v7, t_v80, t_v9, t_v10, t_v11, t_v30, v13)
                    }
                }
                US2::US2_Engage => {
                    let v148: any = g_game.getLocalPlayer():getPosition();
                    let here_v149: i32 = v148.x;
                    let here_v150: i32 = v148.y;
                    let here_v151: i32 = v148.z;
                    let mut people: any = g_map.getSpectators({ x = here_v149, y = here_v150, z = here_v151 }, false);
                    let v153: i32 = #(people.clone());
                    let mut index: i32 = 1i32;
                    let mut best: US3 = US3::US3_None;
                    let v156: US3 = scan_21(here_v149, here_v150, here_v151, people.clone(), v153, index, best);
                    match v156 {
                        US3::US3_None => {
                            (t_v28, t_v5, t_v6, t_v7, t_v80, t_v9, t_v10, t_v11, t_v30, v13)
                        }
                        US3::US3_Some(n_v157, _) => {
                            let n_v157: i32 = n_v157;
                            let mut c: any = (people)[n_v157];
                            let mut on: bool = true;
                            chasing_10(on);
                            let v161: any = g_game.getAttackingCreature();
                            let v162: bool = (v161) == (c.clone());
                            let v163: bool = v162 == false;
                            if v163 {
                                g_game.attack(c.clone());
                                remember_23(&t_v3, c.clone());
                                let name_v164: Rc<str> = (c.clone()):getName();
                                let v166: any = (c):getPosition();
                                let x_v167: i32 = v166.x;
                                let x_v168: i32 = v166.y;
                                let x_v169: i32 = v166.z;
                                let b_v170: Rc<str> = format_real_8(x_v167);
                                let b_v173: Rc<str> = format_real_8(x_v168);
                                let b_v176: Rc<str> = format_real_8(x_v169);
                                let b_v180: Rc<str> = format_real_8(here_v149);
                                let b_v183: Rc<str> = format_real_8(here_v150);
                                let b_v186: Rc<str> = format_real_8(here_v151);
                                let b_v191: Rc<str> = format_real_8(health);
                                let line_v193: Rc<str> = string_concat(&["[tibia-gauge] strike ", &*name_v164, " at ", &*b_v170, ",", &*b_v173, ",", &*b_v176, " from ", &*b_v180, ",", &*b_v183, ",", &*b_v186, " health ", &*b_v191]);
                                write_log_line_6(line_v193)
                            };
                            let v194: i32 = t_v6.wrapping_add(1i32);
                            (t_v28, t_v5, v194, t_v7, t_v80, t_v9, t_v10, t_v11, t_v30, v13)
                        }
                    }
                }
                US2::US2_Stand => {
                    let v308: i32 = t_v7.wrapping_add(1i32);
                    (t_v28, t_v5, t_v6, v308, t_v80, t_v9, t_v10, t_v11, t_v30, v13)
                }
                US2::US2_StepSomewhere => {
                    let v215: bool = now >= v13;
                    let v218: bool = if v215 {
                        let v216: bool = g_game.getLocalPlayer():isWalking();
                        let v217: bool = v216 == false;
                        v217
                    } else {
                        false
                    };
                    if v218 {
                        let y_v219: i64 = (1i32 as i64);
                        let y_v220: i64 = (9i32 as i64);
                        let current_v221: u64 = SPIRAL_NATIVE_RNG.load(std::sync::atomic::Ordering::Relaxed);
                        let v222: bool = current_v221 == 0u64;
                        let v237: u64 = if v222 {
                            let mut hasher_v223: std::collections::hash_map::DefaultHasher = std::hash::BuildHasher::build_hasher(&std::collections::hash_map::RandomState::new());
                            let v225: bool = true; // 1;
                            let mut hasher_v223 = hasher_v223;
                            let mut v227: std::time::SystemTime = std::time::SystemTime::now();
                            let mut v228: std::time::Duration = v227.duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
                            let v229: u64 = v228.as_secs();
                            let v230: u64 = v229.wrapping_mul(1000000000u64);
                            let v231: u32 = v228.subsec_nanos();
                            let v232: u64 = (v231 as u64);
                            let ns_v233: u64 = v230.wrapping_add(v232);
                            std::hash::Hasher::write_u64(&mut hasher_v223, ns_v233);
                            let a_v234: u64 = std::hash::Hasher::finish(&hasher_v223);
                            std::hash::Hasher::write_u64(&mut hasher_v223, a_v234);
                            let b_v235: u64 = std::hash::Hasher::finish(&hasher_v223);
                            let v236: u64 = a_v234 | 1u64;
                            v236
                        } else {
                            current_v221
                        };
                        let v238: u64 = v237.wrapping_shl((13i32) as u32);
                        let x_v239: u64 = v237 ^ v238;
                        let v240: u64 = x_v239.wrapping_shr((7i32) as u32);
                        let x_v241: u64 = x_v239 ^ v240;
                        let v242: u64 = x_v241.wrapping_shl((17i32) as u32);
                        let next_v243: u64 = x_v241 ^ v242;
                        SPIRAL_NATIVE_RNG.store(next_v243, std::sync::atomic::Ordering::Relaxed);
                        let span_v244: i64 = y_v220.wrapping_sub(y_v219);
                        let v245: bool = span_v244 <= 0i64;
                        let backend_v250: i64 = if v245 {
                            y_v219
                        } else {
                            let v246: u64 = (span_v244 as u64);
                            let backend_v247: u64 = next_v243.wrapping_rem(v246);
                            let y_v248: i64 = (backend_v247 as i64);
                            let v249: i64 = y_v219.wrapping_add(y_v248);
                            v249
                        };
                        let x_v251: i32 = ((backend_v250) as i32);
                        let v252: bool = x_v251 == 1i32;
                        let v254: bool = if v252 {
                            true
                        } else {
                            let v253: bool = x_v251 == 2i32;
                            v253
                        };
                        let (mut h_v279, mut h_v280, mut h_v281): (i32, i32, bool) = if v254 {
                            let (mut v255, mut v256, mut v257): (i32, i32, bool) = if v252 {
                                (0i32, -1i32, false)
                            } else {
                                (1i32, 0i32, false)
                            };
                            (v255, v256, v257)
                        } else {
                            let v258: bool = x_v251 == 3i32;
                            let v260: bool = if v258 {
                                true
                            } else {
                                let v259: bool = x_v251 == 4i32;
                                v259
                            };
                            let (mut v276, mut v277, mut v278): (i32, i32, bool) = if v260 {
                                let (mut v261, mut v262, mut v263): (i32, i32, bool) = if v258 {
                                    (0i32, 1i32, false)
                                } else {
                                    (-1i32, 0i32, false)
                                };
                                (v261, v262, v263)
                            } else {
                                let v264: bool = x_v251 == 5i32;
                                let (mut v273, mut v274, mut v275): (i32, i32, bool) = if v264 {
                                    (1i32, -1i32, true)
                                } else {
                                    let v265: bool = x_v251 == 6i32;
                                    let (mut v270, mut v271, mut v272): (i32, i32, bool) = if v265 {
                                        (1i32, 1i32, true)
                                    } else {
                                        let v266: bool = x_v251 == 7i32;
                                        let (mut v267, mut v268, mut v269): (i32, i32, bool) = if v266 {
                                            (-1i32, 1i32, true)
                                        } else {
                                            (-1i32, -1i32, true)
                                        };
                                        (v267, v268, v269)
                                    };
                                    (v270, v271, v272)
                                };
                                (v273, v274, v275)
                            };
                            (v276, v277, v278)
                        };
                        let v282: bool = step_25(h_v279, h_v280);
                        if v282 {
                            let v283: i32 = t_v9.wrapping_add(1i32);
                            let v284: i32 = if h_v281 {
                                3i32
                            } else {
                                1i32
                            };
                            let v285: i32 = 650i32.wrapping_mul(v284);
                            let v286: i32 = now.wrapping_add(v285);
                            (t_v28, t_v5, t_v6, t_v7, t_v80, v283, t_v10, t_v11, t_v30, v286)
                        } else {
                            let v287: i32 = t_v11.wrapping_add(1i32);
                            (t_v28, t_v5, t_v6, t_v7, t_v80, t_v9, t_v10, v287, t_v30, v13)
                        }
                    } else {
                        (t_v28, t_v5, t_v6, t_v7, t_v80, t_v9, t_v10, t_v11, t_v30, v13)
                    }
                }
            };
            let v349: i32 = x_v339.wrapping_rem(100i32);
            let v350: bool = v349 == 0i32;
            if v350 {
                let v351: any = g_game.getLocalPlayer():getPosition();
                let x_v352: i32 = v351.x;
                let x_v353: i32 = v351.y;
                let x_v354: i32 = v351.z;
                let b_v355: Rc<str> = format_real_8(x_v352);
                let b_v358: Rc<str> = format_real_8(x_v353);
                let b_v361: Rc<str> = format_real_8(x_v354);
                let x_v363: i32 = (function(p) return p[v26](p) end)(g_game.getLocalPlayer());
                let v364: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getExperience"); } LIT.with(|lit| lit.clone()) };
                let v365: i32 = (function(p) return p[v364](p) end)(g_game.getLocalPlayer());
                let x_v366: i32 = v365.wrapping_sub(v0);
                let b_v367: Rc<str> = format_real_8(x_v339);
                let b_v370: Rc<str> = format_real_8(x_v340);
                let b_v373: Rc<str> = format_real_8(x_v341);
                let b_v376: Rc<str> = format_real_8(x_v342);
                let b_v378: Rc<str> = format_real_8(x_v344);
                let b_v381: Rc<str> = format_real_8(x_v345);
                let b_v384: Rc<str> = format_real_8(x_v346);
                let b_v387: Rc<str> = format_real_8(x_v343);
                let b_v390: Rc<str> = format_real_8(x_v363);
                let b_v393: Rc<str> = format_real_8(x_v347);
                let b_v396: Rc<str> = format_real_8(x_v366);
                let line_v401: Rc<str> = string_concat(&["[tibia-gauge] ticks ", &*b_v367, " heals ", &*b_v370, " strikes ", &*b_v373, " holds ", &*b_v376, " retreats ", &*b_v378, " cornered ", &*b_v381, " throttled ", &*b_v384, " kills ", &*b_v387, " health ", &*b_v390, " lowest ", &*b_v393, " experience +", &*b_v396, " player at ", &*b_v355, ",", &*b_v358, ",", &*b_v361]);
                write_log_line_6(line_v401)
            };
            US1::US1_Some(x_v339, x_v340, x_v341, x_v342, x_v343, x_v344, x_v345, x_v346, x_v347, v348)
        }
    };
    match v404 {
        US1::US1_None => {
            ()
        }
        US1::US1_Some(x_v405, x_v406, x_v407, x_v408, x_v409, x_v410, x_v411, x_v412, x_v413, v414) => {
            let x_v405: i32 = x_v405;
            let x_v406: i32 = x_v406;
            let x_v407: i32 = x_v407;
            let x_v408: i32 = x_v408;
            let x_v409: i32 = x_v409;
            let x_v410: i32 = x_v410;
            let x_v411: i32 = x_v411;
            let x_v412: i32 = x_v412;
            let x_v413: i32 = x_v413;
            let v414: i32 = v414;
            let v415: i32 = g_clock.millis();
            let v416: i32 = v1.borrow().l0;
            let v417: i32 = v415.wrapping_sub(v416);
            let name_v418: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_ARENA_RUN_MS"); } LIT.with(|lit| lit.clone()) };
            let mut fallback: i32 = 150000i32;
            let v420: i32 = env_i32_11(name_v418, fallback);
            let v421: bool = v417 > v420;
            if v421 {
                let v422: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getHealth"); } LIT.with(|lit| lit.clone()) };
                let x_v423: i32 = (function(p) return p[v422](p) end)(g_game.getLocalPlayer());
                let v424: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getExperience"); } LIT.with(|lit| lit.clone()) };
                let v425: i32 = (function(p) return p[v424](p) end)(g_game.getLocalPlayer());
                let x_v426: i32 = v425.wrapping_sub(v0);
                let b_v427: Rc<str> = format_real_8(x_v405);
                let b_v430: Rc<str> = format_real_8(x_v406);
                let b_v433: Rc<str> = format_real_8(x_v407);
                let b_v436: Rc<str> = format_real_8(x_v408);
                let b_v438: Rc<str> = format_real_8(x_v410);
                let b_v441: Rc<str> = format_real_8(x_v411);
                let b_v444: Rc<str> = format_real_8(x_v412);
                let b_v447: Rc<str> = format_real_8(x_v409);
                let b_v450: Rc<str> = format_real_8(x_v423);
                let b_v453: Rc<str> = format_real_8(x_v413);
                let b_v456: Rc<str> = format_real_8(x_v426);
                let line_v460: Rc<str> = string_concat(&["[tibia-gauge] end: ticks ", &*b_v427, " heals ", &*b_v430, " strikes ", &*b_v433, " holds ", &*b_v436, " retreats ", &*b_v438, " cornered ", &*b_v441, " throttled ", &*b_v444, " kills ", &*b_v447, " health ", &*b_v450, " lowest ", &*b_v453, " experience +", &*b_v456]);
                write_log_line_6(line_v460);
                let parity_v461: Rc<str> = parity_summary_15();
                let v462: bool = &*parity_v461 != "";
                if v462 {
                    let line_v463: Rc<str> = string_concat(&["[tibia-gauge] ", &*parity_v461]);
                    write_log_line_6(line_v463)
                };
                let line_v464: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: run complete"); } LIT.with(|lit| lit.clone()) };
                write_log_line_6(line_v464);
                let v465: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
                let v466: bool = g_game[v465]();
                if v466 {
                    let v467: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("safeLogout"); } LIT.with(|lit| lit.clone()) };
                    g_game[v467]();
                    ()
                };
                let v468: Rc<dyn Fn() -> ()> = closure3();
                scheduleEvent(v468, 2000i32);
                ()
            } else {
                let v469: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getExperience"); } LIT.with(|lit| lit.clone()) };
                let v470: i32 = (function(p) return p[v469.clone()](p) end)(g_game.getLocalPlayer());
                let v471: i32 = v470.wrapping_sub(v0);
                let v472: bool = v471 >= v2;
                if v472 {
                    let v473: i32 = g_clock.millis();
                    let v474: i32 = v1.borrow().l0;
                    let at_v475: i32 = v473.wrapping_sub(v474);
                    let b_v476: Rc<str> = format_real_8(at_v475);
                    let line_v479: Rc<str> = string_concat(&["[tibia-gauge] cleared at ", &*b_v476, " ms"]);
                    write_log_line_6(line_v479);
                    let v480: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getHealth"); } LIT.with(|lit| lit.clone()) };
                    let x_v481: i32 = (function(p) return p[v480](p) end)(g_game.getLocalPlayer());
                    let v482: i32 = (function(p) return p[v469](p) end)(g_game.getLocalPlayer());
                    let x_v483: i32 = v482.wrapping_sub(v0);
                    let b_v484: Rc<str> = format_real_8(x_v405);
                    let b_v487: Rc<str> = format_real_8(x_v406);
                    let b_v490: Rc<str> = format_real_8(x_v407);
                    let b_v493: Rc<str> = format_real_8(x_v408);
                    let b_v495: Rc<str> = format_real_8(x_v410);
                    let b_v498: Rc<str> = format_real_8(x_v411);
                    let b_v501: Rc<str> = format_real_8(x_v412);
                    let b_v504: Rc<str> = format_real_8(x_v409);
                    let b_v507: Rc<str> = format_real_8(x_v481);
                    let b_v510: Rc<str> = format_real_8(x_v413);
                    let b_v513: Rc<str> = format_real_8(x_v483);
                    let line_v517: Rc<str> = string_concat(&["[tibia-gauge] cleared: ticks ", &*b_v484, " heals ", &*b_v487, " strikes ", &*b_v490, " holds ", &*b_v493, " retreats ", &*b_v495, " cornered ", &*b_v498, " throttled ", &*b_v501, " kills ", &*b_v504, " health ", &*b_v507, " lowest ", &*b_v510, " experience +", &*b_v513]);
                    write_log_line_6(line_v517);
                    let parity_v518: Rc<str> = parity_summary_15();
                    let v519: bool = &*parity_v518 != "";
                    if v519 {
                        let line_v520: Rc<str> = string_concat(&["[tibia-gauge] ", &*parity_v518]);
                        write_log_line_6(line_v520)
                    };
                    let line_v521: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: cleared"); } LIT.with(|lit| lit.clone()) };
                    write_log_line_6(line_v521);
                    let v522: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
                    let v523: bool = g_game[v522]();
                    if v523 {
                        let v524: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("safeLogout"); } LIT.with(|lit| lit.clone()) };
                        g_game[v524]();
                        ()
                    };
                    let v525: Rc<dyn Fn() -> ()> = closure3();
                    scheduleEvent(v525, 2000i32);
                    ()
                } else {
                    let v526: Rc<dyn Fn() -> ()> = closure10(v0, v1, v2, t_v3, v414, x_v405, x_v406, x_v407, x_v408, x_v409, x_v410, x_v411, x_v412, x_v413);
                    scheduleEvent(v526, 100i32);
                    ()
                }
            }
        }
    }
}
fn closure8(mut v0: Rc<RefCell<Mut0>>, mut v1: Rc<RefCell<Mut1>>, mut v2: i32) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        let v3: any = g_game.getLocalPlayer():getPosition();
        let v4: i32 = v3.x;
        let v5: i32 = v3.y;
        let mut v6: i32 = v3.z;
        let v7: Rc<str> = format_real_8(v4);
        let v10: Rc<str> = format_real_8(v5);
        let v13: Rc<str> = format_real_8(v6);
        let v17: i32 = 100i32;
        let v18: Rc<str> = format_real_8(v17);
        let v21: Rc<str> = string_concat(&["[tibia-gauge] random control starts at ", &*v7, ",", &*v10, ",", &*v13, " (drink, engage, random step or stand, equal odds every ", &*v18, " ms)"]);
        write_log_line_6(v21);
        let v22: i32 = g_clock.millis();
        v0.borrow_mut().l0 = v22;
        let v23: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_ARENA_FULL_EXPERIENCE"); } LIT.with(|lit| lit.clone()) };
        let v24: i32 = 90i32;
        let v25: i32 = env_i32_11(v23, v24);
        let v26: i32 = 0i32;
        let v27: i32 = 0i32;
        let v28: i32 = 0i32;
        let v29: i32 = 0i32;
        let v30: i32 = 0i32;
        let v31: i32 = 0i32;
        let v32: i32 = 0i32;
        let v33: i32 = 0i32;
        let v34: i32 = 999i32;
        let v35: i32 = 0i32;
        ticked_13(v2, v0.clone(), v25, v1.clone(), v26, v27, v28, v29, v30, v31, v32, v33, v34, v35)
    })
}
fn closure7(mut v0: Rc<RefCell<Mut0>>, mut v1: Rc<RefCell<Mut1>>) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        let v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getExperience"); } LIT.with(|lit| lit.clone()) };
        let v3: i32 = (function(p) return p[v2](p) end)(g_game.getLocalPlayer());
        let v4: bool = false;
        chasing_10(v4);
        g_game.setFightMode(FightBalanced);
        let v5: Rc<dyn Fn() -> ()> = closure8(v0.clone(), v1.clone(), v3);
        scheduleEvent(v5, 1000i32);
        ()
    })
}
fn closure6(mut v0: Rc<RefCell<Mut0>>, mut v1: Rc<RefCell<Mut1>>) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        let v2: Rc<str> = g_game.getLocalPlayer():getName();
        let v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getHealth"); } LIT.with(|lit| lit.clone()) };
        let v4: i32 = (function(p) return p[v3](p) end)(g_game.getLocalPlayer());
        let v5: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getMana"); } LIT.with(|lit| lit.clone()) };
        let mut v6: i32 = (function(p) return p[v5](p) end)(g_game.getLocalPlayer());
        let v9: Rc<str> = format_real_8(v4);
        let v12: Rc<str> = format_real_8(v6);
        let v14: Rc<str> = string_concat(&["[tibia-gauge] in game as ", &*v2, " health ", &*v9, " mana ", &*v12]);
        write_log_line_6(v14);
        let v15: Rc<dyn Fn() -> ()> = closure7(v0.clone(), v1.clone());
        scheduleEvent(v15, 1500i32);
        ()
    })
}
fn closure11(mut v0: Rc<str>, mut v1: Rc<str>, mut v2: Rc<RefCell<Mut0>>, mut v3: Rc<RefCell<Mut1>>, mut v4: Rc<RefCell<Mut0>>, mut v5: Rc<RefCell<Mut1>>) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        poll_4(v0.clone(), v1.clone(), v2.clone(), v3.clone(), v4.clone(), v5.clone())
    })
}
fn poll_4(mut path: Rc<str>, mut v1: Rc<str>, mut typed_v2: Rc<RefCell<Mut0>>, mut typed_v3: Rc<RefCell<Mut1>>, mut v4: Rc<RefCell<Mut0>>, mut v5: Rc<RefCell<Mut1>>) -> () {
    let mut v6: bool = &*path == "";
    let v8: bool = if v6 {
        true
    } else {
        file_exists_5(path.clone())
    };
    if v8 {
        g_game.setClientVersion(1511);
        g_game.setProtocolVersion(g_game.getClientProtocolVersion(1511));
        g_game.chooseRsa("127.0.0.1");
        let v9: Rc<dyn Fn(any) -> ()> = typed_c2();
        let v10: any = function(message) (v9)(message) end;
        let v11: Rc<dyn Fn(any) -> Rc<dyn Fn(any) -> ()>> = typed_c4(typed_v2, typed_v3);
        let v12: any = function(mode, text) (v11)(mode)(text) end;
        let v13: Rc<dyn Fn() -> ()> = closure6(v4, v5);
        connect(g_game, { onGameStart = v13, onLoginError = v10, onTextMessage = v12 });
        let v14: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("@god"); } LIT.with(|lit| lit.clone()) };
        let v15: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("@god\ngod"); } LIT.with(|lit| lit.clone()) };
        g_game.loginWorld(v14, "god", "OTServBR-Global", "127.0.0.1", 7172, v1, "", v15);
        ()
    } else {
        let v16: Rc<dyn Fn() -> ()> = closure11(path, v1, typed_v2, typed_v3, v4, v5);
        scheduleEvent(v16, 50i32);
        ()
    }
}
fn closure1(mut v0: Rc<str>, mut v1: Rc<RefCell<Mut0>>, mut v2: Rc<RefCell<Mut1>>, mut v3: Rc<RefCell<Mut0>>, mut v4: Rc<RefCell<Mut1>>) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        let v5: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_LOGIN_WAIT"); } LIT.with(|lit| lit.clone()) };
        let mut v6: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
        let v7: Rc<str> = env_text_0(v5, v6);
        poll_4(v7, v0.clone(), v1.clone(), v2.clone(), v3.clone(), v4.clone())
    })
}
fn closure12() -> Rc<dyn Fn() -> ()> {
    thread_local!{ static CLOSURE: Rc<dyn Fn() -> ()> = Rc::new(move || -> () {
        let mut v0: Rc<str> = parity_summary_15();
        let v1: bool = &*v0 != "";
        if v1 {
            let v2: Rc<str> = string_concat(&["[tibia-gauge] ", &*v0]);
            write_log_line_6(v2)
        };
        let v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: timeout"); } LIT.with(|lit| lit.clone()) };
        write_log_line_6(v3);
        let v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
        let v5: bool = g_game[v4]();
        if v5 {
            let mut v6: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("safeLogout"); } LIT.with(|lit| lit.clone()) };
            g_game[v6]();
            ()
        };
        let v7: Rc<dyn Fn() -> ()> = closure3();
        scheduleEvent(v7, 2000i32);
        ()
    }); } CLOSURE.with(|closure| closure.clone())
}
fn spiral_main() -> i32 {
    math.randomseed(os.time());
    let r_v0: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    let v1: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let r_v2: Rc<RefCell<Mut1>> = Rc::new(RefCell::new(Mut1 { l0: v1 }));
    let mut name: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_ARENA_CHARACTER"); } LIT.with(|lit| lit.clone()) };
    let mut fallback: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Knight Sample"); } LIT.with(|lit| lit.clone()) };
    let mut a: Rc<str> = env_text_0(name.clone(), fallback.clone());
    let mut character_key: Rc<str> = string_concat(&[&*a, "_1511"]);
    disable_client_bot_2(character_key);
    let v7: Rc<str> = env_text_0(name, fallback);
    let mut var: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_GAUGE_HIDDEN"); } LIT.with(|lit| lit.clone()) };
    let v9: Rc<str> = get_environment_variable_1(var);
    let v10: bool = &*v9 == "1";
    if v10 {
        g_window.move({ x = -32000, y = -32000 });
        g_window.hide();
        ()
    };
    mute_3();
    let v11: Rc<dyn Fn() -> ()> = closure0();
    scheduleEvent(v11.clone(), 200i32);
    scheduleEvent(v11, 1000i32);
    let v12: Rc<dyn Fn() -> ()> = closure1(v7, r_v0.clone(), r_v2.clone(), r_v0, r_v2);
    scheduleEvent(v12, 3000i32);
    let v13: Rc<dyn Fn() -> ()> = closure12();
    scheduleEvent(v13, 200000i32);
    0i32
}
fn main() { #[cfg(target_arch = "wasm32")] { spiral_main(); return; }
    let main = std::thread::Builder::new().stack_size(1 << 30).spawn(spiral_main).unwrap();
    std::process::exit(match main.join() { Ok(code) => code, Err(_) => 1 });
}
