use crate::app::db::db;
use crate::app::global::get_app;
use crate::clipboard::cache::get_cache;
use crate::clipboard::ocr;
use crate::clipboard::service::{
    get_recent_clipboards_db, insert_clipboard_dbo, new_clipboard_event, upsert_clipboard_dto,
};
use crate::crypto::cipher::is_encryption_key_set;
use crate::crypto::encrypt::encrypt_clipboard;
use crate::prelude::*;
use crate::settings::service::get_global_settings;
use crate::window::service::calculate_thumbnail_dimensions;
use base64::{engine::general_purpose::STANDARD, Engine};
use chrono::DateTime;
use common::constants::CACHE_KEY;
use common::types::enums::{ClipboardTextType, ClipboardType};
use common::types::orm_query::FullClipboardDbo;
use common::types::types::TextMatcher;
use image::imageops;
use regex::Regex;
use sea_orm::prelude::Uuid;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
use std::fs;
use std::io::Cursor;
use std::path::Path;
use std::sync::LazyLock;

static RE_LINK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(https?|ftp):\/\/[^\s/$.?#].[^\s]*$").unwrap());
static RE_HEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^#?(?:[0-9a-fA-F]{3}){1,2}(?:[0-9]{2})?$").unwrap());
static RE_RGB: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:rgb|rgba|hsl|hsla|hsv|hwb)\((.*)\)").unwrap());

/// Drives which icon and colour swatch the entry renders with, so it has to be
/// recomputed whenever the text changes and not just on capture.
pub fn detect_text_type(text: &str) -> ClipboardTextType {
    match text {
        t if RE_LINK.is_match(t) => ClipboardTextType::Link,
        t if RE_HEX.is_match(t) => ClipboardTextType::Hex,
        t if RE_RGB.is_match(t) => ClipboardTextType::Rgb,
        _ => ClipboardTextType::Text,
    }
}
use tauri::Manager;
use tauri_plugin_clipboard::Clipboard;
use urlencoding::decode;

pub trait ClipboardManagerExt {
    fn new() -> Self;
    fn upsert_clipboard() -> impl std::future::Future<Output = ()> + Send;
    fn check_if_duplicate(&mut self) -> impl std::future::Future<Output = Option<Uuid>> + Send;
    fn parse_model(
        &mut self,
        text: Option<String>,
        html: Option<String>,
        rtf: Option<String>,
        image_data: Option<Vec<u8>>,
        files: Option<Vec<String>>,
    ) -> ();
    fn parse_image_model(&mut self, img_bytes: Vec<u8>);
    fn parse_file_models(&mut self, file_paths: Vec<String>) -> std::io::Result<()>;
    fn apply_text_matchers(&mut self) -> bool;
}

impl ClipboardManagerExt for FullClipboardDbo {
    fn new() -> Self {
        FullClipboardDbo {
            clipboard_model: entity::clipboard::ActiveModel::default(),
            clipboard_text_model: entity::clipboard_text::ActiveModel::default(),
            clipboard_html_model: entity::clipboard_html::ActiveModel::default(),
            clipboard_image_model: entity::clipboard_image::ActiveModel::default(),
            clipboard_rtf_model: entity::clipboard_rtf::ActiveModel::default(),
            clipboard_files_model: Vec::new(),
        }
    }

