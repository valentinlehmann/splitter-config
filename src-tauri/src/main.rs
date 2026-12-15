#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod device;
use device::{discover, transact, Reply, Scan};
use std::sync::Mutex;

static BUS: Mutex<()> = Mutex::new(());

async fn serial<T: Send + 'static>(
    task: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let _lock = BUS.lock().map_err(|_| "Restart the application")?;
        task()
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
async fn scan() -> Result<Scan, String> {
    serial(discover).await
}

#[tauri::command]
async fn request(port: String, command: String, data: Option<Vec<u8>>) -> Result<Reply, String> {
    serial(move || transact(&port, &command, data)).await
}

// Inspect the rendered WebView when launched explicitly for a read-only smoke test.
#[tauri::command]
fn smoke_result(app: tauri::AppHandle, report: String, ready: bool) {
    if std::env::args().any(|a| a == "--smoke-test") {
        println!("{report}");
        app.exit(if ready { 0 } else { 1 });
    }
}

fn main() {
    use tauri::Manager;
    tauri::Builder::default()
        .setup(|app| {
            if std::env::args().any(|a| a == "--smoke-test") {
                let window = app.get_webview_window("main").unwrap();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_secs(6));
                    window
                        .eval(
                            r#"
                      window.__TAURI__.core.invoke('smoke_result',{
                        report:document.body.innerText,
                        ready:!!document.querySelector('.segment [aria-pressed=true]') &&
                          document.querySelectorAll('.output').length>0 &&
                          !document.getElementById('device').hidden
                      })"#,
                        )
                        .expect("WebView unavailable");
                });
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![scan, request, smoke_result])
        .run(tauri::generate_context!())
        .expect("Cannot start Splitter Control");
}
