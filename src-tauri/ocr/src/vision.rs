use crate::Unavailable;
use objc2::rc::{autoreleasepool, Retained};
use objc2::AnyThread;
use objc2_foundation::{NSArray, NSData, NSDictionary, NSString};
use objc2_vision::{
    VNImageRequestHandler, VNRecognizeTextRequest, VNRequest, VNRequestTextRecognitionLevel,
};

// Languages Vision's accurate recognizer reads. Others fall back to PP-OCR.
fn vision_language(language: &str) -> Option<&'static str> {
    Some(match language {
        "en" => "en-US",
        "de" => "de-DE",
        "fr" => "fr-FR",
        "es" => "es-ES",
        "it" => "it-IT",
        "pt" => "pt-BR",
        "nl" => "nl-NL",
        "pl" => "pl-PL",
        "tr" => "tr-TR",
        "vi" => "vi-VT",
        "zh" => "zh-Hans",
        "ja" => "ja-JP",
        "ko" => "ko-KR",
        "ru" => "ru-RU",
        "th" => "th-TH",
        "ar" => "ar-SA",
        _ => return None,
    })
}

pub fn recognize(image: &[u8], language: &str) -> Result<Option<String>, Unavailable> {
    let tag = vision_language(language).ok_or(Unavailable)?;
    autoreleasepool(|_| {
        let request = VNRecognizeTextRequest::new();
        request.setRecognitionLevel(VNRequestTextRecognitionLevel::Accurate);
        request.setUsesLanguageCorrection(true);
        // Screenshots mix the user's language with English UI text.
        let languages = NSArray::from_retained_slice(&[
            NSString::from_str(tag),
            NSString::from_str("en-US"),
        ]);
        request.setRecognitionLanguages(&languages);

        let data = NSData::with_bytes(image);
        let handler = VNImageRequestHandler::initWithData_options(
            VNImageRequestHandler::alloc(),
            &data,
            &NSDictionary::new(),
        );
        let base: Retained<VNRequest> = Retained::into_super(Retained::into_super(request.clone()));
        handler
            .performRequests_error(&NSArray::from_retained_slice(&[base]))
            .map_err(|e| {
                log::warn!("OCR: Vision failed: {}", e.localizedDescription());
                Unavailable
            })?;

        let lines: Vec<String> = request
            .results()
            .map(|observations| {
                observations
                    .iter()
                    .filter_map(|observation| observation.topCandidates(1).firstObject())
                    .map(|text| text.string().to_string())
                    .filter(|text| !text.trim().is_empty())
                    .collect()
            })
            .unwrap_or_default();
        Ok((!lines.is_empty()).then(|| lines.join("\n")))
    })
}
