// En release no abre una consola extra en Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    xair_control_lib::run();
}
