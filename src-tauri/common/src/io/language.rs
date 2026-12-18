use crate::types::enums::Language;
pub use sea_orm::Iden;

impl Language {
    pub fn from_iso_code(lang_code: &str) -> Self {
        match lang_code {
            code if code == Language::Mandarin.to_string() => Language::Mandarin,
            code if code == Language::Hindi.to_string() => Language::Hindi,
            code if code == Language::Spanish.to_string() => Language::Spanish,
            code if code == Language::French.to_string() => Language::French,
            code if code == Language::Arabic.to_string() => Language::Arabic,
            code if code == Language::Bengali.to_string() => Language::Bengali,
            code if code == Language::Portuguese.to_string() => Language::Portuguese,
            code if code == Language::Russian.to_string() => Language::Russian,
            code if code == Language::Urdu.to_string() => Language::Urdu,
            code if code == Language::Japanese.to_string() => Language::Japanese,
            code if code == Language::German.to_string() => Language::German,
            code if code == Language::Korean.to_string() => Language::Korean,
            code if code == Language::Vietnamese.to_string() => Language::Vietnamese,
            code if code == Language::Turkish.to_string() => Language::Turkish,
            code if code == Language::Italian.to_string() => Language::Italian,
            code if code == Language::Thai.to_string() => Language::Thai,
            code if code == Language::Polish.to_string() => Language::Polish,
            code if code == Language::Dutch.to_string() => Language::Dutch,
            _ => Language::English,
        }
    }
}

pub struct UpdateLabels {
    pub message: &'static str,
    pub install: &'static str,
    pub later: &'static str,
}

impl Language {
    pub fn update_labels(&self) -> UpdateLabels {
        match self {
            Language::English => UpdateLabels {
                message: "Clippy {version} is available. Install it now and restart?",
                install: "Install",
                later: "Later",
            },
            Language::Mandarin => UpdateLabels {
                message: "Clippy {version} 已发布。现在安装并重启吗？",
                install: "安装",
                later: "稍后",
            },
            Language::Hindi => UpdateLabels {
                message: "Clippy {version} उपलब्ध है। अभी इंस्टॉल करके फिर से शुरू करें?",
                install: "इंस्टॉल करें",
                later: "बाद में",
            },
            Language::Spanish => UpdateLabels {
                message: "Clippy {version} está disponible. ¿Instalar ahora y reiniciar?",
                install: "Instalar",
                later: "Más tarde",
            },
            Language::French => UpdateLabels {
                message: "Clippy {version} est disponible. Installer maintenant et redémarrer ?",
                install: "Installer",
                later: "Plus tard",
            },
            Language::Arabic => UpdateLabels {
                message: "Clippy {version} متاح. هل تريد تثبيته الآن وإعادة التشغيل؟",
                install: "تثبيت",
                later: "لاحقًا",
            },
            Language::Bengali => UpdateLabels {
                message: "Clippy {version} উপলব্ধ। এখনই ইনস্টল করে পুনরায় চালু করবেন?",
                install: "ইনস্টল করুন",
                later: "পরে",
            },
            Language::Portuguese => UpdateLabels {
                message: "Clippy {version} está disponível. Instalar agora e reiniciar?",
                install: "Instalar",
                later: "Mais tarde",
            },
            Language::Russian => UpdateLabels {
                message: "Доступна версия Clippy {version}. Установить сейчас и перезапустить?",
                install: "Установить",
                later: "Позже",
            },
            Language::Urdu => UpdateLabels {
                message: "Clippy {version} دستیاب ہے۔ ابھی انسٹال کر کے دوبارہ شروع کریں؟",
                install: "انسٹال کریں",
                later: "بعد میں",
            },
            Language::Japanese => UpdateLabels {
                message: "Clippy {version} が利用可能です。今すぐインストールして再起動しますか？",
                install: "インストール",
                later: "後で",
            },
            Language::German => UpdateLabels {
                message: "Clippy {version} ist verfügbar. Jetzt installieren und neu starten?",
                install: "Installieren",
                later: "Später",
            },
            Language::Korean => UpdateLabels {
                message: "Clippy {version}을(를) 사용할 수 있습니다. 지금 설치하고 다시 시작할까요?",
                install: "설치",
                later: "나중에",
            },
            Language::Vietnamese => UpdateLabels {
                message: "Clippy {version} đã có. Cài đặt ngay và khởi động lại?",
                install: "Cài đặt",
                later: "Để sau",
            },
            Language::Turkish => UpdateLabels {
                message: "Clippy {version} kullanılabilir. Şimdi yüklenip yeniden başlatılsın mı?",
                install: "Yükle",
                later: "Daha sonra",
            },
            Language::Italian => UpdateLabels {
                message: "Clippy {version} è disponibile. Installare ora e riavviare?",
                install: "Installa",
                later: "Più tardi",
            },
            Language::Thai => UpdateLabels {
                message: "Clippy {version} พร้อมใช้งานแล้ว ติดตั้งและรีสตาร์ทตอนนี้ไหม",
                install: "ติดตั้ง",
                later: "ภายหลัง",
            },
            Language::Polish => UpdateLabels {
                message: "Clippy {version} jest dostępny. Zainstalować teraz i uruchomić ponownie?",
                install: "Zainstaluj",
                later: "Później",
            },
            Language::Dutch => UpdateLabels {
                message: "Clippy {version} is beschikbaar. Nu installeren en opnieuw starten?",
                install: "Installeren",
                later: "Later",
            },
        }
    }
}

