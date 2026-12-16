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
struct Mut1 { l0: bool }
struct Mut2 { l0: i32 }
struct Mut3 { l0: Rc<str> }
fn closure1(mut v0: any, mut v1: Rc<RefCell<Mut1>>) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        let mut v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
        let v3: bool = g_game[v2]();
        let v6: bool = if v3 {
            let v4: bool = v1.borrow().l0;
            let v5: bool = v4 == false;
            v5
        } else {
            false
        };
        if v6 {
            (v0)(South);
            v1.borrow_mut().l0 = true;
            let v7: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] parity: login protection ended for every competitor by one turn after login"); } LIT.with(|lit| lit.clone()) };
            g_logger.info(v7);
            ()
        }
    })
}
fn closure0(mut v0: any, mut v1: Rc<RefCell<Mut1>>) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        let mut v2: Rc<dyn Fn() -> ()> = closure1(v0.clone(), v1.clone());
        scheduleEvent(v2, 300i32);
        ()
    })
}
fn closure2(mut v0: Rc<RefCell<Mut0>>, mut v1: Rc<RefCell<Mut0>>, mut v2: Rc<RefCell<Mut0>>, mut v3: any) -> Rc<dyn Fn(any) -> bool> {
    Rc::new(move |mut v4: any| -> bool {
        let v5: i32 = g_clock.millis();
        let v6: i32 = v0.borrow().l0;
        let v7: i32 = v5.wrapping_sub(v6);
        let v8: bool = v7 < 250i32;
        let v13: bool = if v8 {
            let v9: i32 = v2.borrow().l0;
            let v10: i32 = v9.wrapping_add(1i32);
            v2.borrow_mut().l0 = v10;
            false
        } else {
            v0.borrow_mut().l0 = v5;
            let v11: i32 = v1.borrow().l0;
            let v12: i32 = v11.wrapping_add(1i32);
            v1.borrow_mut().l0 = v12;
            true
        };
        if v13 {
            (v3)(v4);
            true
        } else {
            false
        }
    })
}
fn closure3(mut v0: Rc<RefCell<Mut0>>, mut v1: Rc<RefCell<Mut0>>, mut v2: Rc<RefCell<Mut0>>, mut v3: any) -> Rc<dyn Fn(any, any, any) -> bool> {
    Rc::new(move |mut v4: any, mut v5: any, mut v6: any| -> bool {
        let v7: i32 = g_clock.millis();
        let v8: i32 = v0.borrow().l0;
        let v9: i32 = v7.wrapping_sub(v8);
        let v10: bool = v9 < 250i32;
        let v15: bool = if v10 {
            let v11: i32 = v2.borrow().l0;
            let v12: i32 = v11.wrapping_add(1i32);
            v2.borrow_mut().l0 = v12;
            false
        } else {
            v0.borrow_mut().l0 = v7;
            let v13: i32 = v1.borrow().l0;
            let v14: i32 = v13.wrapping_add(1i32);
            v1.borrow_mut().l0 = v14;
            true
        };
        if v15 {
            (v3)(v4, v5, v6);
            true
        } else {
            false
        }
    })
}
fn closure4(mut v0: Rc<RefCell<Mut0>>, mut v1: Rc<RefCell<Mut0>>, mut v2: Rc<RefCell<Mut0>>, mut v3: any) -> Rc<dyn Fn(any, any) -> bool> {
    Rc::new(move |mut v4: any, mut v5: any| -> bool {
        let v6: i32 = g_clock.millis();
        let v7: i32 = v0.borrow().l0;
        let v8: i32 = v6.wrapping_sub(v7);
        let v9: bool = v8 < 250i32;
        let v14: bool = if v9 {
            let v10: i32 = v2.borrow().l0;
            let v11: i32 = v10.wrapping_add(1i32);
            v2.borrow_mut().l0 = v11;
            false
        } else {
            v0.borrow_mut().l0 = v6;
            let v12: i32 = v1.borrow().l0;
            let v13: i32 = v12.wrapping_add(1i32);
            v1.borrow_mut().l0 = v13;
            true
        };
        if v14 {
            (v3)(v4, v5);
            true
        } else {
            false
        }
    })
}
fn closure5(mut v0: Rc<RefCell<Mut0>>, mut v1: Rc<RefCell<Mut0>>, mut v2: Rc<RefCell<Mut0>>, mut v3: any) -> Rc<dyn Fn() -> bool> {
    Rc::new(move || -> bool {
        let v4: i32 = g_clock.millis();
        let v5: i32 = v0.borrow().l0;
        let v6: i32 = v4.wrapping_sub(v5);
        let v7: bool = v6 < 250i32;
        let v12: bool = if v7 {
            let v8: i32 = v2.borrow().l0;
            let v9: i32 = v8.wrapping_add(1i32);
            v2.borrow_mut().l0 = v9;
            false
        } else {
            v0.borrow_mut().l0 = v4;
            let v10: i32 = v1.borrow().l0;
            let v11: i32 = v10.wrapping_add(1i32);
            v1.borrow_mut().l0 = v11;
            true
        };
        if v12 {
            (v3)();
            true
        } else {
            false
        }
    })
}
fn method0(mut v0: i32, mut v1: &Rc<RefCell<Mut2>>) -> bool {
    let mut v2: i32 = v1.borrow().l0;
    let v3: bool = v2 < v0;
    v3
}
fn closure6(mut v0: any) -> Rc<dyn Fn(any, bool) -> any> {
    Rc::new(move |mut v1: any, mut v2: bool| -> any {
        let v3: any = (v0)(v1, v2);
        let v4: any = g_game.getLocalPlayer();
        let v5: bool = (v4.clone()) ~= nil;
        let v6: bool = v5 == false;
        if v6 {
            v3
        } else {
            let v7: any = (v4):getPosition();
            let v8: bool = (v7.clone()) ~= nil;
            let v9: bool = v8 == false;
            if v9 {
                v3
            } else {
                let v10: any = {};
                let v11: i32 = (v7).x;
                let v12: i32 = (v7).y;
                let v13: i32 = (v7).z;
                let v14: i32 = #(v3.clone());
                let v15: i32 = v14.wrapping_add(1i32);
                let mut v16: Rc<RefCell<Mut2>> = Rc::new(RefCell::new(Mut2 { l0: 1i32 }));
                while method0(v15, &v16) {
                    let v18: i32 = v16.borrow().l0;
                    let v19: any = (v3)[v18];
                    let v20: any = (v19.clone()):getPosition();
                    let v21: bool = (v20.clone()) ~= nil;
                    if v21 {
                        let v22: i32 = (v20).x;
                        let v23: i32 = v22.wrapping_sub(v11);
                        let v24: bool = v23 <= 7i32;
                        let v27: bool = if v24 {
                            let v25: i32 = v11.wrapping_sub(v22);
                            let v26: bool = v25 <= 7i32;
                            v26
                        } else {
                            false
                        };
                        let v28: i32 = (v20).y;
                        let v29: i32 = v28.wrapping_sub(v12);
                        let v30: bool = v29 <= 5i32;
                        let v33: bool = if v30 {
                            let v31: i32 = v12.wrapping_sub(v28);
                            let v32: bool = v31 <= 5i32;
                            v32
                        } else {
                            false
                        };
                        let v34: i32 = (v20).z;
                        let v35: bool = v34 == v13;
                        let v36: bool = v35 && v27;
                        let v37: bool = v36 && v33;
                        if v37 {
                            table.insert(v10.clone(), v19);
                            ()
                        }
                    };
                    let v38: i32 = v18.wrapping_add(1i32);
                    v16.borrow_mut().l0 = v38;
                    ()
                };
                v10
            }
        }
    })
}
fn method2(mut v0: &Rc<RefCell<Mut3>>, mut x: Rc<str>) -> () {
    let mut s: Rc<str> = v0.borrow().l0.clone();
    let v3: Rc<str> = string_concat(&[&*s, &*x]);
    v0.borrow_mut().l0 = v3;
    ()
}
fn format_real_1(mut x: i32) -> Rc<str> {
    let mut v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
    let mut result: Rc<RefCell<Mut3>> = Rc::new(RefCell::new(Mut3 { l0: v1 }));
    let s_v3: Rc<str> = Rc::<str>::from(format!("{}", x));
    method2(&result, s_v3);
    let v4: Rc<str> = result.borrow().l0.clone();
    v4
}
fn closure7(mut v0: Rc<RefCell<Mut0>>, mut v1: Rc<RefCell<Mut0>>, mut v2: Rc<RefCell<Mut0>>) -> Rc<dyn Fn() -> Rc<str>> {
    Rc::new(move || -> Rc<str> {
        let v3: i32 = v1.borrow().l0;
        let v4: i32 = v2.borrow().l0;
        let v5: i32 = 250i32;
        let v6: Rc<str> = format_real_1(v5);
        let v9: i32 = 15i32;
        let v10: Rc<str> = format_real_1(v9);
        let v13: i32 = 11i32;
        let v14: Rc<str> = format_real_1(v13);
        let v17: Rc<str> = format_real_1(v3);
        let v20: Rc<str> = format_real_1(v4);
        let v21: Rc<str> = string_concat(&["parity: gap ", &*v6, " ms, view ", &*v10, "x", &*v14, ", actions allowed ", &*v17, " dropped ", &*v20]);
        v21
    })
}
fn spiral_main() -> i32 {
    let s_v0: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: -1000000i32 }));
    let s_v1: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    let s_v2: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    let mut game: any = g_game;
    let v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("turn"); } LIT.with(|lit| lit.clone()) };
    let mut native_turn: any = (game)[v4.clone()];
    let mut login_ended: Rc<RefCell<Mut1>> = Rc::new(RefCell::new(Mut1 { l0: false }));
    let v7: Rc<dyn Fn() -> ()> = closure0(native_turn, login_ended);
    connect(g_game, { onGameStart = v7 });
    let v8: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("attack"); } LIT.with(|lit| lit.clone()) };
    let original_v9: any = (game)[v8.clone()];
    let v10: bool = type(original_v9.clone()) == "function";
    if v10 {
        let v11: Rc<dyn Fn(any) -> bool> = closure2(s_v0.clone(), s_v1.clone(), s_v2.clone(), original_v9);
        (game)[v8] = v11;
        ()
    };
    let v12: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("follow"); } LIT.with(|lit| lit.clone()) };
    let original_v13: any = (game)[v12.clone()];
    let v14: bool = type(original_v13.clone()) == "function";
    if v14 {
        let v15: Rc<dyn Fn(any) -> bool> = closure2(s_v0.clone(), s_v1.clone(), s_v2.clone(), original_v13);
        (game)[v12] = v15;
        ()
    };
    let mut v16: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("walk"); } LIT.with(|lit| lit.clone()) };
    let original_v17: any = (game)[v16.clone()];
    let v18: bool = type(original_v17.clone()) == "function";
    if v18 {
        let v19: Rc<dyn Fn(any) -> bool> = closure2(s_v0.clone(), s_v1.clone(), s_v2.clone(), original_v17);
        (game)[v16] = v19;
        ()
    };
    let original_v20: any = (game)[v4.clone()];
    let v21: bool = type(original_v20.clone()) == "function";
    if v21 {
        let v22: Rc<dyn Fn(any) -> bool> = closure2(s_v0.clone(), s_v1.clone(), s_v2.clone(), original_v20);
        (game)[v4] = v22;
        ()
    };
    let v23: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("talk"); } LIT.with(|lit| lit.clone()) };
    let original_v24: any = (game)[v23.clone()];
    let v25: bool = type(original_v24.clone()) == "function";
    if v25 {
        let v26: Rc<dyn Fn(any) -> bool> = closure2(s_v0.clone(), s_v1.clone(), s_v2.clone(), original_v24);
        (game)[v23] = v26;
        ()
    };
    let v27: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("talkChannel"); } LIT.with(|lit| lit.clone()) };
    let original_v28: any = (game)[v27.clone()];
    let v29: bool = type(original_v28.clone()) == "function";
    if v29 {
        let v30: Rc<dyn Fn(any, any, any) -> bool> = closure3(s_v0.clone(), s_v1.clone(), s_v2.clone(), original_v28);
        (game)[v27] = function(a, b, c) return (v30)({ a, b, c }) end;
        ()
    };
    let v31: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("use"); } LIT.with(|lit| lit.clone()) };
    let original_v32: any = (game)[v31.clone()];
    let v33: bool = type(original_v32.clone()) == "function";
    if v33 {
        let v34: Rc<dyn Fn(any) -> bool> = closure2(s_v0.clone(), s_v1.clone(), s_v2.clone(), original_v32);
        (game)[v31] = v34;
        ()
    };
    let v35: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("useWith"); } LIT.with(|lit| lit.clone()) };
    let original_v36: any = (game)[v35.clone()];
    let v37: bool = type(original_v36.clone()) == "function";
    if v37 {
        let v38: Rc<dyn Fn(any, any) -> bool> = closure4(s_v0.clone(), s_v1.clone(), s_v2.clone(), original_v36);
        (game)[v35] = function(a, b) return (v38)({ a, b }) end;
        ()
    };
    let v39: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("useInventoryItem"); } LIT.with(|lit| lit.clone()) };
    let original_v40: any = (game)[v39.clone()];
    let v41: bool = type(original_v40.clone()) == "function";
    if v41 {
        let v42: Rc<dyn Fn(any) -> bool> = closure2(s_v0.clone(), s_v1.clone(), s_v2.clone(), original_v40);
        (game)[v39] = v42;
        ()
    };
    let v43: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("useInventoryItemWith"); } LIT.with(|lit| lit.clone()) };
    let original_v44: any = (game)[v43.clone()];
    let v45: bool = type(original_v44.clone()) == "function";
    if v45 {
        let v46: Rc<dyn Fn(any, any) -> bool> = closure4(s_v0.clone(), s_v1.clone(), s_v2.clone(), original_v44);
        (game)[v43] = function(a, b) return (v46)({ a, b }) end;
        ()
    };
    let v47: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("move"); } LIT.with(|lit| lit.clone()) };
    let original_v48: any = (game)[v47.clone()];
    let v49: bool = type(original_v48.clone()) == "function";
    if v49 {
        let v50: Rc<dyn Fn(any, any, any) -> bool> = closure3(s_v0.clone(), s_v1.clone(), s_v2.clone(), original_v48);
        (game)[v47] = function(a, b, c) return (v50)({ a, b, c }) end;
        ()
    };
    let v51: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("cancelAttack"); } LIT.with(|lit| lit.clone()) };
    let original_v52: any = (game)[v51.clone()];
    let v53: bool = type(original_v52.clone()) == "function";
    if v53 {
        let v54: Rc<dyn Fn() -> bool> = closure5(s_v0.clone(), s_v1.clone(), s_v2.clone(), original_v52);
        (game)[v51] = v54;
        ()
    };
    let v55: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("cancelAttackAndFollow"); } LIT.with(|lit| lit.clone()) };
    let original_v56: any = (game)[v55.clone()];
    let v57: bool = type(original_v56.clone()) == "function";
    if v57 {
        let v58: Rc<dyn Fn() -> bool> = closure5(s_v0.clone(), s_v1.clone(), s_v2.clone(), original_v56);
        (game)[v55] = v58;
        ()
    };
    let mut player_class: any = LocalPlayer;
    let v60: bool = (player_class.clone()) ~= nil;
    if v60 {
        let v61: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("autoWalk"); } LIT.with(|lit| lit.clone()) };
        let original_v62: any = (player_class)[v61.clone()];
        let v63: bool = type(original_v62.clone()) == "function";
        if v63 {
            let v64: Rc<dyn Fn(any, any) -> bool> = closure4(s_v0.clone(), s_v1.clone(), s_v2.clone(), original_v62);
            (player_class)[v61] = function(a, b) return (v64)({ a, b }) end;
            ()
        }
    };
    let v65: any = g_map;
    let v66: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getSpectators"); } LIT.with(|lit| lit.clone()) };
    let mut native_spectators: any = (v65)[v66];
    let v68: Rc<dyn Fn(any, bool) -> any> = closure6(native_spectators);
    g_map.getSpectators = function(a, b) return (v68)({ a, b }) end;
    let v69: Rc<dyn Fn() -> Rc<str>> = closure7(s_v0, s_v1, s_v2);
    ArenaParity = { summary = v69 };
    0
}
fn main() { #[cfg(target_arch = "wasm32")] { spiral_main(); return; }
    let main = std::thread::Builder::new().stack_size(1 << 30).spawn(spiral_main).unwrap();
    std::process::exit(match main.join() { Ok(code) => code, Err(_) => 1 });
}
