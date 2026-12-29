#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod core;
mod theme;

use commands::{AppState, CliBootstrap};
use tauri::{DragDropEvent, Emitter, Manager, WindowEvent};

fn parse_cli() -> CliBootstrap {
    let args: Vec<String> = std::env::args().collect();
    let mut cli = CliBootstrap {
        screenshot_delay_ms: 2200,
        ..Default::default()
    };
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--page" if i + 1 < args.len() => {
                cli.page = Some(args[i + 1].clone());
                i += 1;
            }
            "--theme" if i + 1 < args.len() => {
                cli.theme = Some(args[i + 1].clone());
                i += 1;
            }
            "--accent" if i + 1 < args.len() => {
                cli.accent = Some(args[i + 1].clone());
                i += 1;
            }
            "--no-splash" => cli.no_splash = true,
            "--splash-hold" => cli.splash_hold = true,
            "--open-account" => cli.open_account = true,
            "--home-grid" => cli.home_grid = true,
            "--home-edit" => {
                cli.home_grid = true;
                cli.home_edit = true;
            }
            "--skin-official" => cli.skin_official = true,
            "--open-detail" => cli.open_detail = true,
            "--open-palette" => cli.open_palette = true,
            "--open-wizard" => cli.open_wizard = true,
            "--open-servers" => cli.open_servers = true,
            "--open-telemetry" => cli.open_telemetry = true,
            "--open-fps-doctor" => cli.open_fps_doctor = true,
            "--open-storage" => cli.open_storage = true,
            "--open-recipes" => cli.open_recipes = true,
            "--open-share" => cli.open_share = true,
            "--open-importer" => cli.open_importer = true,
            "--open-shortcuts" => cli.open_shortcuts = true,
            "--privacy" => cli.privacy = true,
            "--vs-tab" if i + 1 < args.len() => {
                cli.vs_tab = Some(args[i + 1].clone());
                i += 1;
            }
            "--vs-sub" if i + 1 < args.len() => {
                cli.vs_sub = Some(args[i + 1].clone());
                i += 1;
            }
            "--lab-tool" if i + 1 < args.len() => {
                cli.lab_tool = Some(args[i + 1].clone());
                i += 1;
            }
            "--quiz-mode" if i + 1 < args.len() => {
                cli.quiz_mode = Some(args[i + 1].clone());
                i += 1;
            }
            "--launch" if i + 1 < args.len() => {
                cli.launch_version = Some(args[i + 1].clone());
                i += 1;
            }
            "--screenshot" if i + 1 < args.len() => {
                cli.screenshot_path = Some(args[i + 1].clone());
                i += 1;
            }
            "--screenshot-delay" if i + 1 < args.len() => {
                if let Ok(ms) = args[i + 1].parse::<u64>() {
                    cli.screenshot_delay_ms = ms;
                }
                i += 1;
            }
            _ => {}
        }
        i += 1;
    }
    cli
}

