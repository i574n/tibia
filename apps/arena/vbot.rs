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
struct Mut0 { l0: i32 }
struct Mut1 { l0: Rc<str> }
#[derive(Clone)]
enum US0 {
    US0_Some(i32),
    US0_None,
}
fn get_environment_variable_1(mut x: Rc<str>) -> Rc<str> {
    let v1: Rc<str> = Rc::<str>::from(std::env::var(&*x).unwrap_or_default());
    v1
}
fn env_text_0(mut var: Rc<str>, mut v1: Rc<str>) -> Rc<str> {
    let mut value: Rc<str> = get_environment_variable_1(var);
    let mut v3: bool = &*value == "";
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
        let mut v3: any = {};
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
        let mut v3: Rc<str> = string_concat(&["[tibia-gauge] game login error: ", &*v1]);
        write_log_line_6(v3);
        let mut v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: game login error"); } LIT.with(|lit| lit.clone()) };
        write_log_line_6(v4);
        let mut v5: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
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
fn method9(mut v0: &Rc<RefCell<Mut1>>, mut x: Rc<str>) -> () {
    let mut s: Rc<str> = v0.borrow().l0.clone();
    let mut v3: Rc<str> = string_concat(&[&*s, &*x]);
    v0.borrow_mut().l0 = v3;
    ()
}
fn format_real_8(mut x: i32) -> Rc<str> {
    let v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
    let mut result: Rc<RefCell<Mut1>> = Rc::new(RefCell::new(Mut1 { l0: v1 }));
    let s_v3: Rc<str> = Rc::<str>::from(format!("{}", x));
    method9(&result, s_v3);
    let mut v4: Rc<str> = result.borrow().l0.clone();
    v4
}
fn closure5(mut v0: Rc<RefCell<Mut0>>, mut v1: Rc<RefCell<Mut0>>, mut v2: any) -> Rc<dyn Fn(any) -> ()> {
    Rc::new(move |mut v3: any| -> () {
        let mut v4: Rc<str> = tostring(v2.clone());
        let mut v5: Rc<str> = tostring(v3);
        let mut v6: i32 = g_clock.millis();
        let v7: i32 = v1.borrow().l0;
        let v8: i32 = v6.wrapping_sub(v7);
        let v9: i32 = v0.borrow().l0;
        let v10: bool = v9 == 1i32;
        let v13: bool = if v10 {
            let v11: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("health potion"); } LIT.with(|lit| lit.clone()) };
            let v12: bool = v5.contains(&*v11);
            v12
        } else {
            false
        };
        if v13 {
            let v16: Rc<str> = format_real_8(v8);
            let v18: Rc<str> = string_concat(&["[tibia-gauge] server text after finish (potion not counted) [", &*v4, "] @t+", &*v16]);
            write_log_line_6(v18)
        } else {
            let v23: Rc<str> = format_real_8(v8);
            let v25: Rc<str> = string_concat(&["[tibia-gauge] server text [", &*v4, "]: ", &*v5, " @t+", &*v23]);
            write_log_line_6(v25)
        }
    })
}
fn typed_c4(mut v0: Rc<RefCell<Mut0>>, mut v1: Rc<RefCell<Mut0>>) -> Rc<dyn Fn(any) -> Rc<dyn Fn(any) -> ()>> {
    Rc::new(move |mut v2: any| -> Rc<dyn Fn(any) -> ()> {
        closure5(v0.clone(), v1.clone(), v2)
    })
}
fn enable_client_bot_10(mut v0: Rc<str>, mut v1: Rc<str>) -> () {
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
fn method12(mut v0: Option<i32>) -> Option<i32> {
    v0
}
fn closure8() -> Rc<dyn Fn((i32)) -> US0> {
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
    let mut v6: Rc<dyn Fn((i32)) -> US0> = closure8();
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
fn closure9(mut v0: i32, mut v1: i32, mut v2: i32, mut v3: Rc<RefCell<Mut0>>, mut v4: Rc<RefCell<Mut0>>, mut v5: Rc<RefCell<Mut0>>) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        go_13(v0, v1, v2, v3.clone(), v4.clone(), v5.clone())
    })
}
fn go_13(mut v0: i32, mut v1: i32, mut v2: i32, mut v3: Rc<RefCell<Mut0>>, mut v4: Rc<RefCell<Mut0>>, mut v5: Rc<RefCell<Mut0>>) -> () {
    let mut v6: i32 = v5.borrow().l0;
    let v7: bool = v6 == 0i32;
    let v9: bool = if v7 {
        player_present_14()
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
            let b_v27: Rc<str> = format_real_8(x_v15);
            let line_v30: Rc<str> = string_concat(&["[tibia-gauge] cleared at ", &*b_v27, " ms"]);
            write_log_line_6(line_v30);
            let b_v31: Rc<str> = format_real_8(x_v25);
            let b_v34: Rc<str> = format_real_8(health);
            let b_v37: Rc<str> = format_real_8(x_v26);
            let line_v39: Rc<str> = string_concat(&["[tibia-gauge] cleared: experience +", &*b_v31, " health ", &*b_v34, " lowest health ", &*b_v37]);
            write_log_line_6(line_v39);
            let v40: i32 = v5.borrow().l0;
            let v41: bool = v40 == 0i32;
            if v41 {
                v5.borrow_mut().l0 = 1i32;
                let mut parity: Rc<str> = parity_summary_15();
                let v43: bool = &*parity != "";
                if v43 {
                    let line_v44: Rc<str> = string_concat(&["[tibia-gauge] ", &*parity]);
                    write_log_line_6(line_v44)
                };
                let line_v45: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: cleared"); } LIT.with(|lit| lit.clone()) };
                write_log_line_6(line_v45);
                let v46: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
                let v47: bool = g_game[v46]();
                if v47 {
                    let v48: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("safeLogout"); } LIT.with(|lit| lit.clone()) };
                    g_game[v48]();
                    ()
                };
                let v49: Rc<dyn Fn() -> ()> = closure3();
                scheduleEvent(v49, 2000i32);
                ()
            };
            true
        } else {
            false
        };
        let v51: bool = v50 == false;
        if v51 {
            let v52: Rc<dyn Fn() -> ()> = closure9(v0, v1, v2, v3, v4, v5);
            scheduleEvent(v52, 100i32);
            ()
        }
    }
}
fn attacking_short_17() -> Rc<str> {
    let a_v0: any = g_game.getAttackingCreature();
    let v1: bool = (a_v0.clone()) ~= nil;
    if v1 {
        let a_v2: Rc<str> = (a_v0.clone()):getName();
        let mut x: i32 = (a_v0):getHealthPercent();
        let mut b: Rc<str> = format_real_8(x);
        let v7: Rc<str> = string_concat(&[&*a_v2, " ", &*b, "%"]);
        v7
    } else {
        let v8: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("nothing"); } LIT.with(|lit| lit.clone()) };
        v8
    }
}
fn closure10(mut v0: i32, mut v1: i32, mut v2: i32, mut v3: Rc<RefCell<Mut0>>, mut v4: Rc<RefCell<Mut0>>, mut v5: Rc<RefCell<Mut0>>) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        go_16(v0, v1, v2, v3.clone(), v4.clone(), v5.clone())
    })
}
fn go_16(mut v0: i32, mut v1: i32, mut v2: i32, mut v3: Rc<RefCell<Mut0>>, mut v4: Rc<RefCell<Mut0>>, mut v5: Rc<RefCell<Mut0>>) -> () {
    let mut v6: i32 = v5.borrow().l0;
    let v7: bool = v6 == 0i32;
    if v7 {
        let v8: bool = player_present_14();
        let v9: bool = v8 == false;
        if v9 {
            let v10: i32 = v5.borrow().l0;
            let v11: bool = v10 == 0i32;
            if v11 {
                v5.borrow_mut().l0 = 1i32;
                let parity_v12: Rc<str> = parity_summary_15();
                let v13: bool = &*parity_v12 != "";
                if v13 {
                    let line_v14: Rc<str> = string_concat(&["[tibia-gauge] ", &*parity_v12]);
                    write_log_line_6(line_v14)
                };
                let line_v15: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: offline"); } LIT.with(|lit| lit.clone()) };
                write_log_line_6(line_v15);
                let v16: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
                let v17: bool = g_game[v16]();
                if v17 {
                    let v18: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("safeLogout"); } LIT.with(|lit| lit.clone()) };
                    g_game[v18]();
                    ()
                };
                let v19: Rc<dyn Fn() -> ()> = closure3();
                scheduleEvent(v19, 2000i32);
                ()
            }
        } else {
            let v20: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getHealth"); } LIT.with(|lit| lit.clone()) };
            let mut health: i32 = (function(p) return p[v20](p) end)(g_game.getLocalPlayer());
            let v22: i32 = v3.borrow().l0;
            let v23: bool = health < v22;
            if v23 {
                v3.borrow_mut().l0 = health;
                ()
            };
            let v24: i32 = g_clock.millis();
            let mut elapsed: i32 = v24.wrapping_sub(v1);
            let v26: i32 = v4.borrow().l0;
            let v27: bool = v26 == 0i32;
            let v32: bool = if v27 {
                let v28: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getExperience"); } LIT.with(|lit| lit.clone()) };
                let v29: i32 = (function(p) return p[v28](p) end)(g_game.getLocalPlayer());
                let v30: i32 = v29.wrapping_sub(v0);
                let v31: bool = v30 >= v2;
                v31
            } else {
                false
            };
            let v60: bool = if v32 {
                v4.borrow_mut().l0 = 1i32;
                let v33: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getExperience"); } LIT.with(|lit| lit.clone()) };
                let v34: i32 = (function(p) return p[v33](p) end)(g_game.getLocalPlayer());
                let x_v35: i32 = v34.wrapping_sub(v0);
                let x_v36: i32 = v3.borrow().l0;
                let b_v37: Rc<str> = format_real_8(elapsed);
                let line_v40: Rc<str> = string_concat(&["[tibia-gauge] cleared at ", &*b_v37, " ms"]);
                write_log_line_6(line_v40);
                let b_v41: Rc<str> = format_real_8(x_v35);
                let b_v44: Rc<str> = format_real_8(health);
                let b_v47: Rc<str> = format_real_8(x_v36);
                let line_v49: Rc<str> = string_concat(&["[tibia-gauge] cleared: experience +", &*b_v41, " health ", &*b_v44, " lowest health ", &*b_v47]);
                write_log_line_6(line_v49);
                let v50: i32 = v5.borrow().l0;
                let v51: bool = v50 == 0i32;
                if v51 {
                    v5.borrow_mut().l0 = 1i32;
                    let parity_v52: Rc<str> = parity_summary_15();
                    let v53: bool = &*parity_v52 != "";
                    if v53 {
                        let line_v54: Rc<str> = string_concat(&["[tibia-gauge] ", &*parity_v52]);
                        write_log_line_6(line_v54)
                    };
                    let line_v55: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: cleared"); } LIT.with(|lit| lit.clone()) };
                    write_log_line_6(line_v55);
                    let v56: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
                    let v57: bool = g_game[v56]();
                    if v57 {
                        let v58: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("safeLogout"); } LIT.with(|lit| lit.clone()) };
                        g_game[v58]();
                        ()
                    };
                    let v59: Rc<dyn Fn() -> ()> = closure3();
                    scheduleEvent(v59, 2000i32);
                    ()
                };
                true
            } else {
                false
            };
            let v61: bool = v60 == false;
            if v61 {
                let v62: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getExperience"); } LIT.with(|lit| lit.clone()) };
                let v63: i32 = (function(p) return p[v62](p) end)(g_game.getLocalPlayer());
                let x_v64: i32 = v63.wrapping_sub(v0);
                let x_v65: i32 = v3.borrow().l0;
                let b_v66: Rc<str> = attacking_short_17();
                let v67: any = g_game.getLocalPlayer():getPosition();
                let x_v68: i32 = v67.x;
                let x_v69: i32 = v67.y;
                let x_v70: i32 = v67.z;
                let b_v71: Rc<str> = format_real_8(x_v68);
                let b_v74: Rc<str> = format_real_8(x_v69);
                let b_v77: Rc<str> = format_real_8(x_v70);
                let x_v79: i32 = elapsed.wrapping_div(1000i32);
                let b_v80: Rc<str> = format_real_8(x_v79);
                let b_v83: Rc<str> = format_real_8(x_v64);
                let b_v86: Rc<str> = format_real_8(health);
                let b_v89: Rc<str> = format_real_8(x_v65);
                let line_v95: Rc<str> = string_concat(&["[tibia-gauge] t=", &*b_v80, "s experience +", &*b_v83, " health ", &*b_v86, " lowest ", &*b_v89, " attacking ", &*b_v66, " at ", &*b_v71, ",", &*b_v74, ",", &*b_v77]);
                write_log_line_6(line_v95);
                let v96: bool = elapsed > 150000i32;
                if v96 {
                    let b_v97: Rc<str> = format_real_8(x_v64);
                    let b_v100: Rc<str> = format_real_8(x_v65);
                    let line_v102: Rc<str> = string_concat(&["[tibia-gauge] end: experience +", &*b_v97, " lowest health ", &*b_v100]);
                    write_log_line_6(line_v102);
                    let v103: i32 = v5.borrow().l0;
                    let v104: bool = v103 == 0i32;
                    if v104 {
                        v5.borrow_mut().l0 = 1i32;
                        let parity_v105: Rc<str> = parity_summary_15();
                        let v106: bool = &*parity_v105 != "";
                        if v106 {
                            let line_v107: Rc<str> = string_concat(&["[tibia-gauge] ", &*parity_v105]);
                            write_log_line_6(line_v107)
                        };
                        let line_v108: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: run complete"); } LIT.with(|lit| lit.clone()) };
                        write_log_line_6(line_v108);
                        let v109: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
                        let v110: bool = g_game[v109]();
                        if v110 {
                            let v111: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("safeLogout"); } LIT.with(|lit| lit.clone()) };
                            g_game[v111]();
                            ()
                        };
                        let v112: Rc<dyn Fn() -> ()> = closure3();
                        scheduleEvent(v112, 2000i32);
                        ()
                    }
                } else {
                    let v113: Rc<dyn Fn() -> ()> = closure10(v0, v1, v2, v3, v4, v5);
                    scheduleEvent(v113, 10000i32);
                    ()
                }
            }
        }
    }
}
fn closure7(mut v0: Rc<RefCell<Mut0>>, mut v1: Rc<RefCell<Mut0>>) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        g_game.setFightMode(FightBalanced);
        let v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_ARENA_CHARACTER"); } LIT.with(|lit| lit.clone()) };
        let mut v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Knight Sample"); } LIT.with(|lit| lit.clone()) };
        let mut v4: Rc<str> = env_text_0(v2, v3);
        let mut v5: Rc<str> = string_concat(&[&*v4, "_1511"]);
        let mut v6: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("vBot_4.8"); } LIT.with(|lit| lit.clone()) };
        enable_client_bot_10(v5, v6);
        modules.game_bot.refresh();
        let v7: i32 = g_clock.millis();
        let v8: i32 = v1.borrow().l0;
        let v9: i32 = v7.wrapping_sub(v8);
        let v10: Rc<str> = format_real_8(v9);
        let v12: Rc<str> = string_concat(&["[tibia-gauge] client bot starts @t+", &*v10]);
        write_log_line_6(v12);
        let v13: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getExperience"); } LIT.with(|lit| lit.clone()) };
        let v14: i32 = (function(p) return p[v13](p) end)(g_game.getLocalPlayer());
        let v15: i32 = g_clock.millis();
        let v16: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_ARENA_FULL_EXPERIENCE"); } LIT.with(|lit| lit.clone()) };
        let v17: i32 = 90i32;
        let v18: i32 = env_i32_11(v16, v17);
        let v19: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 999i32 }));
        let v20: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
        go_13(v14, v15, v18, v19.clone(), v20.clone(), v0.clone());
        go_16(v14, v15, v18, v19, v20, v0.clone())
    })
}
fn ready_c6(mut v0: Rc<RefCell<Mut0>>, mut v1: Rc<RefCell<Mut0>>) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        let v2: Rc<str> = g_game.getLocalPlayer():getName();
        let mut v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getHealth"); } LIT.with(|lit| lit.clone()) };
        let mut v4: i32 = (function(p) return p[v3](p) end)(g_game.getLocalPlayer());
        let v7: Rc<str> = format_real_8(v4);
        let v11: Rc<str> = string_concat(&["[tibia-gauge] in game as ", &*v2, " health ", &*v7, " (vBot_4.8 TargetBot arena config)"]);
        write_log_line_6(v11);
        let v12: i32 = g_clock.millis();
        v0.borrow_mut().l0 = v12;
        let v13: Rc<dyn Fn() -> ()> = closure7(v1.clone(), v0.clone());
        scheduleEvent(v13, 2500i32);
        ()
    })
}
fn closure11(mut v0: Rc<str>, mut v1: Rc<str>, mut v2: Rc<RefCell<Mut0>>, mut v3: Rc<RefCell<Mut0>>, mut v4: Rc<RefCell<Mut0>>, mut v5: Rc<RefCell<Mut0>>) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        poll_4(v0.clone(), v1.clone(), v2.clone(), v3.clone(), v4.clone(), v5.clone())
    })
}
fn poll_4(mut path: Rc<str>, mut v1: Rc<str>, mut typed_v2: Rc<RefCell<Mut0>>, mut typed_v3: Rc<RefCell<Mut0>>, mut v4: Rc<RefCell<Mut0>>, mut v5: Rc<RefCell<Mut0>>) -> () {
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
        let v13: Rc<dyn Fn() -> ()> = ready_c6(v4, v5);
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
fn closure1(mut v0: Rc<str>, mut v1: Rc<RefCell<Mut0>>, mut v2: Rc<RefCell<Mut0>>, mut v3: Rc<RefCell<Mut0>>, mut v4: Rc<RefCell<Mut0>>) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        let mut v5: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_LOGIN_WAIT"); } LIT.with(|lit| lit.clone()) };
        let mut v6: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
        let v7: Rc<str> = env_text_0(v5, v6);
        poll_4(v7, v0.clone(), v1.clone(), v2.clone(), v3.clone(), v4.clone())
    })
}
fn closure12(mut v0: Rc<RefCell<Mut0>>) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        let v1: i32 = v0.borrow().l0;
        let v2: bool = v1 == 0i32;
        if v2 {
            v0.borrow_mut().l0 = 1i32;
            let mut v3: Rc<str> = parity_summary_15();
            let mut v4: bool = &*v3 != "";
            if v4 {
                let mut v5: Rc<str> = string_concat(&["[tibia-gauge] ", &*v3]);
                write_log_line_6(v5)
            };
            let mut v6: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: timeout"); } LIT.with(|lit| lit.clone()) };
            write_log_line_6(v6);
            let v7: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
            let v8: bool = g_game[v7]();
            if v8 {
                let v9: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("safeLogout"); } LIT.with(|lit| lit.clone()) };
                g_game[v9]();
                ()
            };
            let v10: Rc<dyn Fn() -> ()> = closure3();
            scheduleEvent(v10, 2000i32);
            ()
        }
    })
}
fn spiral_main() -> i32 {
    let ready_v0: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    let ready_v1: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    let mut name: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_ARENA_CHARACTER"); } LIT.with(|lit| lit.clone()) };
    let mut fallback: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Knight Sample"); } LIT.with(|lit| lit.clone()) };
    let mut a: Rc<str> = env_text_0(name.clone(), fallback.clone());
    let mut character_key: Rc<str> = string_concat(&[&*a, "_1511"]);
    disable_client_bot_2(character_key);
    let mut v6: Rc<str> = env_text_0(name, fallback);
    let mut var: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_GAUGE_HIDDEN"); } LIT.with(|lit| lit.clone()) };
    let v8: Rc<str> = get_environment_variable_1(var);
    let v9: bool = &*v8 == "1";
    if v9 {
        g_window.move({ x = -32000, y = -32000 });
        g_window.hide();
        ()
    };
    mute_3();
    let v10: Rc<dyn Fn() -> ()> = closure0();
    scheduleEvent(v10.clone(), 200i32);
    scheduleEvent(v10, 1000i32);
    let v11: Rc<dyn Fn() -> ()> = closure1(v6, ready_v0.clone(), ready_v1.clone(), ready_v1, ready_v0.clone());
    scheduleEvent(v11, 3000i32);
    let v12: Rc<dyn Fn() -> ()> = closure12(ready_v0);
    scheduleEvent(v12, 200000i32);
    0i32
}
fn main() { #[cfg(target_arch = "wasm32")] { spiral_main(); return; }
    let main = std::thread::Builder::new().stack_size(1 << 30).spawn(spiral_main).unwrap();
    std::process::exit(match main.join() { Ok(code) => code, Err(_) => 1 });
}
