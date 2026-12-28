use std::pin::Pin;

use cxx_qt_lib::QString;

use mitsuki_core::install_sizes;
use mitsuki_core::library::SourceKind;
use mitsuki_core::store::nile;

use crate::bridge::expand_path;

impl super::qobject::GameModel {
    pub fn nile_check_existing_install(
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
        let (bytes, has_resume) = nile::inspect_existing_install(&app_s, &install);
        QString::from(&format!(
            r#"{{"bytes":{},"hasResume":{}}}"#,
            bytes, has_resume
        ))
    }

    pub fn nile_dir_has_game(&self, _app_id: &QString, install_path: &QString) -> bool {
        let path = expand_path(install_path);
        if path.trim().is_empty() {
            return false;
        }
        nile::fuel::path_in(std::path::Path::new(path.trim())).exists()
    }

    pub fn fetch_nile_install_size(self: Pin<&mut Self>, request_id: &QString, app_name: &QString) {
        let rid = request_id.to_string();
        let app_name_str = app_name.to_string();

        install_sizes::spawn_fetch_ex(rid, move || async move {
            nile::fetch_install_size(&app_name_str)
                .await
                .map(|s| {
                    (
                        s.download_bytes,
                        s.download_bytes,
                        String::new(),
                        "[]".to_string(),
                    )
                })
                .map_err(|e| e.to_string())
        });
    }

    pub fn nile_import_after_install(
        self: Pin<&mut Self>,
        app_name: &QString,
        display_name: &QString,
        prefix_path: &QString,
        runner_version: &QString,
    ) -> QString {
        self.register_store_game(
            SourceKind::Nile,
            app_name,
            display_name,
            prefix_path,
            runner_version,
            &QString::default(),
        )
    }
}
