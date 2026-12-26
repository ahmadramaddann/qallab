//! Everything Qallap says, in Arabic and English.

use qallap_core::engine::{Hotkey, Options};
use qallap_core::gesture::{Trigger, selection_keys};
use qallap_core::keys::Modifier;
use qallap_core::settings::Language;
use qallap_core::shortcuts_doc::Refusal;

use crate::help::Feature;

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
        Item::About => ("حول البرنامج", "About"),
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
    ShortcutsTab,
    HowToTab,
    KeysTab,
    KeysWord,
    KeysSelection,
    KeysAuto,
    Suggestions,
    OpenIssues,
    CopyMail,
    Copied,
    KeysOwn,
    KeysUse,
    KeysClash,
    KeysSame,
    KeysTyping,
    AboutTab,
    StickyWarning,
    StickyIsOff,
    StickyTurnOff,
    StickyTurnOn,
    OtherLanguage,
}

#[cfg(test)]
const TEXTS: [Text; 36] = [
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
    Text::ShortcutsTab,
    Text::HowToTab,
    Text::KeysTab,
    Text::KeysWord,
    Text::KeysSelection,
    Text::KeysAuto,
    Text::Suggestions,
    Text::OpenIssues,
    Text::CopyMail,
    Text::Copied,
    Text::KeysOwn,
    Text::KeysUse,
    Text::KeysClash,
    Text::KeysSame,
    Text::KeysTyping,
    Text::AboutTab,
    Text::StickyWarning,
    Text::StickyIsOff,
    Text::StickyTurnOff,
    Text::StickyTurnOn,
    Text::OtherLanguage,
];

