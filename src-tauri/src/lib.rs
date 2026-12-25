pub mod cards;
pub mod game;
pub mod server;

#[cfg(feature = "desktop")]
mod desktop {
    use crate::server::{build_server_info, start_embedded_server, ManagedServer, ServerInfo};
    use std::path::PathBuf;
    use tauri::{AppHandle, Manager, State};

    fn resolve_static_dir(app: &AppHandle) -> Option<PathBuf> {
        // 1. Check bundled resources directory (release builds on Windows/Linux)
        if let Ok(res_dir) = app.path().resource_dir() {
            let candidate = res_dir.join("dist");
            if candidate.join("index.html").exists() {
                return Some(candidate);
            }
            if res_dir.join("index.html").exists() {
                return Some(res_dir);
            }
        }
        // 2. Check workspace ../dist (dev mode)
        let dev_dist = PathBuf::from("../dist");
        if dev_dist.join("index.html").exists() {
            return Some(dev_dist);
        }
        let local_dist = PathBuf::from("dist");
        if local_dist.join("index.html").exists() {
            return Some(local_dist);
        }
        None
    }

    #[tauri::command]
    async fn start_host_server(
        app: AppHandle,
        state: State<'_, ManagedServer>,
        port: Option<u16>,
    ) -> Result<ServerInfo, String> {
        let mut guard = state.0.lock().await;
        if let Some(ref handle) = *guard {
            return Ok(build_server_info(handle.info.port, true));
        }
        let static_dir = resolve_static_dir(&app);
        let handle = start_embedded_server(port.unwrap_or(7777), static_dir).await?;
        let info = handle.info.clone();
        *guard = Some(handle);
        Ok(info)
    }

    #[tauri::command]
    async fn stop_host_server(state: State<'_, ManagedServer>) -> Result<(), String> {
        let mut guard = state.0.lock().await;
        if let Some(mut handle) = guard.take() {
            handle.stop();
        }
        Ok(())
    }

    #[tauri::command]
    async fn get_host_server_info(state: State<'_, ManagedServer>) -> Result<ServerInfo, String> {
        let guard = state.0.lock().await;
        if let Some(ref handle) = *guard {
            Ok(build_server_info(handle.info.port, true))
        } else {
            Ok(build_server_info(7777, false))
        }
    }

    pub fn run() {
        tauri::Builder::default()
            .manage(ManagedServer::default())
            .invoke_handler(tauri::generate_handler![
                start_host_server,
                stop_host_server,
                get_host_server_info
            ])
            .run(tauri::generate_context!())
            .expect("error while running Can't Say Umm!");
    }
}

#[cfg(feature = "desktop")]
pub fn run() {
    desktop::run();
}
