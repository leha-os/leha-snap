//! Bilingual EN/VI professional technical localization (pure ASCII source with Unicode escapes).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiLang {
    En,
    Vi,
}

impl UiLang {
    pub fn from_code(code: &str) -> Self {
        if code.trim().eq_ignore_ascii_case("vi") {
            Self::Vi
        } else {
            Self::En
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Vi => "vi",
        }
    }

    pub fn toggle(self) -> Self {
        match self {
            Self::En => Self::Vi,
            Self::Vi => Self::En,
        }
    }

    pub fn badge_label(self) -> &'static str {
        match self {
            Self::En => "EN/VI",
            Self::Vi => "VI/EN",
        }
    }
}

pub fn tr(lang: UiLang, key: &str) -> &'static str {
    match (lang, key) {
        (UiLang::En, "tip_move") => "Move selection/annotations (Wheel:Dock %)",
        (UiLang::Vi, "tip_move") => "Di chuy\u{1ec3}n v\u{f9}ng/ch\u{fa} th\u{ed}ch (Cu\u{1ed9}n:C\u{1ee1} thanh %)",
        (UiLang::En, "tip_pen") => "Freehand pen (Wheel:Stroke px)",
        (UiLang::Vi, "tip_pen") => "B\u{fa}t v\u{1ebd} t\u{1ef1} do (Cu\u{1ed9}n:\u{110}\u{1ed9} d\u{e0}y px)",
        (UiLang::En, "tip_line") => "Straight line (Wheel:Stroke px)",
        (UiLang::Vi, "tip_line") => "\u{110}\u{1b0}\u{1edd}ng th\u{1eb3}ng (Cu\u{1ed9}n:\u{110}\u{1ed9} d\u{e0}y px)",
        (UiLang::En, "tip_arrow") => "Arrow callout (Wheel:Stroke px)",
        (UiLang::Vi, "tip_arrow") => "M\u{169}i t\u{ea}n ch\u{fa} th\u{ed}ch (Cu\u{1ed9}n:\u{110}\u{1ed9} d\u{e0}y px)",
        (UiLang::En, "tip_rect") => "Rectangle frame (Wheel:Stroke px)",
        (UiLang::Vi, "tip_rect") => "Khung ch\u{1eef} nh\u{1ead}t (Cu\u{1ed9}n:\u{110}\u{1ed9} d\u{e0}y px)",
        (UiLang::En, "tip_oval") => "Ellipse/Circle (Wheel:Stroke px)",
        (UiLang::Vi, "tip_oval") => "H\u{ec}nh elip/tr\u{f2}n (Cu\u{1ed9}n:\u{110}\u{1ed9} d\u{e0}y px)",
        (UiLang::En, "tip_highlight") => "Highlighter marker (Wheel:Width)",
        (UiLang::Vi, "tip_highlight") => "B\u{fa}t \u{111}\u{e1}nh d\u{1ea5}u d\u{1ea1} quang (Cu\u{1ed9}n:\u{110}\u{1ed9} r\u{1ed9}ng)",
        (UiLang::En, "tip_text") => "Unicode text label (Wheel:Font px)",
        (UiLang::Vi, "tip_text") => "Nh\u{e3}n v\u{103}n b\u{1ea3}n Unicode (Cu\u{1ed9}n:C\u{1ee1} ch\u{1eef} px)",
        (UiLang::En, "tip_number") => "Sequential numbering 1, 2, 3... (Wheel:Size)",
        (UiLang::Vi, "tip_number") => "\u{110}\u{e1}nh s\u{1ed1} tu\u{1ea7}n t\u{1ef1} 1, 2, 3... (Cu\u{1ed9}n:C\u{1ee1} s\u{1ed1})",
        (UiLang::En, "tip_mosaic") => "Mosaic privacy blur (Wheel:Block px)",
        (UiLang::Vi, "tip_mosaic") => "L\u{e0}m m\u{1edd} b\u{1ea3}o m\u{1ead}t Mosaic (Cu\u{1ed9}n:\u{d4} m\u{1edd} px)",
        (UiLang::En, "tip_undo") => "Undo (Ctrl+Z)",
        (UiLang::Vi, "tip_undo") => "Ho\u{e0}n t\u{e1}c (Ctrl+Z)",
        (UiLang::En, "tip_redo") => "Redo (Ctrl+Y)",
        (UiLang::Vi, "tip_redo") => "L\u{e0}m l\u{1ea1}i (Ctrl+Y)",
        (UiLang::En, "tip_copy") => "Copy to clipboard (Enter/Ctrl+C)",
        (UiLang::Vi, "tip_copy") => "Sao ch\u{e9}p v\u{e0}o Clipboard (Enter/Ctrl+C)",
        (UiLang::En, "tip_save") => "Save lossless PNG (Ctrl+S)",
        (UiLang::Vi, "tip_save") => "L\u{1b0}u t\u{1ec7}p PNG g\u{1ed1}c (Ctrl+S)",
        (UiLang::En, "tip_close") => "Cancel capture (Esc)",
        (UiLang::Vi, "tip_close") => "H\u{1ee7}y thao t\u{e1}c ch\u{1ee5}p (Esc)",
        (UiLang::En, "tip_pin") => "Pin floating preview (Ctrl+P)",
        (UiLang::Vi, "tip_pin") => "Ghim \u{1ea3}nh n\u{1ed5}i tr\u{ea}n m\u{e0}n h\u{ec}nh (Ctrl+P)",
        (UiLang::En, "tip_batch") => "Toggle Batch Capture & Paste All",
        (UiLang::Vi, "tip_batch") => "B\u{1ead}t/T\u{1eaf}t ch\u{1ee5}p h\u{e0}ng lo\u{1ea1}t & d\u{e1}n t\u{1ea5}t c\u{1ea3}",
        (UiLang::En, "tip_settings") => "Preferences, Hotkeys & EN/VI",
        (UiLang::Vi, "tip_settings") => "T\u{f9}y ch\u{1ecd}n, Ph\u{ed}m t\u{1eaf}t & EN/VI",
        (UiLang::En, "tip_ocr") => "OCR region & auto-copy text",
        (UiLang::Vi, "tip_ocr") => "Nh\u{1ead}n di\u{1ec7}n v\u{103}n b\u{1ea3}n OCR & t\u{1ef1} sao ch\u{e9}p",
        (UiLang::En, "tip_default") => "Enter/Ctrl+C:Copy \u{2022} Wheel:Size \u{2022} Ctrl+Wheel:Dock",
        (UiLang::Vi, "tip_default") => "Enter/Ctrl+C:Ch\u{e9}p \u{2022} Cu\u{1ed9}n:C\u{1ee1} n\u{e9}t \u{2022} Ctrl+Cu\u{1ed9}n:Thanh",
        (UiLang::En, "tip_size_step") => "Adjust active tool/dock size (Wheel)",
        (UiLang::Vi, "tip_size_step") => "\u{110}i\u{1ec1}u ch\u{1ec9}nh k\u{ed}ch th\u{1b0}\u{1edb}c c\u{f4}ng c\u{1ee5}/thanh n\u{1ed5}i",
        (UiLang::En, "tip_lang") => "Switch interface language (EN/VI)",
        (UiLang::Vi, "tip_lang") => "Chuy\u{1ec3}n ng\u{f4}n ng\u{1eef} giao di\u{1ec7}n (EN/VI)",
        (UiLang::En, "banner_quick_region") => "Quick Region (Auto-Copy) \u{2022} Drag & release to copy instantly \u{2022} Esc to cancel",
        (UiLang::Vi, "banner_quick_region") => "Ch\u{1ee5}p v\u{f9}ng nhanh (t\u{1ef1} sao ch\u{e9}p) \u{2022} K\u{e9}o th\u{1ea3} \u{111}\u{1ec3} sao ch\u{e9}p t\u{1ee9}c th\u{ec} \u{2022} Esc \u{111}\u{1ec3} h\u{1ee7}y",
        (UiLang::En, "banner_window_quick") => "Quick Window (Auto-Copy) \u{2022} Hover any window & click to copy \u{2022} Esc to cancel",
        (UiLang::Vi, "banner_window_quick") => "Ch\u{1ee5}p c\u{1eed}a s\u{1ed5} nhanh (t\u{1ef1} sao ch\u{e9}p) \u{2022} R\u{ea} chu\u{1ed9}t v\u{e0}o c\u{1eed}a s\u{1ed5} & nh\u{1ea5}p \u{111}\u{1ec3} ch\u{e9}p \u{2022} Esc \u{111}\u{1ec3} h\u{1ee7}y",
        (UiLang::En, "banner_window_edit") => "Window + Floating Dock \u{2022} Hover any window & click to annotate \u{2022} Esc to cancel",
        (UiLang::Vi, "banner_window_edit") => "Ch\u{1ee5}p c\u{1eed}a s\u{1ed5} + Thanh c\u{f4}ng c\u{1ee5} \u{2022} R\u{ea} v\u{e0}o c\u{1eed}a s\u{1ed5} & nh\u{1ea5}p \u{111}\u{1ec3} ch\u{fa} th\u{ed}ch \u{2022} Esc \u{111}\u{1ec3} h\u{1ee7}y",
        (UiLang::En, "banner_ocr_region") => "Quick OCR (VI/EN) \u{2022} Drag over text to recognize & auto-copy \u{2022} Esc to cancel",
        (UiLang::Vi, "banner_ocr_region") => "Nh\u{1ead}n di\u{1ec7}n ch\u{1eef} OCR (VI/EN) \u{2022} K\u{e9}o ch\u{1ecd}n v\u{f9}ng v\u{103}n b\u{1ea3}n \u{111}\u{1ec3} t\u{1ef1} sao ch\u{e9}p \u{2022} Esc \u{111}\u{1ec3} h\u{1ee7}y",
        (UiLang::En, "banner_full_edit") => "Fullscreen Capture \u{2022} Annotate & press Enter/Ctrl+C to copy",
        (UiLang::Vi, "banner_full_edit") => "To\u{e0}n m\u{e0}n h\u{ec}nh \u{2022} Ch\u{fa} th\u{ed}ch v\u{e0} nh\u{1ea5}n Enter/Ctrl+C \u{111}\u{1ec3} sao ch\u{e9}p",
        (UiLang::En, "banner_region_edit") => "Region + Floating Dock \u{2022} Drag area or click a window \u{2022} Ctrl+Wheel:Dock \u{2022} Alt+C:HEX",
        (UiLang::Vi, "banner_region_edit") => "Ch\u{1ee5}p v\u{f9}ng + Thanh c\u{f4}ng c\u{1ee5} \u{2022} K\u{e9}o ch\u{1ecd}n v\u{f9}ng ho\u{1eb7}c nh\u{1ea5}p c\u{1eed}a s\u{1ed5} \u{2022} Ctrl+Cu\u{1ed9}n:Thanh \u{2022} Alt+C:HEX",
        (UiLang::En, "hk_0") => "Quick Region (Auto-Copy)",
        (UiLang::Vi, "hk_0") => "Ch\u{1ee5}p v\u{f9}ng nhanh (t\u{1ef1} sao ch\u{e9}p)",
        (UiLang::En, "hk_1") => "Region + Floating Dock",
        (UiLang::Vi, "hk_1") => "Ch\u{1ee5}p v\u{f9}ng + Thanh c\u{f4}ng c\u{1ee5}",
        (UiLang::En, "hk_2") => "Quick Window (Auto-Copy)",
        (UiLang::Vi, "hk_2") => "Ch\u{1ee5}p c\u{1eed}a s\u{1ed5} nhanh (t\u{1ef1} sao ch\u{e9}p)",
        (UiLang::En, "hk_3") => "Window + Floating Dock",
        (UiLang::Vi, "hk_3") => "Ch\u{1ee5}p c\u{1eed}a s\u{1ed5} + Thanh c\u{f4}ng c\u{1ee5}",
        (UiLang::En, "hk_4") => "Quick Fullscreen (Auto-Copy)",
        (UiLang::Vi, "hk_4") => "Ch\u{1ee5}p to\u{e0}n m\u{e0}n h\u{ec}nh nhanh",
        (UiLang::En, "hk_5") => "Fullscreen + Floating Dock",
        (UiLang::Vi, "hk_5") => "Ch\u{1ee5}p to\u{e0}n m\u{e0}n h\u{ec}nh + Thanh c\u{f4}ng c\u{1ee5}",
        (UiLang::En, "hk_6") => "Full-Page Scrolling Capture",
        (UiLang::Vi, "hk_6") => "Ch\u{1ee5}p cu\u{1ed9}n to\u{e0}n trang",
        (UiLang::En, "hk_7") => "Batch Capture & Paste All",
        (UiLang::Vi, "hk_7") => "Ch\u{1ee5}p h\u{e0}ng lo\u{1ea1}t & D\u{e1}n t\u{1ea5}t c\u{1ea3}",
        (UiLang::En, "hk_8") => "Quick OCR (Auto-Copy Text)",
        (UiLang::Vi, "hk_8") => "Nh\u{1ead}n di\u{1ec7}n ch\u{1eef} OCR nhanh",
        (UiLang::En, "tray_batch_stop") => "Stop Batch Capture Queue",
        (UiLang::Vi, "tray_batch_stop") => "K\u{1ebf}t th\u{fa}c ch\u{1ee5}p h\u{e0}ng lo\u{1ea1}t",
        (UiLang::En, "tray_settings") => "Settings & Hotkeys...",
        (UiLang::Vi, "tray_settings") => "C\u{e0}i \u{111}\u{1eb7}t & Ph\u{ed}m t\u{1eaf}t...",
        (UiLang::En, "tray_dark_bar") => "Dark Frosted-Glass Dock",
        (UiLang::Vi, "tray_dark_bar") => "Thanh c\u{f4}ng c\u{1ee5} k\u{ed}nh t\u{1ed1}i",
        (UiLang::En, "tray_notifs") => "HUD Notifications",
        (UiLang::Vi, "tray_notifs") => "Th\u{f4}ng b\u{e1}o HUD n\u{1ed5}i",
        (UiLang::En, "tray_hide_tray") => "Silent Mode (Hide Tray Icon)",
        (UiLang::Vi, "tray_hide_tray") => "Ch\u{1ebf} \u{111}\u{1ed9} n\u{1ec1}n (\u{1ea8}n bi\u{1ec3}u t\u{1b0}\u{1ee3}ng khay)",
        (UiLang::En, "tray_lang") => "Language",
        (UiLang::Vi, "tray_lang") => "Ng\u{f4}n ng\u{1eef}",
        (UiLang::En, "tray_backup") => "Export Settings (JSON)...",
        (UiLang::Vi, "tray_backup") => "Xu\u{1ea5}t c\u{1ea5}u h\u{ec}nh (JSON)...",
        (UiLang::En, "tray_restore") => "Import Settings (JSON)...",
        (UiLang::Vi, "tray_restore") => "Nh\u{1ead}p c\u{1ea5}u h\u{ec}nh (JSON)...",
        (UiLang::En, "tray_updates") => "Check for Updates...",
        (UiLang::Vi, "tray_updates") => "Ki\u{1ec3}m tra c\u{1ead}p nh\u{1ead}t...",
        (UiLang::En, "tray_about") => "About LEHA Snap",
        (UiLang::Vi, "tray_about") => "Th\u{f4}ng tin LEHA Snap",
        (UiLang::En, "tray_exit") => "Exit LEHA Snap",
        (UiLang::Vi, "tray_exit") => "Tho\u{e1}t LEHA Snap",
        (UiLang::En, "set_title") => "Preferences & Hotkeys",
        (UiLang::Vi, "set_title") => "C\u{1ea5}u h\u{ec}nh & Ph\u{ed}m t\u{1eaf}t",
        (UiLang::En, "set_col_hk") => "GLOBAL HOTKEYS (CLICK TO RECORD, BACKSPACE TO CLEAR)",
        (UiLang::Vi, "set_col_hk") => "PH\u{cd}M T\u{1eae}T TO\u{c0}N C\u{1ee4}C (NH\u{1ea4}P \u{110}\u{1ec2} GHI, BACKSPACE \u{110}\u{1ec2} X\u{d3}A)",
        (UiLang::En, "set_col_sz") => "DIMENSIONS & SYSTEM BEHAVIOR",
        (UiLang::Vi, "set_col_sz") => "K\u{cd}CH TH\u{1af}\u{1eda}C & V\u{1eac}N H\u{c0}NH H\u{1ec6} TH\u{1ed0}NG",
        (UiLang::En, "hk_press") => "Press keys...",
        (UiLang::Vi, "hk_press") => "Nh\u{1ea5}n t\u{1ed5} h\u{1ee3}p...",
        (UiLang::En, "hk_disabled") => "Unassigned",
        (UiLang::Vi, "hk_disabled") => "Ch\u{1b0}a g\u{e1}n",
        (UiLang::En, "sz_0") => "Floating Dock Scale",
        (UiLang::Vi, "sz_0") => "T\u{1ef7} l\u{1ec7} thanh c\u{f4}ng c\u{1ee5}",
        (UiLang::En, "sz_1") => "Annotation Font Size",
        (UiLang::Vi, "sz_1") => "C\u{1ee1} ch\u{1eef} ch\u{fa} th\u{ed}ch",
        (UiLang::En, "sz_2") => "Number Badge Size",
        (UiLang::Vi, "sz_2") => "C\u{1ee1} v\u{f2}ng \u{111}\u{e1}nh s\u{1ed1}",
        (UiLang::En, "sz_3") => "Stroke Width",
        (UiLang::Vi, "sz_3") => "\u{110}\u{1ed9} d\u{e0}y n\u{e9}t v\u{1ebd}",
        (UiLang::En, "sz_4") => "Mosaic Block Size",
        (UiLang::Vi, "sz_4") => "K\u{ed}ch th\u{1b0}\u{1edb}c \u{f4} m\u{1edd}",
        (UiLang::En, "tog_0") => "Dark Glass Dock",
        (UiLang::Vi, "tog_0") => "Giao di\u{1ec7}n k\u{ed}nh t\u{1ed1}i",
        (UiLang::En, "tog_1") => "Pixel Magnifier",
        (UiLang::Vi, "tog_1") => "K\u{ed}nh l\u{fa}p \u{111}i\u{1ec3}m \u{1ea3}nh",
        (UiLang::En, "tog_2") => "Batch Paste Format",
        (UiLang::Vi, "tog_2") => "\u{110}\u{1ecb}nh d\u{1ea1}ng d\u{e1}n lo\u{1ea1}t",
        (UiLang::En, "tog_3") => "Start with Windows",
        (UiLang::Vi, "tog_3") => "Kh\u{1edf}i \u{111}\u{1ed9}ng c\u{f9}ng Windows",
        (UiLang::En, "tog_4") => "Hide Tray Icon (Silent)",
        (UiLang::Vi, "tog_4") => "\u{1ea8}n bi\u{1ec3}u t\u{1b0}\u{1ee3}ng khay",
        (UiLang::En, "tog_5") => "HUD Notifications",
        (UiLang::Vi, "tog_5") => "Hi\u{1ec3}n th\u{1ecb} th\u{f4}ng b\u{e1}o HUD",
        (UiLang::En, "val_dark") => "Dark",
        (UiLang::Vi, "val_dark") => "T\u{1ed1}i",
        (UiLang::En, "val_light") => "Light",
        (UiLang::Vi, "val_light") => "S\u{e1}ng",
        (UiLang::En, "val_on") => "Enabled",
        (UiLang::Vi, "val_on") => "B\u{1ead}t",
        (UiLang::En, "val_off") => "Disabled",
        (UiLang::Vi, "val_off") => "T\u{1eaf}t",
        (UiLang::En, "val_files") => "Files",
        (UiLang::Vi, "val_files") => "T\u{1ec7}p r\u{1edd}i",
        (UiLang::En, "val_strip") => "Strip",
        (UiLang::Vi, "val_strip") => "Gh\u{e9}p d\u{1ecd}c",
        (UiLang::En, "btn_reset") => "Reset",
        (UiLang::Vi, "btn_reset") => "M\u{1eb7}c \u{111}\u{1ecb}nh",
        (UiLang::En, "btn_backup") => "Export",
        (UiLang::Vi, "btn_backup") => "Xu\u{1ea5}t JSON",
        (UiLang::En, "btn_restore") => "Import",
        (UiLang::Vi, "btn_restore") => "Nh\u{1ead}p JSON",
        (UiLang::En, "btn_save_apply") => "Save & Apply",
        (UiLang::Vi, "btn_save_apply") => "L\u{1b0}u & \u{c1}p d\u{1ee5}ng",
        (UiLang::En, "btn_ocr_pack") => "Install VI OCR...",
        (UiLang::Vi, "btn_ocr_pack") => "C\u{e0}i OCR VI...",
        (UiLang::En, "btn_ocr_ready") => "VI OCR: Ready",
        (UiLang::Vi, "btn_ocr_ready") => "OCR VI: S\u{1eb5}n s\u{e0}ng",
        (UiLang::En, "ocr_install_prompt") => "Vietnamese OCR model (Tesseract 5 + tessdata_best) is not installed yet, so Windows used English [en-US].\n\nInstall the offline Vietnamese OCR pack automatically now? (~20 seconds, one-time setup)",
        (UiLang::Vi, "ocr_install_prompt") => "M\u{e1}y ch\u{1b0}a c\u{e0}i m\u{f4} h\u{ec}nh OCR Ti\u{1ebf}ng Vi\u{1ec7}t (Tesseract 5 + tessdata_best) n\u{ea}n \u{111}ang nh\u{1ead}n di\u{1ec7}n b\u{1eb1}ng g\u{f3}i Ti\u{1ebf}ng Anh [en-US].\n\nC\u{e0}i \u{111}\u{1eb7}t t\u{1ef1} \u{111}\u{1ed9}ng g\u{f3}i OCR Ti\u{1ebf}ng Vi\u{1ec7}t chu\u{1ea9}n ngay b\u{e2}y gi\u{1edd}? (Kho\u{1ea3}ng 20 gi\u{e2}y, ch\u{1ec9} c\u{1ea7}n c\u{e0}i 1 l\u{1ea7}n)",
        (UiLang::En, "ocr_running_title") => "Recognizing Text (OCR)...",
        (UiLang::Vi, "ocr_running_title") => "\u{110}ang nh\u{1ead}n di\u{1ec7}n ch\u{1eef} OCR...",
        (UiLang::En, "ocr_running_sub") => "Analyzing upscaled frame with VI/EN OCR",
        (UiLang::Vi, "ocr_running_sub") => "\u{110}ang ph\u{e2}n t\u{ed}ch khung \u{1ea3}nh \u{111}\u{1ed9} n\u{e9}t cao VI/EN",
        (UiLang::En, "ocr_done_title") => "OCR Text Copied",
        (UiLang::Vi, "ocr_done_title") => "\u{110}\u{e3} sao ch\u{e9}p v\u{103}n b\u{1ea3}n OCR",
        (UiLang::En, "ocr_empty_title") => "OCR Notice",
        (UiLang::Vi, "ocr_empty_title") => "Th\u{f4}ng b\u{e1}o OCR",
        (UiLang::En, "ocr_empty_sub") => "No readable text found in selected region",
        (UiLang::Vi, "ocr_empty_sub") => "Kh\u{f4}ng ph\u{e1}t hi\u{1ec7}n v\u{103}n b\u{1ea3}n r\u{f5} trong v\u{f9}ng ch\u{1ecd}n",
        (UiLang::En, "batch_on_title") => "Batch Queue Active",
        (UiLang::Vi, "batch_on_title") => "\u{110}\u{e3} b\u{1ead}t ch\u{1ee5}p h\u{e0}ng lo\u{1ea1}t",
        (UiLang::En, "batch_on_sub") => "Take captures, then press Ctrl+V to paste all",
        (UiLang::Vi, "batch_on_sub") => "Th\u{1ef1}c hi\u{1ec7}n ch\u{1ee5}p r\u{1ed3}i nh\u{1ea5}n Ctrl+V \u{111}\u{1ec3} d\u{e1}n to\u{e0}n b\u{1ed9}",
        (UiLang::En, "batch_done_sub") => "All captures remain ready on clipboard (Ctrl+V)",
        (UiLang::Vi, "batch_done_sub") => "To\u{e0}n b\u{1ed9} \u{1ea3}nh \u{111}\u{e3} s\u{1eb5}n s\u{e0}ng trong Clipboard (Ctrl+V)",
        (UiLang::En, "scroll_stop") => "Finish",
        (UiLang::Vi, "scroll_stop") => "Ho\u{e0}n t\u{1ea5}t",
        (UiLang::En, "scroll_save") => "Save PNG",
        (UiLang::Vi, "scroll_save") => "L\u{1b0}u PNG",
        (UiLang::En, "scroll_pin") => "Pin",
        (UiLang::Vi, "scroll_pin") => "Ghim",
        (UiLang::En, "copied_toast") => "Copied to Clipboard",
        (UiLang::Vi, "copied_toast") => "\u{110}\u{e3} sao ch\u{e9}p v\u{e0}o Clipboard",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switches_en_vi_cleanly() {
        assert_eq!(UiLang::from_code("vi"), UiLang::Vi);
        assert_eq!(UiLang::from_code("en"), UiLang::En);
        assert_eq!(UiLang::En.toggle(), UiLang::Vi);
        assert!(!tr(UiLang::En, "hk_8").is_empty());
        assert!(!tr(UiLang::Vi, "hk_8").is_empty());
        assert!(!tr(UiLang::En, "tip_copy").contains(concat!(" ", "/", " ")));
        assert!(!tr(UiLang::Vi, "tip_copy").contains(concat!(" ", "/", " ")));
    }
}
