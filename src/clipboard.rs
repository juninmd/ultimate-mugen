pub const SUPPORTED: bool = cfg!(not(any(
    target_arch = "wasm32",
    target_os = "android",
    target_os = "ios"
)));

#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
pub fn text() -> Option<String> {
    arboard::Clipboard::new().ok()?.get_text().ok()
}

#[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
pub fn text() -> Option<String> {
    None
}
