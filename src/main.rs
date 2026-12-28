#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

mod application;
mod atmosphere;
mod config;
mod document;
mod editor;
mod i18n;
mod paper_format;
mod sound_manager;
mod typewriter_view;
mod window;

fn main() {
    application::run();
}
