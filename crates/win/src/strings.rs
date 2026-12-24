//! Everything Qallap says, in Arabic and English.

use qallap_core::engine::{Hotkey, Options};
use qallap_core::gesture::Trigger;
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
    OtherLanguage,
}

#[cfg(test)]
const TEXTS: [Text; 18] = [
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
    Text::OtherLanguage,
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
        Text::ShortcutsTab => ("اختصاراتي", "Shortcuts"),
        Text::HowToTab => ("كيف أستعمله", "How to use"),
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

fn combination(key: Hotkey) -> String {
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

/// How the gestures are made with the trigger in use: fix the last word, and
/// convert a selection.
fn gestures(trigger: Trigger, lang: Lang) -> (String, String) {
    let arabic = lang == Lang::Arabic;
    let twice = |key: &str| {
        if arabic {
            format!("اضغط {key} مرتين")
        } else {
            format!("press {key} twice")
        }
    };
    match trigger {
        Trigger::DoubleShift => (twice("Shift"), format!("Ctrl + {}", twice("Shift"))),
        Trigger::DoubleCtrl => (twice("Ctrl"), format!("Shift + {}", twice("Ctrl"))),
        Trigger::Key(scan) => {
            let key = key_name(scan);
            let once = if arabic {
                format!("اضغط {key}")
            } else {
                format!("press {key}")
            };
            (once.clone(), format!("Ctrl + {once}"))
        }
    }
}

/// Above the box to try things in.
pub fn try_label(options: &Options, lang: Lang) -> String {
    let (fix, _) = gestures(options.trigger, lang);
    match lang {
        Lang::Arabic => format!("جرّب هنا: اكتب lvpfh ثم {fix}"),
        Lang::English => format!("Try here: type lvpfh, then {fix}"),
    }
}

/// The "How to use" page, line by line, naming the keys that are in use.
pub fn how_to(options: &Options, lang: Lang) -> Vec<String> {
    let arabic = lang == Lang::Arabic;
    let (fix, select) = gestures(options.trigger, lang);
    let pause = combination(options.pause);
    let mut lines: Vec<String> = Vec::new();
    let mut section = |title: &str, body: &[String]| {
        if !lines.is_empty() {
            lines.push(String::new());
        }
        lines.push(format!("■ {title}"));
        lines.extend(body.iter().map(|line| format!("• {line}")));
    };
    if arabic {
        section(
            "إصلاح آخر كلمة",
            &[
                format!("كتبت واللغة إنجليزية lvpfh وأنت تريد «مرحبا»؟ {fix} فتنقلب وتتبدّل اللغة."),
                format!("وبالعكس: كتبت واللغة عربية فظهر «اثممخ» بدل hello؟ {fix}."),
                "إن أردت التراجع فأعد الحركة فورًا.".to_owned(),
                "افعلها بعد الكتابة مباشرة: النقر والأسهم وEnter تُنسي البرنامج الكلمة.".to_owned(),
            ],
        );
        section(
            "تحويل نص محدد",
            &[
                format!("حدّد النص ثم {select}."),
                "مثال: حدّد hgsghl ugd;l فيصير «السلام عليكم».".to_owned(),
            ],
        );
        section(
            "الاختصارات",
            &[
                "اكتب =d ثم مسافة فيظهر تاريخ اليوم.".to_owned(),
                format!("وإن لم ترد ذلك: {fix} فورًا فيعود ما كتبت."),
                "أضف من تبويب «اختصاراتي»: الاسم sig، والنص «مع خالص التحية»، ثم «أضف». \
                 بعدها اكتب =sig ثم مسافة."
                    .to_owned(),
                "لتعديل اختصار أو حذفه: اختر سطره في الجدول. وللاختصار أكثر من اسم تفصلها فاصلة."
                    .to_owned(),
                "{date} تاريخ اليوم و{time} الساعة، ضعهما داخل أي نص. النص سطر واحد.".to_owned(),
                "يعمل الاسم بأي لغة كانت لوحة المفاتيح.".to_owned(),
            ],
        );
    } else {
        section(
            "Fix the last word",
            &[
                format!(
                    "Typed lvpfh with the layout on English, but meant مرحبا? {}. The word \
                     is rewritten and the layout switches.",
                    capital(&fix)
                ),
                format!(
                    "The other way: you see اثممخ instead of hello? {}.",
                    capital(&fix)
                ),
                "To undo, do it again at once.".to_owned(),
                "Do it straight after typing: a click, the arrows or Enter make Qallap forget \
                 the word."
                    .to_owned(),
            ],
        );
        section(
            "Convert selected text",
            &[
                format!("Select the text, then {select}."),
                "Example: select hgsghl ugd;l and it becomes السلام عليكم.".to_owned(),
            ],
        );
        section(
            "Shortcuts",
            &[
                "Type =d then Space, and today's date appears.".to_owned(),
                format!("Not what you wanted? At once, {fix}, and what you typed comes back."),
                "Add one on the Shortcuts tab: name sig, text \"Kind regards\", then Add. Now \
                 type =sig and Space."
                    .to_owned(),
                "To change or delete one, choose its row in the table. One shortcut may have \
                 several names, separated by commas."
                    .to_owned(),
                "{date} is today's date and {time} the time; put them in any text. A text is one \
                 line."
                    .to_owned(),
                "A name works whichever layout the keyboard is on.".to_owned(),
            ],
        );
    }
    if options.clips_max > 0 {
        let cycle = combination(options.paste.cycle);
        let add = combination(options.paste.add);
        let add_line = combination(options.paste.add_line);
        let kept = options.clips_max;
        if arabic {
            section(
                "لصق ما نسخته سابقًا",
                &[
                    "مثال: انسخ الاسم، ثم الرقم، ثم العنوان. وانتقل إلى الخانة المطلوبة.".to_owned(),
                    format!(
                        "{cycle}: يلصق آخر ما نسخت (العنوان). أعدها وأنت ممسك بـ Ctrl وAlt فيحلّ الأقدم (الرقم)."
                    ),
                    format!("{add}: يضيف الأقدم بعد الملصق، و{add_line}: يضيفه في سطر جديد."),
                    "Esc مع بقاء Ctrl وAlt: يمحو ما لصقته في هذه المرة.".to_owned(),
                    format!("يُحفظ آخر {kept} نصًا في الذاكرة فقط، ويزول بإغلاق البرنامج."),
                ],
            );
        } else {
            section(
                "Paste earlier copies",
                &[
                    "Example: copy a name, then a number, then an address. Go to the field."
                        .to_owned(),
                    format!(
                        "{cycle} pastes the latest copy (the address). Press again, still holding Ctrl and Alt, for the older one (the number)."
                    ),
                    format!("{add} adds an older copy after it; {add_line} adds it on a new line."),
                    "Esc with Ctrl and Alt still held removes what this round pasted.".to_owned(),
                    format!(
                        "The last {kept} texts are kept in memory only, gone when Qallap closes."
                    ),
                ],
            );
        }
    }
    if arabic {
        section(
            "الإيقاف والأيقونة",
            &[
                format!("الإيقاف المؤقت أو الاستئناف: {pause}، أو من قائمة الأيقونة."),
                "الأيقونة: ق حين تكتب بالعربية، وQ بالإنجليزية، ورمادية عند الإيقاف.".to_owned(),
                "النقر الأيسر يفتح هذه النافذة، والأيمن يفتح القائمة وفيها «التشغيل مع ويندوز»."
                    .to_owned(),
                "لا يعمل في حقول كلمات المرور ولا في نوافذ المدير. أوقفه قبل كتابة كلمة سر في \
                 نافذة الأوامر."
                    .to_owned(),
            ],
        );
    } else {
        section(
            "Pause and the icon",
            &[
                format!("Pause or resume: {pause}, or from the icon's menu."),
                "The icon shows ق while you type Arabic, Q for English, and is grey when paused."
                    .to_owned(),
                "Left click opens this window; right click opens the menu, with \"Start with \
                 Windows\"."
                    .to_owned(),
                "It does nothing in password fields or administrator windows. Pause it before \
                 typing a password in a terminal."
                    .to_owned(),
            ],
        );
    }
    lines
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
    let (fix, select) = gestures(options.trigger, lang);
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
            "اكتب =d ثم مسافة فيظهر تاريخ اليوم.".to_owned(),
            format!("لم ترد ذلك؟ {fix} فورًا فيعود ما كتبت."),
            "أضف اختصاراتك من «اختصاراتي»، و{date} و{time} تاريخ اليوم والساعة.".to_owned(),
        ],
        (Feature::Shortcuts, false) => vec![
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
                    format!("{cycle}: يلصق آخر ما نسخت، أعدها فيحلّ الأقدم."),
                    format!("{add}: يضيف الأقدم، و{add_line}: في سطر جديد."),
                    format!("Esc يمحو ما لصقته. يُحفظ آخر {kept} نصًا في الذاكرة فقط."),
                ]
            } else {
                vec![
                    format!("{cycle} pastes your latest copy; again for the one before."),
                    format!("{add} adds an older one; {add_line} on a new line."),
                    format!("Esc removes it. The last {kept} texts are kept in memory only."),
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
    fn how_to_use_explains_each_thing_with_an_example() {
        for lang in [Lang::Arabic, Lang::English] {
            let text = how_to(&Options::default(), lang).join("\n");
            // In the order the page teaches them.
            let mut rest = text.as_str();
            for part in [
                "lvpfh",
                "مرحبا",
                "اثممخ",
                "hello",
                "hgsghl ugd;l",
                "السلام عليكم",
                "=d",
                "=sig",
                "{date}",
                "Ctrl + Alt + V",
                "Ctrl + Alt + Shift + V",
                "Ctrl + Alt + Shift + Enter",
                "Esc",
                "Ctrl + Shift + F12",
            ] {
                let at = rest.find(part);
                assert!(at.is_some(), "{lang:?}: {part}");
                rest = &rest[at.unwrap_or_default()..];
            }
        }
        assert_ne!(
            how_to(&Options::default(), Lang::Arabic),
            how_to(&Options::default(), Lang::English)
        );
    }

    #[test]
    fn how_to_use_follows_the_settings() {
        let (settings, bad) =
            parse_settings("trigger = f5\npaste-history-size = 0\npause-hotkey = ctrl+alt+p");
        assert!(bad.is_empty());
        for lang in [Lang::Arabic, Lang::English] {
            let text = how_to(&settings.options, lang).join("\n");
            assert!(text.contains("F5") && text.contains("Ctrl + Alt + P"));
            assert!(!text.contains("Shift"), "{text}");
            assert!(!text.contains("Ctrl + Alt + V") && !text.contains("Esc"));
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

    #[test]
    fn each_feature_has_at_most_three_lines_in_both_languages() {
        for feature in features(&Options::default()) {
            let arabic = help_lines(feature, &Options::default(), Lang::Arabic);
            let english = help_lines(feature, &Options::default(), Lang::English);
            assert!((1..=3).contains(&arabic.len()), "{feature:?}");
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
    fn lines_keep_the_warnings() {
        let lines = |feature| help_lines(feature, &Options::default(), Lang::English).join("\n");
        assert!(lines(Feature::Pause).contains("password"));
        assert!(lines(Feature::FixWord).contains("click"));
    }
}
