#![allow(unused_mut, unused_variables, unused_imports, unused_parens, unused_braces, unused_assignments, dead_code, non_snake_case, non_camel_case_types, unreachable_code, while_true)]
use std::cell::RefCell;
use std::rc::Rc;
fn closure0() -> Rc<dyn Fn() -> i32> {
    thread_local!{ static CLOSURE: Rc<dyn Fn() -> i32> = Rc::new(move || -> i32 {
        0i32
    }); } CLOSURE.with(|closure| closure.clone())
}
fn closure1() -> Rc<dyn Fn() -> ()> {
    thread_local!{ static CLOSURE: Rc<dyn Fn() -> ()> = Rc::new(move || -> () {
        ()
    }); } CLOSURE.with(|closure| closure.clone())
}
fn closure2() -> Rc<dyn Fn(Rc<str>) -> any> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(Rc<str>) -> any> = Rc::new(move |mut v0: Rc<str>| -> any {
        let v1: any = dofile;
        let v2: any = (v1)(v0);
        v2
    }); } CLOSURE.with(|closure| closure.clone())
}
fn spiral_main() -> i32 {
    let table_v0: any = {};
    let v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("get"); } LIT.with(|lit| lit.clone()) };
    let v2: Rc<dyn Fn() -> i32> = closure0();
    (table_v0)[v1.clone()] = v2;
    let v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("post"); } LIT.with(|lit| lit.clone()) };
    (table_v0)[v3.clone()] = v2;
    let v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("download"); } LIT.with(|lit| lit.clone()) };
    (table_v0)[v4.clone()] = v2;
    let v5: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("ws"); } LIT.with(|lit| lit.clone()) };
    (table_v0)[v5] = v2;
    let v6: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("cancel"); } LIT.with(|lit| lit.clone()) };
    let v7: Rc<dyn Fn() -> ()> = closure1();
    (table_v0)[v6.clone()] = v7;
    g_http = table_v0;
    let table_v8: any = {};
    (table_v8)[v1] = v2;
    let v9: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("getJSON"); } LIT.with(|lit| lit.clone()) };
    (table_v8)[v9] = v2;
    (table_v8)[v3] = v2;
    let v10: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("postJSON"); } LIT.with(|lit| lit.clone()) };
    (table_v8)[v10] = v2;
    (table_v8)[v4] = v2;
    (table_v8)[v6] = v7;
    HTTP = table_v8;
    let v11: Rc<dyn Fn(Rc<str>) -> any> = closure2();
    SpiralBotDofile = v11;
    0
}
fn main() { #[cfg(target_arch = "wasm32")] { spiral_main(); return; }
    let main = std::thread::Builder::new().stack_size(1 << 30).spawn(spiral_main).unwrap();
    std::process::exit(match main.join() { Ok(code) => code, Err(_) => 1 });
}
