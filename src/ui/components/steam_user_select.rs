use crate::steam::SteamUsersInfo;

pub fn render_user_select<'a>(
    steam_user: Option<&'a SteamUsersInfo>,
    steam_users: &'a [SteamUsersInfo],
    preferred_user_id: Option<&str>,
    ui: &mut egui::Ui,
) -> Option<&'a SteamUsersInfo> {
    if let Some(mut selected_user) = steam_user {
        let id_before = selected_user.user_id.clone();
        if steam_users.len() <= 1 {
            return None;
        }
        if !steam_users.is_empty() {
            let combo_box = egui::ComboBox::new("ImageUserSelect", "")
                .selected_text(format!("Steam user id: {}", selected_user.user_id));
            combo_box.show_ui(ui, |ui| {
                for user in steam_users {
                    ui.selectable_value(&mut selected_user, user, &user.user_id);
                }
            });
        }
        let id_now = selected_user.user_id.clone();
        if !id_before.eq(&id_now) {
            Some(selected_user)
        } else {
            None
        }
    } else {
        // Nothing selected yet: use the remembered account if it still exists.
        preferred_user_id
            .and_then(|id| steam_users.iter().find(|u| u.user_id == id))
            .or_else(|| steam_users.first())
    }
}

/// Dropdown for the account an import writes to. `None` means all accounts.
/// Returns `Some(new_value)` when the user changed it.
pub fn render_sync_user_select(
    steam_users: &[SteamUsersInfo],
    current: Option<&str>,
    ui: &mut egui::Ui,
) -> Option<Option<String>> {
    if steam_users.len() <= 1 {
        return None;
    }
    // A remembered account that no longer exists means all accounts, as in sync.
    let current = current.filter(|id| steam_users.iter().any(|u| u.user_id == *id));
    let mut selected = current.map(str::to_string);
    egui::ComboBox::new("SyncUserSelect", "")
        .selected_text(format!(
            "Import to: {}",
            selected.as_deref().unwrap_or(ALL_ACCOUNTS)
        ))
        .show_ui(ui, |ui| {
            ui.selectable_value(&mut selected, None, ALL_ACCOUNTS);
            for user in steam_users {
                ui.selectable_value(&mut selected, Some(user.user_id.clone()), &user.user_id);
            }
        });
    if selected.as_deref() != current {
        Some(selected)
    } else {
        None
    }
}

const ALL_ACCOUNTS: &str = "<All Accounts>";
