use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct SteamSettings {
    pub location: Option<String>,
    pub create_collections: bool,
    pub optimize_for_big_picture: bool,
    pub stop_steam: bool,
    pub start_steam: bool,
    /// Steam account that import writes to. `None` means all accounts.
    #[serde(default)]
    pub sync_user_id: Option<String>,
    /// Steam account last picked on the image download screen.
    #[serde(default)]
    pub image_user_id: Option<String>,
}
