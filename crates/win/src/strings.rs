//! Everything Qallap says, in Arabic and English.

use qallap_core::settings::Language;
use qallap_core::shortcuts_doc::Refusal;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Arabic,
    English,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Item {
    Pause,
    ClearHistory,
    Shortcuts,
    HowTo,
    EditSettings,
    StartWithWindows,
    About,
    Exit,
}

/// The menu, top to bottom.
pub const ITEMS: [Item; 8] = [
    Item::Pause,
    Item::ClearHistory,
    Item::Shortcuts,
    Item::HowTo,
    Item::EditSettings,
    Item::StartWithWindows,
    Item::About,
    Item::Exit,
];

const NAME: &str = "قلّاب Qallap — يقلب الخطأ صح!";

/// Shown when 0.1.0 is still running, before any setting is read.
pub const CLOSE_THE_OLD_ONE: &str = "أغلق البرنامج القديم Qallab من أيقونته، ثم شغّل قلّاب من جديد.\n\n\
    Close the old Qallab from its tray icon, then start Qallap again.";

/// `ui_language` is the Windows language id of the user interface.
pub fn lang(setting: Language, ui_language: u16) -> Lang {
    match setting {
        Language::Arabic => Lang::Arabic,
        Language::English => Lang::English,
        Language::Auto if ui_language & 0x3FF == 0x01 => Lang::Arabic,
        Language::Auto => Lang::English,
    }
}

pub fn label(item: Item, lang: Lang) -> &'static str {
    let (arabic, english) = match item {
        Item::Pause => ("إيقاف مؤقت", "Pause"),
        Item::ClearHistory => ("مسح سجل اللصق", "Clear paste history"),
        Item::Shortcuts => ("اختصاراتي", "Shortcuts"),
        Item::HowTo => ("كيف أستعمله", "How to use"),
        Item::EditSettings => ("تعديل الإعدادات", "Edit settings"),
        Item::StartWithWindows => ("التشغيل مع ويندوز", "Start with Windows"),
        Item::About => ("حول", "About"),
        Item::Exit => ("خروج", "Exit"),
    };
    match lang {
        Lang::Arabic => arabic,
        Lang::English => english,
    }
}

/// The window's title.
pub fn window_title(lang: Lang) -> &'static str {
    match lang {
        Lang::Arabic => "قلّاب Qallap",
        Lang::English => "Qallap قلّاب",
    }
}

/// Above the box to try things in.
pub fn try_label(lang: Lang) -> &'static str {
    match lang {
        Lang::Arabic => "جرّب هنا: اكتب lvpfh ثم اضغط Shift مرتين",
        Lang::English => "Try here: type lvpfh, then press Shift twice",
    }
}

/// The words inside the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Text {
    YouType,
    YouGet,
    Name,
    Output,
    InsertDate,
    InsertTime,
    Add,
    SaveChange,
    Delete,
    ConfirmDelete,
    ChooseRow,
    Unreadable,
    Changed,
    NotSaved,
    Saved,
}

#[cfg(test)]
const TEXTS: [Text; 15] = [
    Text::YouType,
    Text::YouGet,
    Text::Name,
    Text::Output,
    Text::InsertDate,
    Text::InsertTime,
    Text::Add,
    Text::SaveChange,
    Text::Delete,
    Text::ConfirmDelete,
    Text::ChooseRow,
    Text::Unreadable,
    Text::Changed,
    Text::NotSaved,
    Text::Saved,
];

pub fn say(text: Text, lang: Lang) -> &'static str {
    let (arabic, english) = match text {
        Text::YouType => ("تكتب", "You type"),
        Text::YouGet => ("فيظهر", "You get"),
        Text::Name => ("الاسم (ثم مسافة)", "Name (then Space)"),
        Text::Output => ("النص الذي يظهر", "Text that appears"),
        Text::InsertDate => ("أدرج التاريخ", "Insert date"),
        Text::InsertTime => ("أدرج الوقت", "Insert time"),
        Text::Add => ("أضف", "Add"),
        Text::SaveChange => ("احفظ التعديل", "Save change"),
        Text::Delete => ("احذف", "Delete"),
        Text::ConfirmDelete => ("أتحذف هذا الاختصار؟", "Delete this shortcut?"),
        Text::ChooseRow => ("اختر سطرًا من الجدول أولًا.", "Choose a row first."),
        Text::Unreadable => (
            "تعذّرت قراءة shortcuts.txt، فلن نغيّره.",
            "shortcuts.txt cannot be read, so it is left alone.",
        ),
        Text::Changed => (
            "تغيّر الملف خارج البرنامج فأُعيد تحميله. أعد المحاولة.",
            "The file changed outside Qallap and was reloaded. Try again.",
        ),
        Text::NotSaved => ("تعذّر الحفظ.", "Could not save."),
        Text::Saved => ("حُفظ.", "Saved."),
    };
    match lang {
        Lang::Arabic => arabic,
        Lang::English => english,
    }
}

