// Desktop entry point. The program itself lives in the library crate (src/lib.rs) so that Android
// can load it as a shared library; see `main_entry` there.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    arnis_lib::main_entry();
}