    async fn upsert_clipboard() {
        let settings = get_global_settings();

        // If clipboards are encypted but not saved before unlocking, return
        if settings.encryption
            && !settings.encryption_save_before_unlock
            && !is_encryption_key_set()
        {
            return;
        }

        let clipboard = get_app().state::<Clipboard>();
        let mut manager = Self::new();

        manager.parse_model(
            clipboard.read_text().ok(),
            clipboard.read_html().ok(),
            clipboard.read_rtf().ok(),
            clipboard.read_image_binary().ok(),
            clipboard.read_files().ok(),
        );

        // Add check for empty types
        if let sea_orm::ActiveValue::Set(types_json) = &manager.clipboard_model.types {
            if let Some(types) = ClipboardType::from_json_value(types_json) {
                if types.is_empty() {
                    return;
                }
            }
        }

        let content_changed = manager.apply_text_matchers();

        if manager.check_if_duplicate().await.is_some() {
            return;
        }

        if manager.clipboard_model.types.is_set() {
            if content_changed {
                // Update system clipboard with modified content if pattern replacements were applied
                if let sea_orm::ActiveValue::Set(text) = manager.clipboard_text_model.data {
                    return clipboard.write_text(text).expect("Failed to write text");
                }
                if let sea_orm::ActiveValue::Set(html) = manager.clipboard_html_model.data {
                    return clipboard.write_html(html).expect("Failed to write html");
                }
                if let sea_orm::ActiveValue::Set(rtf) = manager.clipboard_rtf_model.data {
                    return clipboard.write_rtf(rtf).expect("Failed to write rtf");
                }
            }

            // insert default not encrypted clipboard. Do NOT panic on failure: a
            // transient DB error (e.g. pool acquire timeout under contention) must not
            // crash the whole app - just log and skip storing this one clipboard.
            let clipboard = match insert_clipboard_dbo(manager).await {
                Ok(clipboard) => clipboard,
                Err(e) => {
                    log::error!("Failed to insert clipboard: {e:?}");
                    return;
                }
            };

            // Run OCR in background for image clipboards
            if let Some(image) = clipboard.image.as_ref().filter(|_| settings.ocr) {
                let image_data = image.data.clone();
                let clipboard_id = clipboard.clipboard.id;
                let should_encrypt = settings.encryption && is_encryption_key_set();
                tokio::spawn(async move {
                    let ocr_text = tokio::task::spawn_blocking(move || {
                        ocr::extract_text_from_image(&image_data)
                    })
                    .await
                    .ok()
                    .flatten();
                    if let Some(ocr_text) = ocr_text {
                        let stored_text = if should_encrypt {
                            use crate::crypto::encrypt::encrypt_data;
                            STANDARD.encode(
                                encrypt_data(ocr_text.as_bytes())
                                    .expect("OCR text encryption failed"),
                            )
                        } else {
                            ocr_text
                        };
                        let conn = db();
                        let update = entity::clipboard_image::ActiveModel {
                            ocr_text: Set(Some(stored_text)),
                            ..Default::default()
                        };
                        let _ = entity::clipboard_image::Entity::update_many()
                            .set(update)
                            .filter(entity::clipboard_image::Column::ClipboardId.eq(clipboard_id))
                            .exec(conn)
                            .await;
                    }
                });
            }

            // If encryption is enabled and key is set, encrypt clipboard before upsert.
            // Log instead of panicking on a transient DB error so a failed encrypt-upsert
            // can't crash the app.
            if settings.encryption && is_encryption_key_set() {
                if let Err(e) = upsert_clipboard_dto(encrypt_clipboard(clipboard.clone())).await {
                    log::error!("Failed to upsert encrypted clipboard: {e:?}");
                    return;
                }
            }

            if let Some(mut cached) = get_cache().get(CACHE_KEY) {
                if clipboard.image.is_none() {
                    cached.insert(0, clipboard.clone());
                    get_cache().insert(CACHE_KEY.to_string(), cached);
                }
            }

            new_clipboard_event(clipboard);
        }
    }

    async fn check_if_duplicate(&mut self) -> Option<Uuid> {
        let recent = get_recent_clipboards_db(1).await.ok()?;
        let curr_types = ClipboardType::from_json_value(self.clipboard_model.types.as_ref())?;

        for entry in recent {
            let entry_types = match ClipboardType::from_json_value(&entry.clipboard.types) {
                Some(t) if t == curr_types => t,
                _ => continue,
            };

            let mut is_match = true;
            for t in &entry_types {
                match t {
                    ClipboardType::Text => {
                        if let (Some(last), sea_orm::ActiveValue::Set(curr)) =
                            (&entry.text, &self.clipboard_text_model.data)
                        {
                            if curr != &last.data {
                                is_match = false;
                                break;
                            }
                        }
                    }
                    ClipboardType::Html => {
                        if let (Some(last), sea_orm::ActiveValue::Set(curr)) =
                            (&entry.html, &self.clipboard_html_model.data)
                        {
                            if curr != &last.data {
                                is_match = false;
                                break;
                            }
                        }
                    }
                    ClipboardType::Rtf => {
                        if let (Some(last), sea_orm::ActiveValue::Set(curr)) =
                            (&entry.rtf, &self.clipboard_rtf_model.data)
                        {
                            if curr != &last.data {
                                is_match = false;
                                break;
                            }
                        }
                    }
                    ClipboardType::Image => {
                        match (&entry.image, &self.clipboard_image_model.data) {
                            (Some(last_img), sea_orm::ActiveValue::Set(curr_data)) => {
                                if curr_data != &last_img.data {
                                    is_match = false;
                                    break;
                                }
                            }
                            _ => {
                                is_match = false;
                                break;
                            }
                        }
                    }
                    ClipboardType::File => {
                        if self.clipboard_files_model.len() != entry.files.len() {
                            is_match = false;
                            break;
                        }
                        for (curr_file, last_file) in
                            self.clipboard_files_model.iter().zip(&entry.files)
                        {
                            if let sea_orm::ActiveValue::Set(curr_data) = &curr_file.data {
                                if curr_data != &last_file.data {
                                    is_match = false;
                                    break;
                                }
                            } else {
                                is_match = false;
                                break;
                            }
                        }
                    }
                }
            }

            if is_match {
                return Some(entry.clipboard.id);
            }
        }

        None
    }

