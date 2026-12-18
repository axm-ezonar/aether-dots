use aether_core::hyprland::exec_cmd;
use aether_core::ipc::{IpcRequest, send_ipc};
use std::env;
use std::process::{Command, ExitCode};

fn print_usage() {
    println!(
        "aether 2.0.0 — Rust Hyprland Shell CLI\n\n\
         Usage:\n\
         \taether start | stop | reload | status\n\
         \taether ipc <panel> toggle|open\n\
         \taether ipc settings [page]\n\
         \taether ipc wallpaper open|<path>|sync\n\
         \taether ipc theme <style|palette|light|dark|wallpaper> [value]\n\
         \taether ipc shader <normal|vibrance|warm|blue-light|grayscale|high-contrast|crt|colorblind>\n\
         \taether ipc gamemode toggle | focus toggle | lock\n\
         \taether ipc screenshot <region|full> [--edit]\n\
         \taether ipc record toggle [--audio]\n\
         \taether zoom <in|out|reset>\n\
         \taether volume <raise|lower|mute|mic-mute>\n\
         \taether brightness <raise|lower>\n\
         \taether ocr | colorpicker | scratchpad [name] | rollback [snapshot]"
    );
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || matches!(args[0].as_str(), "-h" | "--help" | "help") {
        print_usage();
        return ExitCode::SUCCESS;
    }

    match args[0].as_str() {
        "start" => {
            if send_ipc(&IpcRequest::Ping).is_ok() {
                println!("[ok] aether-shell is already running");
                return ExitCode::SUCCESS;
            }
            let _ = exec_cmd("awww-daemon");
            let _ = exec_cmd("wl-paste --type text --watch cliphist store");
            let _ = exec_cmd("wl-paste --type image --watch cliphist store");
            match exec_cmd("aether-shell") {
                Ok(()) => {
                    println!("[ok] launched aether-shell under Hyprland session");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("[err] {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "stop" => {
            // Exact binary match guarantees Antigravity and other processes are never touched.
            let _ = Command::new("pkill").args(["-x", "aether-shell"]).status();
            println!("[ok] stopped aether-shell");
            ExitCode::SUCCESS
        }
        "reload" => run_ipc(IpcRequest::Reload),
        "status" => run_ipc(IpcRequest::Status),
        "zoom" => {
            let action = args.get(1).cloned().unwrap_or_else(|| "reset".to_string());
            run_ipc(IpcRequest::Zoom { action })
        }
        "volume" => {
            let action = args.get(1).cloned().unwrap_or_else(|| "mute".to_string());
            run_ipc(IpcRequest::Volume { action })
        }
        "brightness" => {
            let action = args.get(1).cloned().unwrap_or_else(|| "raise".to_string());
            run_ipc(IpcRequest::Brightness { action })
        }
        "ocr" => run_ipc(IpcRequest::Ocr),
        "colorpicker" => run_ipc(IpcRequest::ColorPicker),
        "scratchpad" => {
            let name = args.get(1).cloned().unwrap_or_default();
            run_ipc(IpcRequest::Scratchpad { name })
        }
        "rollback" => {
            let snapshot = args.get(1).cloned();
            run_ipc(IpcRequest::Rollback { snapshot })
        }
        "ipc" => handle_ipc_args(&args[1..]),
        other => {
            eprintln!("[err] unknown command: {other}");
            print_usage();
            ExitCode::FAILURE
        }
    }
}

fn handle_ipc_args(args: &[String]) -> ExitCode {
    if args.is_empty() {
        print_usage();
        return ExitCode::FAILURE;
    }
    match args[0].as_str() {
        "gamemode" => run_ipc(IpcRequest::ToggleGameMode),
        "focus" => run_ipc(IpcRequest::ToggleFocusMode),
        "lock" => run_ipc(IpcRequest::Lock),
        "close" => run_ipc(IpcRequest::CloseAll),
        "ocr" => run_ipc(IpcRequest::Ocr),
        "colorpicker" => run_ipc(IpcRequest::ColorPicker),
        "pomodoro" => {
            let action = args.get(1).cloned().unwrap_or_else(|| "toggle".to_string());
            run_ipc(IpcRequest::Pomodoro { action })
        }
        "shader" => {
            let name = args.get(1).cloned().unwrap_or_else(|| "normal".to_string());
            run_ipc(IpcRequest::SetShader { name })
        }
        "screenshot" => {
            let mode = args.get(1).cloned().unwrap_or_else(|| "region".to_string());
            let edit = args.iter().any(|a| a == "--edit");
            run_ipc(IpcRequest::Screenshot { mode, edit })
        }
        "record" => {
            let audio = args.iter().any(|a| a == "--audio");
            run_ipc(IpcRequest::RecordToggle { audio })
        }
        "settings" => {
            let page = args.get(1).and_then(|s| {
                if s == "toggle" || s == "open" {
                    args.get(2).cloned()
                } else {
                    Some(s.clone())
                }
            });
            if args.get(1).map(String::as_str) == Some("toggle") && page.is_none() {
                run_ipc(IpcRequest::TogglePanel {
                    panel: "settings".to_string(),
                })
            } else {
                run_ipc(IpcRequest::OpenSettings { page })
            }
        }
        "wallpaper" => match args.get(1).map(String::as_str) {
            Some("open") | None => run_ipc(IpcRequest::OpenPanel {
                panel: "wallpaper".to_string(),
            }),
            Some("sync") => run_ipc(IpcRequest::SyncWallpaper),
            Some(path) => run_ipc(IpcRequest::SetWallpaper {
                path: path.to_string(),
            }),
        },
        "theme" => match args.get(1).map(String::as_str) {
            Some("light") => run_ipc(IpcRequest::SetColorMode {
                mode: "light".to_string(),
            }),
            Some("dark") => run_ipc(IpcRequest::SetColorMode {
                mode: "dark".to_string(),
            }),
            Some("wallpaper") => run_ipc(IpcRequest::SyncWallpaper),
            Some("style") => {
                let style = args
                    .get(2)
                    .cloned()
                    .unwrap_or_else(|| "liquid-glass".to_string());
                run_ipc(IpcRequest::SetThemeStyle { style })
            }
            Some(preset) => run_ipc(IpcRequest::SetPalette {
                name: preset.to_string(),
            }),
            None => {
                eprintln!("[err] missing theme argument");
                ExitCode::FAILURE
            }
        },
        panel => {
            let action = args.get(1).map(String::as_str).unwrap_or("toggle");
            if action == "open" {
                run_ipc(IpcRequest::OpenPanel {
                    panel: panel.to_string(),
                })
            } else {
                run_ipc(IpcRequest::TogglePanel {
                    panel: panel.to_string(),
                })
            }
        }
    }
}

fn run_ipc(req: IpcRequest) -> ExitCode {
    match send_ipc(&req) {
        Ok(resp) => {
            if !resp.data.is_null() {
                if let Ok(pretty) = serde_json::to_string_pretty(&resp.data) {
                    println!("{pretty}");
                }
            } else if resp.ok {
                println!("[ok] {}", resp.message);
            } else {
                eprintln!("[err] {}", resp.message);
            }
            if resp.ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(err) => {
            eprintln!("[err] {err}");
            ExitCode::FAILURE
        }
    }
}
