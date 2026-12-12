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
enum UH0 {
    UH0_Nil,
    UH0_Cons(i32, i32, Rc<str>, Rc<UH0>),
}
struct Mut0 { l0: Rc<UH0> }
#[derive(Clone)]
enum UH2 {
    UH2_Nil,
    UH2_Cons(i32, Rc<UH2>),
}
#[derive(Clone)]
enum UH1 {
    UH1_Nil,
    UH1_Cons(Rc<str>, Rc<UH2>, Rc<UH1>),
}
struct Mut1 { l0: Rc<UH1> }
#[derive(Clone)]
enum US0 {
    US0_Some(i32, Rc<str>),
    US0_None,
}
struct Mut2 { l0: Rc<str> }
#[derive(Clone)]
enum US1 {
    US1_Some(i32, i32),
    US1_None,
}
#[derive(Clone)]
enum UH3 {
    UH3_Nil,
    UH3_Cons(Rc<str>, Rc<UH3>),
}
fn get_environment_variable_0(mut x: Rc<str>) -> Rc<str> {
    let mut v1: Rc<str> = Rc::<str>::from(std::env::var(&*x).unwrap_or_default());
    v1
}
fn player_present_1() -> bool {
    let mut v0: bool = g_game.getLocalPlayer() ~= nil;
    if v0 {
        let mut v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
        let mut v2: bool = g_game[v1]();
        v2
    } else {
        false
    }
}
fn stamp_of_2(mut key: i32, mut v1: Rc<UH0>) -> US0 {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH0::UH0_Cons(v3, v4, v5, stamps) => {
                let v3: i32 = v3;
                let v4: i32 = v4;
                let v5: Rc<str> = v5;
                let mut stamps: Rc<UH0> = stamps;
                let v7: bool = v3 == key;
                if v7 {
                    return US0::US0_Some(v4, v5);
                } else {
                    v1 = stamps;
                    continue;
                }
            }
            UH0::UH0_Nil => {
                return US0::US0_None;
            }
        }
    }
}
fn restamped_3(mut key: i32, mut at: i32, mut kind: Rc<str>, mut v3: Rc<UH0>) -> Rc<UH0> {
    match Rc::unwrap_or_clone(v3) {
        UH0::UH0_Cons(v6, v7, v8, stamps) => {
            let v6: i32 = v6;
            let v7: i32 = v7;
            let v8: Rc<str> = v8;
            let mut stamps: Rc<UH0> = stamps;
            let v10: bool = v6 == key;
            if v10 {
                Rc::new(UH0::UH0_Cons(key, at, kind, stamps))
            } else {
                let v12: Rc<UH0> = restamped_3(key, at, kind, stamps);
                Rc::new(UH0::UH0_Cons(v6, v7, v8, v12))
            }
        }
        UH0::UH0_Nil => {
            let v4: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
            Rc::new(UH0::UH0_Cons(key, at, kind, v4))
        }
    }
}
fn with_labeled_4(mut label: Rc<str>, mut value: i32, mut v2: Rc<UH1>) -> Rc<UH1> {
    match Rc::unwrap_or_clone(v2) {
        UH1::UH1_Cons(v7, v8, xs) => {
            let v7: Rc<str> = v7;
            let v8: Rc<UH2> = v8;
            let mut xs: Rc<UH1> = xs;
            let v10: bool = &*v7 == &*label;
            if v10 {
                let v11: Rc<UH2> = Rc::new(UH2::UH2_Cons(value, v8));
                Rc::new(UH1::UH1_Cons(v7, v11, xs))
            } else {
                let v13: Rc<UH1> = with_labeled_4(label, value, xs);
                Rc::new(UH1::UH1_Cons(v7, v8, v13))
            }
        }
        UH1::UH1_Nil => {
            let v3: Rc<UH2> = { thread_local!{ static CASE: Rc<UH2> = Rc::new(UH2::UH2_Nil); } CASE.with(|case| case.clone()) };
            let v4: Rc<UH2> = Rc::new(UH2::UH2_Cons(value, v3));
            let v5: Rc<UH1> = { thread_local!{ static CASE: Rc<UH1> = Rc::new(UH1::UH1_Nil); } CASE.with(|case| case.clone()) };
            Rc::new(UH1::UH1_Cons(label, v4, v5))
        }
    }
}
fn method6(mut v0: &Rc<RefCell<Mut2>>, mut x: Rc<str>) -> () {
    let mut s: Rc<str> = v0.borrow().l0.clone();
    let v3: Rc<str> = string_concat(&[&*s, &*x]);
    v0.borrow_mut().l0 = v3;
    ()
}
fn format_real_5(mut x: i32) -> Rc<str> {
    let mut v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
    let mut result: Rc<RefCell<Mut2>> = Rc::new(RefCell::new(Mut2 { l0: v1 }));
    let s_v3: Rc<str> = Rc::<str>::from(format!("{}", x));
    method6(&result, s_v3);
    let v4: Rc<str> = result.borrow().l0.clone();
    v4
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
fn closure2(mut v0: bool, mut v1: Rc<RefCell<Mut0>>, mut v2: Rc<RefCell<Mut1>>, mut v3: any, mut v4: any) -> Rc<dyn Fn(any) -> ()> {
    Rc::new(move |mut v5: any| -> () {
        let v6: bool = (v4.clone()) ~= nil;
        let v8: bool = if v6 {
            let v7: bool = (v5.clone()) ~= nil;
            v7
        } else {
            false
        };
        if v8 {
            let v9: i32 = v4.x;
            let v10: i32 = v4.y;
            let v11: i32 = v4.z;
            let v12: i32 = v5.x;
            let v13: i32 = v5.y;
            let v14: i32 = v5.z;
            let v15: bool = (v3.clone()):isLocalPlayer();
            let v16: bool = (v3.clone()):isMonster();
            let v17: bool = v16 || v15;
            let v34: bool = if v17 {
                let v18: bool = v9 > v12;
                let v21: i32 = if v18 {
                    let v19: i32 = v9.wrapping_sub(v12);
                    v19
                } else {
                    let v20: i32 = v12.wrapping_sub(v9);
                    v20
                };
                let v22: bool = v10 > v13;
                let v25: i32 = if v22 {
                    let v23: i32 = v10.wrapping_sub(v13);
                    v23
                } else {
                    let v24: i32 = v13.wrapping_sub(v10);
                    v24
                };
                let v26: bool = v11 == v14;
                let v29: bool = if v26 {
                    let v27: i32 = v21.wrapping_add(v25);
                    let v28: bool = v27 != 0i32;
                    v28
                } else {
                    false
                };
                let v31: bool = if v29 {
                    let v30: bool = v21 <= 1i32;
                    v30
                } else {
                    false
                };
                if v31 {
                    let v32: bool = v25 <= 1i32;
                    v32
                } else {
                    false
                }
            } else {
                false
            };
            if v34 {
                let v35: i32 = g_clock.millis();
                let v36: i32 = (v3.clone()):getId();
                let v37: bool = v9 > v12;
                let v40: i32 = if v37 {
                    let v38: i32 = v9.wrapping_sub(v12);
                    v38
                } else {
                    let v39: i32 = v12.wrapping_sub(v9);
                    v39
                };
                let v41: bool = v40 == 1i32;
                let v47: bool = if v41 {
                    let v42: bool = v10 > v13;
                    let v45: i32 = if v42 {
                        let v43: i32 = v10.wrapping_sub(v13);
                        v43
                    } else {
                        let v44: i32 = v13.wrapping_sub(v10);
                        v44
                    };
                    let v46: bool = v45 == 1i32;
                    v46
                } else {
                    false
                };
                let v48: bool = player_present_1();
                let v64: bool = if v48 {
                    let v49: any = g_game.getLocalPlayer():getPosition();
                    let v50: i32 = v49.x;
                    let v51: i32 = v49.y;
                    let v52: i32 = v49.z;
                    let v53: bool = v9 > v50;
                    let v56: i32 = if v53 {
                        let v54: i32 = v9.wrapping_sub(v50);
                        v54
                    } else {
                        let v55: i32 = v50.wrapping_sub(v9);
                        v55
                    };
                    let v57: bool = v10 > v51;
                    let v60: i32 = if v57 {
                        let v58: i32 = v10.wrapping_sub(v51);
                        v58
                    } else {
                        let v59: i32 = v51.wrapping_sub(v10);
                        v59
                    };
                    let v61: bool = v56 > v60;
                    let v62: i32 = if v61 {
                        v56
                    } else {
                        v60
                    };
                    let v63: bool = v62 <= 1i32;
                    v63
                } else {
                    false
                };
                let v67: Rc<str> = if v15 {
                    let v65: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("knight-"); } LIT.with(|lit| lit.clone()) };
                    v65
                } else {
                    let v66: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                    v66
                };
                let v70: Rc<str> = if v47 {
                    let v68: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("diagonal"); } LIT.with(|lit| lit.clone()) };
                    v68
                } else {
                    let v69: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("straight"); } LIT.with(|lit| lit.clone()) };
                    v69
                };
                let v71: Rc<str> = string_concat(&[&*v67, &*v70]);
                let v73: bool = if v0 {
                    let v72: bool = v15 == false;
                    v72
                } else {
                    false
                };
                let v78: Rc<str> = if v73 {
                    let v76: Rc<str> = if v64 {
                        let v74: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-adjacent"); } LIT.with(|lit| lit.clone()) };
                        v74
                    } else {
                        let v75: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-chasing"); } LIT.with(|lit| lit.clone()) };
                        v75
                    };
                    let v77: Rc<str> = string_concat(&[&*v71, &*v76]);
                    v77
                } else {
                    v71
                };
                let v79: Rc<UH0> = v1.borrow().l0.clone();
                let v80: US0 = stamp_of_2(v36, v79);
                let v81: Rc<UH0> = v1.borrow().l0.clone();
                let v82: Rc<UH0> = restamped_3(v36, v35, v78.clone(), v81);
                v1.borrow_mut().l0 = v82;
                match v80 {
                    US0::US0_None => {
                        ()
                    }
                    US0::US0_Some(v83, v84) => {
                        let v83: i32 = v83;
                        let v84: Rc<str> = v84;
                        let v85: i32 = v35.wrapping_sub(v83);
                        let v86: Rc<UH1> = v2.borrow().l0.clone();
                        let v87: Rc<UH1> = with_labeled_4(v84.clone(), v85, v86);
                        v2.borrow_mut().l0 = v87;
                        let v88: Rc<str> = (v3.clone()):getName();
                        let v89: Rc<str> = format_real_5(v12);
                        let v92: Rc<str> = format_real_5(v13);
                        let v95: Rc<str> = format_real_5(v14);
                        let v97: Rc<str> = format_real_5(v9);
                        let v100: Rc<str> = format_real_5(v10);
                        let v103: Rc<str> = format_real_5(v11);
                        let v106: Rc<str> = format_real_5(v36);
                        let v117: Rc<str> = format_real_5(v85);
                        let v120: Rc<str> = string_concat(&["[tibia-gauge] ", &*v88, " ", &*v106, " ", &*v78, " step ", &*v89, ",", &*v92, ",", &*v95, " -> ", &*v97, ",", &*v100, ",", &*v103, "; interval after its ", &*v84, " step ", &*v117, " ms"]);
                        write_log_line_7(v120)
                    }
                }
            }
        }
    })
}
fn closure1(mut v0: bool, mut v1: Rc<RefCell<Mut0>>, mut v2: Rc<RefCell<Mut1>>, mut v3: any) -> Rc<dyn Fn(any) -> Rc<dyn Fn(any) -> ()>> {
    Rc::new(move |mut v4: any| -> Rc<dyn Fn(any) -> ()> {
        closure2(v0, v1.clone(), v2.clone(), v3.clone(), v4)
    })
}
fn closure0(mut v0: bool, mut v1: Rc<RefCell<Mut0>>, mut v2: Rc<RefCell<Mut1>>) -> Rc<dyn Fn(any) -> Rc<dyn Fn(any) -> Rc<dyn Fn(any) -> ()>>> {
    Rc::new(move |mut v3: any| -> Rc<dyn Fn(any) -> Rc<dyn Fn(any) -> ()>> {
        closure1(v0, v1.clone(), v2.clone(), v3)
    })
}
fn on_position_change_9(mut v0: Rc<dyn Fn(any) -> Rc<dyn Fn(any) -> Rc<dyn Fn(any) -> ()>>>) -> () {
    let mut handler: any = function(c, n, o) (v0)(c)(n)(o) end;
    connect(Creature, { onPositionChange = handler });
    connect(LocalPlayer, { onPositionChange = handler });
    ()
}
fn env_text_10(mut var: Rc<str>, mut v1: Rc<str>) -> Rc<str> {
    let mut value: Rc<str> = get_environment_variable_0(var);
    let v3: bool = &*value == "";
    if v3 {
        v1
    } else {
        value
    }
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
fn closure3() -> Rc<dyn Fn() -> ()> {
    thread_local!{ static CLOSURE: Rc<dyn Fn() -> ()> = Rc::new(move || -> () {
        let mut v0: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_GAUGE_HIDDEN"); } LIT.with(|lit| lit.clone()) };
        let mut v1: Rc<str> = get_environment_variable_0(v0);
        let mut v2: bool = &*v1 == "1";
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
    let v8: bool = path_buf.clone().exists();
    if v8 {
        let v10: bool = path_buf.is_file();
        v10
    } else {
        false
    }
}
fn closure6() -> Rc<dyn Fn() -> ()> {
    thread_local!{ static CLOSURE: Rc<dyn Fn() -> ()> = Rc::new(move || -> () {
        g_app.exit();
        ()
    }); } CLOSURE.with(|closure| closure.clone())
}
fn typed_c5() -> Rc<dyn Fn(any) -> ()> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(any) -> ()> = Rc::new(move |mut v0: any| -> () {
        let mut v1: Rc<str> = tostring(v0);
        let v3: Rc<str> = string_concat(&["[tibia-gauge] game login error: ", &*v1]);
        write_log_line_7(v3);
        let v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: game login error"); } LIT.with(|lit| lit.clone()) };
        write_log_line_7(v4);
        let v5: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
        let v6: bool = g_game[v5]();
        if v6 {
            let v7: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("safeLogout"); } LIT.with(|lit| lit.clone()) };
            g_game[v7]();
            ()
        };
        let v8: Rc<dyn Fn() -> ()> = closure6();
        scheduleEvent(v8, 2000i32);
        ()
    }); } CLOSURE.with(|closure| closure.clone())
}
fn closure8(mut v0: any) -> Rc<dyn Fn(any) -> ()> {
    Rc::new(move |mut v1: any| -> () {
        let mut v2: Rc<str> = tostring(v0.clone());
        let v3: Rc<str> = tostring(v1);
        let v7: Rc<str> = string_concat(&["[tibia-gauge] server text [", &*v2, "]: ", &*v3]);
        write_log_line_7(v7)
    })
}
fn typed_c7() -> Rc<dyn Fn(any) -> Rc<dyn Fn(any) -> ()>> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(any) -> Rc<dyn Fn(any) -> ()>> = Rc::new(move |mut v0: any| -> Rc<dyn Fn(any) -> ()> {
        closure8(v0)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn live_monster_16(mut v0: any) -> bool {
    let mut v1: bool = (v0.clone()):isMonster();
    let v4: bool = if v1 {
        let mut v2: bool = (v0.clone()):isDead();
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
fn scan_15(mut v0: i32, mut v1: i32, mut v2: i32, mut v3: any, mut v4: i32, mut v5: i32, mut v6: US1) -> US1 {
    loop {
        let v7: bool = v5 > v4;
        if v7 {
            return v6;
        } else {
            let mut index: i32 = v5.wrapping_add(1i32);
            let mut c: any = (v3)[v5];
            let v10: bool = live_monster_16(c.clone());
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
fn diagonal_south_20(mut v0: i32, mut v1: i32) -> bool {
    let mut v2: bool = v0 == 1i32;
    let v4: bool = if v2 {
        let v3: bool = v1 == 1i32;
        v3
    } else {
        false
    };
    if v4 {
        let v5: any = SouthEast;
        let v6: bool = g_game.walk(v5) ~= false;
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
fn diagonal_step_19(mut dx: i32, mut dy: i32) -> bool {
    let mut v2: bool = dx == 1i32;
    let v4: bool = if v2 {
        let v3: bool = dy == -1i32;
        v3
    } else {
        false
    };
    if v4 {
        let v5: any = NorthEast;
        let v6: bool = g_game.walk(v5) ~= false;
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
            diagonal_south_20(dx, dy)
        }
    }
}
fn south_or_west_step_18(mut dx: i32, mut dy: i32) -> bool {
    let mut v2: bool = dx == 0i32;
    let v4: bool = if v2 {
        let v3: bool = dy == 1i32;
        v3
    } else {
        false
    };
    if v4 {
        let v5: any = South;
        let v6: bool = g_game.walk(v5) ~= false;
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
            diagonal_step_19(dx, dy)
        }
    }
}
fn step_17(mut dx: i32, mut dy: i32) -> bool {
    let mut v2: bool = dx == 0i32;
    let v4: bool = if v2 {
        let v3: bool = dy == -1i32;
        v3
    } else {
        false
    };
    if v4 {
        let v5: any = North;
        let v6: bool = g_game.walk(v5) ~= false;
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
            south_or_west_step_18(dx, dy)
        }
    }
}
fn walk_away_14() -> () {
    let mut v0: bool = player_present_1();
    if v0 {
        let mut v1: any = g_game.getLocalPlayer():getPosition();
        let here_v2: i32 = v1.x;
        let here_v3: i32 = v1.y;
        let here_v4: i32 = v1.z;
        let mut people: any = g_map.getSpectators({ x = here_v2, y = here_v3, z = here_v4 }, false);
        let v6: i32 = #(people.clone());
        let mut index: i32 = 1i32;
        let mut best: US1 = US1::US1_None;
        let v9: US1 = scan_15(here_v2, here_v3, here_v4, people.clone(), v6, index, best);
        let v17: US1 = match &v9 {
            US1::US1_None => {
                US1::US1_None
            }
            US1::US1_Some(_, n_v11) => {
                let n_v11: i32 = *n_v11;
                let v12: bool = n_v11 <= 2i32;
                if v12 {
                    v9
                } else {
                    US1::US1_None
                }
            }
        };
        match v17 {
            US1::US1_None => {
                ()
            }
            US1::US1_Some(n_v18, _) => {
                let n_v18: i32 = n_v18;
                let v20: bool = g_game.getLocalPlayer():isWalking();
                let v21: bool = v20 == false;
                if v21 {
                    let v22: any = (people)[n_v18];
                    let v23: any = (v22):getPosition();
                    let v24: i32 = v23.x;
                    let v25: i32 = v23.y;
                    let v26: i32 = v23.z;
                    let v27: i32 = here_v2.wrapping_sub(v24);
                    let v28: bool = v27 > 0i32;
                    let mut dx: i32 = if v28 {
                        1i32
                    } else {
                        let v29: bool = v27 < 0i32;
                        if v29 {
                            -1i32
                        } else {
                            0i32
                        }
                    };
                    let v32: i32 = here_v3.wrapping_sub(v25);
                    let v33: bool = v32 > 0i32;
                    let mut dy: i32 = if v33 {
                        1i32
                    } else {
                        let v34: bool = v32 < 0i32;
                        if v34 {
                            -1i32
                        } else {
                            0i32
                        }
                    };
                    let v37: bool = dx != 0i32;
                    let v39: bool = if v37 {
                        true
                    } else {
                        let v38: bool = dy != 0i32;
                        v38
                    };
                    if v39 {
                        let v40: bool = step_17(dx, dy);
                        ()
                    }
                }
            }
        };
        let v41: Rc<dyn Fn() -> ()> = closure10();
        scheduleEvent(v41, 1300i32);
        ()
    }
}
fn closure10() -> Rc<dyn Fn() -> ()> {
    thread_local!{ static CLOSURE: Rc<dyn Fn() -> ()> = Rc::new(move || -> () {
        walk_away_14()
    }); } CLOSURE.with(|closure| closure.clone())
}
fn closure12(mut v0: i32, mut v1: i32, mut v2: i32) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        let v3: i32 = v2.wrapping_add(1i32);
        walk_leg_21(v0, v1, v3)
    })
}
fn closure13(mut v0: i32, mut v1: i32) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        let mut v2: i32 = v1.wrapping_sub(1i32);
        let v3: i32 = 0i32;
        walk_leg_21(v0, v2, v3)
    })
}
fn walk_leg_21(mut dx_v0: i32, mut v1: i32, mut v2: i32) -> () {
    loop {
        let v3: bool = player_present_1();
        let v4: bool = v3 == false;
        if v4 {
            let line_v5: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] knight walk stopped: no player in game"); } LIT.with(|lit| lit.clone()) };
            return write_log_line_7(line_v5);
        } else {
            let v6: bool = g_game.getLocalPlayer():isWalking();
            if v6 {
                let v7: i32 = v2.wrapping_rem(40i32);
                let v8: bool = v7 == 39i32;
                if v8 {
                    let v9: any = g_game.getLocalPlayer():getPosition();
                    let x_v10: i32 = v9.x;
                    let x_v11: i32 = v9.y;
                    let x_v12: i32 = v9.z;
                    let b_v13: Rc<str> = format_real_5(x_v10);
                    let b_v16: Rc<str> = format_real_5(x_v11);
                    let b_v19: Rc<str> = format_real_5(x_v12);
                    let x_v23: i32 = v2.wrapping_add(1i32);
                    let b_v24: Rc<str> = format_real_5(x_v23);
                    let line_v27: Rc<str> = string_concat(&["[tibia-gauge] knight walk still walking at ", &*b_v13, ",", &*b_v16, ",", &*b_v19, " after ", &*b_v24, " polls"]);
                    write_log_line_7(line_v27)
                };
                let v28: Rc<dyn Fn() -> ()> = closure12(dx_v0, v1, v2);
                scheduleEvent(v28, 50i32);
                return ();
            } else {
                let v29: bool = v1 == 0i32;
                if v29 {
                    let dx_v30: i32 = dx_v0.wrapping_neg();
                    let mut left: i32 = 5i32;
                    let mut waits: i32 = 0i32;
                    (dx_v0, v1, v2) = (dx_v30, left, waits);
                    continue;
                } else {
                    let mut dy: i32 = 0i32;
                    let v34: bool = step_17(dx_v0, dy);
                    let v35: bool = v34 == false;
                    if v35 {
                        let b_v36: Rc<str> = format_real_5(dx_v0);
                        let v39: any = g_game.getLocalPlayer():getPosition();
                        let x_v40: i32 = v39.x;
                        let x_v41: i32 = v39.y;
                        let x_v42: i32 = v39.z;
                        let b_v43: Rc<str> = format_real_5(x_v40);
                        let b_v46: Rc<str> = format_real_5(x_v41);
                        let b_v49: Rc<str> = format_real_5(x_v42);
                        let line_v52: Rc<str> = string_concat(&["[tibia-gauge] knight walk step ", &*b_v36, " refused at ", &*b_v43, ",", &*b_v46, ",", &*b_v49]);
                        write_log_line_7(line_v52)
                    };
                    let v53: Rc<dyn Fn() -> ()> = closure13(dx_v0, v1);
                    scheduleEvent(v53, 50i32);
                    return ();
                }
            }
        }
        return ();
    }
}
fn closure11() -> Rc<dyn Fn() -> ()> {
    thread_local!{ static CLOSURE: Rc<dyn Fn() -> ()> = Rc::new(move || -> () {
        let mut v0: bool = g_game.getLocalPlayer():getPosition() ~= nil;
        let v14: Rc<str> = if v0 {
            let mut v1: any = g_game.getLocalPlayer():getPosition();
            let mut v2: i32 = v1.x;
            let v3: i32 = v1.y;
            let v4: i32 = v1.z;
            let v5: Rc<str> = format_real_5(v2);
            let v8: Rc<str> = format_real_5(v3);
            let v11: Rc<str> = format_real_5(v4);
            let v12: Rc<str> = string_concat(&["", &*v5, ",", &*v8, ",", &*v11]);
            v12
        } else {
            let v13: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("nil"); } LIT.with(|lit| lit.clone()) };
            v13
        };
        let v15: bool = g_game.getLocalPlayer():isWalking();
        let v18: Rc<str> = if v15 {
            let v16: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("yes"); } LIT.with(|lit| lit.clone()) };
            v16
        } else {
            let v17: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("no"); } LIT.with(|lit| lit.clone()) };
            v17
        };
        let v21: any = g_game.getLocalPlayer():getSpeed();
        let v22: Rc<str> = tostring(v21);
        let v26: Rc<str> = string_concat(&["[tibia-gauge] knight walk starts at ", &*v14, " speed ", &*v22, " walking ", &*v18]);
        write_log_line_7(v26);
        let v27: i32 = -1i32;
        let v28: i32 = 5i32;
        let v29: i32 = 0i32;
        walk_leg_21(v27, v28, v29)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn insert_by_label_23(mut entry_v0: Rc<str>, mut entry_v1: Rc<UH2>, mut v2: Rc<UH1>) -> Rc<UH1> {
    match &*v2 {
        UH1::UH1_Cons(v5, v6, xs) => {
            let v5: Rc<str> = v5.clone();
            let v6: Rc<UH2> = v6.clone();
            let mut xs: Rc<UH1> = xs.clone();
            let v8: bool = &*entry_v0 < &*v5;
            let v11: i32 = if v8 {
                -1i32
            } else {
                let v9: bool = &*entry_v0 > &*v5;
                if v9 {
                    1i32
                } else {
                    0i32
                }
            };
            let v12: bool = v11 == -1i32;
            if v12 {
                Rc::new(UH1::UH1_Cons(entry_v0, entry_v1, v2))
            } else {
                let v14: Rc<UH1> = insert_by_label_23(entry_v0, entry_v1, xs);
                Rc::new(UH1::UH1_Cons(v5, v6, v14))
            }
        }
        UH1::UH1_Nil => {
            let v3: Rc<UH1> = { thread_local!{ static CASE: Rc<UH1> = Rc::new(UH1::UH1_Nil); } CASE.with(|case| case.clone()) };
            Rc::new(UH1::UH1_Cons(entry_v0, entry_v1, v3))
        }
    }
}
fn method22(mut v0: Rc<UH1>, mut xs: Rc<UH1>) -> Rc<UH1> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH1::UH1_Cons(entry_v2, entry_v3, v4) => {
                let entry_v2: Rc<str> = entry_v2;
                let entry_v3: Rc<UH2> = entry_v3;
                let v4: Rc<UH1> = v4;
                let mut s: Rc<UH1> = insert_by_label_23(entry_v2, entry_v3, xs);
                (v0, xs) = (v4, s);
                continue;
            }
            UH1::UH1_Nil => {
                return xs;
            }
        }
    }
}
fn method24(mut v0: Rc<UH1>, mut v1: Rc<UH1>) -> Rc<UH1> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH1::UH1_Cons(v2, v3, v4) => {
                let mut v2: Rc<str> = v2;
                let v3: Rc<UH2> = v3;
                let v4: Rc<UH1> = v4;
                let mut s: Rc<UH1> = Rc::new(UH1::UH1_Cons(v2, v3, v1));
                (v0, v1) = (v4, s);
                continue;
            }
            UH1::UH1_Nil => {
                return v1;
            }
        }
    }
}
fn insert_sorted_27(mut value: i32, mut v1: Rc<UH2>) -> Rc<UH2> {
    match &*v1 {
        UH2::UH2_Cons(v4, xs) => {
            let v4: i32 = *v4;
            let mut xs: Rc<UH2> = xs.clone();
            let v6: bool = value <= v4;
            if v6 {
                Rc::new(UH2::UH2_Cons(value, v1))
            } else {
                let v8: Rc<UH2> = insert_sorted_27(value, xs);
                Rc::new(UH2::UH2_Cons(v4, v8))
            }
        }
        UH2::UH2_Nil => {
            let mut v2: Rc<UH2> = { thread_local!{ static CASE: Rc<UH2> = Rc::new(UH2::UH2_Nil); } CASE.with(|case| case.clone()) };
            Rc::new(UH2::UH2_Cons(value, v2))
        }
    }
}
fn method26(mut v0: Rc<UH2>, mut xs: Rc<UH2>) -> Rc<UH2> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH2::UH2_Cons(value, v3) => {
                let mut value: i32 = value;
                let v3: Rc<UH2> = v3;
                let mut s: Rc<UH2> = insert_sorted_27(value, xs);
                (v0, xs) = (v3, s);
                continue;
            }
            UH2::UH2_Nil => {
                return xs;
            }
        }
    }
}
fn method28(mut v0: Rc<UH2>, mut v1: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH2::UH2_Cons(_, v3) => {
                let v3: Rc<UH2> = v3;
                let mut s: i32 = v1.wrapping_add(1i32);
                (v0, v1) = (v3, s);
                continue;
            }
            UH2::UH2_Nil => {
                return v1;
            }
        }
    }
}
fn nth_29(mut v0: i32, mut v1: Rc<UH2>) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH2::UH2_Cons(v2, xs) => {
                let mut v2: i32 = v2;
                let mut xs: Rc<UH2> = xs;
                let v4: bool = v0 == 0i32;
                if v4 {
                    return v2;
                } else {
                    let mut index: i32 = v0.wrapping_sub(1i32);
                    (v0, v1) = (index, xs);
                    continue;
                }
            }
            UH2::UH2_Nil => {
                return 0i32;
            }
        }
    }
}
fn method25(mut v0: Rc<UH1>, mut v1: Rc<UH3>) -> Rc<UH3> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH1::UH1_Cons(a_v2, v3, v4) => {
                let a_v2: Rc<str> = a_v2;
                let v3: Rc<UH2> = v3;
                let v4: Rc<UH1> = v4;
                let s_v5: Rc<UH2> = { thread_local!{ static CASE: Rc<UH2> = Rc::new(UH2::UH2_Nil); } CASE.with(|case| case.clone()) };
                let mut ordered: Rc<UH2> = method26(v3.clone(), s_v5);
                let s_v7: i32 = 0i32;
                let mut n: i32 = method28(v3, s_v7);
                let b_v10: Rc<str> = format_real_5(n);
                let v13: i32 = n.wrapping_add(1i32);
                let v14: i32 = v13.wrapping_div(2i32);
                let index_v15: i32 = v14.wrapping_sub(1i32);
                let x_v16: i32 = nth_29(index_v15, ordered.clone());
                let b_v17: Rc<str> = format_real_5(x_v16);
                let index_v19: i32 = 0i32;
                let x_v20: i32 = nth_29(index_v19, ordered.clone());
                let b_v21: Rc<str> = format_real_5(x_v20);
                let index_v24: i32 = n.wrapping_sub(1i32);
                let x_v25: i32 = nth_29(index_v24, ordered);
                let b_v26: Rc<str> = format_real_5(x_v25);
                let v28: Rc<str> = string_concat(&[&*a_v2, " n=", &*b_v10, " median ", &*b_v17, " min ", &*b_v21, " max ", &*b_v26]);
                let s_v29: Rc<UH3> = Rc::new(UH3::UH3_Cons(v28, v1));
                (v0, v1) = (v4, s_v29);
                continue;
            }
            UH1::UH1_Nil => {
                return v1;
            }
        }
    }
}
fn method30(mut v0: Rc<RefCell<Vec<Rc<str>>>>, mut v1: Rc<UH3>, mut v2: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH3::UH3_Cons(v3, v4) => {
                let v3: Rc<str> = v3;
                let v4: Rc<UH3> = v4;
                v0.borrow_mut().push(v3);
                let mut s: i32 = v2.wrapping_add(1i32);
                (v1, v2) = (v4, s);
                continue;
            }
            UH3::UH3_Nil => {
                return v2;
            }
        }
    }
}
fn closure14(mut v0: bool, mut v1: Rc<RefCell<Mut0>>, mut v2: Rc<RefCell<Mut1>>) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        let v3: Rc<UH1> = v2.borrow().l0.clone();
        let v4: Rc<UH1> = { thread_local!{ static CASE: Rc<UH1> = Rc::new(UH1::UH1_Nil); } CASE.with(|case| case.clone()) };
        let v5: Rc<UH1> = method22(v3, v4);
        let v6: Rc<UH1> = { thread_local!{ static CASE: Rc<UH1> = Rc::new(UH1::UH1_Nil); } CASE.with(|case| case.clone()) };
        let v7: Rc<UH1> = method24(v5, v6);
        let v8: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
        let v9: Rc<UH3> = method25(v7, v8);
        let v10: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
        let v11: i32 = 0i32;
        let v12: i32 = method30(v10.clone(), v9, v11);
        let v13: Rc<Vec<Rc<str>>> = Rc::new(v10.borrow().clone());
        let v14: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((v13).as_ref().clone());
        let v15: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("; "); } LIT.with(|lit| lit.clone()) };
        let v16: Rc<str> = Rc::<str>::from((*v14.borrow()).join(&*v15));
        let v18: Rc<str> = string_concat(&["[tibia-gauge] end: ", &*v16]);
        write_log_line_7(v18);
        let v19: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: steps measured"); } LIT.with(|lit| lit.clone()) };
        write_log_line_7(v19);
        let v20: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
        let v21: bool = g_game[v20]();
        if v21 {
            let v22: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("safeLogout"); } LIT.with(|lit| lit.clone()) };
            g_game[v22]();
            ()
        };
        let v23: Rc<dyn Fn() -> ()> = closure6();
        scheduleEvent(v23, 2000i32);
        ()
    })
}
fn closure9(mut v0: bool, mut v1: bool, mut v2: Rc<RefCell<Mut0>>, mut v3: Rc<RefCell<Mut1>>) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        let v4: Rc<str> = g_game.getLocalPlayer():getName();
        let v5: bool = g_game.getLocalPlayer():getPosition() ~= nil;
        let v19: Rc<str> = if v5 {
            let v6: any = g_game.getLocalPlayer():getPosition();
            let v7: i32 = v6.x;
            let v8: i32 = v6.y;
            let v9: i32 = v6.z;
            let v10: Rc<str> = format_real_5(v7);
            let v13: Rc<str> = format_real_5(v8);
            let v16: Rc<str> = format_real_5(v9);
            let v17: Rc<str> = string_concat(&["", &*v10, ",", &*v13, ",", &*v16]);
            v17
        } else {
            let v18: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("nil"); } LIT.with(|lit| lit.clone()) };
            v18
        };
        let v24: any = g_game.getLocalPlayer():getSpeed();
        let v25: Rc<str> = tostring(v24);
        let v27: Rc<str> = string_concat(&["[tibia-gauge] in game as ", &*v4, " at ", &*v19, " speed ", &*v25]);
        write_log_line_7(v27);
        if v1 {
            let v28: Rc<dyn Fn() -> ()> = closure10();
            scheduleEvent(v28, 2000i32);
            ()
        };
        if v0 {
            let v29: Rc<dyn Fn() -> ()> = closure11();
            scheduleEvent(v29, 2000i32);
            ()
        };
        let v30: Rc<dyn Fn() -> ()> = closure14(v1, v2.clone(), v3.clone());
        scheduleEvent(v30, 45000i32);
        ()
    })
}
fn closure15(mut v0: Rc<str>, mut v1: Rc<str>, mut v2: bool, mut v3: bool, mut v4: Rc<RefCell<Mut0>>, mut v5: Rc<RefCell<Mut1>>) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        poll_12(v0.clone(), v1.clone(), v2, v3, v4.clone(), v5.clone())
    })
}
fn poll_12(mut path: Rc<str>, mut v1: Rc<str>, mut v2: bool, mut v3: bool, mut v4: Rc<RefCell<Mut0>>, mut v5: Rc<RefCell<Mut1>>) -> () {
    let v6: bool = &*path == "";
    let v8: bool = if v6 {
        true
    } else {
        file_exists_13(path.clone())
    };
    if v8 {
        g_game.setClientVersion(1511);
        g_game.setProtocolVersion(g_game.getClientProtocolVersion(1511));
        g_game.chooseRsa("127.0.0.1");
        let v9: Rc<dyn Fn(any) -> ()> = typed_c5();
        let v10: any = function(message) (v9)(message) end;
        let v11: Rc<dyn Fn(any) -> Rc<dyn Fn(any) -> ()>> = typed_c7();
        let v12: any = function(mode, text) (v11)(mode)(text) end;
        let v13: Rc<dyn Fn() -> ()> = closure9(v2, v3, v4, v5);
        connect(g_game, { onGameStart = v13, onLoginError = v10, onTextMessage = v12 });
        let v14: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("@god"); } LIT.with(|lit| lit.clone()) };
        let v15: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("@god\ngod"); } LIT.with(|lit| lit.clone()) };
        g_game.loginWorld(v14, "god", "OTServBR-Global", "127.0.0.1", 7172, v1, "", v15);
        ()
    } else {
        let v16: Rc<dyn Fn() -> ()> = closure15(path, v1, v2, v3, v4, v5);
        scheduleEvent(v16, 50i32);
        ()
    }
}
fn closure4(mut v0: Rc<str>, mut v1: bool, mut v2: bool, mut v3: Rc<RefCell<Mut0>>, mut v4: Rc<RefCell<Mut1>>) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        let v5: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_LOGIN_WAIT"); } LIT.with(|lit| lit.clone()) };
        let v6: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
        let v7: Rc<str> = env_text_10(v5, v6);
        poll_12(v7, v0.clone(), v1, v2, v3.clone(), v4.clone())
    })
}
fn closure16() -> Rc<dyn Fn() -> ()> {
    thread_local!{ static CLOSURE: Rc<dyn Fn() -> ()> = Rc::new(move || -> () {
        let mut v0: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: timeout"); } LIT.with(|lit| lit.clone()) };
        write_log_line_7(v0);
        let mut v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
        let mut v2: bool = g_game[v1]();
        if v2 {
            let v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("safeLogout"); } LIT.with(|lit| lit.clone()) };
            g_game[v3]();
            ()
        };
        let v4: Rc<dyn Fn() -> ()> = closure6();
        scheduleEvent(v4, 2000i32);
        ()
    }); } CLOSURE.with(|closure| closure.clone())
}
fn spiral_main() -> i32 {
    let var_v0: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_STEPS_CHASE"); } LIT.with(|lit| lit.clone()) };
    let mut v1: Rc<str> = get_environment_variable_0(var_v0);
    let log_v2: bool = &*v1 == "1";
    let var_v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_STEPS_KNIGHT_WALK"); } LIT.with(|lit| lit.clone()) };
    let v4: Rc<str> = get_environment_variable_0(var_v3);
    let v5: bool = &*v4 == "1";
    let v6: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let log_v7: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: v6 }));
    let v8: Rc<UH1> = { thread_local!{ static CASE: Rc<UH1> = Rc::new(UH1::UH1_Nil); } CASE.with(|case| case.clone()) };
    let log_v9: Rc<RefCell<Mut1>> = Rc::new(RefCell::new(Mut1 { l0: v8 }));
    let mut f: Rc<dyn Fn(any) -> Rc<dyn Fn(any) -> Rc<dyn Fn(any) -> ()>>> = closure0(log_v2, log_v7.clone(), log_v9.clone());
    on_position_change_9(f);
    let mut name: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_ARENA_CHARACTER"); } LIT.with(|lit| lit.clone()) };
    let mut fallback: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Knight Sample"); } LIT.with(|lit| lit.clone()) };
    let v13: Rc<str> = env_text_10(name, fallback);
    let var_v14: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_GAUGE_HIDDEN"); } LIT.with(|lit| lit.clone()) };
    let v15: Rc<str> = get_environment_variable_0(var_v14);
    let v16: bool = &*v15 == "1";
    if v16 {
        g_window.move({ x = -32000, y = -32000 });
        g_window.hide();
        ()
    };
    mute_11();
    let v17: Rc<dyn Fn() -> ()> = closure3();
    scheduleEvent(v17.clone(), 200i32);
    scheduleEvent(v17, 1000i32);
    let v18: Rc<dyn Fn() -> ()> = closure4(v13, v5, log_v2, log_v7, log_v9);
    scheduleEvent(v18, 3000i32);
    let v19: Rc<dyn Fn() -> ()> = closure16();
    scheduleEvent(v19, 90000i32);
    0i32
}
fn main() { #[cfg(target_arch = "wasm32")] { spiral_main(); return; }
    let main = std::thread::Builder::new().stack_size(1 << 30).spawn(spiral_main).unwrap();
    std::process::exit(match main.join() { Ok(code) => code, Err(_) => 1 });
}
