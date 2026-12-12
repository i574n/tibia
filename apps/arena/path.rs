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
    US0_Some(i32, i32, i32),
    US0_None,
}
#[derive(Clone)]
enum US1 {
    US1_Some(i32, i32),
    US1_None,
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
        let v6: bool = g_game[v5]();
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
fn closure5(mut v0: any) -> Rc<dyn Fn(any) -> ()> {
    Rc::new(move |mut v1: any| -> () {
        let v2: Rc<str> = tostring(v0.clone());
        let v3: Rc<str> = tostring(v1);
        let v7: Rc<str> = string_concat(&["[tibia-gauge] server text [", &*v2, "]: ", &*v3]);
        write_log_line_6(v7)
    })
}
fn typed_c4() -> Rc<dyn Fn(any) -> Rc<dyn Fn(any) -> ()>> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(any) -> Rc<dyn Fn(any) -> ()>> = Rc::new(move |mut v0: any| -> Rc<dyn Fn(any) -> ()> {
        closure5(v0)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn method9(mut v0: &Rc<RefCell<Mut1>>, mut x: Rc<str>) -> () {
    let mut s: Rc<str> = v0.borrow().l0.clone();
    let v3: Rc<str> = string_concat(&[&*s, &*x]);
    v0.borrow_mut().l0 = v3;
    ()
}
fn format_real_8(mut x: i32) -> Rc<str> {
    let v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
    let mut result: Rc<RefCell<Mut1>> = Rc::new(RefCell::new(Mut1 { l0: v1 }));
    let s_v3: Rc<str> = Rc::<str>::from(format!("{}", x));
    method9(&result, s_v3);
    let v4: Rc<str> = result.borrow().l0.clone();
    v4
}
fn player_present_11() -> bool {
    let mut v0: bool = g_game.getLocalPlayer() ~= nil;
    if v0 {
        let v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
        let v2: bool = g_game[v1]();
        v2
    } else {
        false
    }
}
fn live_monster_13(mut v0: any) -> bool {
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
fn scan_12(mut v0: i32, mut v1: i32, mut v2: i32, mut v3: any, mut v4: i32, mut v5: i32, mut v6: US1) -> US1 {
    loop {
        let v7: bool = v5 > v4;
        if v7 {
            return v6;
        } else {
            let mut index: i32 = v5.wrapping_add(1i32);
            let mut c: any = (v3)[v5];
            let v10: bool = live_monster_13(c.clone());
            let mut best: US1 = if v10 {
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
                    US1::US1_None => {
                        let v28: bool = v24 < 999i32;
                        v28
                    }
                    US1::US1_Some(_, b_v26) => {
                        let b_v26: i32 = *b_v26;
                        let v27: bool = v24 < b_v26;
                        v27
                    }
                };
                if v30 {
                    US1::US1_Some(v5, v24)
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
fn closure8(mut v0: Rc<RefCell<Mut0>>, mut v1: i32, mut v2: US0, mut v3: i32) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        go_10(v0.clone(), v1, v2.clone(), v3)
    })
}
fn go_10(mut v0: Rc<RefCell<Mut0>>, mut v1: i32, mut v2: US0, mut v3: i32) -> () {
    let v4: bool = player_present_11();
    let v5: bool = v4 == false;
    if v5 {
        let v6: i32 = v0.borrow().l0;
        let v7: bool = v6 == 0i32;
        if v7 {
            v0.borrow_mut().l0 = 1i32;
            let line_v8: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: offline"); } LIT.with(|lit| lit.clone()) };
            write_log_line_6(line_v8);
            let v9: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
            let v10: bool = g_game[v9]();
            if v10 {
                let v11: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("safeLogout"); } LIT.with(|lit| lit.clone()) };
                g_game[v11]();
                ()
            };
            let v12: Rc<dyn Fn() -> ()> = closure3();
            scheduleEvent(v12, 2000i32);
            ()
        }
    } else {
        let v13: i32 = g_clock.millis();
        let x_v14: i32 = v13.wrapping_sub(v1);
        let v15: any = g_game.getLocalPlayer():getPosition();
        let here_v16: i32 = v15.x;
        let here_v17: i32 = v15.y;
        let here_v18: i32 = v15.z;
        let mut people: any = g_map.getSpectators({ x = here_v16, y = here_v17, z = here_v18 }, false);
        let v20: i32 = #(people.clone());
        let mut index: i32 = 1i32;
        let mut best: US1 = US1::US1_None;
        let v23: US1 = scan_12(here_v16, here_v17, here_v18, people.clone(), v20, index, best);
        let (mut v68, mut v69, mut x_v70): (bool, US0, i32) = match v23 {
            US1::US1_None => {
                (false, v2, v3)
            }
            US1::US1_Some(n_v24, n_v25) => {
                let n_v24: i32 = n_v24;
                let n_v25: i32 = n_v25;
                let v26: bool = n_v25 <= 1i32;
                let v27: any = (people)[n_v24];
                let v28: any = (v27):getPosition();
                let x_v29: i32 = v28.x;
                let x_v30: i32 = v28.y;
                let x_v31: i32 = v28.z;
                let (mut v42, mut x_v43): (bool, i32) = match &v2 {
                    US0::US0_None => {
                        (true, v3)
                    }
                    US0::US0_Some(l_v32, l_v33, _) => {
                        let l_v32: i32 = *l_v32;
                        let l_v33: i32 = *l_v33;
                        let v35: bool = x_v29 != l_v32;
                        let mut moved: bool = if v35 {
                            true
                        } else {
                            let v36: bool = x_v30 != l_v33;
                            v36
                        };
                        let v39: i32 = if moved {
                            let v38: i32 = v3.wrapping_add(1i32);
                            v38
                        } else {
                            v3
                        };
                        (moved, v39)
                    }
                };
                if v42 {
                    let b_v44: Rc<str> = format_real_8(x_v29);
                    let b_v47: Rc<str> = format_real_8(x_v30);
                    let b_v50: Rc<str> = format_real_8(x_v31);
                    let b_v52: Rc<str> = format_real_8(x_v14);
                    let b_v57: Rc<str> = format_real_8(n_v25);
                    let b_v60: Rc<str> = format_real_8(x_v43);
                    let line_v62: Rc<str> = string_concat(&["[tibia-gauge] path t=", &*b_v52, " ms monster at ", &*b_v44, ",", &*b_v47, ",", &*b_v50, " distance ", &*b_v57, " step ", &*b_v60]);
                    write_log_line_6(line_v62)
                };
                let v64: US0 = if v42 {
                    US0::US0_Some(x_v29, x_v30, x_v31)
                } else {
                    v2
                };
                (v26, v64, x_v43)
            }
        };
        let v110: bool = if v68 {
            let b_v71: Rc<str> = format_real_8(here_v16);
            let b_v74: Rc<str> = format_real_8(here_v17);
            let b_v77: Rc<str> = format_real_8(here_v18);
            let b_v79: Rc<str> = format_real_8(x_v14);
            let b_v82: Rc<str> = format_real_8(x_v70);
            let line_v86: Rc<str> = string_concat(&["[tibia-gauge] arrived at ", &*b_v79, " ms after ", &*b_v82, " steps, knight at ", &*b_v71, ",", &*b_v74, ",", &*b_v77]);
            write_log_line_6(line_v86);
            let v87: i32 = v0.borrow().l0;
            let v88: bool = v87 == 0i32;
            if v88 {
                v0.borrow_mut().l0 = 1i32;
                let line_v89: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: arrived"); } LIT.with(|lit| lit.clone()) };
                write_log_line_6(line_v89);
                let v90: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
                let v91: bool = g_game[v90]();
                if v91 {
                    let v92: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("safeLogout"); } LIT.with(|lit| lit.clone()) };
                    g_game[v92]();
                    ()
                };
                let v93: Rc<dyn Fn() -> ()> = closure3();
                scheduleEvent(v93, 2000i32);
                ()
            };
            true
        } else {
            let v94: bool = x_v14 > 30000i32;
            if v94 {
                let b_v95: Rc<str> = format_real_8(x_v14);
                let b_v98: Rc<str> = format_real_8(x_v70);
                let line_v101: Rc<str> = string_concat(&["[tibia-gauge] not arrived after ", &*b_v95, " ms, ", &*b_v98, " steps"]);
                write_log_line_6(line_v101);
                let v102: i32 = v0.borrow().l0;
                let v103: bool = v102 == 0i32;
                if v103 {
                    v0.borrow_mut().l0 = 1i32;
                    let line_v104: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: not arrived"); } LIT.with(|lit| lit.clone()) };
                    write_log_line_6(line_v104);
                    let v105: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
                    let v106: bool = g_game[v105]();
                    if v106 {
                        let v107: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("safeLogout"); } LIT.with(|lit| lit.clone()) };
                        g_game[v107]();
                        ()
                    };
                    let v108: Rc<dyn Fn() -> ()> = closure3();
                    scheduleEvent(v108, 2000i32);
                    ()
                };
                true
            } else {
                false
            }
        };
        let v111: bool = v110 == false;
        if v111 {
            let v112: Rc<dyn Fn() -> ()> = closure8(v0, v1, v69, x_v70);
            scheduleEvent(v112, 50i32);
            ()
        }
    }
}
fn closure7(mut v0: Rc<RefCell<Mut0>>) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        let v1: Rc<str> = g_game.getLocalPlayer():getName();
        let v2: any = g_game.getLocalPlayer():getPosition();
        let v3: i32 = v2.x;
        let v4: i32 = v2.y;
        let v5: i32 = v2.z;
        let v6: Rc<str> = format_real_8(v3);
        let v9: Rc<str> = format_real_8(v4);
        let v12: Rc<str> = format_real_8(v5);
        let v18: Rc<str> = string_concat(&["[tibia-gauge] in game as ", &*v1, " at ", &*v6, ",", &*v9, ",", &*v12, " (path check, standing, no attack)"]);
        write_log_line_6(v18);
        let v19: i32 = g_clock.millis();
        let v20: US0 = US0::US0_None;
        let v21: i32 = 0i32;
        go_10(v0.clone(), v19, v20, v21)
    })
}
fn ready_c6(mut v0: Rc<RefCell<Mut0>>) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        let v1: Rc<dyn Fn() -> ()> = closure7(v0.clone());
        scheduleEvent(v1, 1500i32);
        ()
    })
}
fn closure9(mut v0: Rc<str>, mut v1: Rc<str>, mut v2: Rc<RefCell<Mut0>>) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        poll_4(v0.clone(), v1.clone(), v2.clone())
    })
}
fn poll_4(mut path: Rc<str>, mut v1: Rc<str>, mut v2: Rc<RefCell<Mut0>>) -> () {
    let v3: bool = &*path == "";
    let v5: bool = if v3 {
        true
    } else {
        file_exists_5(path.clone())
    };
    if v5 {
        g_game.setClientVersion(1511);
        g_game.setProtocolVersion(g_game.getClientProtocolVersion(1511));
        g_game.chooseRsa("127.0.0.1");
        let v6: Rc<dyn Fn(any) -> ()> = typed_c2();
        let v7: any = function(message) (v6)(message) end;
        let v8: Rc<dyn Fn(any) -> Rc<dyn Fn(any) -> ()>> = typed_c4();
        let v9: any = function(mode, text) (v8)(mode)(text) end;
        let v10: Rc<dyn Fn() -> ()> = ready_c6(v2);
        connect(g_game, { onGameStart = v10, onLoginError = v7, onTextMessage = v9 });
        let v11: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("@god"); } LIT.with(|lit| lit.clone()) };
        let v12: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("@god\ngod"); } LIT.with(|lit| lit.clone()) };
        g_game.loginWorld(v11, "god", "OTServBR-Global", "127.0.0.1", 7172, v1, "", v12);
        ()
    } else {
        let v13: Rc<dyn Fn() -> ()> = closure9(path, v1, v2);
        scheduleEvent(v13, 50i32);
        ()
    }
}
fn closure1(mut v0: Rc<str>, mut v1: Rc<RefCell<Mut0>>) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        let v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_LOGIN_WAIT"); } LIT.with(|lit| lit.clone()) };
        let v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
        let v4: Rc<str> = env_text_0(v2, v3);
        poll_4(v4, v0.clone(), v1.clone())
    })
}
fn closure10(mut v0: Rc<RefCell<Mut0>>) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        let v1: i32 = v0.borrow().l0;
        let v2: bool = v1 == 0i32;
        if v2 {
            v0.borrow_mut().l0 = 1i32;
            let v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: timeout"); } LIT.with(|lit| lit.clone()) };
            write_log_line_6(v3);
            let v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
            let v5: bool = g_game[v4]();
            if v5 {
                let v6: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("safeLogout"); } LIT.with(|lit| lit.clone()) };
                g_game[v6]();
                ()
            };
            let v7: Rc<dyn Fn() -> ()> = closure3();
            scheduleEvent(v7, 2000i32);
            ()
        }
    })
}
fn spiral_main() -> i32 {
    let mut done: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    let mut name: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_ARENA_CHARACTER"); } LIT.with(|lit| lit.clone()) };
    let mut fallback: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Knight Sample"); } LIT.with(|lit| lit.clone()) };
    let mut a: Rc<str> = env_text_0(name.clone(), fallback.clone());
    let mut character_key: Rc<str> = string_concat(&[&*a, "_1511"]);
    disable_client_bot_2(character_key);
    let v5: Rc<str> = env_text_0(name, fallback);
    let mut var: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_GAUGE_HIDDEN"); } LIT.with(|lit| lit.clone()) };
    let v7: Rc<str> = get_environment_variable_1(var);
    let v8: bool = &*v7 == "1";
    if v8 {
        g_window.move({ x = -32000, y = -32000 });
        g_window.hide();
        ()
    };
    mute_3();
    let v9: Rc<dyn Fn() -> ()> = closure0();
    scheduleEvent(v9.clone(), 200i32);
    scheduleEvent(v9, 1000i32);
    let v10: Rc<dyn Fn() -> ()> = closure1(v5, done.clone());
    scheduleEvent(v10, 3000i32);
    let v11: Rc<dyn Fn() -> ()> = closure10(done);
    scheduleEvent(v11, 60000i32);
    0i32
}
fn main() { #[cfg(target_arch = "wasm32")] { spiral_main(); return; }
    let main = std::thread::Builder::new().stack_size(1 << 30).spawn(spiral_main).unwrap();
    std::process::exit(match main.join() { Ok(code) => code, Err(_) => 1 });
}
