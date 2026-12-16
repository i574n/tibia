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
struct Mut0 { l0: i32, l1: Rc<UH0> }
#[derive(Clone)]
enum US0 {
    US0_Some(Rc<str>),
    US0_None,
}
struct Mut1 { l0: Rc<str> }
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
fn method2(mut v0: &Rc<RefCell<Mut0>>) -> bool {
    let v1: i32 = v0.borrow().l0;
    let mut v2: bool = v1 > 0i32;
    v2
}
fn method3(mut v0: Rc<UH0>, mut v1: i32) -> i32 {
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
fn method4(mut v0: &Rc<RefCell<Vec<Rc<str>>>>, mut v1: Rc<UH0>, mut v2: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH0::UH0_Cons(v3, v4) => {
                let v3: Rc<str> = v3;
                let v4: Rc<UH0> = v4;
                v0.borrow_mut()[v2 as usize] = v3;
                let mut s: i32 = v2.wrapping_add(1i32);
                (v1, v2) = (v4, s);
                continue;
            }
            UH0::UH0_Nil => {
                return v2;
            }
        }
    }
}
fn mute_5() -> () {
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
        let mut v2: bool = &*v1 == "1";
        if v2 {
            g_window.move({ x = -32000, y = -32000 });
            g_window.hide();
            ()
        };
        mute_5()
    }); } CLOSURE.with(|closure| closure.clone())
}
fn file_exists_7(mut backend_v0: Rc<str>) -> bool {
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
fn log_flush_9() -> () {
    let mut a: Rc<str> = table.concat(TibiaGaugeLog, string.char(10));
    let mut joined: Rc<str> = string_concat(&[&*a, "\n"]);
    g_resources.writeFileContents("/tibia-gauge.log", joined);
    ()
}
fn write_log_line_8(mut v0: Rc<str>) -> () {
    let v1: bool = TibiaGaugeLog == nil;
    if v1 {
        TibiaGaugeLog = {};
        ()
    };
    table.insert(TibiaGaugeLog, v0.clone());
    g_logger.info(v0);
    log_flush_9()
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
        write_log_line_8(v3);
        let v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: game login error"); } LIT.with(|lit| lit.clone()) };
        write_log_line_8(v4);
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
        let mut v2: Rc<str> = tostring(v0.clone());
        let v3: Rc<str> = tostring(v1);
        let v5: Rc<str> = string_concat(&["[tibia-gauge] server text: ", &*v3]);
        write_log_line_8(v5)
    })
}
fn typed_c4() -> Rc<dyn Fn(any) -> Rc<dyn Fn(any) -> ()>> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(any) -> Rc<dyn Fn(any) -> ()>> = Rc::new(move |mut v0: any| -> Rc<dyn Fn(any) -> ()> {
        closure5(v0)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn method11(mut v0: &Rc<RefCell<Mut1>>, mut x: Rc<str>) -> () {
    let mut s: Rc<str> = v0.borrow().l0.clone();
    let v3: Rc<str> = string_concat(&[&*s, &*x]);
    v0.borrow_mut().l0 = v3;
    ()
}
fn format_real_10(mut x: i32) -> Rc<str> {
    let v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
    let mut result: Rc<RefCell<Mut1>> = Rc::new(RefCell::new(Mut1 { l0: v1 }));
    let s_v3: Rc<str> = Rc::<str>::from(format!("{}", x));
    method11(&result, s_v3);
    let v4: Rc<str> = result.borrow().l0.clone();
    v4
}
fn closure8(mut v0: Rc<str>) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        let v1: Rc<str> = string_concat(&["/m ", &*v0]);
        g_game.talk(v1);
        ()
    })
}
fn schedule_12(mut backend_v0: &Rc<RefCell<Vec<Rc<str>>>>, mut v1: i32, mut v2: i32) -> () {
    loop {
        let v3: bool = v2 <= v1;
        if v3 {
            let backend_v4: i32 = v2.wrapping_sub(1i32);
            let mut order: Rc<str> = backend_v0.borrow()[backend_v4 as usize].clone();
            let v6: i32 = 500i32.wrapping_mul(backend_v4);
            let v7: i32 = 1200i32.wrapping_add(v6);
            let v8: Rc<dyn Fn() -> ()> = closure8(order);
            scheduleEvent(v8, v7);
            let mut index: i32 = v2.wrapping_add(1i32);
            v2 = index;
            continue;
        }
        return ();
    }
}
fn creatures_from_13(mut people: any, mut size: i32, mut v2: i32) -> () {
    loop {
        let v3: bool = v2 <= size;
        if v3 {
            let v4: any = (people)[v2];
            let mut name: Rc<str> = (v4.clone()):getName();
            let v6: bool = (v4.clone()):isMonster();
            let mut monster: Rc<str> = if v6 {
                let v7: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("true"); } LIT.with(|lit| lit.clone()) };
                v7
            } else {
                let v8: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("false"); } LIT.with(|lit| lit.clone()) };
                v8
            };
            let v14: any = (v4):getPosition();
            let x_v15: i32 = v14.x;
            let x_v16: i32 = v14.y;
            let x_v17: i32 = v14.z;
            let b_v18: Rc<str> = format_real_10(x_v15);
            let b_v21: Rc<str> = format_real_10(x_v16);
            let b_v24: Rc<str> = format_real_10(x_v17);
            let mut line: Rc<str> = string_concat(&["[tibia-gauge] sees ", &*name, " monster=", &*monster, " at ", &*b_v18, ",", &*b_v21, ",", &*b_v24]);
            write_log_line_8(line);
            let mut index: i32 = v2.wrapping_add(1i32);
            v2 = index;
            continue;
        }
        return ();
    }
}
fn closure9() -> Rc<dyn Fn() -> ()> {
    thread_local!{ static CLOSURE: Rc<dyn Fn() -> ()> = Rc::new(move || -> () {
        let mut v0: any = g_game.getLocalPlayer():getPosition();
        let v1: i32 = v0.x;
        let mut v2: i32 = v0.y;
        let v3: i32 = v0.z;
        let v4: any = g_map.getSpectators({ x = v1, y = v2, z = v3 }, false);
        let v5: i32 = #(v4.clone());
        let v6: i32 = 1i32;
        creatures_from_13(v4, v5, v6);
        let v7: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: summoned"); } LIT.with(|lit| lit.clone()) };
        write_log_line_8(v7);
        let v8: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
        let v9: bool = g_game[v8]();
        if v9 {
            let v10: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("safeLogout"); } LIT.with(|lit| lit.clone()) };
            g_game[v10]();
            ()
        };
        let v11: Rc<dyn Fn() -> ()> = closure3();
        scheduleEvent(v11, 2000i32);
        ()
    }); } CLOSURE.with(|closure| closure.clone())
}
fn closure7(mut v0: Rc<str>, mut v1: Rc<RefCell<Vec<Rc<str>>>>) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        let mut v2: any = g_game.getLocalPlayer():getPosition();
        let v3: i32 = v2.x;
        let v4: i32 = v2.y;
        let v5: i32 = v2.z;
        let v6: Rc<str> = format_real_10(v3);
        let v9: Rc<str> = format_real_10(v4);
        let v12: Rc<str> = format_real_10(v5);
        let v15: Rc<str> = string_concat(&["[tibia-gauge] at ", &*v6, ",", &*v9, ",", &*v12]);
        write_log_line_8(v15);
        let v17: Rc<str> = string_concat(&["/pos ", &*v0, ", 7"]);
        g_game.talk(v17);
        let v18: i32 = (v1.borrow().len() as i32);
        let v19: i32 = 1i32;
        schedule_12(&v1, v18, v19);
        let v20: Rc<dyn Fn() -> ()> = closure9();
        scheduleEvent(v20, 4000i32);
        ()
    })
}
fn closure6(mut v0: Rc<RefCell<Vec<Rc<str>>>>, mut v1: Rc<str>) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        let mut v2: Rc<str> = g_game.getLocalPlayer():getName();
        let v4: Rc<str> = string_concat(&["[tibia-gauge] in game as ", &*v2]);
        write_log_line_8(v4);
        let v5: Rc<dyn Fn() -> ()> = closure7(v1.clone(), v0.clone());
        scheduleEvent(v5, 1500i32);
        ()
    })
}
fn closure10(mut v0: Rc<str>, mut v1: Rc<RefCell<Vec<Rc<str>>>>, mut v2: Rc<str>) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        poll_6(v0.clone(), v1.clone(), v2.clone())
    })
}
fn poll_6(mut path: Rc<str>, mut v1: Rc<RefCell<Vec<Rc<str>>>>, mut v2: Rc<str>) -> () {
    let v3: bool = &*path == "";
    let v5: bool = if v3 {
        true
    } else {
        file_exists_7(path.clone())
    };
    if v5 {
        g_game.setClientVersion(1511);
        g_game.setProtocolVersion(g_game.getClientProtocolVersion(1511));
        g_game.chooseRsa("127.0.0.1");
        let v6: Rc<dyn Fn(any) -> ()> = typed_c2();
        let v7: any = function(message) (v6)(message) end;
        let v8: Rc<dyn Fn(any) -> Rc<dyn Fn(any) -> ()>> = typed_c4();
        let v9: any = function(mode, text) (v8)(mode)(text) end;
        let v10: Rc<dyn Fn() -> ()> = closure6(v1, v2);
        connect(g_game, { onGameStart = v10, onLoginError = v7, onTextMessage = v9 });
        let v11: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("@god"); } LIT.with(|lit| lit.clone()) };
        let v12: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("GOD"); } LIT.with(|lit| lit.clone()) };
        let v13: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("@god\ngod"); } LIT.with(|lit| lit.clone()) };
        g_game.loginWorld(v11, "god", "OTServBR-Global", "127.0.0.1", 7172, v12, "", v13);
        ()
    } else {
        let v14: Rc<dyn Fn() -> ()> = closure10(path, v1, v2);
        scheduleEvent(v14, 50i32);
        ()
    }
}
fn closure1(mut v0: Rc<RefCell<Vec<Rc<str>>>>, mut v1: Rc<str>) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        let mut v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_LOGIN_WAIT"); } LIT.with(|lit| lit.clone()) };
        let v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
        let v4: Rc<str> = env_text_0(v2, v3);
        poll_6(v4, v0.clone(), v1.clone())
    })
}
fn closure11() -> Rc<dyn Fn() -> ()> {
    thread_local!{ static CLOSURE: Rc<dyn Fn() -> ()> = Rc::new(move || -> () {
        let mut v0: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: timeout"); } LIT.with(|lit| lit.clone()) };
        write_log_line_8(v0);
        let v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
        let mut v2: bool = g_game[v1]();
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
    let name_v0: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_SUMMON_AT"); } LIT.with(|lit| lit.clone()) };
    let fallback_v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("1932, 1352"); } LIT.with(|lit| lit.clone()) };
    let mut v2: Rc<str> = env_text_0(name_v0, fallback_v1);
    let name_v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_SUMMON_ORDERS"); } LIT.with(|lit| lit.clone()) };
    let fallback_v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("green frog,3,,2"); } LIT.with(|lit| lit.clone()) };
    let backend_v5: Rc<str> = env_text_0(name_v3, fallback_v4);
    let mut separator: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(";"); } LIT.with(|lit| lit.clone()) };
    let v7: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(backend_v5.split(&*separator).map(|x| Rc::<str>::from(x)).collect::<Vec<Rc<str>>>()));
    let v8: i32 = (v7.borrow().len() as i32);
    let v9: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let mut s_v10: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: v8, l1: v9 }));
    while method2(&s_v10) {
        let v12: i32 = s_v10.borrow().l0;
        let i_v13: i32 = v12.wrapping_sub(1i32);
        let v14: Rc<UH0> = s_v10.borrow().l1.clone();
        let v15: Rc<str> = v7.borrow()[i_v13 as usize].clone();
        let v16: bool = &*v15 == "";
        let v19: US0 = if v16 {
            US0::US0_None
        } else {
            US0::US0_Some(v15)
        };
        let v23: Rc<UH0> = match v19 {
            US0::US0_None => {
                v14
            }
            US0::US0_Some(y) => {
                let mut y: Rc<str> = y;
                Rc::new(UH0::UH0_Cons(y, v14))
            }
        };
        s_v10.borrow_mut().l0 = i_v13;
        s_v10.borrow_mut().l1 = v23;
        ()
    };
    let v24: Rc<UH0> = s_v10.borrow().l1.clone();
    let s_v25: i32 = 0i32;
    let v26: i32 = method3(v24.clone(), s_v25);
    let mut out: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(vec![<Rc<str>>::default(); v26 as usize]));
    let s_v28: i32 = 0i32;
    let i_v29: i32 = method4(&out, v24, s_v28);
    let mut var: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_GAUGE_HIDDEN"); } LIT.with(|lit| lit.clone()) };
    let v31: Rc<str> = get_environment_variable_1(var);
    let v32: bool = &*v31 == "1";
    if v32 {
        g_window.move({ x = -32000, y = -32000 });
        g_window.hide();
        ()
    };
    mute_5();
    let v33: Rc<dyn Fn() -> ()> = closure0();
    scheduleEvent(v33.clone(), 200i32);
    scheduleEvent(v33, 1000i32);
    let v34: Rc<dyn Fn() -> ()> = closure1(out, v2);
    scheduleEvent(v34, 3000i32);
    let v35: Rc<dyn Fn() -> ()> = closure11();
    scheduleEvent(v35, 60000i32);
    0i32
}
fn main() { #[cfg(target_arch = "wasm32")] { spiral_main(); return; }
    let main = std::thread::Builder::new().stack_size(1 << 30).spawn(spiral_main).unwrap();
    std::process::exit(match main.join() { Ok(code) => code, Err(_) => 1 });
}
