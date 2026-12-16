#![allow(unused_mut, unused_variables, unused_imports, unused_parens, unused_braces, unused_assignments, dead_code, non_snake_case, non_camel_case_types, unreachable_code, while_true)]
use std::cell::RefCell;
use std::rc::Rc;
type Wide = *const u16;
type Line = *mut u16;
type Bytes = *const u8;
type Startup = *const StartupInfo;
type Information = *mut ProcessInformation;
const NONE: Bytes = std::ptr::null();
const NO_WIDE: Wide = std::ptr::null();
#[repr(C)] #[derive(Default)] struct StartupInfo { cb: u32, pointers: [usize; 3], geometry: [u32; 8], show: [u16; 2], reserved2: usize, handles: [i64; 3] }
#[repr(C)] #[derive(Default, Clone, Copy)] struct ProcessInformation { process: i64, thread: i64, process_id: u32, thread_id: u32 }
unsafe extern "system" { safe fn CreateDesktopW(_: Wide, _: Wide, _: Bytes, _: u32, _: u32, _: Bytes) -> i64; }
#[cfg_attr(windows, link(name = "user32"))] unsafe extern "system" { safe fn CloseDesktop(_: i64) -> i32; }
unsafe extern "system" { safe fn GetLastError() -> u32; }
unsafe extern "system" { safe fn GetProcessId(process: i64) -> u32; }
unsafe extern "system" { safe fn WaitForSingleObject(handle: i64, milliseconds: u32) -> u32; }
unsafe extern "system" { safe fn TerminateProcess(process: i64, code: u32) -> i32; }
unsafe extern "system" { safe fn GetExitCodeProcess(process: i64, code: *mut u32) -> i32; }
unsafe extern "system" { safe fn CloseHandle(handle: i64) -> i32; }
unsafe extern "system" { safe fn CreateProcessW(_: Wide, _: Line, _: Bytes, _: Bytes, _: i32, _: u32, _: Bytes, _: Wide, _: Startup, _: Information) -> i32; }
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
#[derive(Clone)]
enum US0 {
    US0_Some(Rc<str>),
    US0_None,
}
#[derive(Clone)]
enum US1 {
    US1_Ready(Rc<str>, Rc<str>, Rc<str>, Rc<str>, i32),
    US1_MissingExe,
    US1_MissingValue(Rc<str>),
    US1_BadTimeout(Rc<str>),
    US1_UnknownFlag(Rc<str>),
}
#[derive(Clone)]
enum US4 {
    US4_Exe,
    US4_Directory,
    US4_Arguments,
    US4_Desktop,
}
#[derive(Clone)]
enum US5 {
    US5_TimeoutSeconds,
}
#[derive(Clone)]
enum US3 {
    US3_Text(US4),
    US3_Number(US5),
}
#[derive(Clone)]
enum US2 {
    US2_Some(US3),
    US2_None,
}
#[derive(Clone)]
enum US6 {
    US6_Some(US4),
    US6_None,
}
#[derive(Clone)]
enum US7 {
    US7_Some(US5),
    US7_None,
}
#[derive(Clone)]
enum US8 {
    US8_Some(i32),
    US8_None,
}
#[derive(Clone)]
enum US9 {
    US9_Exited(u32, u32),
    US9_TimedOut(u32, u32),
    US9_NoDesktop(u32),
    US9_NotStarted(u32),
}
struct Mut0 { l0: Rc<str> }
fn command_line_argument_count_1() -> i32 {
    let mut backend: usize = std::env::args().count();
    let x_v1: i32 = ((backend) as i32);
    let v2: i32 = x_v1.wrapping_sub(1i32);
    v2
}
fn command_line_argument_2(mut v0: i32) -> Rc<str> {
    let x_v1: i32 = v0.wrapping_add(1i32);
    let x_v2: usize = ((x_v1) as usize);
    let v3: Rc<str> = Rc::<str>::from(std::env::args().nth(x_v2).unwrap_or_default());
    v3
}
fn arguments_from_0(mut index_v0: i32) -> Rc<UH0> {
    let v1: bool = index_v0 >= 0i32;
    let v4: bool = if v1 {
        let v2: i32 = command_line_argument_count_1();
        let v3: bool = index_v0 < v2;
        v3
    } else {
        false
    };
    let v8: US0 = if v4 {
        let v5: Rc<str> = command_line_argument_2(index_v0);
        US0::US0_Some(v5)
    } else {
        US0::US0_None
    };
    match v8 {
        US0::US0_None => {
            { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) }
        }
        US0::US0_Some(argument) => {
            let mut argument: Rc<str> = argument;
            let index_v11: i32 = index_v0.wrapping_add(1i32);
            let v12: Rc<UH0> = arguments_from_0(index_v11);
            Rc::new(UH0::UH0_Cons(argument, v12))
        }
    }
}
fn labelled_4(mut separator: Rc<str>, mut name: Rc<str>, mut backend_v2: i32, mut a: Rc<str>) -> Rc<str> {
    loop {
        let v4: i32 = (name.clone().len() as i32);
        let v5: bool = backend_v2 >= v4;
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
                let v12: bool = &*lower != &*backend_v9;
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
fn method5(mut v0: Option<i32>) -> Option<i32> {
    v0
}
fn closure0() -> Rc<dyn Fn((i32)) -> US8> {
    thread_local!{ static CLOSURE: Rc<dyn Fn((i32)) -> US8> = Rc::new(move |mut v0: (i32)| -> US8 {
        let v1: i32 = (v0);
        US8::US8_Some(v1)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn parse_from_3(mut v0: Rc<UH0>, mut v1: Rc<str>, mut v2: Rc<str>, mut v3: Rc<str>, mut v4: Rc<str>, mut v5: i32) -> US1 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(backend_v10, v11) => {
                let backend_v10: Rc<str> = backend_v10;
                let v11: Rc<UH0> = v11;
                match Rc::unwrap_or_clone(v11) {
                    UH0::UH0_Cons(backend_v13, args) => {
                        let backend_v13: Rc<str> = backend_v13;
                        let mut args: Rc<UH0> = args;
                        let search_v15: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("--"); } LIT.with(|lit| lit.clone()) };
                        let v16: bool = backend_v10.starts_with(&*search_v15);
                        let v101: US2 = if v16 {
                            let v17: bool = backend_v10.starts_with(&*search_v15);
                            let mut hit: Rc<str> = if v17 {
                                let v18: i32 = (backend_v10.clone().len() as i32);
                                let backend_v19: i32 = v18.wrapping_sub(2i32);
                                let x_v20: usize = ((2i32) as usize);
                                let backend_v21: i32 = 2i32.wrapping_add(backend_v19);
                                let x_v22: usize = ((backend_v21) as usize);
                                let v23: Rc<str> = Rc::<str>::from(&(backend_v10)[x_v20..x_v22]);
                                v23
                            } else {
                                backend_v10.clone()
                            };
                            ;
                            ;
                            ;
                            ;
                            let mut separator: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("-"); } LIT.with(|lit| lit.clone()) };
                            let s_v26: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Exe"); } LIT.with(|lit| lit.clone()) };
                            let search_v27: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                            let v28: bool = s_v26.starts_with(&*search_v27);
                            let name_v32: Rc<str> = if v28 {
                                let x_v29: usize = ((0i32) as usize);
                                let x_v30: usize = ((3i32) as usize);
                                let v31: Rc<str> = Rc::<str>::from(&(s_v26)[x_v29..x_v30]);
                                v31
                            } else {
                                s_v26
                            };
                            let at_v33: i32 = 0i32;
                            let v34: Rc<str> = labelled_4(separator.clone(), name_v32, at_v33, search_v27.clone());
                            let v35: bool = &*v34 == &*hit;
                            let v39: US6 = if v35 {
                                let v36: US4 = US4::US4_Exe;
                                US6::US6_Some(v36)
                            } else {
                                US6::US6_None
                            };
                            let s_v40: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Directory"); } LIT.with(|lit| lit.clone()) };
                            let v41: bool = s_v40.starts_with(&*search_v27);
                            let name_v45: Rc<str> = if v41 {
                                let x_v42: usize = ((0i32) as usize);
                                let x_v43: usize = ((9i32) as usize);
                                let v44: Rc<str> = Rc::<str>::from(&(s_v40)[x_v42..x_v43]);
                                v44
                            } else {
                                s_v40
                            };
                            let at_v46: i32 = 0i32;
                            let v47: Rc<str> = labelled_4(separator.clone(), name_v45, at_v46, search_v27.clone());
                            let v48: bool = &*v47 == &*hit;
                            let v51: US6 = if v48 {
                                let v49: US4 = US4::US4_Directory;
                                US6::US6_Some(v49)
                            } else {
                                v39
                            };
                            let s_v52: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Arguments"); } LIT.with(|lit| lit.clone()) };
                            let v53: bool = s_v52.starts_with(&*search_v27);
                            let name_v57: Rc<str> = if v53 {
                                let x_v54: usize = ((0i32) as usize);
                                let x_v55: usize = ((9i32) as usize);
                                let v56: Rc<str> = Rc::<str>::from(&(s_v52)[x_v54..x_v55]);
                                v56
                            } else {
                                s_v52
                            };
                            let at_v58: i32 = 0i32;
                            let v59: Rc<str> = labelled_4(separator.clone(), name_v57, at_v58, search_v27.clone());
                            let v60: bool = &*v59 == &*hit;
                            let v63: US6 = if v60 {
                                let v61: US4 = US4::US4_Arguments;
                                US6::US6_Some(v61)
                            } else {
                                v51
                            };
                            let s_v64: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Desktop"); } LIT.with(|lit| lit.clone()) };
                            let v65: bool = s_v64.starts_with(&*search_v27);
                            let name_v69: Rc<str> = if v65 {
                                let x_v66: usize = ((0i32) as usize);
                                let x_v67: usize = ((7i32) as usize);
                                let v68: Rc<str> = Rc::<str>::from(&(s_v64)[x_v66..x_v67]);
                                v68
                            } else {
                                s_v64
                            };
                            let at_v70: i32 = 0i32;
                            let v71: Rc<str> = labelled_4(separator.clone(), name_v69, at_v70, search_v27.clone());
                            let v72: bool = &*v71 == &*hit;
                            let v75: US6 = if v72 {
                                let v73: US4 = US4::US4_Desktop;
                                US6::US6_Some(v73)
                            } else {
                                v63
                            };
                            match v75 {
                                US6::US6_None => {
                                    ;
                                    let s_v79: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("TimeoutSeconds"); } LIT.with(|lit| lit.clone()) };
                                    let v80: bool = s_v79.starts_with(&*search_v27);
                                    let name_v84: Rc<str> = if v80 {
                                        let x_v81: usize = ((0i32) as usize);
                                        let x_v82: usize = ((14i32) as usize);
                                        let v83: Rc<str> = Rc::<str>::from(&(s_v79)[x_v81..x_v82]);
                                        v83
                                    } else {
                                        s_v79
                                    };
                                    let at_v85: i32 = 0i32;
                                    let v86: Rc<str> = labelled_4(separator, name_v84, at_v85, search_v27);
                                    let v87: bool = &*v86 == &*hit;
                                    let v91: US7 = if v87 {
                                        let v88: US5 = US5::US5_TimeoutSeconds;
                                        US7::US7_Some(v88)
                                    } else {
                                        US7::US7_None
                                    };
                                    match v91 {
                                        US7::US7_None => {
                                            US2::US2_None
                                        }
                                        US7::US7_Some(n_v92) => {
                                            let n_v92: US5 = n_v92;
                                            let v93: US3 = US3::US3_Number(n_v92);
                                            US2::US2_Some(v93)
                                        }
                                    }
                                }
                                US6::US6_Some(t_v76) => {
                                    let t_v76: US4 = t_v76;
                                    let v77: US3 = US3::US3_Text(t_v76);
                                    US2::US2_Some(v77)
                                }
                            }
                        } else {
                            US2::US2_None
                        };
                        let mut failed: US1 = match v101 {
                            US2::US2_None => {
                                US1::US1_UnknownFlag(backend_v10)
                            }
                            US2::US2_Some(f) => {
                                let mut f: US3 = f;
                                match f {
                                    US3::US3_Number(n_v125) => {
                                        let n_v125: US5 = n_v125;
                                        match n_v125 {
                                            US5::US5_TimeoutSeconds => {
                                                let backend_v126: Option<i32> = (backend_v13).trim().parse::<i32>().ok();
                                                let x_v127: Option<i32> = method5(backend_v126);
                                                let mut v128: Rc<dyn Fn((i32)) -> US8> = closure0();
                                                let mut backend_v129: Option<US8> = x_v127.map(|x| v128(x));
                                                let v131: US8 = US8::US8_None;
                                                let mut value: US8 = v131.clone();
                                                let v133: US8 = backend_v129.unwrap_or(value);
                                                match v133 {
                                                    US8::US8_None => {
                                                        US1::US1_BadTimeout(backend_v13)
                                                    }
                                                    US8::US8_Some(seconds) => {
                                                        let mut seconds: i32 = seconds;
                                                        US1::US1_Ready(v1, v2, v3, v4, seconds)
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    US3::US3_Text(t_v103) => {
                                        let t_v103: US4 = t_v103;
                                        let (mut v119, mut v120, mut v121, mut v122, mut v123): (Rc<str>, Rc<str>, Rc<str>, Rc<str>, i32) = match &t_v103 {
                                            US4::US4_Exe => {
                                                (backend_v13, v2, v3, v4, v5)
                                            }
                                            _ => {
                                                let (mut v114, mut v115, mut v116, mut v117, mut v118): (Rc<str>, Rc<str>, Rc<str>, Rc<str>, i32) = match &t_v103 {
                                                    US4::US4_Directory => {
                                                        (v1, backend_v13, v3, v4, v5)
                                                    }
                                                    _ => {
                                                        let (mut v109, mut v110, mut v111, mut v112, mut v113): (Rc<str>, Rc<str>, Rc<str>, Rc<str>, i32) = match &t_v103 {
                                                            US4::US4_Arguments => {
                                                                (v1, v2, backend_v13, v4, v5)
                                                            }
                                                            _ => {
                                                                let (mut v104, mut v105, mut v106, mut v107, mut v108): (Rc<str>, Rc<str>, Rc<str>, Rc<str>, i32) = match t_v103 {
                                                                    US4::US4_Desktop => {
                                                                        (v1, v2, v3, backend_v13, v5)
                                                                    }
                                                                    _ => unreachable!(),
                                                                };
                                                                (v104, v105, v106, v107, v108)
                                                            }
                                                        };
                                                        (v109, v110, v111, v112, v113)
                                                    }
                                                };
                                                (v114, v115, v116, v117, v118)
                                            }
                                        };
                                        US1::US1_Ready(v119, v120, v121, v122, v123)
                                    }
                                }
                            }
                        };
                        match &failed {
                            US1::US1_Ready(next_v145, next_v146, next_v147, next_v148, next_v149) => {
                                let next_v145: Rc<str> = next_v145.clone();
                                let next_v146: Rc<str> = next_v146.clone();
                                let next_v147: Rc<str> = next_v147.clone();
                                let next_v148: Rc<str> = next_v148.clone();
                                let next_v149: i32 = *next_v149;
                                (v0, v1, v2, v3, v4, v5) = (args, next_v145, next_v146, next_v147, next_v148, next_v149);
                                continue;
                            }
                            _ => {
                                return failed;
                            }
                        }
                    }
                    UH0::UH0_Nil => {
                        return US1::US1_MissingValue(backend_v10);
                    }
                }
            }
            UH0::UH0_Nil => {
                let v6: bool = &*v1 == "";
                if v6 {
                    return US1::US1_MissingExe;
                } else {
                    return US1::US1_Ready(v1, v2, v3, v4, v5);
                }
            }
        }
    }
}
fn method7(mut v0: std::path::PathBuf) -> std::path::PathBuf {
    v0
}
fn directory_get_parent_6(mut backend_v0: Rc<str>) -> Option<Rc<str>> {
    let x_v2: &str = &*backend_v0;
    let backend_v4: std::string::String = String::from(x_v2);
    let mut path_buf_v6: std::path::PathBuf = std::path::PathBuf::from(backend_v4);
    let parent_v8: Option<std::path::PathBuf> = path_buf_v6.parent().map(std::path::PathBuf::from);
    let v10: bool = true; let _optionm_map_ = parent_v8.map(|x| { //;
    let x_v12: std::path::PathBuf = x;
    let mut path_buf_v13: std::path::PathBuf = method7(x_v12.clone());
    let x_v15: std::path::Display = path_buf_v13.display();
    let backend_v17: std::string::String = format!("{}", x_v15);
    let mut result: Rc<str> = Rc::<str>::from(String::as_str(&backend_v17));
    let v21: bool = true; result });
    let v23: Option<Rc<str>> = _optionm_map_;
    v23
}
fn method8(mut v0: Option<Rc<str>>) -> Option<Rc<str>> {
    v0
}
fn closure1() -> Rc<dyn Fn((Rc<str>)) -> US0> {
    thread_local!{ static CLOSURE: Rc<dyn Fn((Rc<str>)) -> US0> = Rc::new(move |mut v0: (Rc<str>)| -> US0 {
        let v1: Rc<str> = (v0);
        US0::US0_Some(v1)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn method10(mut v0: &Rc<RefCell<Mut0>>, mut x: Rc<str>) -> () {
    let mut s: Rc<str> = v0.borrow().l0.clone();
    let v3: Rc<str> = string_concat(&[&*s, &*x]);
    v0.borrow_mut().l0 = v3;
    ()
}
fn format_real_9(mut x: u32) -> Rc<str> {
    let v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
    let mut result: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: v1 }));
    let s_v3: Rc<str> = Rc::<str>::from(format!("{}", x));
    method10(&result, s_v3);
    let v4: Rc<str> = result.borrow().l0.clone();
    v4
}
fn format_real_11(mut x: i32) -> Rc<str> {
    let v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
    let mut result: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: v1 }));
    let mut s: Rc<str> = Rc::<str>::from(format!("{}", x));
    method10(&result, s);
    let v4: Rc<str> = result.borrow().l0.clone();
    v4
}
fn method12(mut v0: Rc<UH0>) -> () {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(backend, v2) => {
                let mut backend: Rc<str> = backend;
                let v2: Rc<UH0> = v2;
                println!("{}", backend);
                v0 = v2;
                continue;
            }
            UH0::UH0_Nil => {
                return ();
            }
        }
        return ();
    }
}
fn spiral_main() -> i32 {
    let mut index: i32 = 0i32;
    let mut args: Rc<UH0> = arguments_from_0(index);
    let l_v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
    let l_v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("tibia-gauge"); } LIT.with(|lit| lit.clone()) };
    let l_v4: i32 = 120i32;
    let mut p: US1 = parse_from_3(args, l_v2.clone(), l_v2.clone(), l_v2.clone(), l_v3, l_v4);
    let code_v136: i32 = match &p {
        US1::US1_Ready(l_v6, l_v7, l_v8, l_v9, l_v10) => {
            let l_v6: Rc<str> = l_v6.clone();
            let l_v7: Rc<str> = l_v7.clone();
            let l_v8: Rc<str> = l_v8.clone();
            let l_v9: Rc<str> = l_v9.clone();
            let l_v10: i32 = *l_v10;
            let mut wide_name: Vec<u16> = (&*l_v9).encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
            let v12: *const u16 = wide_name.as_ptr();
            let mut desktop: i64 = CreateDesktopW(v12, NO_WIDE, NONE, 0, 0x01FF, NONE);
            let v14: bool = desktop == 0i64;
            let o_v73: US9 = if v14 {
                let v15: u32 = GetLastError();
                US9::US9_NoDesktop(v15)
            } else {
                let v17: Rc<str> = string_concat(&["WinSta0\\", &*l_v9]);
                let mut quoted: Rc<str> = string_concat(&["\"", &*l_v6, "\""]);
                let v20: bool = &*l_v8 == "";
                let v23: Rc<str> = if v20 {
                    quoted
                } else {
                    let v22: Rc<str> = string_concat(&[&*quoted, " ", &*l_v8]);
                    v22
                };
                let w_v24: Vec<u16> = (&*l_v6).encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
                let w_v25: Vec<u16> = (&*v23).encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
                let v26: bool = &*l_v7 != "";
                let v38: Rc<str> = if v26 {
                    l_v7
                } else {
                    let backend_v27: Option<Rc<str>> = directory_get_parent_6(l_v6);
                    let x_v28: Option<Rc<str>> = method8(backend_v27);
                    let mut v29: Rc<dyn Fn((Rc<str>)) -> US0> = closure1();
                    let mut backend_v30: Option<US0> = x_v28.map(|x| v29(x));
                    let v32: US0 = US0::US0_None;
                    let value_v33: US0 = v32.clone();
                    let v34: US0 = backend_v30.unwrap_or(value_v33);
                    match v34 {
                        US0::US0_None => {
                            l_v2
                        }
                        US0::US0_Some(parent) => {
                            let mut parent: Rc<str> = parent;
                            parent
                        }
                    }
                };
                let w_v39: Vec<u16> = (&*v38).encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
                let w_v40: Vec<u16> = (&*v17).encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
                let mut information: std::cell::Cell<ProcessInformation> = std::cell::Cell::new(ProcessInformation::default());
                let v42: *const u16 = w_v24.as_ptr();
                let v43: *mut u16 = w_v25.as_ptr().cast_mut();
                let v44: *const u16 = w_v39.as_ptr();
                let v45: u32 = u32::try_from(std::mem::size_of::<StartupInfo>()).unwrap();
                let v46: usize = w_v40.as_ptr().addr();
                let v47: StartupInfo = StartupInfo { cb: v45, pointers: [0, v46, 0], ..Default::default() };
                let v48: *mut ProcessInformation = information.as_ptr();
                let v49: i32 = CreateProcessW(v42, v43, NONE, NONE, 0, 0, NONE, v44, &v47, v48);
                let v50: bool = v49 == 0i32;
                let mut process: i64 = if v50 {
                    0i64
                } else {
                    let v51: i64 = information.get().thread;
                    let v52: i32 = CloseHandle(v51);
                    let v53: i64 = information.get().process;
                    v53
                };
                let v55: bool = process == 0i64;
                let o_v71: US9 = if v55 {
                    let v56: u32 = GetLastError();
                    US9::US9_NotStarted(v56)
                } else {
                    let mut pid: u32 = GetProcessId(process);
                    let v59: u32 = (l_v10 as u32);
                    let v60: u32 = v59.wrapping_mul(1000u32);
                    let v61: u32 = WaitForSingleObject(process, v60);
                    let mut timed_out: bool = v61 != 0u32;
                    if timed_out {
                        let v63: i32 = TerminateProcess(process, 124u32);
                        ()
                    };
                    let mut cell: std::cell::Cell<u32> = std::cell::Cell::new(0u32);
                    let v65: i32 = GetExitCodeProcess(process, cell.as_ptr());
                    let code_v66: u32 = cell.get();
                    let v67: i32 = CloseHandle(process);
                    if timed_out {
                        US9::US9_TimedOut(pid, code_v66)
                    } else {
                        US9::US9_Exited(pid, code_v66)
                    }
                };
                let v72: i32 = CloseDesktop(desktop);
                o_v71
            };
            let v113: Rc<UH0> = match &o_v73 {
                US9::US9_Exited(x_v74, x_v75) => {
                    let x_v74: u32 = *x_v74;
                    let x_v75: u32 = *x_v75;
                    let b_v76: Rc<str> = format_real_9(x_v74);
                    let b_v79: Rc<str> = format_real_9(x_v75);
                    let v82: Rc<str> = string_concat(&["offscreen: pid ", &*b_v76, " exit ", &*b_v79, " on desktop ", &*l_v9]);
                    let v83: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                    Rc::new(UH0::UH0_Cons(v82, v83))
                }
                US9::US9_NoDesktop(error_v100) => {
                    let error_v100: u32 = *error_v100;
                    let b_v101: Rc<str> = format_real_9(error_v100);
                    let v102: Rc<str> = string_concat(&["CreateDesktop failed: ", &*b_v101]);
                    let v103: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                    Rc::new(UH0::UH0_Cons(v102, v103))
                }
                US9::US9_NotStarted(error_v105) => {
                    let error_v105: u32 = *error_v105;
                    let b_v106: Rc<str> = format_real_9(error_v105);
                    let v107: Rc<str> = string_concat(&["CreateProcess failed: ", &*b_v106]);
                    let v108: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                    Rc::new(UH0::UH0_Cons(v107, v108))
                }
                US9::US9_TimedOut(x_v85, x_v86) => {
                    let x_v85: u32 = *x_v85;
                    let x_v86: u32 = *x_v86;
                    let b_v87: Rc<str> = format_real_11(l_v10);
                    let v89: Rc<str> = string_concat(&["offscreen: killed after ", &*b_v87, " s"]);
                    let b_v90: Rc<str> = format_real_9(x_v85);
                    let b_v93: Rc<str> = format_real_9(x_v86);
                    let v96: Rc<str> = string_concat(&["offscreen: pid ", &*b_v90, " exit ", &*b_v93, " on desktop ", &*l_v9]);
                    let v97: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                    let v98: Rc<UH0> = Rc::new(UH0::UH0_Cons(v96, v97));
                    Rc::new(UH0::UH0_Cons(v89, v98))
                }
            };
            method12(v113);
            match o_v73 {
                US9::US9_Exited(_, _) => {
                    0i32
                }
                US9::US9_NoDesktop(_) => {
                    1i32
                }
                US9::US9_NotStarted(_) => {
                    1i32
                }
                US9::US9_TimedOut(_, _) => {
                    0i32
                }
            }
        }
        _ => {
            let backend_v135: Rc<str> = match p {
                US1::US1_BadTimeout(value_v128) => {
                    let value_v128: Rc<str> = value_v128;
                    let v129: Rc<str> = string_concat(&["offscreen: --timeout-seconds is not a number: ", &*value_v128]);
                    v129
                }
                US1::US1_MissingExe => {
                    let v124: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("offscreen: --exe is required"); } LIT.with(|lit| lit.clone()) };
                    v124
                }
                US1::US1_MissingValue(flag_v125) => {
                    let flag_v125: Rc<str> = flag_v125;
                    let v127: Rc<str> = string_concat(&["offscreen: ", &*flag_v125, " needs a value"]);
                    v127
                }
                US1::US1_UnknownFlag(flag_v130) => {
                    let flag_v130: Rc<str> = flag_v130;
                    let v131: Rc<str> = string_concat(&["offscreen: unknown flag ", &*flag_v130]);
                    v131
                }
                _ => unreachable!(),
            };
            println!("{}", backend_v135);
            2i32
        }
    };
    std::process::exit(code_v136);
    0
}
fn main() { #[cfg(target_arch = "wasm32")] { spiral_main(); return; }
    let main = std::thread::Builder::new().stack_size(1 << 30).spawn(spiral_main).unwrap();
    std::process::exit(match main.join() { Ok(code) => code, Err(_) => 1 });
}
