#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() {
    #[cfg(not(target_arch = "wasm32"))]
    env_logger::init();
    #[cfg(not(target_arch = "wasm32"))]
    bb_game::app::run();
}
