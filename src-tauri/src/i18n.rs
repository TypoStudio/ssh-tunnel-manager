/// Minimal translation helper for tray menu strings.
pub fn resolve_lang(pref: &str) -> &'static str {
    match pref {
        "ko" => "ko",
        "en" => "en",
        _ => detect_system(),
    }
}

fn detect_system() -> &'static str {
    // sys_locale asks the OS (CFLocale on macOS, GetUserDefaultLocaleName on Windows),
    // which is accurate regardless of shell env vars.
    let raw = sys_locale::get_locale()
        .or_else(|| std::env::var("LANG").ok())
        .or_else(|| std::env::var("LC_ALL").ok())
        .or_else(|| std::env::var("LC_MESSAGES").ok())
        .unwrap_or_default()
        .to_lowercase();
    if raw.starts_with("ko") {
        "ko"
    } else {
        "en"
    }
}

pub fn tr(lang: &str, key: &str) -> &'static str {
    match (lang, key) {
        ("ko", "No tunnels configured") => "설정된 터널 없음",
        ("ko", "Open Manager...") => "매니저 열기…",
        ("ko", "Reconnect All") => "모두 재연결",
        ("ko", "Disconnect All") => "모두 끊기",
        ("ko", "Check for Updates...") => "업데이트 확인…",
        ("ko", "Settings...") => "설정…",
        ("ko", "Quit") => "종료",
        ("ko", "Connected") => "연결됨",
        ("ko", "Connecting...") => "연결 중…",
        ("ko", "Error") => "오류",
        ("ko", "Edit") => "편집",
        ("ko", "View") => "보기",
        ("ko", "Window") => "윈도우",
        ("ko", "Help") => "도움말",
        ("ko", "About") => "정보",
        ("ko", "Services") => "서비스",
        ("ko", "Hide") => "숨기기",
        ("ko", "Hide Others") => "다른 항목 숨기기",
        ("ko", "Show All") => "모두 보기",
        ("ko", "Undo") => "실행 취소",
        ("ko", "Redo") => "다시 실행",
        ("ko", "Cut") => "잘라내기",
        ("ko", "Copy") => "복사",
        ("ko", "Paste") => "붙여넣기",
        ("ko", "Select All") => "모두 선택",
        ("ko", "Minimize") => "최소화",
        ("ko", "Maximize") => "확대/축소",
        ("ko", "Close") => "닫기",
        ("ko", "Settings") => "설정",
        ("en", "Edit") => "Edit",
        ("en", "View") => "View",
        ("en", "Window") => "Window",
        ("en", "Help") => "Help",
        ("en", "About") => "About",
        ("en", "Services") => "Services",
        ("en", "Hide") => "Hide",
        ("en", "Hide Others") => "Hide Others",
        ("en", "Show All") => "Show All",
        ("en", "Undo") => "Undo",
        ("en", "Redo") => "Redo",
        ("en", "Cut") => "Cut",
        ("en", "Copy") => "Copy",
        ("en", "Paste") => "Paste",
        ("en", "Select All") => "Select All",
        ("en", "Minimize") => "Minimize",
        ("en", "Maximize") => "Maximize",
        ("en", "Close") => "Close",
        ("en", "Settings") => "Settings",
        ("en", "No tunnels configured") => "No tunnels configured",
        ("en", "Open Manager...") => "Open Manager...",
        ("en", "Reconnect All") => "Reconnect All",
        ("en", "Disconnect All") => "Disconnect All",
        ("en", "Check for Updates...") => "Check for Updates...",
        ("en", "Settings...") => "Settings...",
        ("en", "Quit") => "Quit",
        ("en", "Connected") => "Connected",
        ("en", "Connecting...") => "Connecting...",
        ("en", "Error") => "Error",
        _ => key_fallback(key),
    }
}

fn key_fallback(key: &str) -> &'static str {
    // Leak the string once so we can return &'static.
    // For our limited set of keys this is negligible and only hit for unknowns.
    Box::leak(key.to_string().into_boxed_str())
}
