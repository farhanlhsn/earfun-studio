//! Bilingual (Vietnamese / English) user-facing text.
//!
//! Every user-visible string is written inline as a Vietnamese/English pair with the
//! [`tr!`](crate::tr) macro, so both translations stay next to each other and format
//! arguments are checked at compile time for both languages:
//!
//! ```ignore
//! let label = tr!("Quét BLE", "Scan BLE");                       // &'static str
//! let msg = tr!("Tìm thấy {} tai nghe.", "Found {} earbuds.", n); // String
//! ```
//!
//! The active language is process-wide so the BLE backend threads produce notices in the
//! same language as the UI. Under `cfg(test)` it is thread-local (default Vietnamese) so
//! parallel tests that assert on text never race with a test that switches language.

use serde::{Deserialize, Serialize};

/// User-selectable interface language.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    Vi,
    En,
}

impl Language {
    pub const ALL: [Language; 2] = [Language::Vi, Language::En];

    /// Name of the language written in that language (the convention for language pickers).
    pub fn native_name(&self) -> &'static str {
        match self {
            Language::Vi => "Tiếng Việt",
            Language::En => "English",
        }
    }

    /// Stable settings value (`"vi"` / `"en"`).
    pub fn code(&self) -> &'static str {
        match self {
            Language::Vi => "vi",
            Language::En => "en",
        }
    }

    pub fn from_code(code: &str) -> Option<Language> {
        match code {
            "vi" => Some(Language::Vi),
            "en" => Some(Language::En),
            _ => None,
        }
    }

    /// Map a POSIX locale value (`vi_VN.UTF-8`, `en_US`, `C`, …) to a language.
    /// Vietnamese locales map to Vietnamese; any other non-empty locale maps to English.
    pub fn from_locale(locale: &str) -> Option<Language> {
        let l = locale.trim();
        if l.is_empty() {
            return None;
        }
        let lower = l.to_ascii_lowercase();
        if lower == "vi"
            || lower.starts_with("vi_")
            || lower.starts_with("vi-")
            || lower.starts_with("vi.")
        {
            Some(Language::Vi)
        } else {
            Some(Language::En)
        }
    }
}

#[cfg(not(test))]
static CURRENT: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

#[cfg(test)]
thread_local! {
    static TEST_LANG: std::cell::Cell<Language> = const { std::cell::Cell::new(Language::Vi) };
}

/// Currently active interface language.
pub fn current() -> Language {
    #[cfg(test)]
    {
        TEST_LANG.with(|c| c.get())
    }
    #[cfg(not(test))]
    {
        match CURRENT.load(std::sync::atomic::Ordering::Relaxed) {
            1 => Language::En,
            _ => Language::Vi,
        }
    }
}

/// Switch the active interface language.
pub fn set(lang: Language) {
    #[cfg(test)]
    {
        TEST_LANG.with(|c| c.set(lang));
    }
    #[cfg(not(test))]
    {
        let v = match lang {
            Language::Vi => 0,
            Language::En => 1,
        };
        CURRENT.store(v, std::sync::atomic::Ordering::Relaxed);
    }
}

pub fn is_en() -> bool {
    current() == Language::En
}

/// Pick the static string for the active language.
pub fn pick(vi: &'static str, en: &'static str) -> &'static str {
    match current() {
        Language::Vi => vi,
        Language::En => en,
    }
}

/// Language suggested by the OS locale (`LC_ALL` › `LC_MESSAGES` › `LANG`).
/// Falls back to Vietnamese, the project's original language, when no locale is set
/// (e.g. on Windows, where these variables are usually absent).
pub fn detect_system() -> Language {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|k| std::env::var(k).ok())
        .find_map(|v| Language::from_locale(&v))
        .unwrap_or(Language::Vi)
}

/// A Vietnamese/English text pair for strings that the UI must also *recognize*
/// (backend notices that drive UI state), regardless of the language active when they
/// were produced.
#[derive(Debug, Clone, Copy)]
pub struct Text {
    pub vi: &'static str,
    pub en: &'static str,
}

impl Text {
    pub fn get(&self) -> &'static str {
        pick(self.vi, self.en)
    }

    pub fn is(&self, msg: &str) -> bool {
        msg == self.vi || msg == self.en
    }

    pub fn starts(&self, msg: &str) -> bool {
        msg.starts_with(self.vi) || msg.starts_with(self.en)
    }
}

/// Backend notices whose text the UI matches on.
pub mod notice {
    use super::Text;