    fn parse_model(
        &mut self,
        text: Option<String>,
        html: Option<String>,
        rtf: Option<String>,
        image: Option<Vec<u8>>,
        files: Option<Vec<String>>,
    ) {
        let settings = get_global_settings();
        let mut types = vec![];

        if let Some(text) =
            text.filter(|t| !t.is_empty() && t.len() <= settings.max_text_size as usize)
        {
            types.push(ClipboardType::Text);
            self.clipboard_text_model.r#type = Set(detect_text_type(&text).to_string());
            self.clipboard_text_model.data = Set(text);
        }

        if let Some(html) =
            html.filter(|h| !h.is_empty() && h.len() <= settings.max_html_size as usize)
        {
            types.push(ClipboardType::Html);
            self.clipboard_html_model.data = Set(html);
        }

        if let Some(rtf) =
            rtf.filter(|r| !r.is_empty() && r.len() <= settings.max_rtf_size as usize)
        {
            types.push(ClipboardType::Rtf);
            self.clipboard_rtf_model.data = Set(rtf);
        }

        if let Some(img) =
            image.filter(|i| !i.is_empty() && i.len() <= settings.max_image_size as usize)
        {
            types.clear(); // Clear all types if image is present
            types.push(ClipboardType::Image);
            self.parse_image_model(img);
        }

        if let Some(paths) = files.filter(|f| !f.is_empty()) {
            let valid_files: Vec<_> = paths
                .into_iter()
                .filter_map(|p| {
                    decode(&p)
                        .map(|path| path.into_owned())
                        .ok()
                        .and_then(|decoded_path| {
                            fs::metadata(&decoded_path).ok().and_then(|m| {
                                if m.len() as i32 <= settings.max_file_size {
                                    Some(decoded_path)
                                } else {
                                    None
                                }
                            })
                        })
                })
                .collect();

            if !valid_files.is_empty() {
                types.clear(); // Clear all types if image is present
                types.push(ClipboardType::File);
                let _ = self.parse_file_models(valid_files);
            }
        }

        printlog!("clipboard types: {:?}", types);

        self.clipboard_model = entity::clipboard::ActiveModel {
            id: Set(Uuid::now_v7()),
            types: Set(ClipboardType::to_json_value(&types)),
            ..Default::default()
        };
    }

    fn parse_image_model(&mut self, img_bytes: Vec<u8>) {
        if let Ok(image_buffer) = image::load_from_memory(&img_bytes) {
            let image_buffer = image_buffer.to_rgba8();
            let (width, height) = (image_buffer.width(), image_buffer.height());

            let extension = image::guess_format(&img_bytes)
                .ok()
                .map(|format| format.extensions_str()[0].to_string())
                .or_else(|| infer::get(&img_bytes).map(|kind| kind.extension().to_string()))
                .unwrap_or_else(|| "png".to_string());

            let (new_width, new_height) = calculate_thumbnail_dimensions(width, height);

            let thumbnail =
                imageops::resize(&image_buffer, new_width, new_height, imageops::Nearest);
            let mut thumbnail_bytes = Vec::new();

            if thumbnail
                .write_to(
                    &mut Cursor::new(&mut thumbnail_bytes),
                    image::ImageFormat::Png,
                )
                .is_ok()
            {
                let base64_thumbnail = STANDARD.encode(&thumbnail_bytes);

                self.clipboard_image_model = entity::clipboard_image::ActiveModel {
                    size: Set(img_bytes.len() as i32),
                    data: Set(img_bytes),
                    thumbnail: Set(base64_thumbnail),
                    extension: Set(extension),
                    width: Set(width as i32),
                    height: Set(height as i32),
                    ..Default::default()
                };
            }
        }
    }