pub fn say(text: Text, lang: Lang) -> &'static str {
    let (arabic, english) = match text {
        Text::YouType => ("تكتب", "You type"),
        Text::YouGet => ("فيظهر", "You get"),
        Text::Name => ("الاختصار (ثم مسافة)", "Shortcut (then Space)"),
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
        Text::ShortcutsTab => ("اختصاراتي", "Shortcuts"),
        Text::HowToTab => ("كيف أستعمله", "How to use"),
        Text::AboutTab => ("حول البرنامج", "About"),
        Text::KeysTab => ("المفاتيح", "Keys"),
        Text::KeysWord => ("إصلاح الكلمة الأخيرة", "Fix the last word"),
        Text::KeysSelection => ("تحويل النص المحدد", "Convert selected text"),
        Text::KeysAuto => ("تلقائي", "Automatic"),
        Text::Suggestions => ("اقتراحات…", "Suggestions…"),
        Text::OpenIssues => ("افتح صفحة الملاحظات", "Open the feedback page"),
        Text::CopyMail => ("انسخ البريد", "Copy the address"),
        Text::Copied => ("نُسخ البريد", "Address copied"),
        Text::KeysOwn => ("تركيبة أختارها…", "My own combination…"),
        Text::KeysUse => ("استعملها", "Use it"),
        Text::KeysClash => (
            "هذه التركيبة مستعملة للإيقاف أو اللصق.",
            "That combination already pauses or pastes.",
        ),
        Text::KeysSame => (
            "هذه مفاتيح الحركة الأخرى.",
            "Those are the other gesture's keys.",
        ),
        Text::KeysTyping => (
            "اضغط في الخانة تركيبة فيها Ctrl أو Alt، أو مفتاح F.",
            "Press in the box a combination with Ctrl or Alt, or an F key.",
        ),
        Text::StickyWarning => (
            "ضغط Shift خمس مرات يفتح نافذة «المفاتيح الثابتة» في ويندوز.",
            "Pressing Shift five times opens the Sticky Keys question in Windows.",
        ),
        Text::StickyIsOff => (
            "أُوقف اختصار Shift في ويندوز.",
            "The Shift shortcut in Windows is off.",
        ),
        Text::StickyTurnOff => (
            "أوقف اختصار Shift في ويندوز",
            "Turn off the Shift shortcut in Windows",
        ),
        Text::StickyTurnOn => ("أعد اختصار Shift", "Turn the Shift shortcut back on"),
        // The button names the language it switches to.
        Text::OtherLanguage => ("English", "العربية"),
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
        Refusal::EmptyName => pick("اكتب الاختصار.", "Type the shortcut."),
        Refusal::BadName(name) if arabic => {
            format!("«{name}»: الاختصار بلا مسافات ولا = ولا يبدأ بـ #.")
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

/// The name printed on a key, by its scan code.
pub fn key_name(scan: u16) -> String {
    const ROWS: [(&str, u16); 4] = [
        ("1234567890", 0x02),
        ("QWERTYUIOP", 0x10),
        ("ASDFGHJKL", 0x1E),
        ("ZXCVBNM", 0x2C),
    ];
    match scan {
        0x1C => "Enter".to_owned(),
        0x45 => "Pause".to_owned(),
        0x46 => "Scroll Lock".to_owned(),
        0x57 => "F11".to_owned(),
        0x58 => "F12".to_owned(),
        0x3B..=0x44 => format!("F{}", scan - 0x3A),
        _ => ROWS
            .iter()
            .find_map(|&(row, first)| row.chars().nth(usize::from(scan.checked_sub(first)?)))
            .map_or_else(|| "?".to_owned(), String::from),
    }
}

pub fn combination(key: Hotkey) -> String {
    let mut parts = Vec::new();
    for (held, name) in [(key.ctrl, "Ctrl"), (key.alt, "Alt"), (key.shift, "Shift")] {
        if held {
            parts.push(name.to_owned());
        }
    }
    // Ctrl + Shift is the usual way round.
    if key.ctrl && key.shift && !key.alt {
        parts = vec!["Ctrl".to_owned(), "Shift".to_owned()];
    }
    parts.push(key_name(key.scan));
    parts.join(" + ")
}

/// How one gesture is made.
fn gesture_words(trigger: Trigger, lang: Lang) -> String {
    let arabic = lang == Lang::Arabic;
    let twice = |key: &str| {
        if arabic {
            format!("اضغط {key} مرتين")
        } else {
            format!("press {key} twice")
        }
    };
    let once = |keys: String| {
        if arabic {
            format!("اضغط {keys}")
        } else {
            format!("press {keys}")
        }
    };
    let together = |keys: &str| {
        if arabic {
            format!("اضغط {keys} معًا ثم ارفعهما")
        } else {
            format!("press {keys} together and let go")
        }
    };
    match trigger {
        Trigger::DoubleShift => twice("Shift"),
        Trigger::DoubleCtrl => twice("Ctrl"),
        Trigger::CtrlShift => together("Ctrl + Shift"),
        Trigger::AltShift => together("Alt + Shift"),
        Trigger::Key(scan) => once(key_name(scan)),
        Trigger::Combo(key) => once(combination(key)),
    }
}

/// How the gestures are made: fix the last word, and convert a selection.
fn gestures(options: &Options, lang: Lang) -> (String, String) {
    let fix = gesture_words(options.trigger, lang);
    let (keys, held) = selection_keys(options.trigger, options.selection);
    let select = gesture_words(keys, lang);
    let select = match held {
        Some(Modifier::Shift) => format!("Shift + {select}"),
        Some(_) => format!("Ctrl + {select}"),
        None => select,
    };
    (fix, select)
}

/// Above the box to try things in.
pub fn try_label(options: &Options, lang: Lang) -> String {
    let (fix, _) = gestures(options, lang);
    match lang {
        Lang::Arabic => format!("جرّب هنا: اكتب lvpfh ثم {fix}"),
        Lang::English => format!("Try here: type lvpfh, then {fix}"),
    }
}

/// The name on a feature's tab.
pub fn feature_title(feature: Feature, lang: Lang) -> &'static str {
    let (arabic, english) = match feature {
        Feature::FixWord => ("إصلاح الكلمة", "Fix a word"),
        Feature::Selection => ("النص المحدد", "Selection"),
        Feature::Shortcuts => ("الاختصارات", "Shortcuts"),
        Feature::Paste => ("اللصق", "Paste"),
        Feature::Pause => ("الإيقاف", "Pause"),
    };
    match lang {
        Lang::Arabic => arabic,
        Lang::English => english,
    }
}

/// The few lines under a feature's picture, naming the keys that are in use.
pub fn help_lines(feature: Feature, options: &Options, lang: Lang) -> Vec<String> {
    let arabic = lang == Lang::Arabic;
    let (fix, select) = gestures(options, lang);
    let pause = combination(options.pause);
    match (feature, arabic) {
        (Feature::FixWord, true) => vec![
            format!("كتبت بلغة وأنت تريد الأخرى؟ {fix} فتنقلب الكلمة وتتبدّل اللغة."),
            "للتراجع أعد الحركة فورًا.".to_owned(),
            "افعلها بعد الكتابة مباشرة: النقر والأسهم وEnter تُنسي البرنامج الكلمة.".to_owned(),
        ],
        (Feature::FixWord, false) => vec![
            format!(
                "Typed in the wrong language? {}: the word is rewritten and the layout \
                 switches.",
                capital(&fix)
            ),
            "To undo, do it again at once.".to_owned(),
            "Do it straight after typing: a click, the arrows or Enter forget the word.".to_owned(),
        ],
        (Feature::Selection, true) => vec![
            format!("حدّد النص ثم {select}."),
            "مثال: hgsghl ugd;l يصير «السلام عليكم».".to_owned(),
        ],
        (Feature::Selection, false) => vec![
            format!("Select the text, then {select}."),
            "Example: hgsghl ugd;l becomes السلام عليكم.".to_owned(),
        ],
        (Feature::Shortcuts, true) => vec![
            "ابدأ الاختصار دائمًا بعلامة =، فدونها لا يظهر شيء.".to_owned(),
            "اكتب \u{200E}=d ثم مسافة فيظهر تاريخ اليوم.".to_owned(),
            format!("لم ترد ذلك؟ {fix} فورًا فيعود ما كتبت."),
            "أضف اختصاراتك من «اختصاراتي»، و{date} و{time} تاريخ اليوم والساعة.".to_owned(),
        ],
        (Feature::Shortcuts, false) => vec![
            "Start a shortcut with = every time: without it nothing appears.".to_owned(),
            "Type =d then Space, and today's date appears.".to_owned(),
            format!("Not wanted? At once, {fix}, and what you typed comes back."),
            "Add your own on the Shortcuts tab; {date} and {time} are today's date and time."
                .to_owned(),
        ],
        (Feature::Paste, arabic) => {
            let cycle = combination(options.paste.cycle);
            let add = combination(options.paste.add);
            let add_line = combination(options.paste.add_line);
            let kept = options.clips_max;
            if arabic {
                vec![
                    format!(
                        "وأنت ممسك بـ Ctrl وAlt: {cycle} يلصق آخر ما نسخت، وإعادته تأتي بالأقدم."
                    ),
                    format!("{add}: يضيف الأقدم، و{add_line}: في سطر جديد."),
                    format!("وEsc وأنت ممسك يمحوه. يُحفظ آخر {kept} نصًا في الذاكرة فقط."),
                ]
            } else {
                vec![
                    format!(
                        "Hold Ctrl and Alt: {cycle} pastes the latest copy, again an older one."
                    ),
                    format!("{add} adds an older one; {add_line} on a new line."),
                    format!(
                        "Still holding, Esc removes it. The last {kept} texts stay in memory only."
                    ),
                ]
            }
        }
        (Feature::Pause, true) => vec![
            format!("الإيقاف أو الاستئناف: {pause}، أو من قائمة الأيقونة."),
            "الأيقونة: ق للعربية وQ للإنجليزية، ورمادية عند الإيقاف.".to_owned(),
            "لا يعمل في كلمات المرور ولا نوافذ المدير. أوقفه قبل كلمة سر في نافذة الأوامر.".to_owned(),
        ],
        (Feature::Pause, false) => vec![
            format!("Pause or resume: {pause}, or from the icon's menu."),
            "The icon shows ق for Arabic, Q for English, and is grey when paused.".to_owned(),
            "Not in password fields or admin windows. Pause before a password in a terminal."
                .to_owned(),
        ],
    }
}

/// The first letter in upper case, to start a sentence with.
fn capital(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

/// Whether the menu has this item. `history` says whether copies are kept.
pub fn shown(item: Item, history: bool) -> bool {
    history || item != Item::ClearHistory
}

/// The text under the tray icon. `bad_lines` are settings lines not understood;
/// `unreadable` is the settings file as a whole.
pub fn tooltip(
    lang: Lang,
    conversion_on: bool,
    paused: bool,
    bad_lines: &[usize],
    unreadable: bool,
) -> String {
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
    if unreadable {
        text.push_str(if arabic {
            "\nsettings.ini: تعذّرت قراءته"
        } else {
            "\nsettings.ini cannot be read"
        });
    } else if !bad_lines.is_empty() {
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

/// Where to write to about the program.
pub const MAIL: &str = "qallap.app@gmail.com";

pub fn about(lang: Lang) -> String {
    let version = env!("CARGO_PKG_VERSION");
    let repository = env!("CARGO_PKG_REPOSITORY");
    match lang {
        Lang::Arabic => format!(
            "{NAME}\nالإصدار {version}\n\nبرنامج حر برخصة MIT، لا يتصل بأي شبكة.\n\
             يستفيد من منطق gswitch (© 2025 arumata).\n\nللتواصل: {MAIL}\n{repository}"
        ),
        Lang::English => format!(
            "{NAME}\nVersion {version}\n\nFree software under the MIT licence. It uses no network.\n\
             Builds on logic from gswitch (© 2025 arumata).\n\nContact: {MAIL}\n{repository}"
        ),
    }
}

#[cfg(test)]
mod tests {
    use qallap_core::settings::{Language, parse_settings};

    use super::*;
    use crate::help::features;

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
    fn the_try_box_names_the_gesture_in_use() {
        let (f5, _) = parse_settings("trigger = f5");
        for lang in [Lang::Arabic, Lang::English] {
            let usual = try_label(&Options::default(), lang);
            assert!(
                usual.contains("lvpfh") && usual.contains("Shift"),
                "{usual}"
            );
            let other = try_label(&f5.options, lang);
            assert!(other.contains("F5") && !other.contains("Shift"), "{other}");
        }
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
            let plain = tooltip(lang, true, false, &[], false);
            assert_eq!(plain, "قلّاب Qallap — يقلب الخطأ صح!");
            let off = tooltip(
                lang,
                false,
                true,
                &[3, 7, 9, 11, 13, 15, 17, 19, 21, 23, 25],
                false,
            );
            assert!(off.len() > plain.len());
            // The notification area keeps 127 UTF-16 units.
            assert!(off.encode_utf16().count() <= 127, "{off}");
            let unread = tooltip(lang, false, true, &[], true);
            assert!(unread.contains("settings.ini"), "{unread}");
            assert!(unread.encode_utf16().count() <= 127, "{unread}");
        }
    }

    #[test]
    fn about_has_a_tab_and_a_menu_item_of_the_same_name() {
        for lang in [Lang::Arabic, Lang::English] {
            assert_eq!(label(Item::About, lang), say(Text::AboutTab, lang));
        }
        assert_eq!(say(Text::AboutTab, Lang::Arabic), "حول البرنامج");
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
                MAIL,
                env!("CARGO_PKG_VERSION"),
            ] {
                assert!(text.contains(part), "{part}");
            }
        }
    }

    #[test]
    fn the_shortcuts_tab_warns_first_to_start_with_an_equals_sign() {
        for (lang, start) in [(Lang::Arabic, "ابدأ"), (Lang::English, "Start")] {
            let lines = help_lines(Feature::Shortcuts, &Options::default(), lang);
            assert!(
                lines[0].starts_with(start) && lines[0].contains('='),
                "{lines:?}"
            );
        }
    }

    #[test]
    fn each_feature_has_few_lines_in_both_languages() {
        for feature in features(&Options::default()) {
            let arabic = help_lines(feature, &Options::default(), Lang::Arabic);
            let english = help_lines(feature, &Options::default(), Lang::English);
            // The shortcuts tab has the warning about `=` besides.
            let most = if feature == Feature::Shortcuts { 4 } else { 3 };
            assert!((1..=most).contains(&arabic.len()), "{feature:?}");
            assert_eq!(arabic.len(), english.len(), "{feature:?}");
            assert_ne!(arabic, english, "{feature:?}");
            assert_ne!(
                feature_title(feature, Lang::Arabic),
                feature_title(feature, Lang::English)
            );
        }
    }

    #[test]
    fn lines_name_the_keys_in_use() {
        let (settings, bad) = parse_settings("trigger = f5\npause-hotkey = ctrl+alt+p");
        assert!(bad.is_empty());
        let paste = help_lines(Feature::Paste, &Options::default(), Lang::English).join("\n");
        for key in [
            "Ctrl + Alt + V",
            "Ctrl + Alt + Shift + V",
            "Ctrl + Alt + Shift + Enter",
            "Esc",
        ] {
            assert!(paste.contains(key), "{key}: {paste}");
        }
        for lang in [Lang::Arabic, Lang::English] {
            let lines = |feature| help_lines(feature, &settings.options, lang).join("\n");
            let fix = lines(Feature::FixWord);
            assert!(fix.contains("F5") && !fix.contains("Shift"), "{fix}");
            assert!(lines(Feature::Selection).contains("Ctrl + "));
            assert!(lines(Feature::Pause).contains("Ctrl + Alt + P"));
        }
    }

    #[test]
    fn an_equals_sign_in_an_arabic_line_stays_before_the_name() {
        let lines = help_lines(Feature::Shortcuts, &Options::default(), Lang::Arabic);
        for line in &lines {
            assert_eq!(
                line.matches("=d").count(),
                line.matches("\u{200E}=d").count(),
                "{line}"
            );
        }
        assert!(lines.join(" ").contains("\u{200E}=d"));
    }

    #[test]
    fn paste_lines_say_to_keep_the_modifiers_held() {
        for (lang, held) in [(Lang::Arabic, "ممسك"), (Lang::English, "old")] {
            let lines = help_lines(Feature::Paste, &Options::default(), lang);
            // Both for pasting an older copy and for Esc.
            let says = |line: &str| line.to_lowercase().replace("older", "").contains(held);
            assert!(says(&lines[0]), "{lines:?}");
            assert!(says(&lines[2]) && lines[2].contains("Esc"), "{lines:?}");
        }
    }

    #[test]
    fn lines_keep_the_warnings() {
        let lines = |feature| help_lines(feature, &Options::default(), Lang::English).join("\n");
        assert!(lines(Feature::Pause).contains("password"));
        assert!(lines(Feature::FixWord).contains("click"));
    }
}
