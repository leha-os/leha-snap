//! Bilingual EN/VI UI localization helper (pure ASCII source with Unicode escapes for Vietnamese diacritics).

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
        (UiLang::En, "tip_move") => "Move region/annotations (Wheel:Bar %)",
        (UiLang::Vi, "tip_move") => "Di chuy\u{1ec3}n v\u{f9}ng/ch\u{fa} th\u{ed}ch (Cu\u{1ed9}n:C\u{1ee1} bar %)",
        (UiLang::En, "tip_pen") => "Freehand pen (Wheel:Stroke px)",
        (UiLang::Vi, "tip_pen") => "B\u{fa}t v\u{1ebd} tay (Cu\u{1ed9}n:N\u{e9}t px)",
        (UiLang::En, "tip_line") => "Straight line (Wheel:Stroke px)",
        (UiLang::Vi, "tip_line") => "\u{110}\u{1b0}\u{1edd}ng th\u{1eb3}ng (Cu\u{1ed9}n:N\u{e9}t px)",
        (UiLang::En, "tip_arrow") => "Arrow callout (Wheel:Stroke px)",
        (UiLang::Vi, "tip_arrow") => "M\u{169}i t\u{ea}n ch\u{1ec9} d\u{1eab}n (Cu\u{1ed9}n:N\u{e9}t px)",
        (UiLang::En, "tip_rect") => "Rectangle frame (Wheel:Stroke px)",
        (UiLang::Vi, "tip_rect") => "Khung ch\u{1eef} nh\u{1ead}t (Cu\u{1ed9}n:N\u{e9}t px)",
        (UiLang::En, "tip_oval") => "Oval/Ellipse (Wheel:Stroke px)",
        (UiLang::Vi, "tip_oval") => "H\u{ec}nh b\u{1ea7}u d\u{1ee5}c/Tr\u{f2}n (Cu\u{1ed9}n:N\u{e9}t px)",
        (UiLang::En, "tip_highlight") => "Highlighter marker (Wheel:Width)",
        (UiLang::Vi, "tip_highlight") => "B\u{fa}t d\u{1ea1} quang (Cu\u{1ed9}n:\u{110}\u{1ed9} r\u{1ed9}ng)",
        (UiLang::En, "tip_text") => "Text label \u{2014} Unicode (Wheel:Font px)",
        (UiLang::Vi, "tip_text") => "Ch\u{e8}n ch\u{1eef} Unicode (Cu\u{1ed9}n:C\u{1ee1} ch\u{1eef} px)",
        (UiLang::En, "tip_number") => "Auto-numbering 1, 2, 3... (Wheel:Size)",
        (UiLang::Vi, "tip_number") => "\u{110}\u{e1}nh s\u{1ed1} t\u{1ef1} \u{111}\u{1ed9}ng 1, 2, 3... (Cu\u{1ed9}n:C\u{1ee1} s\u{1ed1})",
        (UiLang::En, "tip_mosaic") => "Mosaic privacy blur (Wheel:Block px)",
        (UiLang::Vi, "tip_mosaic") => "L\u{e0}m m\u{1edd} che th\u{f4}ng tin (Cu\u{1ed9}n:\u{d4} m\u{1edd} px)",
        (UiLang::En, "tip_undo") => "Undo (Ctrl+Z)",
        (UiLang::Vi, "tip_undo") => "Ho\u{e0}n t\u{e1}c (Ctrl+Z)",
        (UiLang::En, "tip_redo") => "Redo (Ctrl+Y)",
        (UiLang::Vi, "tip_redo") => "L\u{e0}m l\u{1ea1}i (Ctrl+Y)",
        (UiLang::En, "tip_copy") => "Copy to clipboard (Enter/Ctrl+C)",
        (UiLang::Vi, "tip_copy") => "Ch\u{e9}p v\u{e0}o Clipboard (Enter/Ctrl+C)",
        (UiLang::En, "tip_save") => "Save lossless PNG (Ctrl+S)",
        (UiLang::Vi, "tip_save") => "L\u{1b0}u \u{1ea3}nh PNG n\u{e9}t g\u{1ed1}c (Ctrl+S)",
        (UiLang::En, "tip_close") => "Cancel capture (Esc)",
        (UiLang::Vi, "tip_close") => "H\u{1ee7}y ch\u{1ee5}p (Esc)",
        (UiLang::En, "tip_pin") => "Pin floating shot on screen (Ctrl+P)",
        (UiLang::Vi, "tip_pin") => "Ghim \u{1ea3}nh n\u{1ed5}i tr\u{ea}n m\u{e0}n h\u{ec}nh (Ctrl+P)",
        (UiLang::En, "tip_batch") => "Toggle Batch Multi-Capture/Paste All",
        (UiLang::Vi, "tip_batch") => "B\u{1ead}t/T\u{1eaf}t ch\u{1ee5}p nhi\u{1ec1}u & d\u{e1}n h\u{e0}ng lo\u{1ea1}t",
        (UiLang::En, "tip_settings") => "Hotkeys, Sizes & EN/VI Settings",
        (UiLang::Vi, "tip_settings") => "C\u{e0}i \u{111}\u{1eb7}t ph\u{ed}m t\u{1eaf}t, k\u{ed}ch th\u{1b0}\u{1edb}c & EN/VI",
        (UiLang::En, "tip_ocr") => "OCR text in selection & auto-copy",
        (UiLang::Vi, "tip_ocr") => "Qu\u{e9}t ch\u{1eef} OCR v\u{f9}ng ch\u{1ecd}n & t\u{1ef1} copy",
        (UiLang::En, "tip_default") => "Enter/Ctrl+C Copy \u{2022} Wheel:Size \u{2022} Ctrl+Wheel:Bar",
        (UiLang::Vi, "tip_default") => "Enter/Ctrl+C Ch\u{e9}p \u{2022} Cu\u{1ed9}n:C\u{1ee1} n\u{e9}t \u{2022} Ctrl+Cu\u{1ed9}n:C\u{1ee1} bar",
        (UiLang::En, "tip_size_step") => "Adjust active tool/toolbar size (Wheel)",
        (UiLang::Vi, "tip_size_step") => "Ch\u{1ec9}nh c\u{1ee1} c\u{f4}ng c\u{1ee5}/thanh bar (ho\u{1eb7}c cu\u{1ed9}n chu\u{1ed9}t)",
        (UiLang::En, "tip_lang") => "Switch interface language (EN/VI)",
        (UiLang::Vi, "tip_lang") => "\u{110}\u{1ed5}i ng\u{f4}n ng\u{1eef} giao di\u{1ec7}n (EN/VI)",
        (UiLang::En, "banner_quick_region") => "Quick Region Auto-Copy \u{2022} Drag & release to copy \u{2022} Esc to cancel",
        (UiLang::Vi, "banner_quick_region") => "Ch\u{1ee5}p nhanh v\u{f9}ng t\u{1ef1} copy \u{2022} K\u{e9}o th\u{1ea3} \u{111}\u{1ec3} ch\u{e9}p ngay \u{2022} Esc \u{111}\u{1ec3} h\u{1ee7}y",
        (UiLang::En, "banner_window_hover") => "Hover Window Capture \u{2022} Move over any window & click \u{2022} Esc to cancel",
        (UiLang::Vi, "banner_window_hover") => "Ch\u{1ee5}p c\u{1eed}a s\u{1ed5} theo chu\u{1ed9}t \u{2022} R\u{ea} v\u{e0}o c\u{1eed}a s\u{1ed5} & b\u{1ea5}m ch\u{1ecd}n \u{2022} Esc \u{111}\u{1ec3} h\u{1ee7}y",
        (UiLang::En, "banner_ocr_region") => "OCR Text Extract \u{2022} Drag area to recognize & auto-copy text \u{2022} Esc to cancel",
        (UiLang::Vi, "banner_ocr_region") => "Qu\u{e9}t ch\u{1eef} OCR \u{2022} K\u{e9}o ch\u{1ecd}n v\u{f9}ng ch\u{1eef} \u{111}\u{1ec3} t\u{1ef1} copy v\u{103}n b\u{1ea3}n \u{2022} Esc \u{111}\u{1ec3} h\u{1ee7}y",
        (UiLang::En, "banner_full_edit") => "Fullscreen Ready \u{2022} Annotate & press Enter/Ctrl+C to Copy",
        (UiLang::Vi, "banner_full_edit") => "\u{110}\u{e3} ch\u{1ee5}p to\u{e0}n m\u{e0}n \u{2022} Ch\u{fa} th\u{ed}ch r\u{1ed3}i nh\u{1ea5}n Enter/Ctrl+C \u{111}\u{1ec3} ch\u{e9}p",
        (UiLang::En, "banner_region_edit") => "Drag region or click a window to snap \u{2022} Ctrl+Wheel:Bar \u{2022} Alt+C:HEX",
        (UiLang::Vi, "banner_region_edit") => "K\u{e9}o v\u{f9}ng ho\u{1eb7}c b\u{1ea5}m v\u{e0}o c\u{1eed}a s\u{1ed5} \u{111}\u{1ec3} b\u{1eaf}t khung \u{2022} Ctrl+Cu\u{1ed9}n:Bar \u{2022} Alt+C:HEX",
        (UiLang::En, "tray_region_edit") => "Region/Window + Floating Dock",
        (UiLang::Vi, "tray_region_edit") => "Ch\u{1ee5}p v\u{f9}ng/c\u{1eed}a s\u{1ed5} + Thanh n\u{1ed5}i",
        (UiLang::En, "tray_region_quick") => "Quick Region + Auto-Copy",
        (UiLang::Vi, "tray_region_quick") => "Ch\u{1ee5}p nhanh v\u{f9}ng + T\u{1ef1} copy",
        (UiLang::En, "tray_window_hover") => "Window Under Mouse Capture",
        (UiLang::Vi, "tray_window_hover") => "Ch\u{1ee5}p c\u{1eed}a s\u{1ed5} chu\u{1ed9}t \u{111}ang r\u{ea}",
        (UiLang::En, "tray_full_edit") => "Fullscreen + Floating Dock",
        (UiLang::Vi, "tray_full_edit") => "Ch\u{1ee5}p to\u{e0}n m\u{e0}n + Thanh n\u{1ed5}i",
        (UiLang::En, "tray_full_quick") => "Fullscreen + Auto-Copy",
        (UiLang::Vi, "tray_full_quick") => "Ch\u{1ee5}p to\u{e0}n m\u{e0}n + T\u{1ef1} copy",
        (UiLang::En, "tray_ocr") => "OCR Region + Auto-Copy Text",
        (UiLang::Vi, "tray_ocr") => "Qu\u{e9}t ch\u{1eef} OCR + T\u{1ef1} copy v\u{103}n b\u{1ea3}n",
        (UiLang::En, "tray_scroll") => "Scrolling Full-Page (Current Screen)",
        (UiLang::Vi, "tray_scroll") => "Ch\u{1ee5}p cu\u{1ed9}n to\u{e0}n trang (M\u{e0}n hi\u{1ec7}n t\u{1ea1}i)",
        (UiLang::En, "tray_batch_start") => "Start Batch Multi-Capture (Paste All)",
        (UiLang::Vi, "tray_batch_start") => "B\u{1ead}t ch\u{1ee5}p nhi\u{1ec1}u & d\u{e1}n h\u{e0}ng lo\u{1ea1}t",
        (UiLang::En, "tray_batch_stop") => "Finish Batch Multi-Capture",
        (UiLang::Vi, "tray_batch_stop") => "K\u{1ebf}t th\u{fa}c ch\u{1ee5}p nhi\u{1ec1}u h\u{e0}ng lo\u{1ea1}t",
        (UiLang::En, "tray_settings") => "Settings: Hotkeys, Sizes & EN/VI...",
        (UiLang::Vi, "tray_settings") => "C\u{e0}i \u{111}\u{1eb7}t: Ph\u{ed}m t\u{1eaf}t, C\u{1ee1} & EN/VI...",
        (UiLang::En, "tray_dark_bar") => "Dark Frosted-Glass Dock",
        (UiLang::Vi, "tray_dark_bar") => "Thanh n\u{1ed5}i k\u{ed}nh m\u{1edd} t\u{1ed1}i",
        (UiLang::En, "tray_lang") => "Language: EN/VI",
        (UiLang::Vi, "tray_lang") => "Ng\u{f4}n ng\u{1eef}: EN/VI",
        (UiLang::En, "tray_backup") => "Backup Settings (JSON)...",
        (UiLang::Vi, "tray_backup") => "Sao l\u{1b0}u c\u{e0}i \u{111}\u{1eb7}t (JSON)...",
        (UiLang::En, "tray_restore") => "Restore Settings (JSON)...",
        (UiLang::Vi, "tray_restore") => "Kh\u{f4}i ph\u{1ee5}c c\u{e0}i \u{111}\u{1eb7}t (JSON)...",
        (UiLang::En, "tray_updates") => "Check for Updates...",
        (UiLang::Vi, "tray_updates") => "Ki\u{1ec3}m tra b\u{1ea3}n c\u{1ead}p nh\u{1ead}t...",
        (UiLang::En, "tray_about") => "About LEHA Snap",
        (UiLang::Vi, "tray_about") => "Gi\u{1edb}i thi\u{1ec7}u LEHA Snap",
        (UiLang::En, "tray_exit") => "Exit LEHA Snap",
        (UiLang::Vi, "tray_exit") => "Tho\u{e1}t LEHA Snap",
        (UiLang::En, "set_title") => "Settings & Hotkeys",
        (UiLang::Vi, "set_title") => "C\u{e0}i \u{111}\u{1eb7}t & Ph\u{ed}m t\u{1eaf}t",
        (UiLang::En, "set_col_hk") => "GLOBAL HOTKEYS (CLICK TO RECORD, BACKSPACE TO CLEAR)",
        (UiLang::Vi, "set_col_hk") => "PH\u{cd}M T\u{1eae}T TO\u{c0}N C\u{1ee4}C (B\u{1ea4}M \u{110}\u{1ec2} GHI, BACKSPACE \u{110}\u{1ec2} T\u{1eae}T)",
        (UiLang::En, "set_col_sz") => "SIZES & STUDIO PREFERENCES",
        (UiLang::Vi, "set_col_sz") => "K\u{cd}CH TH\u{1af}\u{1eda}C & T\u{d9}Y CH\u{1ecc}N H\u{1ec6} TH\u{1ed0}NG",
        (UiLang::En, "hk_0") => "Region + Floating Dock",
        (UiLang::Vi, "hk_0") => "Ch\u{1ee5}p v\u{f9}ng + Thanh n\u{1ed5}i",
        (UiLang::En, "hk_1") => "Quick Region Auto-Copy",
        (UiLang::Vi, "hk_1") => "Ch\u{1ee5}p nhanh v\u{f9}ng t\u{1ef1} copy",
        (UiLang::En, "hk_2") => "Window Under Mouse",
        (UiLang::Vi, "hk_2") => "Ch\u{1ee5}p c\u{1eed}a s\u{1ed5} chu\u{1ed9}t \u{111}ang r\u{ea}",
        (UiLang::En, "hk_3") => "Fullscreen + Floating Dock",
        (UiLang::Vi, "hk_3") => "Ch\u{1ee5}p to\u{e0}n m\u{e0}n + Thanh n\u{1ed5}i",
        (UiLang::En, "hk_4") => "Fullscreen Auto-Copy",
        (UiLang::Vi, "hk_4") => "Ch\u{1ee5}p to\u{e0}n m\u{e0}n t\u{1ef1} copy",
        (UiLang::En, "hk_5") => "OCR Region Auto-Copy Text",
        (UiLang::Vi, "hk_5") => "Qu\u{e9}t ch\u{1eef} OCR t\u{1ef1} copy",
        (UiLang::En, "hk_6") => "Batch Multi-Capture/Paste All",
        (UiLang::Vi, "hk_6") => "Ch\u{1ee5}p nhi\u{1ec1}u & d\u{e1}n h\u{e0}ng lo\u{1ea1}t",
        (UiLang::En, "hk_7") => "Scrolling Full-Page (Screen)",
        (UiLang::Vi, "hk_7") => "Ch\u{1ee5}p cu\u{1ed9}n to\u{e0}n trang",
        (UiLang::En, "hk_press") => "Press keys...",
        (UiLang::Vi, "hk_press") => "Nh\u{1ea5}n ph\u{ed}m...",
        (UiLang::En, "hk_disabled") => "Disabled",
        (UiLang::Vi, "hk_disabled") => "\u{110}ang t\u{1eaf}t",
        (UiLang::En, "sz_0") => "Toolbar Size",
        (UiLang::Vi, "sz_0") => "C\u{1ee1} thanh c\u{f4}ng c\u{1ee5}",
        (UiLang::En, "sz_1") => "Text Font Size",
        (UiLang::Vi, "sz_1") => "K\u{ed}ch th\u{1b0}\u{1edb}c ch\u{1eef}",
        (UiLang::En, "sz_2") => "Auto-Number Size",
        (UiLang::Vi, "sz_2") => "C\u{1ee1} v\u{f2}ng s\u{1ed1} t\u{1ef1} \u{111}\u{1ed9}ng",
        (UiLang::En, "sz_3") => "Stroke Thickness",
        (UiLang::Vi, "sz_3") => "\u{110}\u{1ed9} d\u{e0}y n\u{e9}t v\u{1ebd}",
        (UiLang::En, "sz_4") => "Mosaic Blur Block",
        (UiLang::Vi, "sz_4") => "C\u{1ee1} \u{f4} m\u{1edd} Mosaic",
        (UiLang::En, "tog_0") => "Dark Glass Dock",
        (UiLang::Vi, "tog_0") => "K\u{ed}nh m\u{1edd} t\u{1ed1}i",
        (UiLang::En, "tog_1") => "Pixel Magnifier Loupe",
        (UiLang::Vi, "tog_1") => "K\u{ed}nh l\u{fa}p \u{111}i\u{1ec3}m \u{1ea3}nh",
        (UiLang::En, "tog_2") => "Batch Paste Format",
        (UiLang::Vi, "tog_2") => "Ki\u{1ec3}u d\u{e1}n h\u{e0}ng lo\u{1ea1}t",
        (UiLang::En, "tog_3") => "Start with Windows",
        (UiLang::Vi, "tog_3") => "M\u{1edf} c\u{f9}ng Windows",
        (UiLang::En, "val_dark") => "Dark",
        (UiLang::Vi, "val_dark") => "T\u{1ed1}i",
        (UiLang::En, "val_light") => "Light",
        (UiLang::Vi, "val_light") => "S\u{e1}ng",
        (UiLang::En, "val_on") => "ON",
        (UiLang::Vi, "val_on") => "B\u{1eac}T",
        (UiLang::En, "val_off") => "OFF",
        (UiLang::Vi, "val_off") => "T\u{1eae}T",
        (UiLang::En, "val_files") => "Files",
        (UiLang::Vi, "val_files") => "Nhi\u{1ec1}u file",
        (UiLang::En, "val_strip") => "Strip",
        (UiLang::Vi, "val_strip") => "Gh\u{e9}p d\u{1ecd}c",
        (UiLang::En, "btn_reset") => "Reset",
        (UiLang::Vi, "btn_reset") => "M\u{1eb7}c \u{111}\u{1ecb}nh",
        (UiLang::En, "btn_backup") => "Backup",
        (UiLang::Vi, "btn_backup") => "Sao l\u{1b0}u",
        (UiLang::En, "btn_restore") => "Restore",
        (UiLang::Vi, "btn_restore") => "Kh\u{f4}i ph\u{1ee5}c",
        (UiLang::En, "btn_save_apply") => "Save & Apply",
        (UiLang::Vi, "btn_save_apply") => "L\u{1b0}u & \u{c1}p d\u{1ee5}ng",
        (UiLang::En, "ocr_running_title") => "Running Native OCR...",
        (UiLang::Vi, "ocr_running_title") => "\u{110}ang nh\u{1ead}n di\u{1ec7}n ch\u{1eef} OCR...",
        (UiLang::En, "ocr_running_sub") => "Extracting text with Windows OCR Engine",
        (UiLang::Vi, "ocr_running_sub") => "\u{110}ang tr\u{ed}ch xu\u{1ea5}t v\u{103}n b\u{1ea3}n chu\u{1ea9}n Unicode",
        (UiLang::En, "ocr_done_title") => "OCR Text Copied!",
        (UiLang::Vi, "ocr_done_title") => "\u{110}\u{e3} copy v\u{103}n b\u{1ea3}n OCR!",
        (UiLang::En, "ocr_empty_title") => "OCR Notice",
        (UiLang::Vi, "ocr_empty_title") => "Th\u{f4}ng b\u{e1}o OCR",
        (UiLang::En, "ocr_empty_sub") => "No readable text detected in selection",
        (UiLang::Vi, "ocr_empty_sub") => "Kh\u{f4}ng t\u{ec}m th\u{1ea5}y v\u{103}n b\u{1ea3}n r\u{f5} trong v\u{f9}ng ch\u{1ecd}n",
        (UiLang::En, "batch_on_title") => "Batch Multi-Capture ON",
        (UiLang::Vi, "batch_on_title") => "\u{110}\u{e3} b\u{1ead}t Ch\u{1ee5}p nhi\u{1ec1}u h\u{e0}ng lo\u{1ea1}t",
        (UiLang::En, "batch_on_sub") => "Capture Region/Full/Window/Scroll, then Ctrl+V to Paste All",
        (UiLang::Vi, "batch_on_sub") => "Ch\u{1ee5}p v\u{f9}ng/full/c\u{1eed}a s\u{1ed5}/cu\u{1ed9}n r\u{1ed3}i nh\u{1ea5}n Ctrl+V \u{111}\u{1ec3} d\u{e1}n t\u{1ea5}t c\u{1ea3}",
        (UiLang::En, "batch_done_sub") => "Clipboard holds all shots \u{2014} press Ctrl+V to paste",
        (UiLang::Vi, "batch_done_sub") => "Clipboard \u{111}ang gi\u{1eef} to\u{e0}n b\u{1ed9} \u{1ea3}nh \u{2014} nh\u{1ea5}n Ctrl+V \u{111}\u{1ec3} d\u{e1}n",
        (UiLang::En, "scroll_stop") => "Stop & Finish",
        (UiLang::Vi, "scroll_stop") => "D\u{1eeb}ng & Ho\u{e0}n t\u{1ea5}t",
        (UiLang::En, "scroll_save") => "Save PNG",
        (UiLang::Vi, "scroll_save") => "L\u{1b0}u PNG",
        (UiLang::En, "scroll_pin") => "Pin",
        (UiLang::Vi, "scroll_pin") => "Ghim",
        (UiLang::En, "copied_toast") => "Copied to Clipboard",
        (UiLang::Vi, "copied_toast") => "\u{110}\u{e3} ch\u{e9}p v\u{e0}o Clipboard",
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
        assert!(!tr(UiLang::En, "tip_ocr").is_empty());
        assert!(!tr(UiLang::Vi, "tip_ocr").is_empty());
        assert!(!tr(UiLang::En, "tip_copy").contains(concat!(" ", "/", " ")));
        assert!(!tr(UiLang::Vi, "tip_copy").contains(concat!(" ", "/", " ")));
    }
}
