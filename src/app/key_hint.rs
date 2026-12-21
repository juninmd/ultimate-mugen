use super::App;

impl App {
    pub(crate) fn key_tag(&self, key: &str) -> String {
        if self.c.touch.enabled {
            String::new()
        } else {
            format!("[{key}] ")
        }
    }
}
