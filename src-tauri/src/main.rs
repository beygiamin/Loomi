#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

/// Starts the Tauri application through its library entry point.
///
/// # Returns
/// No value; the application runs until it exits.
fn main() {
    loomi_home_cinema_lib::run()
}
