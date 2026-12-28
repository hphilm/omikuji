use std::pin::Pin;

use cxx_qt::Threading;
use cxx_qt_lib::QString;

use mitsuki_core::i18n::{Phrase, Text};
use mitsuki_core::library::SourceKind;
use mitsuki_core::store::epic;
use mitsuki_core::{install_sizes, launch, notifications};

use crate::bridge::expand_path;

impl super::qobject::GameModel {
    pub fn epic_check_existing_install(
        &self,
        app_name: &QString,
        install_path: &QString,
    ) -> QString {
        let app_s = app_name.to_string();
        let install_s = expand_path(install_path);
        if app_s.is_empty() || install_s.trim().is_empty() {
            return QString::from(r#"{"bytes":0,"hasResume":false}"#);
        }
        let install = std::path::PathBuf::from(install_s.trim());
        let (bytes, has_resume) = epic::inspect_existing_install(&app_s, &install);
        QString::from(&format!(
            r#"{{"bytes":{},"hasResume":{}}}"#,
            bytes, has_resume
        ))
    }

    pub fn fetch_epic_game_details(self: Pin<&mut Self>, request_id: &QString, app_name: &QString) {
        let rid = request_id.to_string();
        let app_name_str = app_name.to_string();

        install_sizes::spawn_fetch_details(rid, move || async move {
            epic::fetch_game_details(&app_name_str)
                .await
                .map_err(|e| e.to_string())
        });
    }

    pub fn fetch_epic_install_size(self: Pin<&mut Self>, request_id: &QString, app_name: &QString) {
        let rid = request_id.to_string();
        let app_name_str = app_name.to_string();

        install_sizes::spawn_fetch_ex(rid, move || async move {
            epic::fetch_install_size(&app_name_str)
                .await
                .map(|s| {
                    let dlcs = serde_json::to_string(&s.dlcs).unwrap_or_else(|_| "[]".to_string());
                    (s.download_bytes, s.install_bytes, s.launch_exe, dlcs)
                })
                .map_err(|e| e.to_string())
        });
    }

    pub fn epic_dir_has_game(&self, launch_exe: &QString, install_path: &QString) -> bool {
        let path = expand_path(install_path);
        if path.trim().is_empty() {
            return false;
        }
        let dir = std::path::Path::new(path.trim());
        let exe = launch_exe.to_string();
        if !exe.is_empty() {
            return dir.join(&exe).exists();
        }
        dir.join(".egstore").exists()
    }

    pub fn epic_import_after_install(
        self: Pin<&mut Self>,
        app_name: &QString,
        display_name: &QString,
        prefix_path: &QString,
        runner_version: &QString,
        dlcs: &QString,
    ) -> QString {
        self.register_store_game(
            SourceKind::Epic,
            app_name,
            display_name,
            prefix_path,
            runner_version,
            dlcs,
        )
    }

    fn is_epic_game(&self, id: &str) -> bool {
        match self.library.game(id) {
            Some(game) if game.is_epic() => true,
            Some(_) => {
                tracing::warn!("game '{}' is not epic", id);
                false
            }
            None => {
                tracing::warn!("game '{}' not found", id);
                false
            }
        }
    }

    pub fn epic_toggle_overlay(mut self: Pin<&mut Self>, game_id: &QString, enable: bool) -> bool {
        let id = game_id.to_string();
        if !self.is_epic_game(&id) {
            return false;
        }
        let Some(game) = self
            .as_mut()
            .update_game(&id, |g| g.source.eos_overlay = enable)
        else {
            return false;
        };
        let game_name = game.metadata.name.clone();
        let prefix = launch::resolve_prefix(&game);

        let qt_thread = self.as_mut().qt_thread();
        std::thread::spawn(move || {
            use mitsuki_core::store::epic::eos_overlay;

            let title = Text::from("EOS Overlay".to_string());
            let (starting, done, failed) = if enable {
                (
                    Phrase::OverlayEnabling,
                    Phrase::OverlayEnabled,
                    Phrase::OverlayEnableFailed,
                )
            } else {
                (
                    Phrase::OverlayDisabling,
                    Phrase::OverlayDisabled,
                    Phrase::OverlayDisableFailed,
                )
            };
            notifications::info(title.clone(), starting.with([&game_name]));

            let result = if enable {
                eos_overlay::enable(&prefix)
            } else {
                eos_overlay::disable(&prefix)
            };

            match result {
                Ok(_) => {
                    notifications::success(title, done.with([&game_name]));
                }
                Err(e) => {
                    notifications::error(title, failed.with([e]));
                    // roll back the persisted flag so the ui toggle re-syncs to the real state
                    let _ = qt_thread.queue(move |obj: Pin<&mut super::qobject::GameModel>| {
                        obj.update_game(&id, |g| g.source.eos_overlay = !enable);
                    });
                }
            }
        });

        true
    }

    pub fn epic_overlay_is_installed(&self) -> bool {
        epic::eos_overlay::is_installed()
    }
}
