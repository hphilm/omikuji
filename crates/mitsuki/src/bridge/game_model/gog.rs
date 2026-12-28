use std::pin::Pin;

use cxx_qt_lib::QString;

use mitsuki_core::install_sizes;
use mitsuki_core::library::SourceKind;
use mitsuki_core::store::gog;

use crate::bridge::expand_path;

impl super::qobject::GameModel {
    pub fn gog_check_existing_install(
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
        let (bytes, has_resume) = gog::inspect_existing_install(&app_s, &install);
        QString::from(&format!(
            r#"{{"bytes":{},"hasResume":{}}}"#,
            bytes, has_resume
        ))
    }

    pub fn gog_dir_has_game(&self, app_id: &QString, install_path: &QString) -> bool {
        let aid = app_id.to_string();
        let path = expand_path(install_path);
        if aid.is_empty() || path.trim().is_empty() {
            return false;
        }
        gog::source::dir_has_info_marker(std::path::Path::new(path.trim()), &aid)
    }

    pub fn fetch_gog_install_size(self: Pin<&mut Self>, request_id: &QString, app_name: &QString) {
        let rid = request_id.to_string();
        let app_name_str = app_name.to_string();

        install_sizes::spawn_fetch_ex(rid, move || async move {
            gog::fetch_install_size(&app_name_str)
                .await
                .map(|s| {
                    let dlcs = serde_json::to_string(&s.dlcs).unwrap_or_else(|_| "[]".to_string());
                    (s.download_bytes, s.install_bytes, String::new(), dlcs)
                })
                .map_err(|e| e.to_string())
        });
    }

    pub fn fetch_gog_game_details(self: Pin<&mut Self>, request_id: &QString, app_name: &QString) {
        let rid = request_id.to_string();
        let app_name_str = app_name.to_string();

        install_sizes::spawn_fetch_details(rid, move || async move {
            gog::fetch_game_details(&app_name_str)
                .await
                .map_err(|e| e.to_string())
        });
    }

    pub fn gog_import_after_install(
        self: Pin<&mut Self>,
        app_name: &QString,
        display_name: &QString,
        prefix_path: &QString,
        runner_version: &QString,
        dlcs: &QString,
    ) -> QString {
        self.register_store_game(
            SourceKind::Gog,
            app_name,
            display_name,
            prefix_path,
            runner_version,
            dlcs,
        )
    }
}
