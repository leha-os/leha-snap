//! LEHA Snap - Ultra-lightweight native Windows screenshot, OCR, and annotation studio.
//! Copyright (c) 2026 Le Ha. Licensed under the Apache License 2.0.

#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]

mod annotations;
mod canvas;
mod config;
mod font;
mod i18n;
mod platform;
mod png_encoder;
mod updater;
mod version;

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use crate::config::AppConfig;
use crate::updater::{check_for_updates, UpdateStatus};
use crate::version::{APP_COPYRIGHT, APP_LICENSE, APP_NAME, APP_VERSION};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.is_empty() {
        return match platform::run_gui(false, false) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("{} error: {}", APP_NAME, err);
                ExitCode::FAILURE
            }
        };
    }

    match args[0].as_str() {
        "-v" | "--version" => {
            println!("{} v{}", APP_NAME, APP_VERSION);
            println!("{} | {}", APP_COPYRIGHT, APP_LICENSE);
            ExitCode::SUCCESS
        }
        "-h" | "--help" => {
            print_help();
            ExitCode::SUCCESS
        }
        "--capture" => match platform::run_gui(true, false) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("Capture error: {}", err);
                ExitCode::FAILURE
            }
        },
        "--settings" => match platform::run_gui(false, true) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("Settings error: {}", err);
                ExitCode::FAILURE
            }
        },
        "--show-tray" => {
            let mut cfg = AppConfig::load_default();
            cfg.hide_tray_icon = false;
            let _ = cfg.save_default();
            match platform::run_gui(false, true) {
                Ok(()) => ExitCode::SUCCESS,
                Err(err) => {
                    eprintln!("{} error: {}", APP_NAME, err);
                    ExitCode::FAILURE
                }
            }
        }
        "--check-update" => {
            match check_for_updates() {
                UpdateStatus::UpToDate { current } => {
                    println!("{} v{} is up to date.", APP_NAME, current);
                }
                UpdateStatus::UpdateAvailable(info) => {
                    println!("Update available: {} ({})", info.version, info.title);
                    println!("{}", info.notes);
                    println!("Download: {}", info.html_url);
                }
                UpdateStatus::Error(err) => {
                    eprintln!("Update check notice: {}", err);
                }
            }
            ExitCode::SUCCESS
        }
        "--backup-config" => {
            let Some(path) = args.get(1) else {
                eprintln!("Usage: leha-snap --backup-config <output.json>");
                return ExitCode::FAILURE;
            };
            let cfg = AppConfig::load_default();
            match cfg.export_backup(&PathBuf::from(path)) {
                Ok(()) => {
                    println!("Settings backed up to {}", path);
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    eprintln!("{}", err);
                    ExitCode::FAILURE
                }
            }
        }
        "--restore-config" => {
            let Some(path) = args.get(1) else {
                eprintln!("Usage: leha-snap --restore-config <input.json>");
                return ExitCode::FAILURE;
            };
            match AppConfig::import_backup(&PathBuf::from(path))
                .and_then(|cfg| cfg.save_default())
            {
                Ok(()) => {
                    println!("Settings restored from {}", path);
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    eprintln!("{}", err);
                    ExitCode::FAILURE
                }
            }
        }
        unknown => {
            eprintln!("Unknown option '{}'. Use --help to view available options.", unknown);
            ExitCode::FAILURE
        }
    }
}

fn print_help() {
    println!("{} v{} - Native Screenshot, OCR & Annotation Studio", APP_NAME, APP_VERSION);
    println!("{} | {}", APP_COPYRIGHT, APP_LICENSE);
    println!();
    println!("USAGE:");
    println!("  leha-snap                       Start background service (or open Settings if already running)");
    println!("  leha-snap --capture             Launch region capture overlay immediately");
    println!("  leha-snap --settings            Open Preferences & Hotkeys window");
    println!("  leha-snap --show-tray           Re-enable system tray icon and open Preferences");
    println!("  leha-snap --check-update        Check GitHub Releases for a newer version");
    println!("  leha-snap --backup-config FILE  Export validated settings to JSON");
    println!("  leha-snap --restore-config FILE Import and validate settings from JSON");
    println!("  leha-snap --version             Display version and copyright information");
    println!("  leha-snap --help                Display this help message");
}