    fn parse_file_models(&mut self, file_paths: Vec<String>) -> std::io::Result<()> {
        for path in file_paths {
            let path = Path::new(&path);

            if let Ok(metadata) = fs::metadata(path) {
                let file_name = path
                    .file_stem()
                    .and_then(|n| n.to_str())
                    .unwrap_or("ERROR.UNKNOWN_FILE")
                    .to_string();

                let file_ext = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|s| s.to_string());

                let mime_type = tree_magic_mini::from_filepath(path)
                    .map(|ct| ct.to_string())
                    .or_else(|| {
                        infer::get_from_path(path)
                            .ok()
                            .flatten()
                            .map(|k| k.mime_type().to_string())
                            .or_else(|| {
                                Some(
                                    mime_guess::from_path(path)
                                        .first_or_octet_stream()
                                        .to_string(),
                                )
                            })
                    });

                let created = metadata
                    .created()
                    .ok()
                    .and_then(|t| {
                        DateTime::from_timestamp(
                            t.duration_since(std::time::UNIX_EPOCH)
                                .unwrap_or_default()
                                .as_secs() as i64,
                            0,
                        )
                    })
                    .map(|dt| dt.naive_utc());

                let modified = metadata
                    .modified()
                    .ok()
                    .and_then(|t| {
                        DateTime::from_timestamp(
                            t.duration_since(std::time::UNIX_EPOCH)
                                .unwrap_or_default()
                                .as_secs() as i64,
                            0,
                        )
                    })
                    .map(|dt| dt.naive_utc());

                if let Ok(file_bytes) = fs::read(path) {
                    let file_model = entity::clipboard_file::ActiveModel {
                        name: Set(file_name),
                        extension: Set(file_ext),
                        size: Set(metadata.len() as i32),
                        mime_type: Set(mime_type),
                        created_date: Set(
                            created.unwrap_or_else(|| chrono::Local::now().naive_utc())
                        ),
                        modified_date: Set(
                            modified.unwrap_or_else(|| chrono::Local::now().naive_utc())
                        ),
                        data: Set(file_bytes),
                        ..Default::default()
                    };

                    self.clipboard_files_model.push(file_model);
                }
            }
        }
        Ok(())
    }

    fn apply_text_matchers(&mut self) -> bool {
        let text_matchers = TextMatcher::from_json_value(&get_global_settings().text_matchers);
        let mut content_changed = false;

        // Handle text content
        if let sea_orm::ActiveValue::Set(ref text) = self.clipboard_text_model.data {
            let mut new_text = text.clone();
            for pattern in &text_matchers {
                if let Some(replaced) = pattern.replace_matches(&new_text) {
                    new_text = replaced;
                    content_changed = true;
                }
            }
            if content_changed {
                self.clipboard_text_model.data = Set(new_text);
            }
        }

        // Handle HTML content
        if let sea_orm::ActiveValue::Set(ref html) = self.clipboard_html_model.data {
            let mut new_html = html.clone();
            let mut html_changed = false;
            for pattern in &text_matchers {
                if let Some(replaced) = pattern.replace_matches(&new_html) {
                    new_html = replaced;
                    html_changed = true;
                }
            }
            if html_changed {
                self.clipboard_html_model.data = Set(new_html);
                content_changed = true;
            }
        }

        // Handle RTF content
        if let sea_orm::ActiveValue::Set(ref rtf) = self.clipboard_rtf_model.data {
            let mut new_rtf = rtf.clone();
            let mut rtf_changed = false;
            for pattern in &text_matchers {
                if let Some(replaced) = pattern.replace_matches(&new_rtf) {
                    new_rtf = replaced;
                    rtf_changed = true;
                }
            }
            if rtf_changed {
                self.clipboard_rtf_model.data = Set(new_rtf);
                content_changed = true;
            }
        }

        content_changed
    }
}
