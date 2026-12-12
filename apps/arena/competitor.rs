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
enum US1 {
    US1_ReachFirst,
    US1_CurrentFirst,
    US1_Scored(i32, i32, i32, i32),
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
enum US3 {
    US3_Knight,
    US3_Target,
}
#[derive(Clone)]
enum US2 {
    US2_Some(US3),
    US2_None,
}
#[derive(Clone)]
enum US4 {
    US4_Some(i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32),
    US4_None,
}
#[derive(Clone)]
enum US5 {
    US5_Some(i32, i32),
    US5_None,
}
#[derive(Clone)]
enum US6 {
    US6_Stepped,
    US6_Throttled,
    US6_Cornered,
}
#[derive(Clone)]
enum US7 {
    US7_Free,
    US7_Ramp,
    US7_Occupied,
    US7_Blocked,
    US7_Unknown,
}
#[derive(Clone)]
enum US8 {
    US8_InReach,
    US8_OutOfReach,
    US8_NoTarget,
}
#[derive(Clone)]
enum US9 {
    US9_Strike,
    US9_Approach,
    US9_Hold,
}
#[derive(Clone)]
enum UH1 {
    UH1_Nil,
    UH1_Cons(Rc<str>, Rc<UH1>),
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
    let backend_v2: Rc<str> = get_environment_variable_1(var);
    let backend_v3: Rc<str> = Rc::<str>::from((backend_v2).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
    let backend_v4: Option<i32> = (backend_v3).trim().parse::<i32>().ok();
    let x_v5: Option<i32> = method2(backend_v4);
    let mut v6: Rc<dyn Fn((i32)) -> US0> = closure0();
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
fn env_text_3(mut var: Rc<str>, mut v1: Rc<str>) -> Rc<str> {
    let mut value: Rc<str> = get_environment_variable_1(var);
    let v3: bool = &*value == "";
    if v3 {
        v1
    } else {
        value
    }
}
fn disable_client_bot_4(mut v0: Rc<str>) -> () {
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
fn mute_5() -> () {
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
        let v2: bool = &*v1 == "1";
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
    let mut v8: bool = path_buf.clone().exists();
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
    let mut v1: bool = TibiaGaugeLog == nil;
    if v1 {
        TibiaGaugeLog = {};
        ()
    };
    table.insert(TibiaGaugeLog, v0.clone());
    g_logger.info(v0);
    log_flush_9()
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
        let v3: Rc<str> = string_concat(&["[tibia-gauge] game login error: ", &*v1]);
        write_log_line_8(v3);
        let v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: game login error"); } LIT.with(|lit| lit.clone()) };
        write_log_line_8(v4);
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
fn method11(mut v0: &Rc<RefCell<Mut2>>, mut x: Rc<str>) -> () {
    let mut s: Rc<str> = v0.borrow().l0.clone();
    let v3: Rc<str> = string_concat(&[&*s, &*x]);
    v0.borrow_mut().l0 = v3;
    ()
}
fn format_real_10(mut x: i32) -> Rc<str> {
    let mut v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
    let mut result: Rc<RefCell<Mut2>> = Rc::new(RefCell::new(Mut2 { l0: v1 }));
    let s_v3: Rc<str> = Rc::<str>::from(format!("{}", x));
    method11(&result, s_v3);
    let v4: Rc<str> = result.borrow().l0.clone();
    v4
}
fn player_present_12() -> bool {
    let mut v0: bool = g_game.getLocalPlayer() ~= nil;
    if v0 {
        let mut v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
        let v2: bool = g_game[v1]();
        v2
    } else {
        false
    }
}
fn live_monster_14(mut v0: any) -> bool {
    let mut v1: bool = (v0.clone()):isMonster();
    let v4: bool = if v1 {
        let v2: bool = (v0.clone()):isDead();
        let v3: bool = v2 == false;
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
fn adjacent_from_13(mut here_v0: i32, mut here_v1: i32, mut here_v2: i32, mut people: any, mut v4: i32, mut v5: i32) -> i32 {
    loop {
        let mut v6: i32 = #(people.clone());
        let mut v7: bool = v4 > v6;
        if v7 {
            return v5;
        } else {
            let mut index: i32 = v4.wrapping_add(1i32);
            let mut c: any = (people)[v4];
            let v10: bool = live_monster_14(c.clone());
            let v26: bool = if v10 {
                let v11: any = (c):getPosition();
                let mut v12: i32 = v11.x;
                let v13: i32 = v11.y;
                let v14: i32 = v11.z;
                let v15: bool = v12 > here_v0;
                let mut dx: i32 = if v15 {
                    let v16: i32 = v12.wrapping_sub(here_v0);
                    v16
                } else {
                    let v17: i32 = here_v0.wrapping_sub(v12);
                    v17
                };
                let v19: bool = v13 > here_v1;
                let mut dy: i32 = if v19 {
                    let v20: i32 = v13.wrapping_sub(here_v1);
                    v20
                } else {
                    let v21: i32 = here_v1.wrapping_sub(v13);
                    v21
                };
                let v23: bool = dx > dy;
                let v24: i32 = if v23 {
                    dx
                } else {
                    dy
                };
                let mut v25: bool = v24 <= 1i32;
                v25
            } else {
                false
            };
            let mut n: i32 = if v26 {
                let v27: i32 = v5.wrapping_add(1i32);
                v27
            } else {
                v5
            };
            (v4, v5) = (index, n);
            continue;
        }
    }
}
fn closure6(mut v0: i32, mut v1: i32, mut v2: i32, mut v3: i32, mut v4: US1, mut v5: Rc<RefCell<Mut0>>, mut v6: Rc<RefCell<Mut0>>, mut v7: Rc<RefCell<Mut0>>, mut v8: Rc<RefCell<Mut0>>, mut v9: Rc<RefCell<Mut1>>, mut v10: bool, mut v11: Rc<RefCell<Mut0>>, mut v12: Rc<RefCell<Mut0>>, mut v13: Rc<RefCell<Mut0>>, mut v14: Rc<Vec<std::cell::Cell<i32>>>, mut v15: any) -> Rc<dyn Fn(any) -> ()> {
    Rc::new(move |mut v16: any| -> () {
        let v17: Rc<str> = tostring(v15.clone());
        let v18: Rc<str> = tostring(v16);
        let v19: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("due to your"); } LIT.with(|lit| lit.clone()) };
        let v20: bool = v18.contains(&*v19);
        if v20 {
            let v21: i32 = g_clock.millis();
            v6.borrow_mut().l0 = v21;
            ()
        };
        let v22: i32 = g_clock.millis();
        let v23: i32 = v5.borrow().l0;
        let v24: i32 = v22.wrapping_sub(v23);
        let v29: Rc<str> = format_real_10(v24);
        let v31: Rc<str> = string_concat(&["[tibia-gauge] server text [", &*v17, "]: ", &*v18, " @t+", &*v29]);
        write_log_line_8(v31);
        let v32: i32 = g_game.getLocalPlayer():getSkillLevel(Skill.Shielding);
        let v33: i32 = v7.borrow().l0;
        let v34: bool = v32 != v33;
        if v34 {
            v7.borrow_mut().l0 = v32;
            let v35: Rc<str> = format_real_10(v32);
            let v38: Rc<str> = format_real_10(v24);
            let v40: Rc<str> = string_concat(&["[tibia-gauge] shield skill ", &*v35, " @t+", &*v38]);
            write_log_line_8(v40)
        };
        let v43: bool = if v10 {
            let v41: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("due to an attack"); } LIT.with(|lit| lit.clone()) };
            let v42: bool = v18.contains(&*v41);
            v42
        } else {
            false
        };
        if v43 {
            let v44: i32 = v12.borrow().l0;
            let v45: i32 = v44.wrapping_add(1i32);
            v12.borrow_mut().l0 = v45;
            let v46: bool = player_present_12();
            if v46 {
                let v47: any = g_game.getLocalPlayer():getPosition();
                let v48: i32 = v47.x;
                let v49: i32 = v47.y;
                let v50: i32 = v47.z;
                let v51: any = g_map.getSpectators({ x = v48, y = v49, z = v50 }, false);
                let v52: i32 = 1i32;
                let v53: i32 = 0i32;
                let v54: i32 = adjacent_from_13(v48, v49, v50, v51, v52, v53);
                let v55: Rc<str> = format_real_10(v24);
                let v58: Rc<str> = format_real_10(v54);
                let v61: Rc<str> = string_concat(&["[tibia-gauge] hit at ", &*v55, " ms with ", &*v58, " adjacent"]);
                write_log_line_8(v61)
            }
        }
    })
}
fn typed_c5(mut v0: i32, mut v1: i32, mut v2: i32, mut v3: i32, mut v4: US1, mut v5: Rc<RefCell<Mut0>>, mut v6: Rc<RefCell<Mut0>>, mut v7: Rc<RefCell<Mut0>>, mut v8: Rc<RefCell<Mut0>>, mut v9: Rc<RefCell<Mut1>>, mut v10: bool, mut v11: Rc<RefCell<Mut0>>, mut v12: Rc<RefCell<Mut0>>, mut v13: Rc<RefCell<Mut0>>, mut v14: Rc<Vec<std::cell::Cell<i32>>>) -> Rc<dyn Fn(any) -> Rc<dyn Fn(any) -> ()>> {
    Rc::new(move |mut v15: any| -> Rc<dyn Fn(any) -> ()> {
        closure6(v0, v1, v2, v3, v4.clone(), v5.clone(), v6.clone(), v7.clone(), v8.clone(), v9.clone(), v10, v11.clone(), v12.clone(), v13.clone(), v14.clone(), v15)
    })
}
fn labelled_15(mut separator: Rc<str>, mut name: Rc<str>, mut backend_v2: i32, mut a: Rc<str>) -> Rc<str> {
    loop {
        let v4: i32 = (name.clone().len() as i32);
        let mut v5: bool = backend_v2 >= v4;
        if v5 {
            return a;
        } else {
            let mut at: i32 = backend_v2.wrapping_add(1i32);
            let x_v7: usize = ((backend_v2) as usize);
            let x_v8: usize = ((at) as usize);
            let backend_v9: Rc<str> = Rc::<str>::from(&(name)[x_v7..x_v8]);
            let mut lower: Rc<str> = Rc::<str>::from(backend_v9.to_lowercase());
            let v11: bool = backend_v2 > 0i32;
            let v13: bool = if v11 {
                let mut v12: bool = &*lower != &*backend_v9;
                v12
            } else {
                false
            };
            let mut b: Rc<str> = if v13 {
                let v14: Rc<str> = string_concat(&[&*separator, &*lower]);
                v14
            } else {
                lower
            };
            let mut done: Rc<str> = string_concat(&[&*a, &*b]);
            (backend_v2, a) = (at, done);
            continue;
        }
    }
}
fn closure10(mut v0: i32, mut v1: i32, mut v2: i32, mut v3: i32, mut v4: US1, mut v5: Rc<RefCell<Mut0>>, mut v6: Rc<RefCell<Mut0>>, mut v7: Rc<RefCell<Mut0>>, mut v8: Rc<RefCell<Mut0>>, mut v9: Rc<RefCell<Mut1>>, mut v10: bool, mut v11: Rc<RefCell<Mut0>>, mut v12: Rc<RefCell<Mut0>>, mut v13: Rc<RefCell<Mut0>>, mut v14: Rc<Vec<std::cell::Cell<i32>>>, mut v15: any, mut v16: any) -> Rc<dyn Fn(any) -> ()> {
    Rc::new(move |mut v17: any| -> () {
        let v18: bool = (v16.clone()) ~= nil;
        let v20: bool = if v18 {
            let v19: bool = (v17) ~= nil;
            v19
        } else {
            false
        };
        if v20 {
            let v21: i32 = v5.borrow().l0;
            let v22: bool = v21 == 0i32;
            let v24: bool = if v22 {
                let v23: bool = (v15.clone()):isMonster();
                v23
            } else {
                false
            };
            if v24 {
                let mut v25: i32 = v16.x;
                let v26: i32 = v16.y;
                let v27: i32 = v16.z;
                let v28: i32 = (v15.clone()):getId();
                let v29: Rc<str> = format_real_10(v28);
                let v32: Rc<str> = format_real_10(v25);
                let v35: Rc<str> = format_real_10(v26);
                let v38: i32 = g_clock.millis();
                let v39: i32 = v8.borrow().l0;
                let v40: i32 = v38.wrapping_sub(v39);
                let v41: Rc<str> = format_real_10(v40);
                let v43: Rc<str> = string_concat(&["[tibia-gauge] monster ", &*v29, " moved to ", &*v32, ",", &*v35, " @login+", &*v41]);
                write_log_line_8(v43)
            } else {
                let v44: i32 = v5.borrow().l0;
                let v45: bool = v44 > 0i32;
                if v45 {
                    let v46: bool = (v15.clone()):isLocalPlayer();
                    let v55: US2 = if v46 {
                        let v47: US3 = US3::US3_Knight;
                        US2::US2_Some(v47)
                    } else {
                        let v49: any = g_game.getAttackingCreature();
                        let v50: bool = (v49) == (v15.clone());
                        if v50 {
                            let v51: US3 = US3::US3_Target;
                            US2::US2_Some(v51)
                        } else {
                            US2::US2_None
                        }
                    };
                    match v55 {
                        US2::US2_None => {
                            ()
                        }
                        US2::US2_Some(v56) => {
                            let v56: US3 = v56;
                            ;
                            ;
                            let v57: bool = match &v56 {
                                US3::US3_Knight => {
                                    true
                                }
                                _ => {
                                    false
                                }
                            };
                            let v69: Rc<str> = if v57 {
                                let v58: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("_"); } LIT.with(|lit| lit.clone()) };
                                let v59: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Knight"); } LIT.with(|lit| lit.clone()) };
                                let v60: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                let v61: bool = v59.starts_with(&*v60);
                                let v65: Rc<str> = if v61 {
                                    let v62: usize = ((0i32) as usize);
                                    let v63: usize = ((6i32) as usize);
                                    let v64: Rc<str> = Rc::<str>::from(&(v59)[v62..v63]);
                                    v64
                                } else {
                                    v59
                                };
                                let v66: i32 = 0i32;
                                labelled_15(v58, v65, v66, v60)
                            } else {
                                let v68: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                v68
                            };
                            let v70: bool = match v56 {
                                US3::US3_Target => {
                                    true
                                }
                                _ => {
                                    false
                                }
                            };
                            let v81: Rc<str> = if v70 {
                                let v71: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("_"); } LIT.with(|lit| lit.clone()) };
                                let v72: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Target"); } LIT.with(|lit| lit.clone()) };
                                let v73: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                let v74: bool = v72.starts_with(&*v73);
                                let v78: Rc<str> = if v74 {
                                    let v75: usize = ((0i32) as usize);
                                    let v76: usize = ((6i32) as usize);
                                    let v77: Rc<str> = Rc::<str>::from(&(v72)[v75..v76]);
                                    v77
                                } else {
                                    v72
                                };
                                let v79: i32 = 0i32;
                                labelled_15(v71, v78, v79, v73)
                            } else {
                                v69
                            };
                            let v82: i32 = v16.x;
                            let v83: i32 = v16.y;
                            let v84: i32 = v16.z;
                            let v86: Rc<str> = format_real_10(v82);
                            let v89: Rc<str> = format_real_10(v83);
                            let v92: i32 = g_clock.millis();
                            let v93: i32 = v5.borrow().l0;
                            let v94: i32 = v92.wrapping_sub(v93);
                            let v95: Rc<str> = format_real_10(v94);
                            let v97: Rc<str> = string_concat(&["[tibia-gauge] ", &*v81, " moved to ", &*v86, ",", &*v89, " @t+", &*v95]);
                            write_log_line_8(v97)
                        }
                    }
                }
            }
        }
    })
}
fn closure9(mut v0: i32, mut v1: i32, mut v2: i32, mut v3: i32, mut v4: US1, mut v5: Rc<RefCell<Mut0>>, mut v6: Rc<RefCell<Mut0>>, mut v7: Rc<RefCell<Mut0>>, mut v8: Rc<RefCell<Mut0>>, mut v9: Rc<RefCell<Mut1>>, mut v10: bool, mut v11: Rc<RefCell<Mut0>>, mut v12: Rc<RefCell<Mut0>>, mut v13: Rc<RefCell<Mut0>>, mut v14: Rc<Vec<std::cell::Cell<i32>>>, mut v15: any) -> Rc<dyn Fn(any) -> Rc<dyn Fn(any) -> ()>> {
    Rc::new(move |mut v16: any| -> Rc<dyn Fn(any) -> ()> {
        closure10(v0, v1, v2, v3, v4.clone(), v5.clone(), v6.clone(), v7.clone(), v8.clone(), v9.clone(), v10, v11.clone(), v12.clone(), v13.clone(), v14.clone(), v15.clone(), v16)
    })
}
fn closure8(mut v0: i32, mut v1: i32, mut v2: i32, mut v3: i32, mut v4: US1, mut v5: Rc<RefCell<Mut0>>, mut v6: Rc<RefCell<Mut0>>, mut v7: Rc<RefCell<Mut0>>, mut v8: Rc<RefCell<Mut0>>, mut v9: Rc<RefCell<Mut1>>, mut v10: bool, mut v11: Rc<RefCell<Mut0>>, mut v12: Rc<RefCell<Mut0>>, mut v13: Rc<RefCell<Mut0>>, mut v14: Rc<Vec<std::cell::Cell<i32>>>) -> Rc<dyn Fn(any) -> Rc<dyn Fn(any) -> Rc<dyn Fn(any) -> ()>>> {
    Rc::new(move |mut v15: any| -> Rc<dyn Fn(any) -> Rc<dyn Fn(any) -> ()>> {
        closure9(v0, v1, v2, v3, v4.clone(), v5.clone(), v6.clone(), v7.clone(), v8.clone(), v9.clone(), v10, v11.clone(), v12.clone(), v13.clone(), v14.clone(), v15)
    })
}
fn on_position_change_16(mut v0: Rc<dyn Fn(any) -> Rc<dyn Fn(any) -> Rc<dyn Fn(any) -> ()>>>) -> () {
    let mut handler: any = function(c, n, o) (v0)(c)(n)(o) end;
    connect(Creature, { onPositionChange = handler });
    connect(LocalPlayer, { onPositionChange = handler });
    ()
}
fn chasing_17(mut v0: bool) -> () {
    let mut wanted: i32 = if v0 {
        let mut v1: i32 = ChaseOpponent;
        v1
    } else {
        let v2: i32 = DontChase;
        v2
    };
    let v4: i32 = g_game.getChaseMode();
    let mut v5: bool = v4 != wanted;
    if v5 {
        g_game.setChaseMode(wanted);
        ()
    }
}
fn parity_summary_19() -> Rc<str> {
    let mut v0: bool = ArenaParity ~= nil;
    if v0 {
        let mut v1: Rc<str> = ArenaParity.summary();
        v1
    } else {
        let v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
        v2
    }
}
fn method21(mut v0: Rc<UH0>, mut v1: i32) -> i32 {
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
fn method22(mut v0: Rc<UH0>, mut v1: Rc<UH0>) -> Rc<UH0> {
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
fn method23(mut v0: Rc<UH0>, mut v1: Rc<UH0>) -> Rc<UH0> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(v2, v3, v4) => {
                let v2: i32 = v2;
                let v3: any = v3;
                let v4: Rc<UH0> = v4;
                let mut v5: bool = (v3.clone()):isDead();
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
fn method24(mut v0: Rc<UH0>, mut v1: Rc<UH0>) -> Rc<UH0> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(v2, v3, v4) => {
                let v2: i32 = v2;
                let v3: any = v3;
                let v4: Rc<UH0> = v4;
                let mut v5: bool = (v3.clone()):isDead();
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
fn forget_dead_20(mut v0: &Rc<RefCell<Mut1>>) -> i32 {
    let mut v1: Rc<UH0> = v0.borrow().l0.clone();
    let s_v2: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v3: Rc<UH0> = method22(v1, s_v2);
    let s_v4: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let mut dead: Rc<UH0> = method23(v3, s_v4);
    let mut v6: Rc<UH0> = v0.borrow().l0.clone();
    let s_v7: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let mut v8: Rc<UH0> = method22(v6, s_v7);
    let s_v9: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v10: Rc<UH0> = method24(v8, s_v9);
    v0.borrow_mut().l0 = v10;
    let mut s_v11: i32 = 0i32;
    method21(dead, s_v11)
}
fn positioned_monster_26(mut v0: any) -> bool {
    let mut v1: bool = (v0.clone()):isMonster();
    if v1 {
        let v2: bool = (v0):getPosition() ~= nil;
        v2
    } else {
        false
    }
}
fn positions_from_25(mut people: any, mut v1: i32, mut a_v2: Rc<str>) -> Rc<str> {
    loop {
        let v3: i32 = #(people.clone());
        let v4: bool = v1 > v3;
        if v4 {
            return a_v2;
        } else {
            let mut index: i32 = v1.wrapping_add(1i32);
            let mut c: any = (people)[v1];
            let mut v7: bool = positioned_monster_26(c.clone());
            let mut text: Rc<str> = if v7 {
                let mut v8: any = (c):getPosition();
                let x_v9: i32 = v8.x;
                let x_v10: i32 = v8.y;
                let x_v11: i32 = v8.z;
                let b_v12: Rc<str> = format_real_10(x_v9);
                let b_v15: Rc<str> = format_real_10(x_v10);
                let b_v18: Rc<str> = format_real_10(x_v11);
                let b_v19: Rc<str> = string_concat(&["", &*b_v12, ",", &*b_v15, ",", &*b_v18]);
                let v20: bool = &*a_v2 == "";
                if v20 {
                    b_v19
                } else {
                    let v22: Rc<str> = string_concat(&[&*a_v2, " ", &*b_v19]);
                    v22
                }
            } else {
                a_v2
            };
            (v1, a_v2) = (index, text);
            continue;
        }
    }
}
fn scan_sight_27(mut s_v0: i32, mut s_v1: i32, mut s_v2: i32, mut s_v3: i32, mut s_v4: US1, mut s_v5: i32, mut s_v6: &Rc<RefCell<Mut0>>, mut s_v7: i32, mut s_v8: &Rc<RefCell<Mut1>>, mut s_v9: &Rc<RefCell<Mut0>>, mut s_v10: bool, mut s_v11: &Rc<RefCell<Mut0>>, mut s_v12: &Rc<RefCell<Mut0>>, mut s_v13: &Rc<RefCell<Mut0>>, mut s_v14: &Rc<Vec<std::cell::Cell<i32>>>, mut s_v15: i32, mut s_v16: i32, mut s_v17: i32, mut s_v18: any, mut s_v19: any, mut v20: i32, mut v21: US5) -> US5 {
    loop {
        let v22: i32 = #(s_v18.clone());
        let v23: bool = v20 > v22;
        if v23 {
            return v21;
        } else {
            let mut index: i32 = v20.wrapping_add(1i32);
            let mut c: any = (s_v18)[v20];
            let v26: bool = live_monster_14(c.clone());
            let mut best: US5 = if v26 {
                let v27: any = (c.clone()):getPosition();
                let v28: i32 = v27.x;
                let v29: i32 = v27.y;
                let v30: i32 = v27.z;
                let v31: bool = v28 > s_v15;
                let mut dx: i32 = if v31 {
                    let v32: i32 = v28.wrapping_sub(s_v15);
                    v32
                } else {
                    let v33: i32 = s_v15.wrapping_sub(v28);
                    v33
                };
                let v35: bool = v29 > s_v16;
                let mut dy: i32 = if v35 {
                    let v36: i32 = v29.wrapping_sub(s_v16);
                    v36
                } else {
                    let v37: i32 = s_v16.wrapping_sub(v29);
                    v37
                };
                let v39: bool = dx > dy;
                let mut d: i32 = if v39 {
                    dx
                } else {
                    dy
                };
                let v101: bool = match &v21 {
                    US5::US5_None => {
                        true
                    }
                    US5::US5_Some(b_v41, b_v42) => {
                        let b_v41: i32 = *b_v41;
                        let b_v42: i32 = *b_v42;
                        let v43: bool = (c.clone()) == (s_v19.clone());
                        let v44: i32 = (c):getHealthPercent();
                        let v45: any = (s_v18)[b_v41];
                        let v46: bool = (v45.clone()) == (s_v19.clone());
                        let v47: i32 = (v45):getHealthPercent();
                        match &s_v4 {
                            US1::US1_CurrentFirst => {
                                let v58: bool = v43 != v46;
                                if v58 {
                                    v43
                                } else {
                                    let v59: bool = d <= 1i32;
                                    let v60: bool = b_v42 <= 1i32;
                                    let v61: bool = v59 != v60;
                                    if v61 {
                                        v59
                                    } else {
                                        let v62: bool = v44 != v47;
                                        if v62 {
                                            let v63: bool = v44 < v47;
                                            v63
                                        } else {
                                            let v64: bool = d < b_v42;
                                            v64
                                        }
                                    }
                                }
                            }
                            US1::US1_ReachFirst => {
                                let v48: bool = d <= 1i32;
                                let v49: bool = b_v42 <= 1i32;
                                let v50: bool = v48 != v49;
                                if v50 {
                                    v48
                                } else {
                                    let v51: bool = v43 != v46;
                                    if v51 {
                                        v43
                                    } else {
                                        let v52: bool = v44 != v47;
                                        if v52 {
                                            let v53: bool = v44 < v47;
                                            v53
                                        } else {
                                            let v54: bool = d < b_v42;
                                            v54
                                        }
                                    }
                                }
                            }
                            US1::US1_Scored(w_v68, w_v69, w_v70, w_v71) => {
                                let w_v68: i32 = *w_v68;
                                let w_v69: i32 = *w_v69;
                                let w_v70: i32 = *w_v70;
                                let w_v71: i32 = *w_v71;
                                let v72: i32 = if v43 {
                                    w_v68
                                } else {
                                    0i32
                                };
                                let v73: bool = d <= 1i32;
                                let v74: i32 = if v73 {
                                    w_v69
                                } else {
                                    0i32
                                };
                                let v75: i32 = v72.wrapping_add(v74);
                                let v76: i32 = w_v70.wrapping_mul(v44);
                                let v77: i32 = v76.wrapping_div(100i32);
                                let v78: i32 = v75.wrapping_add(v77);
                                let v79: i32 = w_v71.wrapping_mul(d);
                                let v80: i32 = v78.wrapping_add(v79);
                                let v81: i32 = if v46 {
                                    w_v68
                                } else {
                                    0i32
                                };
                                let v82: bool = b_v42 <= 1i32;
                                let v83: i32 = if v82 {
                                    w_v69
                                } else {
                                    0i32
                                };
                                let v84: i32 = v81.wrapping_add(v83);
                                let v85: i32 = w_v70.wrapping_mul(v47);
                                let v86: i32 = v85.wrapping_div(100i32);
                                let v87: i32 = v84.wrapping_add(v86);
                                let v88: i32 = w_v71.wrapping_mul(b_v42);
                                let v89: i32 = v87.wrapping_add(v88);
                                let v90: bool = v80 != v89;
                                if v90 {
                                    let v91: bool = v80 > v89;
                                    v91
                                } else {
                                    let v92: bool = v44 != v47;
                                    if v92 {
                                        let v93: bool = v44 < v47;
                                        v93
                                    } else {
                                        let v94: bool = d < b_v42;
                                        v94
                                    }
                                }
                            }
                        }
                    }
                };
                if v101 {
                    US5::US5_Some(v20, d)
                } else {
                    v21
                }
            } else {
                v21
            };
            (v20, v21) = (index, best);
            continue;
        }
    }
}
fn scan_threats_28(mut here_v0: i32, mut here_v1: i32, mut here_v2: i32, mut people: any, mut v4: i32, mut v5: i32, mut v6: US0) -> (i32, US0) {
    loop {
        let mut v7: i32 = #(people.clone());
        let mut v8: bool = v4 > v7;
        if v8 {
            return (v5, v6);
        } else {
            let mut index: i32 = v4.wrapping_add(1i32);
            let mut c: any = (people)[v4];
            let v11: bool = live_monster_14(c.clone());
            let v27: bool = if v11 {
                let mut v12: any = (c.clone()):getPosition();
                let v13: i32 = v12.x;
                let v14: i32 = v12.y;
                let v15: i32 = v12.z;
                let v16: bool = v13 > here_v0;
                let mut dx: i32 = if v16 {
                    let v17: i32 = v13.wrapping_sub(here_v0);
                    v17
                } else {
                    let v18: i32 = here_v0.wrapping_sub(v13);
                    v18
                };
                let v20: bool = v14 > here_v1;
                let mut dy: i32 = if v20 {
                    let v21: i32 = v14.wrapping_sub(here_v1);
                    v21
                } else {
                    let v22: i32 = here_v1.wrapping_sub(v14);
                    v22
                };
                let v24: bool = dx > dy;
                let mut v25: i32 = if v24 {
                    dx
                } else {
                    dy
                };
                let v26: bool = v25 <= 1i32;
                v26
            } else {
                false
            };
            let (mut t_v48, mut t_v49): (i32, US0) = if v27 {
                let v28: i32 = v5.wrapping_add(1i32);
                let v45: bool = match &v6 {
                    US0::US0_None => {
                        true
                    }
                    US0::US0_Some(first) => {
                        let mut first: i32 = *first;
                        let v30: any = (c):getPosition();
                        let v31: i32 = v30.x;
                        let v32: i32 = v30.y;
                        let v33: i32 = v30.z;
                        let v34: i32 = v31.wrapping_mul(100000i32);
                        let v35: i32 = v34.wrapping_add(v32);
                        let v36: any = (people)[first];
                        let v37: any = (v36):getPosition();
                        let v38: i32 = v37.x;
                        let v39: i32 = v37.y;
                        let v40: i32 = v37.z;
                        let v41: i32 = v38.wrapping_mul(100000i32);
                        let v42: i32 = v41.wrapping_add(v39);
                        let v43: bool = v35 < v42;
                        v43
                    }
                };
                let v47: US0 = if v45 {
                    US0::US0_Some(v4)
                } else {
                    v6
                };
                (v28, v47)
            } else {
                (v5, v6)
            };
            (v4, v5, v6) = (index, t_v48, t_v49);
            continue;
        }
    }
}
fn fill_29(mut v0: &Rc<Vec<std::cell::Cell<i32>>>, mut v1: i32) -> () {
    loop {
        let v2: bool = v1 < 66i32;
        if v2 {
            v0[v1 as usize].set(0i32);
            let mut i: i32 = v1.wrapping_add(1i32);
            v1 = i;
            continue;
        }
        return ();
    }
}
fn outputs_from_30(mut w: &Rc<Vec<std::cell::Cell<i32>>>, mut x_v1: i32, mut x_v2: i32, mut x_v3: i32, mut x_v4: i32, mut x_v5: i32, mut x_v6: i32, mut x_v7: i32, mut v8: i32, mut v9: i32, mut v10: i32, mut v11: i32) -> (bool, bool, bool) {
    loop {
        let mut v12: bool = v8 >= 6i32;
        if v12 {
            let v13: i32 = v9.wrapping_div(256i32);
            let v14: i32 = v10.wrapping_div(256i32);
            let v15: i32 = v11.wrapping_div(256i32);
            let v16: bool = v13 > 0i32;
            let v17: bool = v14 > 0i32;
            let v19: bool = if v17 {
                let v18: bool = v14 >= v15;
                v18
            } else {
                false
            };
            let v20: bool = v15 > 0i32;
            let v22: bool = if v20 {
                let v21: bool = v15 > v14;
                v21
            } else {
                false
            };
            return (v16, v19, v22);
        } else {
            let v23: i32 = v8.wrapping_mul(8i32);
            let v24: i32 = w[v23 as usize].get();
            let mut v25: i32 = v24.wrapping_mul(x_v1);
            let v26: i32 = v23.wrapping_add(1i32);
            let v27: i32 = w[v26 as usize].get();
            let v28: i32 = v27.wrapping_mul(x_v2);
            let v29: i32 = v25.wrapping_add(v28);
            let v30: i32 = v23.wrapping_add(2i32);
            let v31: i32 = w[v30 as usize].get();
            let v32: i32 = v31.wrapping_mul(x_v3);
            let v33: i32 = v29.wrapping_add(v32);
            let v34: i32 = v23.wrapping_add(3i32);
            let v35: i32 = w[v34 as usize].get();
            let v36: i32 = v35.wrapping_mul(x_v4);
            let v37: i32 = v33.wrapping_add(v36);
            let v38: i32 = v23.wrapping_add(4i32);
            let v39: i32 = w[v38 as usize].get();
            let v40: i32 = v39.wrapping_mul(x_v5);
            let v41: i32 = v23.wrapping_add(5i32);
            let v42: i32 = w[v41 as usize].get();
            let v43: i32 = v42.wrapping_mul(x_v6);
            let v44: i32 = v40.wrapping_add(v43);
            let v45: i32 = v23.wrapping_add(6i32);
            let v46: i32 = w[v45 as usize].get();
            let v47: i32 = v46.wrapping_mul(x_v7);
            let v48: i32 = v44.wrapping_add(v47);
            let v49: i32 = v23.wrapping_add(7i32);
            let v50: i32 = w[v49 as usize].get();
            let v51: i32 = v50.wrapping_mul(256i32);
            let v52: i32 = v48.wrapping_add(v51);
            let v53: i32 = v37.wrapping_add(v52);
            let h_v54: i32 = v53.wrapping_div(256i32);
            let v55: bool = h_v54 > 0i32;
            let mut a: i32 = if v55 {
                h_v54
            } else {
                0i32
            };
            let mut j: i32 = v8.wrapping_add(1i32);
            let v58: i32 = 48i32.wrapping_add(v8);
            let v59: i32 = w[v58 as usize].get();
            let v60: i32 = v59.wrapping_mul(a);
            let h_v61: i32 = v9.wrapping_add(v60);
            let v62: i32 = 54i32.wrapping_add(v8);
            let v63: i32 = w[v62 as usize].get();
            let v64: i32 = v63.wrapping_mul(a);
            let mut e: i32 = v10.wrapping_add(v64);
            let v66: i32 = 60i32.wrapping_add(v8);
            let v67: i32 = w[v66 as usize].get();
            let v68: i32 = v67.wrapping_mul(a);
            let mut r: i32 = v11.wrapping_add(v68);
            (v8, v9, v10, v11) = (j, h_v61, e, r);
            continue;
        }
    }
}
fn arena_protection_zone_dy35_37(mut v0: i32) -> bool {
    let mut v1: bool = v0 >= 7i32;
    let v3: bool = if v1 {
        let v2: bool = v0 <= 14i32;
        v2
    } else {
        false
    };
    let mut v7: bool = if v3 {
        true
    } else {
        let v4: bool = v0 >= 21i32;
        if v4 {
            let mut v5: bool = v0 <= 23i32;
            v5
        } else {
            false
        }
    };
    let v11: bool = if v7 {
        true
    } else {
        let mut v8: bool = v0 >= 25i32;
        if v8 {
            let v9: bool = v0 <= 27i32;
            v9
        } else {
            false
        }
    };
    let v15: bool = if v11 {
        true
    } else {
        let mut v12: bool = v0 >= 29i32;
        if v12 {
            let v13: bool = v0 <= 31i32;
            v13
        } else {
            false
        }
    };
    if v15 {
        true
    } else {
        let v16: bool = v0 >= 33i32;
        if v16 {
            let v17: bool = v0 <= 40i32;
            v17
        } else {
            false
        }
    }
}
fn arena_protection_zone_dy36_38(mut v0: i32) -> bool {
    let mut v1: bool = v0 >= 7i32;
    let v3: bool = if v1 {
        let v2: bool = v0 <= 14i32;
        v2
    } else {
        false
    };
    let mut v7: bool = if v3 {
        true
    } else {
        let v4: bool = v0 >= 21i32;
        if v4 {
            let mut v5: bool = v0 <= 23i32;
            v5
        } else {
            false
        }
    };
    let v11: bool = if v7 {
        true
    } else {
        let mut v8: bool = v0 >= 25i32;
        if v8 {
            let v9: bool = v0 <= 27i32;
            v9
        } else {
            false
        }
    };
    let v15: bool = if v11 {
        true
    } else {
        let mut v12: bool = v0 >= 29i32;
        if v12 {
            let v13: bool = v0 <= 31i32;
            v13
        } else {
            false
        }
    };
    if v15 {
        true
    } else {
        let v16: bool = v0 >= 33i32;
        if v16 {
            let v17: bool = v0 <= 40i32;
            v17
        } else {
            false
        }
    }
}
fn arena_protection_zone_11_45(mut v0: i32, mut v1: i32) -> bool {
    let v2: bool = v1 == 5i32;
    if v2 {
        let v3: bool = v0 >= 33i32;
        if v3 {
            let v4: bool = v0 <= 40i32;
            v4
        } else {
            false
        }
    } else {
        false
    }
}
fn arena_protection_zone_10_44(mut dx: i32, mut dy: i32) -> bool {
    let v2: bool = dy == 2i32;
    if v2 {
        let v3: bool = dx >= 33i32;
        if v3 {
            let v4: bool = dx <= 40i32;
            v4
        } else {
            false
        }
    } else {
        let mut v6: bool = dy == 3i32;
        if v6 {
            let mut v7: bool = dx >= 33i32;
            if v7 {
                let mut v8: bool = dx <= 40i32;
                v8
            } else {
                false
            }
        } else {
            let v10: bool = dy == 4i32;
            if v10 {
                let v11: bool = dx >= 33i32;
                if v11 {
                    let mut v12: bool = dx <= 40i32;
                    v12
                } else {
                    false
                }
            } else {
                arena_protection_zone_11_45(dx, dy)
            }
        }
    }
}
fn arena_protection_zone_9_43(mut dx: i32, mut dy: i32) -> bool {
    let v2: bool = dy == 0i32;
    if v2 {
        let v3: bool = dx >= 7i32;
        let mut v5: bool = if v3 {
            let v4: bool = dx <= 14i32;
            v4
        } else {
            false
        };
        if v5 {
            true
        } else {
            let mut v6: bool = dx >= 21i32;
            if v6 {
                let mut v7: bool = dx <= 40i32;
                v7
            } else {
                false
            }
        }
    } else {
        let v10: bool = dy == 1i32;
        if v10 {
            let v11: bool = dx >= 8i32;
            let v13: bool = if v11 {
                let mut v12: bool = dx <= 14i32;
                v12
            } else {
                false
            };
            if v13 {
                true
            } else {
                let v14: bool = dx >= 33i32;
                if v14 {
                    let v15: bool = dx <= 40i32;
                    v15
                } else {
                    false
                }
            }
        } else {
            arena_protection_zone_10_44(dx, dy)
        }
    }
}
fn arena_protection_zone_8_42(mut dx: i32, mut dy: i32) -> bool {
    let v2: bool = dy == -2i32;
    if v2 {
        let v3: bool = dx >= 7i32;
        let mut v5: bool = if v3 {
            let v4: bool = dx <= 14i32;
            v4
        } else {
            false
        };
        if v5 {
            true
        } else {
            let mut v6: bool = dx >= 21i32;
            if v6 {
                let mut v7: bool = dx <= 40i32;
                v7
            } else {
                false
            }
        }
    } else {
        let v10: bool = dy == -1i32;
        if v10 {
            let v11: bool = dx >= 7i32;
            let v13: bool = if v11 {
                let mut v12: bool = dx <= 14i32;
                v12
            } else {
                false
            };
            if v13 {
                true
            } else {
                let v14: bool = dx >= 21i32;
                if v14 {
                    let v15: bool = dx <= 40i32;
                    v15
                } else {
                    false
                }
            }
        } else {
            arena_protection_zone_9_43(dx, dy)
        }
    }
}
fn arena_protection_zone_7_41(mut dx: i32, mut dy: i32) -> bool {
    let v2: bool = dy == -4i32;
    if v2 {
        let v3: bool = dx >= 7i32;
        let mut v5: bool = if v3 {
            let v4: bool = dx <= 14i32;
            v4
        } else {
            false
        };
        if v5 {
            true
        } else {
            let mut v6: bool = dx >= 21i32;
            if v6 {
                let mut v7: bool = dx <= 40i32;
                v7
            } else {
                false
            }
        }
    } else {
        let v10: bool = dy == -3i32;
        if v10 {
            let v11: bool = dx >= 7i32;
            let v13: bool = if v11 {
                let mut v12: bool = dx <= 14i32;
                v12
            } else {
                false
            };
            if v13 {
                true
            } else {
                let v14: bool = dx >= 21i32;
                if v14 {
                    let v15: bool = dx <= 40i32;
                    v15
                } else {
                    false
                }
            }
        } else {
            arena_protection_zone_8_42(dx, dy)
        }
    }
}
fn arena_protection_zone_6_40(mut dx: i32, mut dy: i32) -> bool {
    let v2: bool = dy == -6i32;
    if v2 {
        let v3: bool = dx >= 7i32;
        let mut v5: bool = if v3 {
            let v4: bool = dx <= 14i32;
            v4
        } else {
            false
        };
        if v5 {
            true
        } else {
            let mut v6: bool = dx >= 21i32;
            if v6 {
                let mut v7: bool = dx <= 40i32;
                v7
            } else {
                false
            }
        }
    } else {
        let v10: bool = dy == -5i32;
        if v10 {
            let v11: bool = dx >= 7i32;
            let v13: bool = if v11 {
                let mut v12: bool = dx <= 14i32;
                v12
            } else {
                false
            };
            if v13 {
                true
            } else {
                let v14: bool = dx >= 21i32;
                if v14 {
                    let v15: bool = dx <= 40i32;
                    v15
                } else {
                    false
                }
            }
        } else {
            arena_protection_zone_7_41(dx, dy)
        }
    }
}
fn arena_protection_zone_5_39(mut dx: i32, mut dy: i32) -> bool {
    let v2: bool = dy == -8i32;
    if v2 {
        let v3: bool = dx >= 7i32;
        let mut v5: bool = if v3 {
            let v4: bool = dx <= 14i32;
            v4
        } else {
            false
        };
        if v5 {
            true
        } else {
            let mut v6: bool = dx >= 21i32;
            if v6 {
                let mut v7: bool = dx <= 40i32;
                v7
            } else {
                false
            }
        }
    } else {
        let v10: bool = dy == -7i32;
        if v10 {
            let v11: bool = dx >= 7i32;
            let v13: bool = if v11 {
                let mut v12: bool = dx <= 14i32;
                v12
            } else {
                false
            };
            if v13 {
                true
            } else {
                let v14: bool = dx >= 21i32;
                if v14 {
                    let v15: bool = dx <= 40i32;
                    v15
                } else {
                    false
                }
            }
        } else {
            arena_protection_zone_6_40(dx, dy)
        }
    }
}
fn arena_protection_zone_4_36(mut dx: i32, mut dy: i32) -> bool {
    let v2: bool = dy == -10i32;
    if v2 {
        arena_protection_zone_dy35_37(dx)
    } else {
        let v4: bool = dy == -9i32;
        if v4 {
            arena_protection_zone_dy36_38(dx)
        } else {
            arena_protection_zone_5_39(dx, dy)
        }
    }
}
fn arena_protection_zone_3_35(mut dx: i32, mut dy: i32) -> bool {
    let v2: bool = dy == -20i32;
    if v2 {
        let v3: bool = dx >= 38i32;
        if v3 {
            let v4: bool = dx <= 45i32;
            v4
        } else {
            false
        }
    } else {
        let mut v6: bool = dy == -19i32;
        if v6 {
            let mut v7: bool = dx >= 38i32;
            if v7 {
                let mut v8: bool = dx <= 45i32;
                v8
            } else {
                false
            }
        } else {
            let v10: bool = dy == -18i32;
            if v10 {
                let v11: bool = dx >= 38i32;
                if v11 {
                    let mut v12: bool = dx <= 45i32;
                    v12
                } else {
                    false
                }
            } else {
                arena_protection_zone_4_36(dx, dy)
            }
        }
    }
}
fn arena_protection_zone_2_34(mut dx: i32, mut dy: i32) -> bool {
    let v2: bool = dy == -23i32;
    if v2 {
        let v3: bool = dx >= 41i32;
        if v3 {
            let v4: bool = dx <= 45i32;
            v4
        } else {
            false
        }
    } else {
        let mut v6: bool = dy == -22i32;
        if v6 {
            let mut v7: bool = dx >= 41i32;
            if v7 {
                let mut v8: bool = dx <= 45i32;
                v8
            } else {
                false
            }
        } else {
            let v10: bool = dy == -21i32;
            if v10 {
                let v11: bool = dx >= 38i32;
                if v11 {
                    let mut v12: bool = dx <= 45i32;
                    v12
                } else {
                    false
                }
            } else {
                arena_protection_zone_3_35(dx, dy)
            }
        }
    }
}
fn arena_protection_zone_1_33(mut dx: i32, mut dy: i32) -> bool {
    let v2: bool = dy == -26i32;
    if v2 {
        let v3: bool = dx >= 41i32;
        if v3 {
            let v4: bool = dx <= 45i32;
            v4
        } else {
            false
        }
    } else {
        let mut v6: bool = dy == -25i32;
        if v6 {
            let mut v7: bool = dx >= 41i32;
            if v7 {
                let mut v8: bool = dx <= 45i32;
                v8
            } else {
                false
            }
        } else {
            let v10: bool = dy == -24i32;
            if v10 {
                let v11: bool = dx >= 41i32;
                if v11 {
                    let mut v12: bool = dx <= 45i32;
                    v12
                } else {
                    false
                }
            } else {
                arena_protection_zone_2_34(dx, dy)
            }
        }
    }
}
fn arena_protection_zone_32(mut dx: i32, mut dy: i32) -> bool {
    let v2: bool = dy == -29i32;
    if v2 {
        let v3: bool = dx >= 41i32;
        let mut v5: bool = if v3 {
            let v4: bool = dx <= 43i32;
            v4
        } else {
            false
        };
        if v5 {
            true
        } else {
            let mut v6: bool = dx == 45i32;
            v6
        }
    } else {
        let mut v8: bool = dy == -28i32;
        if v8 {
            let v9: bool = dx >= 41i32;
            let v11: bool = if v9 {
                let v10: bool = dx <= 43i32;
                v10
            } else {
                false
            };
            if v11 {
                true
            } else {
                let mut v12: bool = dx == 45i32;
                v12
            }
        } else {
            let v14: bool = dy == -27i32;
            if v14 {
                let v15: bool = dx >= 40i32;
                if v15 {
                    let v16: bool = dx <= 45i32;
                    v16
                } else {
                    false
                }
            } else {
                arena_protection_zone_1_33(dx, dy)
            }
        }
    }
}
fn walk_footing_48(mut v0: bool) -> US7 {
    if v0 {
        US7::US7_Ramp
    } else {
        US7::US7_Free
    }
}
fn footing_of_47(mut v0: bool, mut v1: bool, mut floor_change: bool, mut v3: bool) -> US7 {
    let v4: bool = v0 == false;
    if v4 {
        US7::US7_Unknown
    } else {
        if v1 {
            walk_footing_48(floor_change)
        } else {
            if v3 {
                US7::US7_Occupied
            } else {
                US7::US7_Blocked
            }
        }
    }
}
fn footing_at_46(mut v0: i32, mut v1: i32, mut v2: i32) -> US7 {
    let mut tile: any = g_map.getTile({ x = v0, y = v1, z = v2 });
    let v4: bool = (tile.clone()) ~= nil;
    if v4 {
        let mut present: bool = true;
        let mut walkable: bool = (tile.clone()):isWalkable();
        let mut floor_change: bool = (tile.clone()):hasFloorChange();
        let mut through_creatures: bool = (tile):isWalkable(true);
        footing_of_47(present, walkable, floor_change, through_creatures)
    } else {
        US7::US7_Unknown
    }
}
fn diagonal_south_52(mut v0: i32, mut v1: i32) -> bool {
    let v2: bool = v0 == 1i32;
    let v4: bool = if v2 {
        let v3: bool = v1 == 1i32;
        v3
    } else {
        false
    };
    if v4 {
        let mut v5: any = SouthEast;
        let mut v6: bool = g_game.walk(v5) ~= false;
        v6
    } else {
        let mut v7: bool = v0 == -1i32;
        let v9: bool = if v7 {
            let mut v8: bool = v1 == 1i32;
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
fn diagonal_step_51(mut dx: i32, mut dy: i32) -> bool {
    let v2: bool = dx == 1i32;
    let v4: bool = if v2 {
        let v3: bool = dy == -1i32;
        v3
    } else {
        false
    };
    if v4 {
        let mut v5: any = NorthEast;
        let mut v6: bool = g_game.walk(v5) ~= false;
        v6
    } else {
        let mut v7: bool = dx == -1i32;
        let v9: bool = if v7 {
            let mut v8: bool = dy == -1i32;
            v8
        } else {
            false
        };
        if v9 {
            let v10: any = NorthWest;
            let v11: bool = g_game.walk(v10) ~= false;
            v11
        } else {
            diagonal_south_52(dx, dy)
        }
    }
}
fn south_or_west_step_50(mut dx: i32, mut dy: i32) -> bool {
    let v2: bool = dx == 0i32;
    let v4: bool = if v2 {
        let v3: bool = dy == 1i32;
        v3
    } else {
        false
    };
    if v4 {
        let mut v5: any = South;
        let mut v6: bool = g_game.walk(v5) ~= false;
        v6
    } else {
        let mut v7: bool = dx == -1i32;
        let v9: bool = if v7 {
            let mut v8: bool = dy == 0i32;
            v8
        } else {
            false
        };
        if v9 {
            let v10: any = West;
            let v11: bool = g_game.walk(v10) ~= false;
            v11
        } else {
            diagonal_step_51(dx, dy)
        }
    }
}
fn step_49(mut dx: i32, mut dy: i32) -> bool {
    let v2: bool = dx == 0i32;
    let v4: bool = if v2 {
        let v3: bool = dy == -1i32;
        v3
    } else {
        false
    };
    if v4 {
        let mut v5: any = North;
        let mut v6: bool = g_game.walk(v5) ~= false;
        v6
    } else {
        let mut v7: bool = dx == 1i32;
        let v9: bool = if v7 {
            let mut v8: bool = dy == 0i32;
            v8
        } else {
            false
        };
        if v9 {
            let v10: any = East;
            let v11: bool = g_game.walk(v10) ~= false;
            v11
        } else {
            south_or_west_step_50(dx, dy)
        }
    }
}
fn near_from_53(mut r_v0: i32, mut r_v1: i32, mut r_v2: i32, mut r_v3: i32, mut r_v4: US1, mut r_v5: i32, mut r_v6: &Rc<RefCell<Mut0>>, mut r_v7: i32, mut r_v8: &Rc<RefCell<Mut1>>, mut r_v9: &Rc<RefCell<Mut0>>, mut r_v10: bool, mut r_v11: &Rc<RefCell<Mut0>>, mut r_v12: &Rc<RefCell<Mut0>>, mut r_v13: &Rc<RefCell<Mut0>>, mut r_v14: &Rc<Vec<std::cell::Cell<i32>>>, mut r_v15: i32, mut r_v16: i32, mut r_v17: i32, mut r_v18: i32, mut r_v19: i32, mut r_v20: i32, mut r_v21: any, mut r_v22: i32, mut r_v23: i32, mut r_v24: i32, mut v25: i32, mut a_v26: Rc<str>) -> Rc<str> {
    loop {
        let v27: i32 = #(r_v21.clone());
        let v28: bool = v25 > v27;
        if v28 {
            return a_v26;
        } else {
            let mut index: i32 = v25.wrapping_add(1i32);
            let mut c: any = (r_v21)[v25];
            let v31: bool = live_monster_14(c.clone());
            let mut near: bool = if v31 {
                let v32: any = (c.clone()):getPosition();
                let v33: i32 = v32.x;
                let v34: i32 = v32.y;
                let v35: i32 = v32.z;
                let v36: bool = v33 > r_v15;
                let mut dx: i32 = if v36 {
                    let v37: i32 = v33.wrapping_sub(r_v15);
                    v37
                } else {
                    let v38: i32 = r_v15.wrapping_sub(v33);
                    v38
                };
                let v40: bool = v34 > r_v16;
                let mut dy: i32 = if v40 {
                    let v41: i32 = v34.wrapping_sub(r_v16);
                    v41
                } else {
                    let v42: i32 = r_v16.wrapping_sub(v34);
                    v42
                };
                let v44: bool = dx > dy;
                let v45: i32 = if v44 {
                    dx
                } else {
                    dy
                };
                let v46: bool = v45 <= 2i32;
                v46
            } else {
                false
            };
            let mut text: Rc<str> = if near {
                let v48: any = (c):getPosition();
                let x_v49: i32 = v48.x;
                let x_v50: i32 = v48.y;
                let x_v51: i32 = v48.z;
                let b_v52: Rc<str> = format_real_10(x_v49);
                let b_v55: Rc<str> = format_real_10(x_v50);
                let b_v58: Rc<str> = format_real_10(x_v51);
                let b_v59: Rc<str> = string_concat(&["", &*b_v52, ",", &*b_v55, ",", &*b_v58]);
                let v60: bool = &*a_v26 == "";
                if v60 {
                    b_v59
                } else {
                    let v62: Rc<str> = string_concat(&[&*a_v26, " ", &*b_v59]);
                    v62
                }
            } else {
                a_v26
            };
            (v25, a_v26) = (index, text);
            continue;
        }
    }
}
fn attempt_from_31(mut r_v0: i32, mut r_v1: i32, mut r_v2: i32, mut r_v3: i32, mut r_v4: US1, mut r_v5: i32, mut r_v6: &Rc<RefCell<Mut0>>, mut r_v7: i32, mut r_v8: &Rc<RefCell<Mut1>>, mut r_v9: &Rc<RefCell<Mut0>>, mut r_v10: bool, mut r_v11: &Rc<RefCell<Mut0>>, mut r_v12: &Rc<RefCell<Mut0>>, mut r_v13: &Rc<RefCell<Mut0>>, mut r_v14: &Rc<Vec<std::cell::Cell<i32>>>, mut x_v15: i32, mut x_v16: i32, mut s_v17: i32, mut r_v18: i32, mut r_v19: i32, mut r_v20: i32, mut r_v21: any, mut r_v22: i32, mut r_v23: i32, mut r_v24: i32, mut v25: i32) -> (US6, i32) {
    loop {
        let v26: bool = v25 >= 7i32;
        if v26 {
            let v27: US6 = US6::US6_Cornered;
            return (v27, 0i32);
        } else {
            let v28: bool = v25 == 0i32;
            let (mut o_v53, mut o_v54, mut o_v55): (i32, i32, bool) = if v28 {
                (r_v22, r_v23, true)
            } else {
                let v29: bool = v25 == 1i32;
                let (mut v50, mut v51, mut v52): (i32, i32, bool) = if v29 {
                    (r_v22, 0i32, true)
                } else {
                    let v30: bool = v25 == 2i32;
                    let (mut v47, mut v48, mut v49): (i32, i32, bool) = if v30 {
                        (0i32, r_v23, true)
                    } else {
                        let v31: bool = v25 <= 4i32;
                        let (mut v44, mut v45, mut v46): (i32, i32, bool) = if v31 {
                            let v32: bool = v25 == 3i32;
                            let (mut v35, mut v36, mut v37): (i32, i32, bool) = if v32 {
                                let v33: bool = r_v22 == 0i32;
                                (1i32, r_v23, v33)
                            } else {
                                let v34: bool = r_v22 == 0i32;
                                (-1i32, r_v23, v34)
                            };
                            (v35, v36, v37)
                        } else {
                            let v38: bool = v25 == 5i32;
                            let (mut v41, mut v42, mut v43): (i32, i32, bool) = if v38 {
                                let v39: bool = r_v23 == 0i32;
                                (r_v22, 1i32, v39)
                            } else {
                                let v40: bool = r_v23 == 0i32;
                                (r_v22, -1i32, v40)
                            };
                            (v41, v42, v43)
                        };
                        (v44, v45, v46)
                    };
                    (v47, v48, v49)
                };
                (v50, v51, v52)
            };
            let v59: bool = if o_v55 {
                let v56: bool = o_v53 != 0i32;
                if v56 {
                    true
                } else {
                    let v57: bool = o_v54 != 0i32;
                    v57
                }
            } else {
                false
            };
            let v69: bool = if v59 {
                let s_v60: i32 = x_v15.wrapping_add(o_v53);
                let s_v61: i32 = x_v16.wrapping_add(o_v54);
                let mut dx: i32 = s_v60.wrapping_sub(1933i32);
                let mut dy: i32 = s_v61.wrapping_sub(1350i32);
                let v64: bool = arena_protection_zone_32(dx, dy);
                let v67: US7 = if v64 {
                    US7::US7_Blocked
                } else {
                    footing_at_46(s_v60, s_v61, s_v17)
                };
                match v67 {
                    US7::US7_Free => {
                        true
                    }
                    _ => {
                        false
                    }
                }
            } else {
                false
            };
            if v69 {
                let v70: bool = step_49(o_v53, o_v54);
                if v70 {
                    let v71: i32 = g_clock.millis();
                    let v72: i32 = r_v6.borrow().l0;
                    let mut t: i32 = v71.wrapping_sub(v72);
                    let b_v74: Rc<str> = format_real_10(x_v15);
                    let b_v77: Rc<str> = format_real_10(x_v16);
                    let b_v80: Rc<str> = format_real_10(s_v17);
                    let mut index: i32 = 1i32;
                    let mut text: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                    let mut near: Rc<str> = near_from_53(r_v0, r_v1, r_v2, r_v3, r_v4, r_v5, r_v6, r_v7, r_v8, r_v9, r_v10, r_v11, r_v12, r_v13, r_v14, x_v15, x_v16, s_v17, r_v18, r_v19, r_v20, r_v21, r_v22, r_v23, r_v24, index, text);
                    let b_v87: Rc<str> = format_real_10(o_v53);
                    let b_v90: Rc<str> = format_real_10(o_v54);
                    let b_v93: Rc<str> = format_real_10(t);
                    let mut line: Rc<str> = string_concat(&["[tibia-gauge] step away from ", &*b_v74, ",", &*b_v77, ",", &*b_v80, " by ", &*b_v87, ",", &*b_v90, " @t+", &*b_v93, " near ", &*near]);
                    write_log_line_8(line);
                    let v98: bool = o_v53 != 0i32;
                    let v100: bool = if v98 {
                        let v99: bool = o_v54 != 0i32;
                        v99
                    } else {
                        false
                    };
                    let v101: i32 = if v100 {
                        3i32
                    } else {
                        1i32
                    };
                    let v102: i32 = 650i32.wrapping_mul(v101);
                    let v103: i32 = r_v24.wrapping_add(v102);
                    let v104: US6 = US6::US6_Stepped;
                    return (v104, v103);
                } else {
                    let v105: US6 = US6::US6_Throttled;
                    return (v105, 0i32);
                }
            } else {
                let mut slot: i32 = v25.wrapping_add(1i32);
                v25 = slot;
                continue;
            }
        }
    }
}
fn adjacent_from_54(mut r_v0: i32, mut r_v1: i32, mut r_v2: i32, mut r_v3: i32, mut r_v4: US1, mut r_v5: i32, mut r_v6: &Rc<RefCell<Mut0>>, mut r_v7: i32, mut r_v8: &Rc<RefCell<Mut1>>, mut r_v9: &Rc<RefCell<Mut0>>, mut r_v10: bool, mut r_v11: &Rc<RefCell<Mut0>>, mut r_v12: &Rc<RefCell<Mut0>>, mut r_v13: &Rc<RefCell<Mut0>>, mut r_v14: &Rc<Vec<std::cell::Cell<i32>>>, mut r_v15: i32, mut r_v16: i32, mut r_v17: i32, mut r_v18: i32, mut r_v19: i32, mut r_v20: i32, mut r_v21: any, mut r_v22: i32, mut r_v23: i32, mut r_v24: i32, mut v25: i32, mut a_v26: Rc<str>) -> Rc<str> {
    loop {
        let v27: i32 = #(r_v21.clone());
        let v28: bool = v25 > v27;
        if v28 {
            return a_v26;
        } else {
            let mut index: i32 = v25.wrapping_add(1i32);
            let mut c: any = (r_v21)[v25];
            let v31: bool = positioned_monster_26(c.clone());
            let mut close: bool = if v31 {
                let v32: any = (c.clone()):getPosition();
                let v33: i32 = v32.x;
                let v34: i32 = v32.y;
                let v35: i32 = v32.z;
                let v36: bool = v33 > r_v15;
                let mut dx: i32 = if v36 {
                    let v37: i32 = v33.wrapping_sub(r_v15);
                    v37
                } else {
                    let v38: i32 = r_v15.wrapping_sub(v33);
                    v38
                };
                let v40: bool = v34 > r_v16;
                let mut dy: i32 = if v40 {
                    let v41: i32 = v34.wrapping_sub(r_v16);
                    v41
                } else {
                    let v42: i32 = r_v16.wrapping_sub(v34);
                    v42
                };
                let v44: bool = dx > dy;
                let v45: i32 = if v44 {
                    dx
                } else {
                    dy
                };
                let v46: bool = v45 <= 1i32;
                v46
            } else {
                false
            };
            let mut text: Rc<str> = if close {
                let v48: any = (c):getPosition();
                let x_v49: i32 = v48.x;
                let x_v50: i32 = v48.y;
                let x_v51: i32 = v48.z;
                let b_v52: Rc<str> = format_real_10(x_v49);
                let b_v55: Rc<str> = format_real_10(x_v50);
                let b_v58: Rc<str> = format_real_10(x_v51);
                let b_v59: Rc<str> = string_concat(&["", &*b_v52, ",", &*b_v55, ",", &*b_v58]);
                let v60: bool = &*a_v26 == "";
                if v60 {
                    b_v59
                } else {
                    let v62: Rc<str> = string_concat(&[&*a_v26, " ", &*b_v59]);
                    v62
                }
            } else {
                a_v26
            };
            (v25, a_v26) = (index, text);
            continue;
        }
    }
}
fn rejected_from_55(mut r_v0: i32, mut r_v1: i32, mut r_v2: i32, mut r_v3: i32, mut r_v4: US1, mut r_v5: i32, mut r_v6: &Rc<RefCell<Mut0>>, mut r_v7: i32, mut r_v8: &Rc<RefCell<Mut1>>, mut r_v9: &Rc<RefCell<Mut0>>, mut r_v10: bool, mut r_v11: &Rc<RefCell<Mut0>>, mut r_v12: &Rc<RefCell<Mut0>>, mut r_v13: &Rc<RefCell<Mut0>>, mut r_v14: &Rc<Vec<std::cell::Cell<i32>>>, mut r_v15: i32, mut r_v16: i32, mut r_v17: i32, mut r_v18: i32, mut r_v19: i32, mut r_v20: i32, mut r_v21: any, mut r_v22: i32, mut r_v23: i32, mut r_v24: i32, mut v25: i32, mut a_v26: Rc<str>) -> Rc<str> {
    loop {
        let v27: bool = v25 >= 7i32;
        if v27 {
            return a_v26;
        } else {
            let v28: bool = v25 == 0i32;
            let (mut o_v53, mut o_v54, mut o_v55): (i32, i32, bool) = if v28 {
                (r_v22, r_v23, true)
            } else {
                let v29: bool = v25 == 1i32;
                let (mut v50, mut v51, mut v52): (i32, i32, bool) = if v29 {
                    (r_v22, 0i32, true)
                } else {
                    let v30: bool = v25 == 2i32;
                    let (mut v47, mut v48, mut v49): (i32, i32, bool) = if v30 {
                        (0i32, r_v23, true)
                    } else {
                        let v31: bool = v25 <= 4i32;
                        let (mut v44, mut v45, mut v46): (i32, i32, bool) = if v31 {
                            let v32: bool = v25 == 3i32;
                            let (mut v35, mut v36, mut v37): (i32, i32, bool) = if v32 {
                                let v33: bool = r_v22 == 0i32;
                                (1i32, r_v23, v33)
                            } else {
                                let v34: bool = r_v22 == 0i32;
                                (-1i32, r_v23, v34)
                            };
                            (v35, v36, v37)
                        } else {
                            let v38: bool = v25 == 5i32;
                            let (mut v41, mut v42, mut v43): (i32, i32, bool) = if v38 {
                                let v39: bool = r_v23 == 0i32;
                                (r_v22, 1i32, v39)
                            } else {
                                let v40: bool = r_v23 == 0i32;
                                (r_v22, -1i32, v40)
                            };
                            (v41, v42, v43)
                        };
                        (v44, v45, v46)
                    };
                    (v47, v48, v49)
                };
                (v50, v51, v52)
            };
            let mut slot: i32 = v25.wrapping_add(1i32);
            let v60: bool = if o_v55 {
                let v57: bool = o_v53 != 0i32;
                if v57 {
                    true
                } else {
                    let v58: bool = o_v54 != 0i32;
                    v58
                }
            } else {
                false
            };
            let mut text: Rc<str> = if v60 {
                let s_v61: i32 = r_v15.wrapping_add(o_v53);
                let s_v62: i32 = r_v16.wrapping_add(o_v54);
                let mut dx: i32 = s_v61.wrapping_sub(1933i32);
                let mut dy: i32 = s_v62.wrapping_sub(1350i32);
                let v65: bool = arena_protection_zone_32(dx, dy);
                let mut label: Rc<str> = if v65 {
                    let v66: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("zone"); } LIT.with(|lit| lit.clone()) };
                    v66
                } else {
                    let v67: US7 = footing_at_46(s_v61, s_v62, r_v17);
                    match v67 {
                        US7::US7_Blocked => {
                            let v71: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("blocked"); } LIT.with(|lit| lit.clone()) };
                            v71
                        }
                        US7::US7_Free => {
                            let v68: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("walk"); } LIT.with(|lit| lit.clone()) };
                            v68
                        }
                        US7::US7_Occupied => {
                            let v70: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("creature"); } LIT.with(|lit| lit.clone()) };
                            v70
                        }
                        US7::US7_Ramp => {
                            let v69: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("walk"); } LIT.with(|lit| lit.clone()) };
                            v69
                        }
                        US7::US7_Unknown => {
                            let v72: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("none"); } LIT.with(|lit| lit.clone()) };
                            v72
                        }
                    }
                };
                let b_v79: Rc<str> = format_real_10(o_v53);
                let b_v82: Rc<str> = format_real_10(o_v54);
                let b_v85: Rc<str> = string_concat(&["", &*b_v79, ",", &*b_v82, ":", &*label]);
                let v86: bool = &*a_v26 == "";
                if v86 {
                    b_v85
                } else {
                    let v88: Rc<str> = string_concat(&[&*a_v26, " ", &*b_v85]);
                    v88
                }
            } else {
                a_v26
            };
            (v25, a_v26) = (slot, text);
            continue;
        }
    }
}
fn method57(mut v0: i32, mut v1: Rc<UH0>, mut v2: Rc<UH0>) -> Rc<UH0> {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH0::UH0_Cons(v3, v4, v5) => {
                let v3: i32 = v3;
                let v4: any = v4;
                let mut v5: Rc<UH0> = v5;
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
fn remember_56(mut v0: &Rc<RefCell<Mut1>>, mut v1: any) -> () {
    let mut id: i32 = (v1.clone()):getId();
    let v3: Rc<UH0> = v0.borrow().l0.clone();
    let s_v4: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let mut v5: Rc<UH0> = method22(v3, s_v4);
    let s_v6: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let mut v7: Rc<UH0> = method57(id, v5, s_v6);
    let mut v8: Rc<UH0> = Rc::new(UH0::UH0_Cons(id, v1, v7));
    v0.borrow_mut().l0 = v8;
    ()
}
fn monster_lines_59(mut seen: any, mut v1: i32, mut v2: Rc<UH1>) -> Rc<UH1> {
    loop {
        let v3: bool = v1 < 1i32;
        if v3 {
            return v2;
        } else {
            let mut c: any = (seen)[v1];
            let mut i: i32 = v1.wrapping_sub(1i32);
            let mut v6: bool = live_monster_14(c.clone());
            let mut acc: Rc<UH1> = if v6 {
                let mut v7: any = (c.clone()):getPosition();
                let at_v8: i32 = v7.x;
                let at_v9: i32 = v7.y;
                let at_v10: i32 = v7.z;
                let a_v11: Rc<str> = (c.clone()):getName();
                let mut x: i32 = (c):getHealthPercent();
                let b_v14: Rc<str> = format_real_10(x);
                let b_v18: Rc<str> = format_real_10(at_v8);
                let b_v21: Rc<str> = format_real_10(at_v9);
                let v22: Rc<str> = string_concat(&[&*a_v11, " ", &*b_v14, "% ", &*b_v18, ",", &*b_v21]);
                Rc::new(UH1::UH1_Cons(v22, v2))
            } else {
                v2
            };
            (v1, v2) = (i, acc);
            continue;
        }
    }
}
fn method60(mut v0: Rc<RefCell<Vec<Rc<str>>>>, mut v1: Rc<UH1>, mut v2: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH1::UH1_Cons(v3, v4) => {
                let v3: Rc<str> = v3;
                let v4: Rc<UH1> = v4;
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
fn monsters_described_58(mut v0: i32, mut v1: i32, mut v2: i32) -> Rc<str> {
    let mut seen: any = g_map.getSpectators({ x = v0, y = v1, z = v2 }, false);
    let mut i: i32 = #(seen.clone());
    let acc_v5: Rc<UH1> = { thread_local!{ static CASE: Rc<UH1> = Rc::new(UH1::UH1_Nil); } CASE.with(|case| case.clone()) };
    let mut lines: Rc<UH1> = monster_lines_59(seen, i, acc_v5);
    match &*lines {
        UH1::UH1_Nil => {
            let mut v7: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("none"); } LIT.with(|lit| lit.clone()) };
            v7
        }
        _ => {
            let acc_v8: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
            let s_v9: i32 = 0i32;
            let v10: i32 = method60(acc_v8.clone(), lines, s_v9);
            let mut backend: Rc<Vec<Rc<str>>> = Rc::new(acc_v8.borrow().clone());
            let mut items: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend).as_ref().clone());
            let v13: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("; "); } LIT.with(|lit| lit.clone()) };
            let v14: Rc<str> = Rc::<str>::from((*items.borrow()).join(&*v13));
            v14
        }
    }
}
fn attacking_described_61() -> Rc<str> {
    let a_v0: any = g_game.getAttackingCreature();
    let mut v1: bool = (a_v0.clone()) ~= nil;
    if v1 {
        let a_v2: Rc<str> = (a_v0.clone()):getName();
        let x_v4: i32 = (a_v0.clone()):getHealthPercent();
        let b_v5: Rc<str> = format_real_10(x_v4);
        let v9: any = (a_v0):getPosition();
        let x_v10: i32 = v9.x;
        let x_v11: i32 = v9.y;
        let x_v12: i32 = v9.z;
        let b_v13: Rc<str> = format_real_10(x_v10);
        let b_v16: Rc<str> = format_real_10(x_v11);
        let b_v19: Rc<str> = format_real_10(x_v12);
        let v21: Rc<str> = string_concat(&[&*a_v2, " ", &*b_v5, "% at ", &*b_v13, ",", &*b_v16, ",", &*b_v19]);
        v21
    } else {
        let v22: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("nothing"); } LIT.with(|lit| lit.clone()) };
        v22
    }
}
fn player_zone_62() -> Rc<str> {
    let mut player: any = g_game.getLocalPlayer();
    let mut v1: bool = (player).isInProtectionZone ~= nil;
    if v1 {
        let v2: bool = (player):isInProtectionZone();
        if v2 {
            let v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("true"); } LIT.with(|lit| lit.clone()) };
            v3
        } else {
            let v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("false"); } LIT.with(|lit| lit.clone()) };
            v4
        }
    } else {
        let mut v6: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("?"); } LIT.with(|lit| lit.clone()) };
        v6
    }
}
fn closure13(mut v0: i32, mut v1: i32, mut v2: i32, mut v3: i32, mut v4: US1, mut v5: i32, mut v6: Rc<RefCell<Mut0>>, mut v7: i32, mut v8: Rc<RefCell<Mut1>>, mut v9: Rc<RefCell<Mut0>>, mut v10: bool, mut v11: Rc<RefCell<Mut0>>, mut v12: Rc<RefCell<Mut0>>, mut v13: Rc<RefCell<Mut0>>, mut v14: Rc<Vec<std::cell::Cell<i32>>>, mut v15: i32, mut v16: i32, mut v17: i32, mut v18: i32, mut v19: i32, mut v20: i32, mut v21: i32, mut v22: i32, mut v23: i32, mut v24: i32, mut v25: i32) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        ticked_18(v0, v1, v2, v3, v4.clone(), v5, v6.clone(), v7, v8.clone(), v9.clone(), v10, v11.clone(), v12.clone(), v13.clone(), v14.clone(), v17, v18, v19, v20, v21, v22, v23, v24, v25, v15, v16)
    })
}
fn ticked_18(mut s_v0: i32, mut s_v1: i32, mut s_v2: i32, mut s_v3: i32, mut s_v4: US1, mut s_v5: i32, mut s_v6: Rc<RefCell<Mut0>>, mut s_v7: i32, mut t_v8: Rc<RefCell<Mut1>>, mut s_v9: Rc<RefCell<Mut0>>, mut s_v10: bool, mut s_v11: Rc<RefCell<Mut0>>, mut s_v12: Rc<RefCell<Mut0>>, mut s_v13: Rc<RefCell<Mut0>>, mut s_v14: Rc<Vec<std::cell::Cell<i32>>>, mut v15: i32, mut t_v16: i32, mut t_v17: i32, mut t_v18: i32, mut t_v19: i32, mut t_v20: i32, mut t_v21: i32, mut t_v22: i32, mut v23: i32, mut v24: i32, mut v25: i32) -> () {
    let v26: bool = player_present_12();
    let v27: bool = v26 == false;
    let v866: US4 = if v27 {
        let parity_v28: Rc<str> = parity_summary_19();
        let v29: bool = &*parity_v28 != "";
        if v29 {
            let line_v30: Rc<str> = string_concat(&["[tibia-gauge] ", &*parity_v28]);
            write_log_line_8(line_v30)
        };
        let line_v31: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: offline"); } LIT.with(|lit| lit.clone()) };
        write_log_line_8(line_v31);
        let v32: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
        let v33: bool = g_game[v32]();
        if v33 {
            let v34: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("safeLogout"); } LIT.with(|lit| lit.clone()) };
            g_game[v34]();
            ()
        };
        let v35: Rc<dyn Fn() -> ()> = closure4();
        scheduleEvent(v35, 2000i32);
        US4::US4_None
    } else {
        let mut now: i32 = g_clock.millis();
        let v38: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getHealth"); } LIT.with(|lit| lit.clone()) };
        let mut health: i32 = (function(p) return p[v38.clone()](p) end)(g_game.getLocalPlayer());
        let t_v40: i32 = v15.wrapping_add(1i32);
        let v41: bool = health < v23;
        let t_v42: i32 = if v41 {
            health
        } else {
            v23
        };
        let v43: bool = health <= 0i32;
        if v43 {
            let x_v44: i32 = (function(p) return p[v38](p) end)(g_game.getLocalPlayer());
            let v45: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getExperience"); } LIT.with(|lit| lit.clone()) };
            let v46: i32 = (function(p) return p[v45](p) end)(g_game.getLocalPlayer());
            let x_v47: i32 = v46.wrapping_sub(s_v5);
            let b_v48: Rc<str> = format_real_10(t_v40);
            let b_v51: Rc<str> = format_real_10(t_v16);
            let b_v54: Rc<str> = format_real_10(t_v17);
            let b_v57: Rc<str> = format_real_10(t_v18);
            let b_v59: Rc<str> = format_real_10(t_v20);
            let b_v62: Rc<str> = format_real_10(t_v21);
            let b_v65: Rc<str> = format_real_10(t_v22);
            let b_v68: Rc<str> = format_real_10(t_v19);
            let b_v71: Rc<str> = format_real_10(x_v44);
            let b_v74: Rc<str> = format_real_10(t_v42);
            let b_v77: Rc<str> = format_real_10(x_v47);
            let line_v81: Rc<str> = string_concat(&["[tibia-gauge] dead: ticks ", &*b_v48, " heals ", &*b_v51, " strikes ", &*b_v54, " holds ", &*b_v57, " retreats ", &*b_v59, " cornered ", &*b_v62, " throttled ", &*b_v65, " kills ", &*b_v68, " health ", &*b_v71, " lowest ", &*b_v74, " experience +", &*b_v77]);
            write_log_line_8(line_v81);
            let parity_v82: Rc<str> = parity_summary_19();
            let v83: bool = &*parity_v82 != "";
            if v83 {
                let line_v84: Rc<str> = string_concat(&["[tibia-gauge] ", &*parity_v82]);
                write_log_line_8(line_v84)
            };
            let line_v85: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: death"); } LIT.with(|lit| lit.clone()) };
            write_log_line_8(line_v85);
            let v86: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
            let v87: bool = g_game[v86]();
            if v87 {
                let v88: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("safeLogout"); } LIT.with(|lit| lit.clone()) };
                g_game[v88]();
                ()
            };
            let v89: Rc<dyn Fn() -> ()> = closure4();
            scheduleEvent(v89, 2000i32);
            US4::US4_None
        } else {
            let v91: i32 = forget_dead_20(&t_v8);
            let t_v92: i32 = t_v19.wrapping_add(v91);
            let v93: any = g_game.getLocalPlayer():getPosition();
            let here_v94: i32 = v93.x;
            let here_v95: i32 = v93.y;
            let here_v96: i32 = v93.z;
            let mut people: any = g_map.getSpectators({ x = here_v94, y = here_v95, z = here_v96 }, false);
            if s_v10 {
                let v98: i32 = s_v13.borrow().l0;
                let v99: bool = v98 < 0i32;
                if v99 {
                    let b_v100: Rc<str> = format_real_10(here_v94);
                    let b_v103: Rc<str> = format_real_10(here_v95);
                    let b_v106: Rc<str> = format_real_10(here_v96);
                    let index_v110: i32 = 1i32;
                    let text_v111: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                    let b_v112: Rc<str> = positions_from_25(people.clone(), index_v110, text_v111);
                    let line_v114: Rc<str> = string_concat(&["[tibia-gauge] start positions: knight ", &*b_v100, ",", &*b_v103, ",", &*b_v106, " monsters ", &*b_v112]);
                    write_log_line_8(line_v114)
                } else {
                    let v115: i32 = now.wrapping_sub(v98);
                    let index_v116: i32 = 1i32;
                    let mut n: i32 = 0i32;
                    let mut adjacent: i32 = adjacent_from_13(here_v94, here_v95, here_v96, people.clone(), index_v116, n);
                    let v119: i32 = s_v11.borrow().l0;
                    let v120: i32 = adjacent.wrapping_mul(v115);
                    let v121: i32 = v119.wrapping_add(v120);
                    s_v11.borrow_mut().l0 = v121;
                    let v122: bool = adjacent > 3i32;
                    let slot_v123: i32 = if v122 {
                        3i32
                    } else {
                        adjacent
                    };
                    let v124: i32 = s_v14[slot_v123 as usize].get();
                    let v125: i32 = v124.wrapping_add(v115);
                    s_v14[slot_v123 as usize].set(v125);
                    ()
                };
                s_v13.borrow_mut().l0 = now;
                ()
            };
            let s_v126: any = g_game.getAttackingCreature();
            let index_v127: i32 = 1i32;
            let mut best: US5 = US5::US5_None;
            let mut seen: US5 = scan_sight_27(s_v0, s_v1, s_v2, s_v3, s_v4.clone(), s_v5, &s_v6, s_v7, &t_v8, &s_v9, s_v10, &s_v11, &s_v12, &s_v13, &s_v14, here_v94, here_v95, here_v96, people.clone(), s_v126, index_v127, best);
            let index_v130: i32 = 1i32;
            let t_v131: i32 = 0i32;
            let t_v132: US0 = US0::US0_None;
            let (mut danger_v133, mut danger_v134): (i32, US0) = scan_threats_28(here_v94, here_v95, here_v96, people.clone(), index_v130, t_v131, t_v132);
            let v135: i32 = now.wrapping_sub(v24);
            let m_v136: bool = v135 >= 1000i32;
            let v137: bool = danger_v133 > 0i32;
            let v139: bool = if v137 {
                let v138: bool = now >= v25;
                v138
            } else {
                false
            };
            let m_v142: bool = if v139 {
                let v140: bool = g_game.getLocalPlayer():isWalking();
                let v141: bool = v140 == false;
                v141
            } else {
                false
            };
            let v143: bool = s_v3 > 0i32;
            let (mut x_v779, mut x_v780, mut x_v781, mut x_v782, mut x_v783, mut x_v784, mut x_v785, mut x_v786, mut x_v787, mut v788, mut v789): (i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32) = if v143 {
                let v144: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getMaxHealth"); } LIT.with(|lit| lit.clone()) };
                let mut max_health: i32 = (function(p) return p[v144](p) end)(g_game.getLocalPlayer());
                let v146: i32 = s_v0.wrapping_sub(1i32);
                let v147: i32 = v146.wrapping_mul(256i32);
                let v148: i32 = v147.wrapping_div(max_health);
                let v149: i32 = v148.wrapping_add(1i32);
                let x_v150: Rc<Vec<std::cell::Cell<i32>>> = Rc::new(vec![std::cell::Cell::new(<i32>::default()); 66i32 as usize]);
                let i_v151: i32 = 0i32;
                fill_29(&x_v150, i_v151);
                x_v150[0i32 as usize].set(-256i32);
                x_v150[7i32 as usize].set(v149);
                x_v150[48i32 as usize].set(256i32);
                x_v150[15i32 as usize].set(256i32);
                x_v150[55i32 as usize].set(256i32);
                x_v150[17i32 as usize].set(256i32);
                x_v150[21i32 as usize].set(-256i32);
                let v152: i32 = s_v3.wrapping_sub(1i32);
                let v153: i32 = v152.wrapping_mul(85i32);
                let v154: i32 = v153.wrapping_neg();
                x_v150[23i32 as usize].set(v154);
                x_v150[62i32 as usize].set(1024i32);
                let v155: i32 = health.wrapping_mul(256i32);
                let x_v156: i32 = v155.wrapping_div(max_health);
                let v162: i32 = match &seen {
                    US5::US5_None => {
                        0i32
                    }
                    US5::US5_Some(b_v157, _) => {
                        let b_v157: i32 = *b_v157;
                        let v159: any = (people)[b_v157];
                        let v160: i32 = (v159):getHealthPercent();
                        v160
                    }
                };
                let v163: i32 = v162.wrapping_mul(256i32);
                let x_v164: i32 = v163.wrapping_div(100i32);
                let v168: i32 = match &seen {
                    US5::US5_None => {
                        0i32
                    }
                    US5::US5_Some(_, b_v166) => {
                        let b_v166: i32 = *b_v166;
                        b_v166
                    }
                };
                let v169: i32 = s_v9.borrow().l0;
                let v170: i32 = now.wrapping_sub(v169);
                let v171: bool = v170 >= 2000i32;
                let x_v172: i32 = if m_v136 {
                    256i32
                } else {
                    0i32
                };
                let x_v173: i32 = if v171 {
                    256i32
                } else {
                    0i32
                };
                let x_v174: i32 = danger_v133.wrapping_mul(85i32);
                let v175: bool = v168 > 7i32;
                let v176: i32 = if v175 {
                    7i32
                } else {
                    v168
                };
                let x_v177: i32 = v176.wrapping_mul(32i32);
                let x_v178: i32 = 0i32;
                let mut j: i32 = 0i32;
                let mut h: i32 = 0i32;
                let e_v181: i32 = 0i32;
                let r_v182: i32 = 0i32;
                let (mut v183, mut v184, mut v185): (bool, bool, bool) = outputs_from_30(&x_v150, x_v156, x_v174, x_v164, x_v177, x_v172, x_v173, x_v178, j, h, e_v181, r_v182);
                let v186: i32 = if v183 {
                    1i32
                } else {
                    0i32
                };
                let v187: i32 = if v184 {
                    2i32
                } else {
                    0i32
                };
                let v188: i32 = v186.wrapping_add(v187);
                let v189: i32 = if v185 {
                    4i32
                } else {
                    0i32
                };
                let mut code: i32 = v188.wrapping_add(v189);
                let v191: i32 = code.wrapping_rem(2i32);
                let v192: bool = v191 == 1i32;
                let v193: bool = v192 && m_v136;
                let (mut v213, mut v214, mut v215, mut v216, mut v217, mut v218, mut v219, mut v220, mut v221, mut v222, mut v223): (i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32) = if v193 {
                    let drunk_v194: bool = g_game.useInventoryItemWith(266i32, g_game.getLocalPlayer()) ~= false;
                    let what_v197: Rc<str> = if drunk_v194 {
                        let v195: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("heal (potion) at health "); } LIT.with(|lit| lit.clone()) };
                        v195
                    } else {
                        let v196: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("heal dropped by the action throttle at health "); } LIT.with(|lit| lit.clone()) };
                        v196
                    };
                    let b_v198: Rc<str> = format_real_10(health);
                    let line_v200: Rc<str> = string_concat(&["[tibia-gauge] ", &*what_v197, &*b_v198]);
                    write_log_line_8(line_v200);
                    if drunk_v194 {
                        let v201: i32 = t_v16.wrapping_add(1i32);
                        (t_v40, v201, t_v17, t_v18, t_v92, t_v20, t_v21, t_v22, t_v42, now, v25)
                    } else {
                        (t_v40, t_v16, t_v17, t_v18, t_v92, t_v20, t_v21, t_v22, t_v42, v24, v25)
                    }
                } else {
                    (t_v40, t_v16, t_v17, t_v18, t_v92, t_v20, t_v21, t_v22, t_v42, v24, v25)
                };
                let v224: i32 = code.wrapping_div(4i32);
                let v225: i32 = v224.wrapping_rem(2i32);
                let v226: bool = v225 == 1i32;
                let v227: bool = v226 && m_v142;
                let (mut v347, mut v348, mut v349, mut v350, mut v351, mut v352, mut v353, mut v354, mut v355, mut v356, mut v357, mut v358): (bool, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32) = if v227 {
                    match danger_v134 {
                        US0::US0_None => {
                            (false, v213, v214, v215, v216, v217, v218, v219, v220, v221, v222, v223)
                        }
                        US0::US0_Some(first_v228) => {
                            let first_v228: i32 = first_v228;
                            let v229: any = (people)[first_v228];
                            let v230: any = (v229):getPosition();
                            let r_v231: i32 = v230.x;
                            let r_v232: i32 = v230.y;
                            let r_v233: i32 = v230.z;
                            let on_v234: bool = false;
                            chasing_17(on_v234);
                            let v235: i32 = here_v94.wrapping_sub(r_v231);
                            let v236: bool = v235 > 0i32;
                            let r_v239: i32 = if v236 {
                                1i32
                            } else {
                                let v237: bool = v235 < 0i32;
                                if v237 {
                                    -1i32
                                } else {
                                    0i32
                                }
                            };
                            let v240: i32 = here_v95.wrapping_sub(r_v232);
                            let v241: bool = v240 > 0i32;
                            let r_v244: i32 = if v241 {
                                1i32
                            } else {
                                let v242: bool = v240 < 0i32;
                                if v242 {
                                    -1i32
                                } else {
                                    0i32
                                }
                            };
                            let r_v245: i32 = g_clock.millis();
                            let slot_v246: i32 = 0i32;
                            let (mut body_v247, mut v248): (US6, i32) = attempt_from_31(s_v0, s_v1, s_v2, s_v3, s_v4.clone(), s_v5, &s_v6, s_v7, &t_v8, &s_v9, s_v10, &s_v11, &s_v12, &s_v13, &s_v14, here_v94, here_v95, here_v96, r_v231, r_v232, r_v233, people.clone(), r_v239, r_v244, r_v245, slot_v246);
                            let v249: bool = match &body_v247 {
                                US6::US6_Cornered => {
                                    true
                                }
                                _ => {
                                    false
                                }
                            };
                            let v253: bool = if v249 {
                                let v250: i32 = v219.wrapping_add(1i32);
                                let v251: i32 = v250.wrapping_rem(50i32);
                                let v252: bool = v251 == 1i32;
                                v252
                            } else {
                                false
                            };
                            if v253 {
                                let b_v254: Rc<str> = format_real_10(here_v94);
                                let b_v257: Rc<str> = format_real_10(here_v95);
                                let b_v260: Rc<str> = format_real_10(here_v96);
                                let b_v264: Rc<str> = format_real_10(r_v231);
                                let b_v267: Rc<str> = format_real_10(r_v232);
                                let b_v270: Rc<str> = format_real_10(r_v233);
                                let index_v273: i32 = 1i32;
                                let text_v274: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                let b_v275: Rc<str> = adjacent_from_54(s_v0, s_v1, s_v2, s_v3, s_v4.clone(), s_v5, &s_v6, s_v7, &t_v8, &s_v9, s_v10, &s_v11, &s_v12, &s_v13, &s_v14, here_v94, here_v95, here_v96, r_v231, r_v232, r_v233, people.clone(), r_v239, r_v244, r_v245, index_v273, text_v274.clone());
                                let slot_v276: i32 = 0i32;
                                let b_v277: Rc<str> = rejected_from_55(s_v0, s_v1, s_v2, s_v3, s_v4.clone(), s_v5, &s_v6, s_v7, &t_v8, &s_v9, s_v10, &s_v11, &s_v12, &s_v13, &s_v14, here_v94, here_v95, here_v96, r_v231, r_v232, r_v233, people.clone(), r_v239, r_v244, r_v245, slot_v276, text_v274);
                                let line_v283: Rc<str> = string_concat(&["[tibia-gauge] cornered at ", &*b_v254, ",", &*b_v257, ",", &*b_v260, " threat ", &*b_v264, ",", &*b_v267, ",", &*b_v270, " adjacent [", &*b_v275, "] candidates [", &*b_v277, "]"]);
                                write_log_line_8(line_v283)
                            };
                            match body_v247 {
                                US6::US6_Cornered => {
                                    let v286: i32 = v219.wrapping_add(1i32);
                                    (false, v213, v214, v215, v216, v217, v218, v286, v220, v221, v222, v223)
                                }
                                US6::US6_Stepped => {
                                    let v284: i32 = v218.wrapping_add(1i32);
                                    (true, v213, v214, v215, v216, v217, v284, v219, v220, v221, v222, v248)
                                }
                                US6::US6_Throttled => {
                                    let v285: i32 = v220.wrapping_add(1i32);
                                    (false, v213, v214, v215, v216, v217, v218, v219, v285, v221, v222, v223)
                                }
                            }
                        }
                    }
                } else {
                    (false, v213, v214, v215, v216, v217, v218, v219, v220, v221, v222, v223)
                };
                if v347 {
                    (v348, v349, v350, v351, v352, v353, v354, v355, v356, v357, v358)
                } else {
                    let mut reach: US8 = match &seen {
                        US5::US5_None => {
                            US8::US8_NoTarget
                        }
                        US5::US5_Some(_, b_v360) => {
                            let b_v360: i32 = *b_v360;
                            let v361: bool = b_v360 <= 1i32;
                            if v361 {
                                US8::US8_InReach
                            } else {
                                US8::US8_OutOfReach
                            }
                        }
                    };
                    let v368: i32 = code.wrapping_div(2i32);
                    let v369: i32 = v368.wrapping_rem(2i32);
                    let v370: bool = v369 == 1i32;
                    let v373: bool = if v370 {
                        let v371: bool = match &reach {
                            US8::US8_NoTarget => {
                                true
                            }
                            _ => {
                                false
                            }
                        };
                        let v372: bool = v371 != true;
                        v372
                    } else {
                        false
                    };
                    if v373 {
                        let on_v374: bool = match reach {
                            US8::US8_OutOfReach => {
                                true
                            }
                            _ => {
                                false
                            }
                        };
                        let v375: bool = g_game.getChaseMode() == ChaseOpponent;
                        let v376: bool = v375 != on_v374;
                        if v376 {
                            let b_v379: Rc<str> = if on_v374 {
                                let v377: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("on"); } LIT.with(|lit| lit.clone()) };
                                v377
                            } else {
                                let v378: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("off"); } LIT.with(|lit| lit.clone()) };
                                v378
                            };
                            let v380: i32 = g_clock.millis();
                            let v381: i32 = s_v6.borrow().l0;
                            let x_v382: i32 = v380.wrapping_sub(v381);
                            let b_v385: Rc<str> = format_real_10(x_v382);
                            let line_v387: Rc<str> = string_concat(&["[tibia-gauge] chase ", &*b_v379, " @t+", &*b_v385]);
                            write_log_line_8(line_v387)
                        };
                        chasing_17(on_v374);
                        match seen {
                            US5::US5_None => {
                                ()
                            }
                            US5::US5_Some(b_v388, _) => {
                                let b_v388: i32 = b_v388;
                                let target_v390: any = (people)[b_v388];
                                let v391: any = g_game.getAttackingCreature();
                                let v392: bool = (v391) == (target_v390.clone());
                                let v393: bool = v392 == false;
                                if v393 {
                                    g_game.attack(target_v390.clone());
                                    remember_56(&t_v8, target_v390.clone());
                                    let verb_v396: Rc<str> = if on_v374 {
                                        let v394: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("approach"); } LIT.with(|lit| lit.clone()) };
                                        v394
                                    } else {
                                        let v395: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("strike"); } LIT.with(|lit| lit.clone()) };
                                        v395
                                    };
                                    let name_v397: Rc<str> = (target_v390.clone()):getName();
                                    let v400: any = (target_v390):getPosition();
                                    let x_v401: i32 = v400.x;
                                    let x_v402: i32 = v400.y;
                                    let x_v403: i32 = v400.z;
                                    let b_v404: Rc<str> = format_real_10(x_v401);
                                    let b_v407: Rc<str> = format_real_10(x_v402);
                                    let b_v410: Rc<str> = format_real_10(x_v403);
                                    let b_v414: Rc<str> = format_real_10(here_v94);
                                    let b_v417: Rc<str> = format_real_10(here_v95);
                                    let b_v420: Rc<str> = format_real_10(here_v96);
                                    let v424: i32 = g_clock.millis();
                                    let v425: i32 = s_v6.borrow().l0;
                                    let ms_v426: i32 = v424.wrapping_sub(v425);
                                    let b_v428: Rc<str> = format_real_10(health);
                                    let b_v431: Rc<str> = format_real_10(ms_v426);
                                    let line_v433: Rc<str> = string_concat(&["[tibia-gauge] ", &*verb_v396, " ", &*name_v397, " at ", &*b_v404, ",", &*b_v407, ",", &*b_v410, " from ", &*b_v414, ",", &*b_v417, ",", &*b_v420, " health ", &*b_v428, " @t+", &*b_v431]);
                                    write_log_line_8(line_v433)
                                }
                            }
                        };
                        let v434: i32 = v350.wrapping_add(1i32);
                        (v348, v349, v434, v351, v352, v353, v354, v355, v356, v357, v358)
                    } else {
                        let v435: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isAttacking"); } LIT.with(|lit| lit.clone()) };
                        let v436: bool = g_game[v435]();
                        let v447: bool = if v436 {
                            let body_v445: US8 = match seen {
                                US5::US5_None => {
                                    US8::US8_NoTarget
                                }
                                US5::US5_Some(_, b_v438) => {
                                    let b_v438: i32 = b_v438;
                                    let v439: bool = b_v438 <= 1i32;
                                    if v439 {
                                        US8::US8_InReach
                                    } else {
                                        US8::US8_OutOfReach
                                    }
                                }
                            };
                            match body_v445 {
                                US8::US8_InReach => {
                                    true
                                }
                                _ => {
                                    false
                                }
                            }
                        } else {
                            false
                        };
                        if v447 {
                            let v448: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("cancelAttack"); } LIT.with(|lit| lit.clone()) };
                            g_game[v448]();
                            let b_v449: Rc<str> = format_real_10(health);
                            let line_v451: Rc<str> = string_concat(&["[tibia-gauge] hold at health ", &*b_v449]);
                            write_log_line_8(line_v451)
                        };
                        let v452: i32 = v351.wrapping_add(1i32);
                        (v348, v349, v350, v452, v352, v353, v354, v355, v356, v357, v358)
                    }
                }
            } else {
                let v485: bool = if m_v136 {
                    let v484: bool = health < s_v0;
                    v484
                } else {
                    false
                };
                let (mut v505, mut v506, mut v507, mut v508, mut v509, mut v510, mut v511, mut v512, mut v513, mut v514, mut v515): (i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32) = if v485 {
                    let drunk_v486: bool = g_game.useInventoryItemWith(266i32, g_game.getLocalPlayer()) ~= false;
                    let what_v489: Rc<str> = if drunk_v486 {
                        let v487: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("heal (potion) at health "); } LIT.with(|lit| lit.clone()) };
                        v487
                    } else {
                        let v488: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("heal dropped by the action throttle at health "); } LIT.with(|lit| lit.clone()) };
                        v488
                    };
                    let b_v490: Rc<str> = format_real_10(health);
                    let line_v492: Rc<str> = string_concat(&["[tibia-gauge] ", &*what_v489, &*b_v490]);
                    write_log_line_8(line_v492);
                    if drunk_v486 {
                        let v493: i32 = t_v16.wrapping_add(1i32);
                        (t_v40, v493, t_v17, t_v18, t_v92, t_v20, t_v21, t_v22, t_v42, now, v25)
                    } else {
                        (t_v40, t_v16, t_v17, t_v18, t_v92, t_v20, t_v21, t_v22, t_v42, v24, v25)
                    }
                } else {
                    (t_v40, t_v16, t_v17, t_v18, t_v92, t_v20, t_v21, t_v22, t_v42, v24, v25)
                };
                let v516: bool = s_v2 > 0i32;
                let v518: bool = if v516 {
                    let v517: bool = danger_v133 >= s_v2;
                    v517
                } else {
                    false
                };
                let v519: bool = v518 && m_v142;
                let (mut v639, mut v640, mut v641, mut v642, mut v643, mut v644, mut v645, mut v646, mut v647, mut v648, mut v649, mut v650): (bool, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32) = if v519 {
                    match danger_v134 {
                        US0::US0_None => {
                            (false, v505, v506, v507, v508, v509, v510, v511, v512, v513, v514, v515)
                        }
                        US0::US0_Some(first_v520) => {
                            let first_v520: i32 = first_v520;
                            let v521: any = (people)[first_v520];
                            let v522: any = (v521):getPosition();
                            let r_v523: i32 = v522.x;
                            let r_v524: i32 = v522.y;
                            let r_v525: i32 = v522.z;
                            let on_v526: bool = false;
                            chasing_17(on_v526);
                            let v527: i32 = here_v94.wrapping_sub(r_v523);
                            let v528: bool = v527 > 0i32;
                            let r_v531: i32 = if v528 {
                                1i32
                            } else {
                                let v529: bool = v527 < 0i32;
                                if v529 {
                                    -1i32
                                } else {
                                    0i32
                                }
                            };
                            let v532: i32 = here_v95.wrapping_sub(r_v524);
                            let v533: bool = v532 > 0i32;
                            let r_v536: i32 = if v533 {
                                1i32
                            } else {
                                let v534: bool = v532 < 0i32;
                                if v534 {
                                    -1i32
                                } else {
                                    0i32
                                }
                            };
                            let r_v537: i32 = g_clock.millis();
                            let slot_v538: i32 = 0i32;
                            let (mut body_v539, mut v540): (US6, i32) = attempt_from_31(s_v0, s_v1, s_v2, s_v3, s_v4.clone(), s_v5, &s_v6, s_v7, &t_v8, &s_v9, s_v10, &s_v11, &s_v12, &s_v13, &s_v14, here_v94, here_v95, here_v96, r_v523, r_v524, r_v525, people.clone(), r_v531, r_v536, r_v537, slot_v538);
                            let v541: bool = match &body_v539 {
                                US6::US6_Cornered => {
                                    true
                                }
                                _ => {
                                    false
                                }
                            };
                            let v545: bool = if v541 {
                                let v542: i32 = v511.wrapping_add(1i32);
                                let v543: i32 = v542.wrapping_rem(50i32);
                                let v544: bool = v543 == 1i32;
                                v544
                            } else {
                                false
                            };
                            if v545 {
                                let b_v546: Rc<str> = format_real_10(here_v94);
                                let b_v549: Rc<str> = format_real_10(here_v95);
                                let b_v552: Rc<str> = format_real_10(here_v96);
                                let b_v556: Rc<str> = format_real_10(r_v523);
                                let b_v559: Rc<str> = format_real_10(r_v524);
                                let b_v562: Rc<str> = format_real_10(r_v525);
                                let index_v565: i32 = 1i32;
                                let text_v566: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                                let b_v567: Rc<str> = adjacent_from_54(s_v0, s_v1, s_v2, s_v3, s_v4.clone(), s_v5, &s_v6, s_v7, &t_v8, &s_v9, s_v10, &s_v11, &s_v12, &s_v13, &s_v14, here_v94, here_v95, here_v96, r_v523, r_v524, r_v525, people.clone(), r_v531, r_v536, r_v537, index_v565, text_v566.clone());
                                let slot_v568: i32 = 0i32;
                                let b_v569: Rc<str> = rejected_from_55(s_v0, s_v1, s_v2, s_v3, s_v4.clone(), s_v5, &s_v6, s_v7, &t_v8, &s_v9, s_v10, &s_v11, &s_v12, &s_v13, &s_v14, here_v94, here_v95, here_v96, r_v523, r_v524, r_v525, people.clone(), r_v531, r_v536, r_v537, slot_v568, text_v566);
                                let line_v575: Rc<str> = string_concat(&["[tibia-gauge] cornered at ", &*b_v546, ",", &*b_v549, ",", &*b_v552, " threat ", &*b_v556, ",", &*b_v559, ",", &*b_v562, " adjacent [", &*b_v567, "] candidates [", &*b_v569, "]"]);
                                write_log_line_8(line_v575)
                            };
                            match body_v539 {
                                US6::US6_Cornered => {
                                    let v578: i32 = v511.wrapping_add(1i32);
                                    (false, v505, v506, v507, v508, v509, v510, v578, v512, v513, v514, v515)
                                }
                                US6::US6_Stepped => {
                                    let v576: i32 = v510.wrapping_add(1i32);
                                    (true, v505, v506, v507, v508, v509, v576, v511, v512, v513, v514, v540)
                                }
                                US6::US6_Throttled => {
                                    let v577: i32 = v512.wrapping_add(1i32);
                                    (false, v505, v506, v507, v508, v509, v510, v511, v577, v513, v514, v515)
                                }
                            }
                        }
                    }
                } else {
                    (false, v505, v506, v507, v508, v509, v510, v511, v512, v513, v514, v515)
                };
                if v639 {
                    (v640, v641, v642, v643, v644, v645, v646, v647, v648, v649, v650)
                } else {
                    let v659: US8 = match &seen {
                        US5::US5_None => {
                            US8::US8_NoTarget
                        }
                        US5::US5_Some(_, b_v652) => {
                            let b_v652: i32 = *b_v652;
                            let v653: bool = b_v652 <= 1i32;
                            if v653 {
                                US8::US8_InReach
                            } else {
                                US8::US8_OutOfReach
                            }
                        }
                    };
                    let v671: US9 = match v659 {
                        US8::US8_InReach => {
                            let v660: bool = health >= s_v1;
                            if v660 {
                                US9::US9_Strike
                            } else {
                                US9::US9_Hold
                            }
                        }
                        US8::US8_NoTarget => {
                            US9::US9_Hold
                        }
                        US8::US8_OutOfReach => {
                            let v664: bool = health >= s_v1;
                            if v664 {
                                US9::US9_Approach
                            } else {
                                US9::US9_Hold
                            }
                        }
                    };
                    let mut decision: i32 = match v671 {
                        US9::US9_Approach => {
                            2i32
                        }
                        US9::US9_Hold => {
                            0i32
                        }
                        US9::US9_Strike => {
                            1i32
                        }
                    };
                    let v675: bool = decision == 1i32;
                    let v677: bool = if v675 {
                        true
                    } else {
                        let v676: bool = decision == 2i32;
                        v676
                    };
                    if v677 {
                        let on_v678: bool = decision == 2i32;
                        let v679: bool = g_game.getChaseMode() == ChaseOpponent;
                        let v680: bool = v679 != on_v678;
                        if v680 {
                            let b_v683: Rc<str> = if on_v678 {
                                let v681: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("on"); } LIT.with(|lit| lit.clone()) };
                                v681
                            } else {
                                let v682: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("off"); } LIT.with(|lit| lit.clone()) };
                                v682
                            };
                            let v684: i32 = g_clock.millis();
                            let v685: i32 = s_v6.borrow().l0;
                            let x_v686: i32 = v684.wrapping_sub(v685);
                            let b_v689: Rc<str> = format_real_10(x_v686);
                            let line_v691: Rc<str> = string_concat(&["[tibia-gauge] chase ", &*b_v683, " @t+", &*b_v689]);
                            write_log_line_8(line_v691)
                        };
                        chasing_17(on_v678);
                        match seen {
                            US5::US5_None => {
                                ()
                            }
                            US5::US5_Some(b_v692, _) => {
                                let b_v692: i32 = b_v692;
                                let target_v694: any = (people)[b_v692];
                                let v695: any = g_game.getAttackingCreature();
                                let v696: bool = (v695) == (target_v694.clone());
                                let v697: bool = v696 == false;
                                if v697 {
                                    g_game.attack(target_v694.clone());
                                    remember_56(&t_v8, target_v694.clone());
                                    let verb_v700: Rc<str> = if on_v678 {
                                        let v698: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("approach"); } LIT.with(|lit| lit.clone()) };
                                        v698
                                    } else {
                                        let v699: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("strike"); } LIT.with(|lit| lit.clone()) };
                                        v699
                                    };
                                    let name_v701: Rc<str> = (target_v694.clone()):getName();
                                    let v704: any = (target_v694):getPosition();
                                    let x_v705: i32 = v704.x;
                                    let x_v706: i32 = v704.y;
                                    let x_v707: i32 = v704.z;
                                    let b_v708: Rc<str> = format_real_10(x_v705);
                                    let b_v711: Rc<str> = format_real_10(x_v706);
                                    let b_v714: Rc<str> = format_real_10(x_v707);
                                    let b_v718: Rc<str> = format_real_10(here_v94);
                                    let b_v721: Rc<str> = format_real_10(here_v95);
                                    let b_v724: Rc<str> = format_real_10(here_v96);
                                    let v728: i32 = g_clock.millis();
                                    let v729: i32 = s_v6.borrow().l0;
                                    let ms_v730: i32 = v728.wrapping_sub(v729);
                                    let b_v732: Rc<str> = format_real_10(health);
                                    let b_v735: Rc<str> = format_real_10(ms_v730);
                                    let line_v737: Rc<str> = string_concat(&["[tibia-gauge] ", &*verb_v700, " ", &*name_v701, " at ", &*b_v708, ",", &*b_v711, ",", &*b_v714, " from ", &*b_v718, ",", &*b_v721, ",", &*b_v724, " health ", &*b_v732, " @t+", &*b_v735]);
                                    write_log_line_8(line_v737)
                                }
                            }
                        };
                        let v738: i32 = v642.wrapping_add(1i32);
                        (v640, v641, v738, v643, v644, v645, v646, v647, v648, v649, v650)
                    } else {
                        let v739: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isAttacking"); } LIT.with(|lit| lit.clone()) };
                        let v740: bool = g_game[v739]();
                        let v751: bool = if v740 {
                            let body_v749: US8 = match seen {
                                US5::US5_None => {
                                    US8::US8_NoTarget
                                }
                                US5::US5_Some(_, b_v742) => {
                                    let b_v742: i32 = b_v742;
                                    let v743: bool = b_v742 <= 1i32;
                                    if v743 {
                                        US8::US8_InReach
                                    } else {
                                        US8::US8_OutOfReach
                                    }
                                }
                            };
                            match body_v749 {
                                US8::US8_InReach => {
                                    true
                                }
                                _ => {
                                    false
                                }
                            }
                        } else {
                            false
                        };
                        if v751 {
                            let v752: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("cancelAttack"); } LIT.with(|lit| lit.clone()) };
                            g_game[v752]();
                            let b_v753: Rc<str> = format_real_10(health);
                            let line_v755: Rc<str> = string_concat(&["[tibia-gauge] hold at health ", &*b_v753]);
                            write_log_line_8(line_v755)
                        };
                        let v756: i32 = v643.wrapping_add(1i32);
                        (v640, v641, v642, v756, v644, v645, v646, v647, v648, v649, v650)
                    }
                }
            };
            let v790: i32 = x_v779.wrapping_rem(10i32);
            let v791: bool = v790 == 0i32;
            if v791 {
                let v792: any = g_game.getLocalPlayer():getPosition();
                let spot_v793: i32 = v792.x;
                let spot_v794: i32 = v792.y;
                let spot_v795: i32 = v792.z;
                let b_v796: Rc<str> = format_real_10(spot_v793);
                let b_v799: Rc<str> = format_real_10(spot_v794);
                let b_v802: Rc<str> = monsters_described_58(spot_v793, spot_v794, spot_v795);
                let line_v804: Rc<str> = string_concat(&["[tibia-gauge] seen at ", &*b_v796, ",", &*b_v799, ": ", &*b_v802]);
                write_log_line_8(line_v804)
            };
            let v805: i32 = x_v779.wrapping_rem(100i32);
            let v806: bool = v805 == 0i32;
            if v806 {
                let mut attacking: Rc<str> = attacking_described_61();
                let v808: any = g_game.getLocalPlayer():getPosition();
                let x_v809: i32 = v808.x;
                let x_v810: i32 = v808.y;
                let x_v811: i32 = v808.z;
                let b_v812: Rc<str> = format_real_10(x_v809);
                let b_v815: Rc<str> = format_real_10(x_v810);
                let b_v818: Rc<str> = format_real_10(x_v811);
                let mut zone: Rc<str> = player_zone_62();
                let x_v826: i32 = (function(p) return p[v38](p) end)(g_game.getLocalPlayer());
                let v827: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getExperience"); } LIT.with(|lit| lit.clone()) };
                let v828: i32 = (function(p) return p[v827](p) end)(g_game.getLocalPlayer());
                let x_v829: i32 = v828.wrapping_sub(s_v5);
                let b_v830: Rc<str> = format_real_10(x_v779);
                let b_v833: Rc<str> = format_real_10(x_v780);
                let b_v836: Rc<str> = format_real_10(x_v781);
                let b_v839: Rc<str> = format_real_10(x_v782);
                let b_v841: Rc<str> = format_real_10(x_v784);
                let b_v844: Rc<str> = format_real_10(x_v785);
                let b_v847: Rc<str> = format_real_10(x_v786);
                let b_v850: Rc<str> = format_real_10(x_v783);
                let b_v853: Rc<str> = format_real_10(x_v826);
                let b_v856: Rc<str> = format_real_10(x_v787);
                let b_v859: Rc<str> = format_real_10(x_v829);
                let line_v863: Rc<str> = string_concat(&["[tibia-gauge] ticks ", &*b_v830, " heals ", &*b_v833, " strikes ", &*b_v836, " holds ", &*b_v839, " retreats ", &*b_v841, " cornered ", &*b_v844, " throttled ", &*b_v847, " kills ", &*b_v850, " health ", &*b_v853, " lowest ", &*b_v856, " experience +", &*b_v859, " attacking ", &*attacking, " player at ", &*b_v812, ",", &*b_v815, ",", &*b_v818, " pz ", &*zone]);
                write_log_line_8(line_v863)
            };
            US4::US4_Some(x_v779, x_v780, x_v781, x_v782, x_v783, x_v784, x_v785, x_v786, x_v787, v788, v789)
        }
    };
    match v866 {
        US4::US4_None => {
            ()
        }
        US4::US4_Some(x_v867, x_v868, x_v869, x_v870, x_v871, x_v872, x_v873, x_v874, x_v875, v876, v877) => {
            let x_v867: i32 = x_v867;
            let x_v868: i32 = x_v868;
            let x_v869: i32 = x_v869;
            let x_v870: i32 = x_v870;
            let x_v871: i32 = x_v871;
            let x_v872: i32 = x_v872;
            let x_v873: i32 = x_v873;
            let x_v874: i32 = x_v874;
            let x_v875: i32 = x_v875;
            let v876: i32 = v876;
            let v877: i32 = v877;
            let v878: i32 = g_clock.millis();
            let v879: i32 = s_v6.borrow().l0;
            let v880: i32 = v878.wrapping_sub(v879);
            let name_v881: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_ARENA_RUN_MS"); } LIT.with(|lit| lit.clone()) };
            let mut fallback: i32 = 150000i32;
            let v883: i32 = env_i32_0(name_v881, fallback);
            let v884: bool = v880 > v883;
            if v884 {
                let v885: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getHealth"); } LIT.with(|lit| lit.clone()) };
                let x_v886: i32 = (function(p) return p[v885](p) end)(g_game.getLocalPlayer());
                let v887: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getExperience"); } LIT.with(|lit| lit.clone()) };
                let v888: i32 = (function(p) return p[v887](p) end)(g_game.getLocalPlayer());
                let x_v889: i32 = v888.wrapping_sub(s_v5);
                let b_v890: Rc<str> = format_real_10(x_v867);
                let b_v893: Rc<str> = format_real_10(x_v868);
                let b_v896: Rc<str> = format_real_10(x_v869);
                let b_v899: Rc<str> = format_real_10(x_v870);
                let b_v901: Rc<str> = format_real_10(x_v872);
                let b_v904: Rc<str> = format_real_10(x_v873);
                let b_v907: Rc<str> = format_real_10(x_v874);
                let b_v910: Rc<str> = format_real_10(x_v871);
                let b_v913: Rc<str> = format_real_10(x_v886);
                let b_v916: Rc<str> = format_real_10(x_v875);
                let b_v919: Rc<str> = format_real_10(x_v889);
                let line_v923: Rc<str> = string_concat(&["[tibia-gauge] end: ticks ", &*b_v890, " heals ", &*b_v893, " strikes ", &*b_v896, " holds ", &*b_v899, " retreats ", &*b_v901, " cornered ", &*b_v904, " throttled ", &*b_v907, " kills ", &*b_v910, " health ", &*b_v913, " lowest ", &*b_v916, " experience +", &*b_v919]);
                write_log_line_8(line_v923);
                let parity_v924: Rc<str> = parity_summary_19();
                let v925: bool = &*parity_v924 != "";
                if v925 {
                    let line_v926: Rc<str> = string_concat(&["[tibia-gauge] ", &*parity_v924]);
                    write_log_line_8(line_v926)
                };
                let line_v927: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: run complete"); } LIT.with(|lit| lit.clone()) };
                write_log_line_8(line_v927);
                let v928: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
                let v929: bool = g_game[v928]();
                if v929 {
                    let v930: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("safeLogout"); } LIT.with(|lit| lit.clone()) };
                    g_game[v930]();
                    ()
                };
                let v931: Rc<dyn Fn() -> ()> = closure4();
                scheduleEvent(v931, 2000i32);
                ()
            } else {
                let v932: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getExperience"); } LIT.with(|lit| lit.clone()) };
                let v933: i32 = (function(p) return p[v932.clone()](p) end)(g_game.getLocalPlayer());
                let v934: i32 = v933.wrapping_sub(s_v5);
                let v935: bool = v934 >= s_v7;
                if v935 {
                    let v936: i32 = g_clock.millis();
                    let v937: i32 = s_v6.borrow().l0;
                    let at_v938: i32 = v936.wrapping_sub(v937);
                    let b_v939: Rc<str> = format_real_10(at_v938);
                    let line_v942: Rc<str> = string_concat(&["[tibia-gauge] cleared at ", &*b_v939, " ms"]);
                    write_log_line_8(line_v942);
                    let v943: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getHealth"); } LIT.with(|lit| lit.clone()) };
                    let x_v944: i32 = (function(p) return p[v943](p) end)(g_game.getLocalPlayer());
                    let v945: i32 = (function(p) return p[v932](p) end)(g_game.getLocalPlayer());
                    let x_v946: i32 = v945.wrapping_sub(s_v5);
                    let b_v947: Rc<str> = format_real_10(x_v867);
                    let b_v950: Rc<str> = format_real_10(x_v868);
                    let b_v953: Rc<str> = format_real_10(x_v869);
                    let b_v956: Rc<str> = format_real_10(x_v870);
                    let b_v958: Rc<str> = format_real_10(x_v872);
                    let b_v961: Rc<str> = format_real_10(x_v873);
                    let b_v964: Rc<str> = format_real_10(x_v874);
                    let b_v967: Rc<str> = format_real_10(x_v871);
                    let b_v970: Rc<str> = format_real_10(x_v944);
                    let b_v973: Rc<str> = format_real_10(x_v875);
                    let b_v976: Rc<str> = format_real_10(x_v946);
                    let line_v980: Rc<str> = string_concat(&["[tibia-gauge] cleared: ticks ", &*b_v947, " heals ", &*b_v950, " strikes ", &*b_v953, " holds ", &*b_v956, " retreats ", &*b_v958, " cornered ", &*b_v961, " throttled ", &*b_v964, " kills ", &*b_v967, " health ", &*b_v970, " lowest ", &*b_v973, " experience +", &*b_v976]);
                    write_log_line_8(line_v980);
                    if s_v10 {
                        let x_v981: i32 = s_v11.borrow().l0;
                        let x_v982: i32 = s_v12.borrow().l0;
                        let b_v983: Rc<str> = format_real_10(x_v981);
                        let b_v986: Rc<str> = format_real_10(x_v982);
                        let head_v988: Rc<str> = string_concat(&["adjacency: ", &*b_v983, " monster-ms adjacent, ", &*b_v986, " landed hits, "]);
                        let v989: f64 = (x_v982 as f64);
                        let v990: f64 = v989 * 1000.0f64;
                        let v991: bool = x_v981 > 1i32;
                        let v992: i32 = if v991 {
                            x_v981
                        } else {
                            1i32
                        };
                        let v993: f64 = (v992 as f64);
                        let backend_v994: f64 = v990 / v993;
                        let x_v995: usize = ((3i32) as usize);
                        let b_v996: Rc<str> = Rc::<str>::from(format!("{:.*}", x_v995, backend_v994).as_str());
                        let line_v999: Rc<str> = string_concat(&["[tibia-gauge] ", &*head_v988, &*b_v996, " landed hits per adjacent monster-second"]);
                        write_log_line_8(line_v999);
                        let x_v1000: i32 = s_v14[0i32 as usize].get();
                        let x_v1001: i32 = s_v14[1i32 as usize].get();
                        let x_v1002: i32 = s_v14[2i32 as usize].get();
                        let x_v1003: i32 = s_v14[3i32 as usize].get();
                        let b_v1004: Rc<str> = format_real_10(x_v1000);
                        let b_v1007: Rc<str> = format_real_10(x_v1001);
                        let b_v1010: Rc<str> = format_real_10(x_v1002);
                        let b_v1013: Rc<str> = format_real_10(x_v1003);
                        let line_v1016: Rc<str> = string_concat(&["[tibia-gauge] adjacent time by count: 0 ", &*b_v1004, " 1 ", &*b_v1007, " 2 ", &*b_v1010, " 3 ", &*b_v1013, " ms"]);
                        write_log_line_8(line_v1016)
                    };
                    let parity_v1017: Rc<str> = parity_summary_19();
                    let v1018: bool = &*parity_v1017 != "";
                    if v1018 {
                        let line_v1019: Rc<str> = string_concat(&["[tibia-gauge] ", &*parity_v1017]);
                        write_log_line_8(line_v1019)
                    };
                    let line_v1020: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: cleared"); } LIT.with(|lit| lit.clone()) };
                    write_log_line_8(line_v1020);
                    let v1021: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
                    let v1022: bool = g_game[v1021]();
                    if v1022 {
                        let v1023: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("safeLogout"); } LIT.with(|lit| lit.clone()) };
                        g_game[v1023]();
                        ()
                    };
                    let v1024: Rc<dyn Fn() -> ()> = closure4();
                    scheduleEvent(v1024, 2000i32);
                    ()
                } else {
                    let v1025: Rc<dyn Fn() -> ()> = closure13(s_v0, s_v1, s_v2, s_v3, s_v4, s_v5, s_v6, s_v7, t_v8, s_v9, s_v10, s_v11, s_v12, s_v13, s_v14, v876, v877, x_v867, x_v868, x_v869, x_v870, x_v871, x_v872, x_v873, x_v874, x_v875);
                    scheduleEvent(v1025, 100i32);
                    ()
                }
            }
        }
    }
}
fn closure12(mut v0: i32, mut v1: i32, mut v2: i32, mut v3: i32, mut v4: US1, mut v5: Rc<RefCell<Mut0>>, mut v6: Rc<RefCell<Mut0>>, mut v7: Rc<RefCell<Mut0>>, mut v8: Rc<RefCell<Mut0>>, mut v9: Rc<RefCell<Mut1>>, mut v10: bool, mut v11: Rc<RefCell<Mut0>>, mut v12: Rc<RefCell<Mut0>>, mut v13: Rc<RefCell<Mut0>>, mut v14: Rc<Vec<std::cell::Cell<i32>>>, mut v15: i32) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        let v16: any = g_game.getLocalPlayer():getPosition();
        let v17: i32 = v16.x;
        let v18: i32 = v16.y;
        let v19: i32 = v16.z;
        let v20: Rc<str> = format_real_10(v17);
        let v23: Rc<str> = format_real_10(v18);
        let v26: Rc<str> = format_real_10(v19);
        let v29: Rc<str> = format_real_10(v0);
        let v32: Rc<str> = format_real_10(v1);
        let v35: Rc<str> = format_real_10(v3);
        let v38: Rc<str> = format_real_10(v2);
        let v41: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_ARENA_TARGETING"); } LIT.with(|lit| lit.clone()) };
        let v42: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("current"); } LIT.with(|lit| lit.clone()) };
        let v43: Rc<str> = env_text_3(v41, v42);
        let v44: i32 = os.time();
        let v48: Rc<str> = format_real_10(v44);
        let v50: Rc<str> = string_concat(&["[tibia-gauge] policy starts at ", &*v20, ",", &*v23, ",", &*v26, " thresholds heal<", &*v29, " strike>=", &*v32, " kite at ", &*v35, " retreat at ", &*v38, " targeting ", &*v43, " wall ", &*v48]);
        write_log_line_8(v50);
        let v51: i32 = g_clock.millis();
        v5.borrow_mut().l0 = v51;
        let v52: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_ARENA_FULL_EXPERIENCE"); } LIT.with(|lit| lit.clone()) };
        let v53: i32 = 90i32;
        let v54: i32 = env_i32_0(v52, v53);
        let v55: i32 = 0i32;
        let v56: i32 = 0i32;
        let v57: i32 = 0i32;
        let v58: i32 = 0i32;
        let v59: i32 = 0i32;
        let v60: i32 = 0i32;
        let v61: i32 = 0i32;
        let v62: i32 = 0i32;
        let v63: i32 = 999i32;
        let v64: i32 = -1000i32;
        let v65: i32 = 0i32;
        ticked_18(v0, v1, v2, v3, v4.clone(), v15, v5.clone(), v54, v9.clone(), v6.clone(), v10, v11.clone(), v12.clone(), v13.clone(), v14.clone(), v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65)
    })
}
fn closure11(mut v0: i32, mut v1: i32, mut v2: i32, mut v3: i32, mut v4: US1, mut v5: Rc<RefCell<Mut0>>, mut v6: Rc<RefCell<Mut0>>, mut v7: Rc<RefCell<Mut0>>, mut v8: Rc<RefCell<Mut0>>, mut v9: Rc<RefCell<Mut1>>, mut v10: bool, mut v11: Rc<RefCell<Mut0>>, mut v12: Rc<RefCell<Mut0>>, mut v13: Rc<RefCell<Mut0>>, mut v14: Rc<Vec<std::cell::Cell<i32>>>) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        let v15: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getExperience"); } LIT.with(|lit| lit.clone()) };
        let v16: i32 = (function(p) return p[v15](p) end)(g_game.getLocalPlayer());
        let v17: bool = false;
        chasing_17(v17);
        g_game.setFightMode(FightBalanced);
        let v18: Rc<dyn Fn() -> ()> = closure12(v0, v1, v2, v3, v4.clone(), v5.clone(), v6.clone(), v7.clone(), v8.clone(), v9.clone(), v10, v11.clone(), v12.clone(), v13.clone(), v14.clone(), v16);
        scheduleEvent(v18, 1000i32);
        ()
    })
}
fn closure7(mut v0: i32, mut v1: i32, mut v2: i32, mut v3: i32, mut v4: US1, mut v5: Rc<RefCell<Mut0>>, mut v6: Rc<RefCell<Mut0>>, mut v7: Rc<RefCell<Mut0>>, mut v8: Rc<RefCell<Mut0>>, mut v9: Rc<RefCell<Mut1>>, mut v10: bool, mut v11: Rc<RefCell<Mut0>>, mut v12: Rc<RefCell<Mut0>>, mut v13: Rc<RefCell<Mut0>>, mut v14: Rc<Vec<std::cell::Cell<i32>>>) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        let v15: Rc<str> = g_game.getLocalPlayer():getName();
        let v16: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getHealth"); } LIT.with(|lit| lit.clone()) };
        let v17: i32 = (function(p) return p[v16](p) end)(g_game.getLocalPlayer());
        let v18: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getMana"); } LIT.with(|lit| lit.clone()) };
        let v19: i32 = (function(p) return p[v18](p) end)(g_game.getLocalPlayer());
        let v22: Rc<str> = format_real_10(v17);
        let mut v25: Rc<str> = format_real_10(v19);
        let v27: Rc<str> = string_concat(&["[tibia-gauge] in game as ", &*v15, " health ", &*v22, " mana ", &*v25]);
        write_log_line_8(v27);
        let v28: i32 = g_clock.millis();
        v8.borrow_mut().l0 = v28;
        let v29: Rc<dyn Fn(any) -> Rc<dyn Fn(any) -> Rc<dyn Fn(any) -> ()>>> = closure8(v0, v1, v2, v3, v4.clone(), v5.clone(), v6.clone(), v7.clone(), v8.clone(), v9.clone(), v10, v11.clone(), v12.clone(), v13.clone(), v14.clone());
        on_position_change_16(v29);
        let v30: Rc<dyn Fn() -> ()> = closure11(v0, v1, v2, v3, v4.clone(), v5.clone(), v6.clone(), v7.clone(), v8.clone(), v9.clone(), v10, v11.clone(), v12.clone(), v13.clone(), v14.clone());
        scheduleEvent(v30, 1500i32);
        ()
    })
}
fn closure14(mut v0: Rc<str>, mut v1: Rc<str>, mut v2: i32, mut v3: i32, mut v4: i32, mut v5: i32, mut v6: US1, mut v7: Rc<RefCell<Mut0>>, mut v8: Rc<RefCell<Mut0>>, mut v9: Rc<RefCell<Mut0>>, mut v10: Rc<RefCell<Mut0>>, mut v11: Rc<RefCell<Mut1>>, mut v12: bool, mut v13: Rc<RefCell<Mut0>>, mut v14: Rc<RefCell<Mut0>>, mut v15: Rc<RefCell<Mut0>>, mut v16: Rc<Vec<std::cell::Cell<i32>>>, mut v17: i32, mut v18: i32, mut v19: i32, mut v20: i32, mut v21: US1, mut v22: Rc<RefCell<Mut0>>, mut v23: Rc<RefCell<Mut0>>, mut v24: Rc<RefCell<Mut0>>, mut v25: Rc<RefCell<Mut0>>, mut v26: Rc<RefCell<Mut1>>, mut v27: bool, mut v28: Rc<RefCell<Mut0>>, mut v29: Rc<RefCell<Mut0>>, mut v30: Rc<RefCell<Mut0>>, mut v31: Rc<Vec<std::cell::Cell<i32>>>) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        poll_6(v0.clone(), v1.clone(), v2, v3, v4, v5, v6.clone(), v7.clone(), v8.clone(), v9.clone(), v10.clone(), v11.clone(), v12, v13.clone(), v14.clone(), v15.clone(), v16.clone(), v17, v18, v19, v20, v21.clone(), v22.clone(), v23.clone(), v24.clone(), v25.clone(), v26.clone(), v27, v28.clone(), v29.clone(), v30.clone(), v31.clone())
    })
}
fn poll_6(mut path: Rc<str>, mut v1: Rc<str>, mut typed_v2: i32, mut typed_v3: i32, mut typed_v4: i32, mut typed_v5: i32, mut typed_v6: US1, mut typed_v7: Rc<RefCell<Mut0>>, mut typed_v8: Rc<RefCell<Mut0>>, mut typed_v9: Rc<RefCell<Mut0>>, mut typed_v10: Rc<RefCell<Mut0>>, mut typed_v11: Rc<RefCell<Mut1>>, mut typed_v12: bool, mut typed_v13: Rc<RefCell<Mut0>>, mut typed_v14: Rc<RefCell<Mut0>>, mut typed_v15: Rc<RefCell<Mut0>>, mut typed_v16: Rc<Vec<std::cell::Cell<i32>>>, mut v17: i32, mut v18: i32, mut v19: i32, mut v20: i32, mut v21: US1, mut v22: Rc<RefCell<Mut0>>, mut v23: Rc<RefCell<Mut0>>, mut v24: Rc<RefCell<Mut0>>, mut v25: Rc<RefCell<Mut0>>, mut v26: Rc<RefCell<Mut1>>, mut v27: bool, mut v28: Rc<RefCell<Mut0>>, mut v29: Rc<RefCell<Mut0>>, mut v30: Rc<RefCell<Mut0>>, mut v31: Rc<Vec<std::cell::Cell<i32>>>) -> () {
    let v32: bool = &*path == "";
    let v34: bool = if v32 {
        true
    } else {
        file_exists_7(path.clone())
    };
    if v34 {
        g_game.setClientVersion(1511);
        g_game.setProtocolVersion(g_game.getClientProtocolVersion(1511));
        g_game.chooseRsa("127.0.0.1");
        let v35: Rc<dyn Fn(any) -> ()> = typed_c3();
        let v36: any = function(message) (v35)(message) end;
        let v37: Rc<dyn Fn(any) -> Rc<dyn Fn(any) -> ()>> = typed_c5(typed_v2, typed_v3, typed_v4, typed_v5, typed_v6, typed_v7, typed_v8, typed_v9, typed_v10, typed_v11, typed_v12, typed_v13, typed_v14, typed_v15, typed_v16);
        let v38: any = function(mode, text) (v37)(mode)(text) end;
        let v39: Rc<dyn Fn() -> ()> = closure7(v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31);
        connect(g_game, { onGameStart = v39, onLoginError = v36, onTextMessage = v38 });
        let v40: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("@god"); } LIT.with(|lit| lit.clone()) };
        let v41: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("@god\ngod"); } LIT.with(|lit| lit.clone()) };
        g_game.loginWorld(v40, "god", "OTServBR-Global", "127.0.0.1", 7172, v1, "", v41);
        ()
    } else {
        let v42: Rc<dyn Fn() -> ()> = closure14(path, v1, typed_v2, typed_v3, typed_v4, typed_v5, typed_v6, typed_v7, typed_v8, typed_v9, typed_v10, typed_v11, typed_v12, typed_v13, typed_v14, typed_v15, typed_v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31);
        scheduleEvent(v42, 50i32);
        ()
    }
}
fn closure2(mut v0: Rc<str>, mut v1: i32, mut v2: i32, mut v3: i32, mut v4: i32, mut v5: US1, mut v6: Rc<RefCell<Mut0>>, mut v7: Rc<RefCell<Mut0>>, mut v8: Rc<RefCell<Mut0>>, mut v9: Rc<RefCell<Mut0>>, mut v10: Rc<RefCell<Mut1>>, mut v11: bool, mut v12: Rc<RefCell<Mut0>>, mut v13: Rc<RefCell<Mut0>>, mut v14: Rc<RefCell<Mut0>>, mut v15: Rc<Vec<std::cell::Cell<i32>>>, mut v16: i32, mut v17: i32, mut v18: i32, mut v19: i32, mut v20: US1, mut v21: Rc<RefCell<Mut0>>, mut v22: Rc<RefCell<Mut0>>, mut v23: Rc<RefCell<Mut0>>, mut v24: Rc<RefCell<Mut0>>, mut v25: Rc<RefCell<Mut1>>, mut v26: bool, mut v27: Rc<RefCell<Mut0>>, mut v28: Rc<RefCell<Mut0>>, mut v29: Rc<RefCell<Mut0>>, mut v30: Rc<Vec<std::cell::Cell<i32>>>) -> Rc<dyn Fn() -> ()> {
    Rc::new(move || -> () {
        let v31: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_LOGIN_WAIT"); } LIT.with(|lit| lit.clone()) };
        let v32: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
        let v33: Rc<str> = env_text_3(v31, v32);
        poll_6(v33, v0.clone(), v1, v2, v3, v4, v5.clone(), v6.clone(), v7.clone(), v8.clone(), v9.clone(), v10.clone(), v11, v12.clone(), v13.clone(), v14.clone(), v15.clone(), v16, v17, v18, v19, v20.clone(), v21.clone(), v22.clone(), v23.clone(), v24.clone(), v25.clone(), v26, v27.clone(), v28.clone(), v29.clone(), v30.clone())
    })
}
fn closure15() -> Rc<dyn Fn() -> ()> {
    thread_local!{ static CLOSURE: Rc<dyn Fn() -> ()> = Rc::new(move || -> () {
        let mut v0: Rc<str> = parity_summary_19();
        let mut v1: bool = &*v0 != "";
        if v1 {
            let v2: Rc<str> = string_concat(&["[tibia-gauge] ", &*v0]);
            write_log_line_8(v2)
        };
        let v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("[tibia-gauge] finish: timeout"); } LIT.with(|lit| lit.clone()) };
        write_log_line_8(v3);
        let v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("isOnline"); } LIT.with(|lit| lit.clone()) };
        let mut v5: bool = g_game[v4]();
        if v5 {
            let mut v6: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("safeLogout"); } LIT.with(|lit| lit.clone()) };
            g_game[v6]();
            ()
        };
        let mut v7: Rc<dyn Fn() -> ()> = closure4();
        scheduleEvent(v7, 2000i32);
        ()
    }); } CLOSURE.with(|closure| closure.clone())
}
fn spiral_main() -> i32 {
    let name_v0: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_ARENA_HEAL_BELOW"); } LIT.with(|lit| lit.clone()) };
    let fallback_v1: i32 = 120i32;
    let mut heal_below: i32 = env_i32_0(name_v0, fallback_v1);
    let name_v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_ARENA_STRIKE_ABOVE"); } LIT.with(|lit| lit.clone()) };
    let fallback_v4: i32 = 40i32;
    let p_v5: i32 = env_i32_0(name_v3, fallback_v4);
    let name_v6: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_ARENA_RETREAT_AT"); } LIT.with(|lit| lit.clone()) };
    let fallback_v7: i32 = 0i32;
    let mut retreat_at: i32 = env_i32_0(name_v6, fallback_v7);
    let name_v9: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_ARENA_KITE_AT"); } LIT.with(|lit| lit.clone()) };
    let fallback_v10: i32 = 0i32;
    let p_v11: i32 = env_i32_0(name_v9, fallback_v10);
    let var_v12: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_ARENA_TARGETING"); } LIT.with(|lit| lit.clone()) };
    let v13: Rc<str> = get_environment_variable_1(var_v12);
    let v14: bool = &*v13 == "reach";
    let (mut v17, mut v18, mut v19, mut v20, mut v21): (i32, i32, i32, i32, US1) = if v14 {
        let v15: US1 = US1::US1_ReachFirst;
        (heal_below, p_v5, retreat_at, p_v11, v15)
    } else {
        let v16: US1 = US1::US1_CurrentFirst;
        (heal_below, p_v5, retreat_at, p_v11, v16)
    };
    let v22: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    let v23: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: -2000i32 }));
    let v24: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    let mut v25: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    let v26: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let v27: Rc<RefCell<Mut1>> = Rc::new(RefCell::new(Mut1 { l0: v26 }));
    let var_v28: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_ARENA_ADJACENCY"); } LIT.with(|lit| lit.clone()) };
    let v29: Rc<str> = get_environment_variable_1(var_v28);
    let v30: bool = &*v29 == "1";
    let v31: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    let v32: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32 }));
    let v33: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: -1i32 }));
    let v34: Rc<Vec<std::cell::Cell<i32>>> = Rc::new(vec![std::cell::Cell::new(0i32), std::cell::Cell::new(0i32), std::cell::Cell::new(0i32), std::cell::Cell::new(0i32)]);
    let name_v35: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_ARENA_RUN_MS"); } LIT.with(|lit| lit.clone()) };
    let fallback_v36: i32 = 150000i32;
    let v37: i32 = env_i32_0(name_v35, fallback_v36);
    let v38: i32 = v37.wrapping_add(50000i32);
    let name_v39: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_ARENA_CHARACTER"); } LIT.with(|lit| lit.clone()) };
    let fallback_v40: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Knight Sample"); } LIT.with(|lit| lit.clone()) };
    let mut a: Rc<str> = env_text_3(name_v39.clone(), fallback_v40.clone());
    let mut character_key: Rc<str> = string_concat(&[&*a, "_1511"]);
    disable_client_bot_4(character_key);
    let v43: Rc<str> = env_text_3(name_v39, fallback_v40);
    let var_v44: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TIBIA_GAUGE_HIDDEN"); } LIT.with(|lit| lit.clone()) };
    let v45: Rc<str> = get_environment_variable_1(var_v44);
    let v46: bool = &*v45 == "1";
    if v46 {
        g_window.move({ x = -32000, y = -32000 });
        g_window.hide();
        ()
    };
    mute_5();
    let v47: Rc<dyn Fn() -> ()> = closure1();
    scheduleEvent(v47.clone(), 200i32);
    scheduleEvent(v47, 1000i32);
    let v48: Rc<dyn Fn() -> ()> = closure2(v43, v17, v18, v19, v20, v21.clone(), v22.clone(), v23.clone(), v24.clone(), v25.clone(), v27.clone(), v30, v31.clone(), v32.clone(), v33.clone(), v34.clone(), v17, v18, v19, v20, v21, v22, v23, v24, v25, v27, v30, v31, v32, v33, v34);
    scheduleEvent(v48, 3000i32);
    let v49: Rc<dyn Fn() -> ()> = closure15();
    scheduleEvent(v49, v38);
    0i32
}
fn main() { #[cfg(target_arch = "wasm32")] { spiral_main(); return; }
    let main = std::thread::Builder::new().stack_size(1 << 30).spawn(spiral_main).unwrap();
    std::process::exit(match main.join() { Ok(code) => code, Err(_) => 1 });
}