fn main() {
    let cli = parse_cli();
    let state = AppState::new(cli);

    tauri::Builder::default()
        .manage(state)
        .on_window_event(|window, event| {
            match event {
                WindowEvent::Destroyed => {
                    if let Some(st) = window.try_state::<AppState>() {
                        if let Ok(mut g) = st.p2p.lock() {
                            g.stop();
                        }
                    }
                }
                WindowEvent::DragDrop(ev) => match ev {
                    DragDropEvent::Enter { paths, .. } => {
                        let first = paths
                            .first()
                            .and_then(|p| p.file_name())
                            .and_then(|n| n.to_str())
                            .unwrap_or("文件")
                            .to_string();
                        let _ = window.emit("file-drop-hover", first);
                    }
                    DragDropEvent::Leave => {
                        let _ = window.emit("file-drop-leave", ());
                    }
                    DragDropEvent::Drop { paths, .. } => {
                        let strs: Vec<String> = paths
                            .iter()
                            .map(|p| p.to_string_lossy().to_string())
                            .collect();
                        let _ = window.emit("file-drop-paths", strs);
                    }
                    _ => {}
                },
                _ => {}
            }
        })
        .setup(|app| {
            // Set real Tsuru crane icon on taskbar & Alt-Tab + Windows 11 rounded corners
            #[cfg(windows)]
            if let Some(win) = app.get_webview_window("main") {
                const ICO_BYTES: &[u8] = include_bytes!("../../dist/assets/tsuru-icon.ico");
                if let Ok(img) = image::load_from_memory(ICO_BYTES) {
                    let rgba = img.to_rgba8();
                    let (w, h) = rgba.dimensions();
                    let _ = win.set_icon(tauri::image::Image::new_owned(rgba.into_raw(), w, h));
                }
                if let Ok(hwnd) = win.hwnd() {
                    #[link(name = "kernel32")]
                    extern "system" {
                        fn LoadLibraryA(name: *const u8) -> isize;
                        fn GetProcAddress(module: isize, proc_name: *const u8) -> isize;
                    }
                    type DwmFn = unsafe extern "system" fn(isize, u32, *const u32, u32) -> i32;
                    let pref: u32 = 2; // DWMWCP_ROUND
                    unsafe {
                        let hmod = LoadLibraryA(b"dwmapi.dll\0".as_ptr());
                        if hmod != 0 {
                            let fp = GetProcAddress(hmod, b"DwmSetWindowAttribute\0".as_ptr());
                            if fp != 0 {
                                let func: DwmFn = std::mem::transmute(fp);
                                let _ = func(
                                    hwnd.0 as isize,
                                    33, // DWMWA_WINDOW_CORNER_PREFERENCE
                                    &pref as *const u32,
                                    std::mem::size_of::<u32>() as u32,
                                );
                            }
                        }
                    }
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_bootstrap,
            commands::scan_local_env,
            commands::save_config,
            commands::read_wallpaper_data_url,
            commands::load_instance_profile,
            commands::save_instance_profile,
            commands::fetch_minecraft_news,
            commands::clear_disk_cache,
            commands::check_github_update,
            commands::open_external,
            commands::pick_file_dialog,
            commands::pick_folder_dialog,
            commands::open_microsoft_auth_browser,
            commands::login_microsoft,
            commands::test_yggdrasil_server,
            commands::login_yggdrasil,
            commands::create_offline_account,
            commands::switch_account,
            commands::delete_account,
            commands::export_accounts_dialog,
            commands::import_accounts_dialog,
            commands::launch_instance,
            commands::clear_live_logs,
            commands::save_live_logs_dialog,
            commands::upload_logs_mclogs,
            commands::upload_file_mclogs,
            commands::open_logs_dir,
            commands::ping_server,
            commands::search_resources,
            commands::get_resource_detail,
            commands::translate_text,
            commands::install_resource_file,
            commands::import_mrpack_cmd,
            commands::fetch_version_manifest,
            commands::fetch_loader_versions,
            commands::install_instance_cmd,
            commands::clone_instance_cmd,
            commands::delete_instance_cmd,
            commands::create_desktop_shortcut_cmd,
            commands::export_instance_mrpack_cmd,
            commands::scan_instance_content,
            commands::toggle_content_file,
            commands::delete_content_file,
            commands::check_and_update_mods_cmd,
            commands::install_adoptium_java_cmd,
            commands::cancel_download_task_cmd,
            commands::cancel_all_downloads_cmd,
            commands::get_skins_cmd,
            commands::import_skin_cmd,
            commands::upload_skin_to_account_cmd,
            commands::sync_account_skin_cmd,
            commands::delete_skin_cmd,
            commands::edit_skin_external_cmd,
            commands::analyze_crash_cmd,
            commands::read_text_file_dialog,
            commands::offline_uuid_cmd,
            commands::probe_ai_tools_cmd,
            commands::launch_ai_tool_cmd,
            commands::install_ai_tool_cmd,
            commands::create_ai_shortcuts_cmd,
            commands::get_quiz_bank_cmd,
            commands::record_quiz_choice_cmd,
            commands::toggle_code_mastered_cmd,
            commands::remove_wrong_id_cmd,
            commands::clear_wrong_book_cmd,
            commands::reset_quiz_progress_cmd,
            commands::run_python_code_cmd,
            commands::generate_exam_paper_cmd,
            commands::submit_exam_paper_cmd,
            commands::handle_file_drop_cmd,
            commands::capture_window_png_cmd,
            commands::audit_instance_mods_cmd,
            commands::resolve_mod_deps_cmd,
            commands::list_worlds_rich_cmd,
            commands::list_world_backups_cmd,
            commands::backup_world_cmd,
            commands::restore_world_backup_cmd,
            commands::list_screenshots_cmd,
            commands::copy_screenshot_to_clipboard_cmd,
            commands::read_image_full_data_url_cmd,
            commands::ping_servers_batch_cmd,
            commands::import_servers_dat_cmd,
            commands::inspect_nbt_file_cmd,
            commands::download_and_apply_update_cmd,
            commands::bisect_status_cmd,
            commands::bisect_start_cmd,
            commands::bisect_step_cmd,
            commands::bisect_abort_cmd,
            commands::bisect_finish_cmd,
            commands::load_game_options_cmd,
            commands::save_game_options_cmd,
            commands::p2p_status_cmd,
            commands::p2p_download_core_cmd,
            commands::p2p_scan_lan_cmd,
            commands::p2p_start_host_cmd,
            commands::p2p_benchmark_relays_cmd,
            commands::p2p_preview_invite_cmd,
            commands::p2p_start_guest_cmd,
            commands::p2p_stop_cmd,
            commands::kill_live_process_cmd,
            commands::get_telemetry_report_cmd,
            commands::run_fps_doctor_cmd,
            commands::install_opt_mods_batch_cmd,
            commands::list_resource_packs_rich_cmd,
            commands::list_config_files_cmd,
            commands::read_config_file_cmd,
            commands::save_config_file_cmd,
            commands::diff_instances_cmd,
            commands::copy_mod_to_instance_cmd,
            commands::export_launch_bat_cmd,
            commands::analyze_storage_cmd,
            commands::clean_old_logs_cmd,
            commands::load_latest_crash_cmd,
            commands::build_ai_crash_prompt_cmd,
            commands::preview_mod_updates_cmd,
            commands::apply_selected_mod_updates_cmd,
            commands::export_instance_share_code_cmd,
            commands::preview_instance_share_code_cmd,
            commands::apply_instance_share_code_cmd,
            commands::list_starter_recipes_cmd,
            commands::fetch_skin_by_username_cmd,
            commands::save_skin_render_png_cmd,
            commands::pre_launch_flight_check_cmd,
            commands::discover_external_profiles_cmd,
            commands::import_external_profile_cmd,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tsuru-launcher");
}
