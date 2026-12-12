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
struct Mut0 { l0: Rc<str> }
#[derive(Clone)]
enum US0 {
    US0_Free,
    US0_Ramp,
    US0_Occupied,
    US0_Blocked,
    US0_Unknown,
}
fn get_environment_variable_0(mut x: Rc<str>) -> Rc<str> {
    let v1: Rc<str> = Rc::<str>::from(std::env::var(&*x).unwrap_or_default());
    v1
}
fn env_text_1(mut var: Rc<str>, mut v1: Rc<str>) -> Rc<str> {
    let mut value: Rc<str> = get_environment_variable_0(var);
    let v3: bool = &*value == "";
    if v3 {
        v1
    } else {
        value
    }
}
fn mute_2() -> () {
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
        let v1: Rc<str> = get_environment_variable_0(v0);
        let v2: bool = &*v1 == "1";
        if v2 {
            g_window.move({ x = -32000, y = -32000 });
            g_window.hide();
            ()
        };
        mute_2()
    }); } CLOSURE.with(|closure| closure.clone())
}
fn file_exists_4(mut backend_v0: Rc<str>) -> bool {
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
fn log_flush_6() -> () {
    let mut a: Rc<str> = table.concat(TibiaGaugeLog, string.char(10));
    let mut joined: Rc<str> = string_concat(&[&*a, "\n"]);
    g_resources.writeFileContents("/tibia-gauge.log", joined);
    ()
}
fn write_log_line_5(mut v0: Rc<str>) -> () {
    let v1: bool = TibiaGaugeLog == nil;
    if v1 {
        TibiaGaugeLog = {};
        ()
    };
    table.insert(TibiaGaugeLog, v0.clone());
    g_logger.info(v0);
    log_flush_6()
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
        write_log_line_5(v3);
        let v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: game login error"); } LIT.with(|lit| lit.clone()) };
        write_log_line_5(v4);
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
fn closure5(mut v0: any) -> Rc<dyn Fn(any) -> ()> {
    Rc::new(move |mut v1: any| -> () {
        let v2: Rc<str> = tostring(v0.clone());
        let v3: Rc<str> = tostring(v1);
        ()
    })
}
fn typed_c4() -> Rc<dyn Fn(any) -> Rc<dyn Fn(any) -> ()>> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(any) -> Rc<dyn Fn(any) -> ()>> = Rc::new(move |mut v0: any| -> Rc<dyn Fn(any) -> ()> {
        closure5(v0)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn method8(mut v0: &Rc<RefCell<Mut0>>, mut x: Rc<str>) -> () {
    let mut s: Rc<str> = v0.borrow().l0.clone();
    let v3: Rc<str> = string_concat(&[&*s, &*x]);
    v0.borrow_mut().l0 = v3;
    ()
}
fn format_real_7(mut x: i32) -> Rc<str> {
    let v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
    let mut result: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: v1 }));
    let s_v3: Rc<str> = Rc::<str>::from(format!("{}", x));
    method8(&result, s_v3);
    let v4: Rc<str> = result.borrow().l0.clone();
    v4
}
fn closure8(mut v0: i32, mut v1: Rc<str>, mut v2: i32) -> Rc<dyn Fn(Rc<str>) -> Rc<str>> {
    Rc::new(move |mut v3: Rc<str>| -> Rc<str> {
        let v4: bool = v2 >= v0;
        if v4 {
            v3
        } else {
            let v5: i32 = v2.wrapping_add(1i32);
            let mut v6: Rc<dyn Fn(Rc<str>) -> Rc<str>> = method10(v0, v1.clone(), v5);
            let v7: Rc<str> = string_concat(&[&*v3, &*v1]);
            v6(v7)
        }
    })
}
fn method10(mut v0: i32, mut v1: Rc<str>, mut v2: i32) -> Rc<dyn Fn(Rc<str>) -> Rc<str>> {
    closure8(v0, v1, v2)
}
fn walk_footing_14(mut v0: bool) -> US0 {
    if v0 {
        US0::US0_Ramp
    } else {
        US0::US0_Free
    }
}
fn footing_of_13(mut v0: bool, mut v1: bool, mut floor_change: bool, mut v3: bool) -> US0 {
    let v4: bool = v0 == false;
    if v4 {
        US0::US0_Unknown
    } else {
        if v1 {
            walk_footing_14(floor_change)
        } else {
            if v3 {
                US0::US0_Occupied
            } else {
                US0::US0_Blocked
            }
        }
    }
}
fn footing_at_12(mut v0: i32, mut v1: i32, mut v2: i32) -> US0 {
    let mut tile: any = g_map.getTile({ x = v0, y = v1, z = v2 });
    let v4: bool = (tile.clone()) ~= nil;
    if v4 {
        let mut present: bool = true;
        let mut walkable: bool = (tile.clone()):isWalkable();
        let mut floor_change: bool = (tile.clone()):hasFloorChange();
        let mut through_creatures: bool = (tile):isWalkable(true);
        footing_of_13(present, walkable, floor_change, through_creatures)
    } else {
        US0::US0_Unknown
    }
}
fn cells_11(mut v0: bool, mut v1: i32, mut v2: i32, mut s_v3: i32, mut v4: i32, mut v5: i32, mut v6: i32, mut a: Rc<str>) -> Rc<str> {
    loop {
        let v8: bool = v6 > v4;
        if v8 {
            return a;
        } else {
            let mut dx: i32 = v6.wrapping_add(1i32);
            let v10: bool = v6 == 0i32;
            let v12: bool = if v10 {
                let v11: bool = v5 == 0i32;
                v11
            } else {
                false
            };
            let mut b: Rc<str> = if v12 {
                let v13: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("K"); } LIT.with(|lit| lit.clone()) };
                v13
            } else {
                let s_v14: i32 = v1.wrapping_add(v6);
                let s_v15: i32 = v2.wrapping_add(v5);
                let v16: US0 = footing_at_12(s_v14, s_v15, s_v3);
                match v16 {
                    US0::US0_Blocked => {
                        let v20: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("#"); } LIT.with(|lit| lit.clone()) };
                        v20
                    }
                    US0::US0_Unknown => {
                        if v0 {
                            let mut v17: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("?"); } LIT.with(|lit| lit.clone()) };
                            v17
                        } else {
                            let v18: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("#"); } LIT.with(|lit| lit.clone()) };
                            v18
                        }
                    }
                    _ => {
                        let v21: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("."); } LIT.with(|lit| lit.clone()) };
                        v21
                    }
                }
            };
            let mut row: Rc<str> = string_concat(&[&*a, &*b]);
            (v6, a) = (dx, row);
            continue;
        }
    }
}
fn rows_from_9(mut marks_unloaded: bool, mut centre_v1: i32, mut centre_v2: i32, mut centre_v3: i32, mut radius: i32, mut x_v5: i32) -> () {
    loop {
        let mut v6: bool = x_v5 <= radius;
        if v6 {
            let v7: bool = x_v5 >= 0i32;
            let a_v10: Rc<str> = if v7 {
                let v8: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("+"); } LIT.with(|lit| lit.clone()) };
                v8
            } else {
                let v9: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                v9
            };
            let b_v11: Rc<str> = format_real_7(x_v5);
            let b_v12: Rc<str> = string_concat(&[&*a_v10, &*b_v11]);
            let v13: Rc<str> = Rc::<str>::from(((b' ') as char).to_string());
            let v14: i32 = (b_v12.clone().len() as i32);
            let v15: i32 = 3i32.wrapping_sub(v14);
            let x_v16: i32 = 0i32;
            let mut v17: Rc<dyn Fn(Rc<str>) -> Rc<str>> = method10(v15, v13, x_v16);
            let mut row: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
            let mut padding: Rc<str> = v17(row.clone());
            let mut dx: i32 = radius.wrapping_neg();
            let b_v23: Rc<str> = cells_11(marks_unloaded, centre_v1, centre_v2, centre_v3, radius, x_v5, dx, row);
            let mut line: Rc<str> = string_concat(&["[tibia-gauge] ", &*padding, &*b_v12, " ", &*b_v23]);
            write_log_line_5(line);
            let mut dy: i32 = x_v5.wrapping_add(1i32);
            x_v5 = dy;
            continue;
        }
        return ();
    }
}
fn closure7(mut v0: i32, mut v1: bool) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        let v2: any = g_game.getLocalPlayer():getPosition();
        let v3: i32 = v2.x;
        let v4: i32 = v2.y;
        let v5: i32 = v2.z;
        let mut v6: Rc<str> = format_real_7(v3);
        let v9: Rc<str> = format_real_7(v4);
        let v12: Rc<str> = format_real_7(v5);
        let v14: Rc<str> = string_concat(&["scan around ", &*v6, ",", &*v9, ",", &*v12]);
        let mut v17: Rc<str> = if v1 {
            let v15: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" (# wall or blocked, . walkable, ? not loaded by the client, K knight)"); } LIT.with(|lit| lit.clone()) };
            v15
        } else {
            let v16: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" (# wall or blocked, . walkable, K knight)"); } LIT.with(|lit| lit.clone()) };
            v16
        };
        let v19: Rc<str> = string_concat(&["[tibia-gauge] ", &*v14, &*v17]);
        write_log_line_5(v19);
        let v20: i32 = v0.wrapping_neg();
        rows_from_9(v1, v3, v4, v5, v0, v20);
        let v21: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: scanned"); } LIT.with(|lit| lit.clone()) };
        write_log_line_5(v21);
        let v22: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
        let v23: bool = g_game[v22]();
        if v23 {
            let v24: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("safeLogout"); } LIT.with(|lit| lit.clone()) };
            g_game[v24]();
            ()
        };
        let v25: Rc<dyn Fn() -> ()> = closure3();
        scheduleEvent(v25, 2000i32);
        ()
    })
}
fn closure6(mut v0: i32, mut v1: bool) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        let v2: Rc<dyn Fn() -> ()> = closure7(v0, v1);
        scheduleEvent(v2, 2500i32);
        ()
    })
}
fn closure9(mut v0: Rc<str>, mut v1: Rc<str>, mut v2: i32, mut v3: bool) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        poll_3(v0.clone(), v1.clone(), v2, v3)
    })
}
fn poll_3(mut path: Rc<str>, mut v1: Rc<str>, mut v2: i32, mut v3: bool) -> () {
    let v4: bool = &*path == "";
    let mut v6: bool = if v4 {
        true
    } else {
        file_exists_4(path.clone())
    };
    if v6 {
        g_game.setClientVersion(1511);
        g_game.setProtocolVersion(g_game.getClientProtocolVersion(1511));
        g_game.chooseRsa("127.0.0.1");
        let v7: Rc<dyn Fn(any) -> ()> = typed_c2();
        let v8: any = function(message) (v7)(message) end;
        let v9: Rc<dyn Fn(any) -> Rc<dyn Fn(any) -> ()>> = typed_c4();
        let v10: any = function(mode, text) (v9)(mode)(text) end;
        let v11: Rc<dyn Fn() -> ()> = closure6(v2, v3);
        connect(g_game, { onGameStart = v11, onLoginError = v8, onTextMessage = v10 });
        let v12: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("@god"); } LIT.with(|lit| lit.clone()) };
        let v13: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("@god\ngod"); } LIT.with(|lit| lit.clone()) };
        g_game.loginWorld(v12, "god", "OTServBR-Global", "127.0.0.1", 7172, v1, "", v13);
        ()
    } else {
        let v14: Rc<dyn Fn() -> ()> = closure9(path, v1, v2, v3);
        scheduleEvent(v14, 50i32);
        ()
    }
}
fn closure1(mut v0: Rc<str>, mut v1: i32, mut v2: bool) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        let v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_LOGIN_WAIT"); } LIT.with(|lit| lit.clone()) };
        let v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
        let v5: Rc<str> = env_text_1(v3, v4);
        poll_3(v5, v0.clone(), v1, v2)
    })
}
fn closure10() -> Rc<dyn Fn() -> ()> {
    thread_local!{ static CLOSURE: Rc<dyn Fn() -> ()> = Rc::new(move || -> () {
        let mut v0: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: timeout"); } LIT.with(|lit| lit.clone()) };
        write_log_line_5(v0);
        let v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
        let v2: bool = g_game[v1]();
        if v2 {
            let v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("safeLogout"); } LIT.with(|lit| lit.clone()) };
            g_game[v3]();
            ()
        };
        let v4: Rc<dyn Fn() -> ()> = closure3();
        scheduleEvent(v4, 2000i32);
        ()
    }); } CLOSURE.with(|closure| closure.clone())
}
fn spiral_main() -> i32 {
    let mut radius: i32 = 12i32;
    let var_v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_SCAN_MARKS_UNLOADED"); } LIT.with(|lit| lit.clone()) };
    let v2: Rc<str> = get_environment_variable_0(var_v1);
    let mut marks_unloaded: bool = &*v2 == "1";
    let mut name: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_ARENA_CHARACTER"); } LIT.with(|lit| lit.clone()) };
    let mut fallback: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Knight Sample"); } LIT.with(|lit| lit.clone()) };
    let mut v6: Rc<str> = env_text_1(name, fallback);
    let var_v7: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_GAUGE_HIDDEN"); } LIT.with(|lit| lit.clone()) };
    let v8: Rc<str> = get_environment_variable_0(var_v7);
    let v9: bool = &*v8 == "1";
    if v9 {
        g_window.move({ x = -32000, y = -32000 });
        g_window.hide();
        ()
    };
    mute_2();
    let v10: Rc<dyn Fn() -> ()> = closure0();
    scheduleEvent(v10.clone(), 200i32);
    scheduleEvent(v10, 1000i32);
    let v11: Rc<dyn Fn() -> ()> = closure1(v6, radius, marks_unloaded);
    scheduleEvent(v11, 3000i32);
    let v12: Rc<dyn Fn() -> ()> = closure10();
    scheduleEvent(v12, 40000i32);
    0i32
}
fn main() { #[cfg(target_arch = "wasm32")] { spiral_main(); return; }
    let main = std::thread::Builder::new().stack_size(1 << 30).spawn(spiral_main).unwrap();
    std::process::exit(match main.join() { Ok(code) => code, Err(_) => 1 });
}