/// Why a shortcut was not added or changed.
pub fn refusal(why: &Refusal, lang: Lang) -> String {
    let arabic = lang == Lang::Arabic;
    let pick = |ar: &str, en: &str| if arabic { ar } else { en }.to_owned();
    match why {
        Refusal::EmptyName => pick("اكتب اسمًا للاختصار.", "Give the shortcut a name."),
        Refusal::BadName(name) if arabic => {
            format!("«{name}»: الاسم بلا مسافات ولا = ولا يبدأ بـ #.")
        }
        Refusal::BadName(name) => format!("\"{name}\": no spaces or =, and no # at the start."),
        Refusal::Taken(name) if arabic => format!("«{name}» مستعمل في اختصار آخر."),
        Refusal::Taken(name) => format!("\"{name}\" is already used by another shortcut."),
        Refusal::EmptyText => pick("اكتب النص الذي يظهر.", "Give the text that should appear."),
        Refusal::LineBreak => pick("النص سطر واحد.", "The text must be one line."),
        Refusal::TooLong => pick(
            "النص أطول من 1000 حرف.",
            "The text is over 1000 characters.",
        ),
        Refusal::NoSuchLine => pick("لم يعد هذا السطر موجودًا.", "That row is no longer there."),
    }
}

/// Whether the menu has this item. `history` says whether copies are kept.
pub fn shown(item: Item, history: bool) -> bool {
    history || item != Item::ClearHistory
}

/// The text under the tray icon. `bad_lines` are settings lines not understood.
pub fn tooltip(lang: Lang, conversion_on: bool, paused: bool, bad_lines: &[usize]) -> String {
    let arabic = lang == Lang::Arabic;
    let mut text = NAME.to_owned();
    if paused {
        text.push_str(if arabic {
            "\nموقوف مؤقتًا"
        } else {
            "\nPaused"
        });
    }
    if !conversion_on {
        text.push_str(if arabic {
            "\nالتحويل متوقف: يلزم تخطيطان"
        } else {
            "\nConversion off: two layouts needed"
        });
    }
    if !bad_lines.is_empty() {
        let shown: Vec<String> = bad_lines.iter().take(3).map(usize::to_string).collect();
        let more = if bad_lines.len() > 3 { ", …" } else { "" };
        text.push_str(if arabic {
            "\nsettings.ini: أسطر غير مفهومة "
        } else {
            "\nsettings.ini: check line "
        });
        text.push_str(&shown.join(", "));
        text.push_str(more);
    }
    text
}

pub fn about(lang: Lang) -> String {
    let version = env!("CARGO_PKG_VERSION");
    let repository = env!("CARGO_PKG_REPOSITORY");
    match lang {
        Lang::Arabic => format!(
            "{NAME}\nالإصدار {version}\n\nبرنامج حر برخصة MIT، لا يتصل بأي شبكة.\n\
             يستفيد من منطق gswitch (© 2025 arumata).\n\n{repository}"
        ),
        Lang::English => format!(
            "{NAME}\nVersion {version}\n\nFree software under the MIT licence. It uses no network.\n\
             Builds on logic from gswitch (© 2025 arumata).\n\n{repository}"
        ),
    }
}

#[cfg(test)]
mod tests {
    use qallap_core::settings::Language;

    use super::*;

    #[test]
    fn every_menu_item_has_both_languages() {
        for item in ITEMS {
            for lang in [Lang::Arabic, Lang::English] {
                assert!(!label(item, lang).is_empty(), "{item:?} {lang:?}");
            }
            assert_ne!(label(item, Lang::Arabic), label(item, Lang::English));
        }
    }

