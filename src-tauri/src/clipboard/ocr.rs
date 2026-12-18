use crate::app::global::get_app;
use crate::settings::service::get_global_settings;
use tauri::Manager;

pub fn extract_text_from_image(image: &[u8]) -> Option<String> {
    let models = get_app().path().resource_dir().ok()?.join("models");
    ocr::recognize(image, &get_global_settings().language, &models)
}
