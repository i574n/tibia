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
fn closure0(mut v0: any) -> Rc<dyn Fn(Rc<str>) -> any> {
    Rc::new(move |mut v1: Rc<str>| -> any {
        let v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("/"); } LIT.with(|lit| lit.clone()) };
        let v3: bool = v1.starts_with(&*v2);
        let v6: Rc<str> = if v3 {
            let v4: Rc<str> = string_concat(&["/bot/nExBot", &*v1]);
            v4
        } else {
            let v5: Rc<str> = string_concat(&["/bot/nExBot/", &*v1]);
            v5
        };
        let v7: bool = g_resources.fileExists(v6.clone());
        if v7 {
            let v8: Rc<str> = g_resources.readFileContents(v6.clone());
            let v9: Rc<str> = string_concat(&["@", &*v6]);
            let v10: any = loadstring(v8.clone(), v9.clone());
            let v11: bool = (v10.clone()) ~= nil;
            if v11 {
                let v12: bool = setfenv ~= nil;
                let v14: bool = if v12 {
                    let v13: bool = (v0.clone()) ~= nil;
                    v13
                } else {
                    false
                };
                if v14 {
                    setfenv(v10.clone(), v0.clone());
                    ()
                };
                let v15: any = { (v10)() };
                v15
            } else {
                let v16: Rc<str> = select(2, loadstring(v8, v9));
                error(v16, 3);
                let v17: any = {};
                v17
            }
        } else {
            let v19: any = {};
            v19
        }
    })
}
fn spiral_main() -> i32 {
    let v0: any = dofile;
    let v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("/bot_env_gauge.lua"); } LIT.with(|lit| lit.clone()) };
    let mut module_env: any = (v0)(v1);
    let v3: Rc<dyn Fn(Rc<str>) -> any> = closure0(module_env.clone());
    dofile = function(path) return unpack((v3)(path)) end;
    let v4: bool = (module_env.clone()) ~= nil;
    if v4 {
        let v5: any = dofile;
        let v6: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("dofile"); } LIT.with(|lit| lit.clone()) };
        (module_env)[v6] = v5;
        ()
    }
    0
}
fn main() { #[cfg(target_arch = "wasm32")] { spiral_main(); return; }
    let main = std::thread::Builder::new().stack_size(1 << 30).spawn(spiral_main).unwrap();
    std::process::exit(match main.join() { Ok(code) => code, Err(_) => 1 });
}
