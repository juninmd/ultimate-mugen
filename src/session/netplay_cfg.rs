use super::Session;

impl Session {
    /// Netplay settings a replay stores; the browser and mobile builds never open a socket.
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    pub fn netplay_config(&self) -> Option<crate::replays::NetplayConfig> {
        self.net.as_ref().map(|n| n.config.clone())
    }

    #[cfg(any(target_os = "android", target_os = "ios"))]
    pub fn netplay_config(&self) -> Option<crate::replays::NetplayConfig> {
        None
    }
}
