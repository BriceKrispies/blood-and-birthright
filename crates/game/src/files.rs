//! Reads game data: from disk next to the executable on desktop, over HTTP in the browser.

/// `path` is relative to the asset root, for example `characters/edric.glb`.
#[cfg(not(target_arch = "wasm32"))]
pub async fn read(path: &str) -> Result<Vec<u8>, String> {
    std::fs::read(root().join(path)).map_err(|e| format!("{path}: {e}"))
}

/// The `assets` folder beside the executable, else the one in the working directory.
#[cfg(not(target_arch = "wasm32"))]
pub fn root() -> std::path::PathBuf {
    let beside = std::env::current_exe()
        .ok()
        .and_then(|e| Some(e.parent()?.join("assets")));
    beside.filter(|p| p.is_dir()).unwrap_or_else(|| "assets".into())
}

#[cfg(target_arch = "wasm32")]
pub async fn read(path: &str) -> Result<Vec<u8>, String> {
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;
    let fail = |e: wasm_bindgen::JsValue| format!("{path}: {e:?}");
    let window = web_sys::window().ok_or("no window")?;
    let response = JsFuture::from(window.fetch_with_str(&format!("assets/{path}")))
        .await
        .map_err(fail)?;
    let response: web_sys::Response = response.dyn_into().map_err(fail)?;
    if !response.ok() {
        return Err(format!("{path}: HTTP {}", response.status()));
    }
    let buffer = JsFuture::from(response.array_buffer().map_err(fail)?)
        .await
        .map_err(fail)?;
    Ok(js_sys::Uint8Array::new(&buffer).to_vec())
}