    #[test]
    fn clearing_the_history_is_offered_only_when_there_is_one() {
        assert!(shown(Item::ClearHistory, true));
        assert!(!shown(Item::ClearHistory, false));
        assert!(shown(Item::Pause, false));
        assert!(ITEMS.contains(&Item::ClearHistory));
        assert_eq!(label(Item::ClearHistory, Lang::Arabic), "مسح سجل اللصق");
        assert_eq!(
            label(Item::ClearHistory, Lang::English),
            "Clear paste history"
        );
    }

    #[test]
    fn the_menu_opens_the_window_instead_of_notepad() {
        assert!(ITEMS.contains(&Item::Shortcuts));
        assert!(ITEMS.contains(&Item::HowTo));
        assert_eq!(label(Item::Shortcuts, Lang::Arabic), "اختصاراتي");
        assert_eq!(label(Item::Shortcuts, Lang::English), "Shortcuts");
        assert_eq!(label(Item::HowTo, Lang::Arabic), "كيف أستعمله");
        assert_eq!(label(Item::HowTo, Lang::English), "How to use");
    }

    #[test]
    fn the_try_box_says_what_to_try_in_both_languages() {
        for lang in [Lang::Arabic, Lang::English] {
            assert!(try_label(lang).contains("lvpfh"), "{lang:?}");
            assert!(try_label(lang).contains("Shift"), "{lang:?}");
        }
        assert_ne!(try_label(Lang::Arabic), try_label(Lang::English));
    }

    #[test]
    fn every_window_text_has_both_languages() {
        for text in TEXTS {
            let (arabic, english) = (say(text, Lang::Arabic), say(text, Lang::English));
            assert!(!arabic.is_empty() && !english.is_empty(), "{text:?}");
            assert_ne!(arabic, english, "{text:?}");
        }
    }

    #[test]
    fn every_refusal_is_said_in_both_languages() {
        let all = [
            Refusal::EmptyName,
            Refusal::BadName("x".into()),
            Refusal::Taken("x".into()),
            Refusal::EmptyText,
            Refusal::LineBreak,
            Refusal::TooLong,
            Refusal::NoSuchLine,
        ];
        for why in &all {
            let arabic = refusal(why, Lang::Arabic);
            let english = refusal(why, Lang::English);
            assert!(!arabic.is_empty() && !english.is_empty(), "{why:?}");
            assert_ne!(arabic, english, "{why:?}");
        }
        for lang in [Lang::Arabic, Lang::English] {
            assert!(refusal(&Refusal::Taken("jz".into()), lang).contains("jz"));
        }
    }

    #[test]
    fn the_language_follows_windows_unless_set() {
        assert_eq!(lang(Language::Auto, 0x0401), Lang::Arabic);
        assert_eq!(lang(Language::Auto, 0x3801), Lang::Arabic);
        assert_eq!(lang(Language::Auto, 0x0409), Lang::English);
        assert_eq!(lang(Language::English, 0x0401), Lang::English);
        assert_eq!(lang(Language::Arabic, 0x0409), Lang::Arabic);
    }

    #[test]
    fn the_tooltip_says_what_is_wrong_and_fits() {
        for lang in [Lang::Arabic, Lang::English] {
            let plain = tooltip(lang, true, false, &[]);
            assert_eq!(plain, "قلّاب Qallap — يقلب الخطأ صح!");
            let off = tooltip(
                lang,
                false,
                true,
                &[3, 7, 9, 11, 13, 15, 17, 19, 21, 23, 25],
            );
            assert!(off.len() > plain.len());
            // The notification area keeps 127 UTF-16 units.
            assert!(off.encode_utf16().count() <= 127, "{off}");
        }
    }

    #[test]
    fn about_names_the_licence_and_gswitch() {
        for lang in [Lang::Arabic, Lang::English] {
            let text = about(lang);
            for part in [
                "MIT",
                "gswitch",
                "arumata",
                "github.com",
                env!("CARGO_PKG_VERSION"),
            ] {
                assert!(text.contains(part), "{part}");
            }
        }
    }
}