pub struct TrayLabels {
    pub open: &'static str,
    pub quit: &'static str,
}

impl Language {
    pub fn tray_labels(&self) -> TrayLabels {
        match self {
            Language::English => TrayLabels {
                open: "Open",
                quit: "Quit",
            },
            Language::Mandarin => TrayLabels {
                open: "打开",
                quit: "退出",
            },
            Language::Hindi => TrayLabels {
                open: "खोलें",
                quit: "बाहर निकलें",
            },
            Language::Spanish => TrayLabels {
                open: "Abrir",
                quit: "Salir",
            },
            Language::French => TrayLabels {
                open: "Ouvrir",
                quit: "Quitter",
            },
            Language::Arabic => TrayLabels {
                open: "فتح",
                quit: "إنهاء",
            },
            Language::Bengali => TrayLabels {
                open: "খুলুন",
                quit: "প্রস্থান",
            },
            Language::Portuguese => TrayLabels {
                open: "Abrir",
                quit: "Sair",
            },
            Language::Russian => TrayLabels {
                open: "Открыть",
                quit: "Выход",
            },
            Language::Urdu => TrayLabels {
                open: "کھولیں",
                quit: "باہر نکلیں",
            },
            Language::Japanese => TrayLabels {
                open: "開く",
                quit: "終了",
            },
            Language::German => TrayLabels {
                open: "Öffnen",
                quit: "Beenden",
            },
            Language::Korean => TrayLabels {
                open: "열기",
                quit: "종료",
            },
            Language::Vietnamese => TrayLabels {
                open: "Mở",
                quit: "Thoát",
            },
            Language::Turkish => TrayLabels {
                open: "Aç",
                quit: "Çıkış",
            },
            Language::Italian => TrayLabels {
                open: "Apri",
                quit: "Esci",
            },
            Language::Thai => TrayLabels {
                open: "เปิด",
                quit: "ออก",
            },
            Language::Polish => TrayLabels {
                open: "Otwórz",
                quit: "Zamknij",
            },
            Language::Dutch => TrayLabels {
                open: "Openen",
                quit: "Afsluiten",
            },
        }
    }
}

pub struct WindowLabels {
    pub settings: &'static str,
    pub about: &'static str,
}

impl Language {
    pub fn window_labels(&self) -> WindowLabels {
        match self {
            Language::English => WindowLabels {
                settings: "Settings",
                about: "About",
            },
            Language::Mandarin => WindowLabels {
                settings: "设置",
                about: "关于",
            },
            Language::Hindi => WindowLabels {
                settings: "समायोजन",
                about: "के बारे में",
            },
            Language::Spanish => WindowLabels {
                settings: "Ajustes",
                about: "Acerca de",
            },
            Language::French => WindowLabels {
                settings: "Paramètres",
                about: "À propos",
            },
            Language::Arabic => WindowLabels {
                settings: "إعدادات",
                about: "عن",
            },
            Language::Bengali => WindowLabels {
                settings: "সেটিংস",
                about: "সম্পর্কে",
            },
            Language::Portuguese => WindowLabels {
                settings: "Configurações",
                about: "Sobre",
            },
            Language::Russian => WindowLabels {
                settings: "Настройки",
                about: "О",
            },
            Language::Urdu => WindowLabels {
                settings: "ترتیبات",
                about: "کے بارے میں",
            },
            Language::Japanese => WindowLabels {
                settings: "設定",
                about: "について",
            },
            Language::German => WindowLabels {
                settings: "Einstellungen",
                about: "Über",
            },
            Language::Korean => WindowLabels {
                settings: "설정",
                about: "에 대한",
            },
            Language::Vietnamese => WindowLabels {
                settings: "Cài đặt",
                about: "Về",
            },
            Language::Turkish => WindowLabels {
                settings: "Ayarlar",
                about: "Hakkında",
            },
            Language::Italian => WindowLabels {
                settings: "Impostazioni",
                about: "Info",
            },
            Language::Thai => WindowLabels {
                settings: "การตั้งค่า",
                about: "เกี่ยวกับ",
            },
            Language::Polish => WindowLabels {
                settings: "Ustawienia",
                about: "O",
            },
            Language::Dutch => WindowLabels {
                settings: "Instellingen",
                about: "Over",
            },
        }
    }
}

pub fn get_system_language() -> Language {
    if cfg!(target_os = "linux") {
        std::env::var("LANG")
            .map(|lang| Language::from_iso_code(&lang.to_lowercase()[..2]))
            .unwrap_or(Language::English)
    } else if cfg!(target_os = "windows") {
        std::process::Command::new("powershell")
            .arg("-Command")
            .arg("(Get-Culture).TwoLetterISOLanguageName")
            .output()
            .ok()
            .and_then(|result| String::from_utf8(result.stdout).ok())
            .map(|lang| Language::from_iso_code(lang.trim()))
            .unwrap_or(Language::English)
    } else if cfg!(target_os = "macos") {
        std::process::Command::new("defaults")
            .arg("read")
            .arg(".GlobalPreferences")
            .arg("AppleLanguages")
            .output()
            .ok()
            .and_then(|result| String::from_utf8(result.stdout).ok())
            .map(|lang| Language::from_iso_code(&lang.to_lowercase()[..2]))
            .unwrap_or(Language::English)
    } else {
        Language::English
    }
}