    pub const FIND_STARTED: Text = Text {
        vi: "Đang phát tiếng tìm; tự dừng sau 10 giây.",
        en: "Playing find tone; it stops automatically after 10 seconds.",
    };
    pub const FIND_STOPPED: Text = Text {
        vi: "Đã gửi dừng tiếng tìm.",
        en: "Stop find tone sent.",
    };
    pub const STATE_READ: Text = Text {
        vi: "Đã đọc trạng thái trực tiếp từ tai nghe.",
        en: "Read live status from the earbuds.",
    };
    pub const OPENING_CHANNEL: Text = Text {
        vi: "Đang mở kênh Bluetooth LE điều khiển tai nghe…",
        en: "Opening the Bluetooth LE control channel…",
    };
    pub const SCANNING: Text = Text {
        vi: "Đang quét Bluetooth trong 5 giây…",
        en: "Scanning Bluetooth for 5 seconds…",
    };
    pub const AUTO_CONNECTING: Text = Text {
        vi: "Đang tự tìm và kết nối EarFun Air Pro 4…",
        en: "Searching for and connecting to EarFun Air Pro 4…",
    };

    /// In-progress notices are shown with the neutral "info" tone instead of "success".
    pub fn is_progress(msg: &str) -> bool {
        msg.starts_with("Đang ")
            || [FIND_STARTED, OPENING_CHANNEL, SCANNING, AUTO_CONNECTING]
                .iter()
                .any(|t| t.is(msg))
    }
}

/// Display label for a protocol gesture/operation name.
///
/// `protocol::GESTURES` / `protocol::OPERATIONS` keep their Vietnamese names as stable
/// internal keys (used in packets, draft maps and tests); only the label shown is translated.
pub fn protocol_label(key: &str) -> &str {
    if !is_en() {
        return key;
    }
    match key {
        "Phát / tạm dừng" => "Play / pause",
        "Tăng âm lượng" => "Volume up",
        "Giảm âm lượng" => "Volume down",
        "Bài trước" => "Previous track",
        "Bài tiếp" => "Next track",
        "Trợ lý giọng nói" => "Voice assistant",
        "Chế độ game" => "Game mode",
        "Đổi chế độ nghe" => "Listening mode",
        "ANC / bình thường" => "ANC / normal",
        "Xuyên âm / bình thường" => "Transparency / normal",
        "ANC / xuyên âm" => "ANC / transparency",
        "Gọi lại" => "Redial",
        "Không gán" => "Not assigned",
        "Chạm một lần" => "Single tap",
        "Chạm hai lần" => "Double tap",
        "Chạm ba lần" => "Triple tap",
        "Nhấn giữ" => "Long press",
        other => other,
    }
}

/// Compile-time guard for [`tr!`]: a plain (argument-less) pair must not contain `{`/`}`,
/// because inline captures like `{e}` would otherwise be shown literally.
#[doc(hidden)]
pub const fn has_brace(s: &str) -> bool {
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'{' || b[i] == b'}' {
            return true;
        }
        i += 1;
    }
    false
}

/// Translate a pair of Vietnamese / English strings for the active language.
///
/// * `tr!("vi", "en")` returns `&'static str`.
/// * `tr!("vi {}", "en {}", args…)` returns a formatted `String`.
#[macro_export]
macro_rules! tr {
    ($vi:literal, $en:literal $(,)?) => {{
        const _: () = assert!(
            !$crate::i18n::has_brace($vi) && !$crate::i18n::has_brace($en),
            "tr!: text with brace placeholders needs explicit format arguments"
        );
        $crate::i18n::pick($vi, $en)
    }};
    ($vi:literal, $en:literal, $($arg:tt)+) => {
        if $crate::i18n::is_en() {
            format!($en, $($arg)+)
        } else {
            format!($vi, $($arg)+)
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_detection_maps_vietnamese_and_others() {
        assert_eq!(Language::from_locale("vi_VN.UTF-8"), Some(Language::Vi));
        assert_eq!(Language::from_locale("vi"), Some(Language::Vi));
        assert_eq!(Language::from_locale("en_US.UTF-8"), Some(Language::En));
        assert_eq!(Language::from_locale("id_ID.UTF-8"), Some(Language::En));
        assert_eq!(Language::from_locale("C"), Some(Language::En));
        assert_eq!(Language::from_locale("  "), None);
    }

    #[test]
    fn tr_macro_follows_active_language() {
        set(Language::Vi);
        assert_eq!(tr!("Quét BLE", "Scan BLE"), "Quét BLE");
        assert_eq!(tr!("{} tai nghe", "{} earbuds", 2), "2 tai nghe");
        set(Language::En);
        assert_eq!(tr!("Quét BLE", "Scan BLE"), "Scan BLE");
        assert_eq!(tr!("{} tai nghe", "{} earbuds", 2), "2 earbuds");
        assert_eq!(protocol_label("Nhấn giữ"), "Long press");
        set(Language::Vi);
        assert_eq!(protocol_label("Nhấn giữ"), "Nhấn giữ");
    }

    #[test]
    fn notices_are_recognized_in_both_languages() {
        assert!(notice::FIND_STARTED.is(notice::FIND_STARTED.en));
        assert!(notice::FIND_STOPPED.starts("Stop find tone sent."));
        assert!(notice::is_progress("Đang quét Bluetooth trong 5 giây…"));
        assert!(notice::is_progress(notice::SCANNING.en));
        assert!(!notice::is_progress(notice::STATE_READ.en));
    }
}
