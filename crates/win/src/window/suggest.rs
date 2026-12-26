//! Ready shortcuts to pick from. They are fixed lists: nothing typed is looked
//! at to choose them.

use qallap_core::shortcuts_doc::ShortcutsDoc;

use crate::strings::Lang;

pub struct Group {
    arabic: &'static str,
    english: &'static str,
    /// Name and text.
    pub items: &'static [(&'static str, &'static str)],
}

impl Group {
    pub fn title(&self, lang: Lang) -> &'static str {
        match lang {
            Lang::Arabic => self.arabic,
            Lang::English => self.english,
        }
    }
}

pub const GROUPS: [Group; 4] = [
    Group {
        arabic: "التحية والدعاء",
        english: "Greetings",
        items: &[
            ("سلام", "السلام عليكم ورحمة الله وبركاته"),
            ("صباح", "صباح الخير"),
            ("جزاك", "جزاك الله خيرًا"),
            ("بارك", "بارك الله فيك"),
            // Written out in full, never abbreviated in the text.
            ("صل", "صلى الله عليه وسلم"),
        ],
    },
    Group {
        arabic: "البريد والمراسلات",
        english: "Mail",
        items: &[
            ("@g", "@gmail.com"),
            ("@h", "@hotmail.com"),
            ("تحية", "مع خالص التحية والتقدير"),
        ],
    },
    Group {
        arabic: "أوامر كلود",
        english: "Claude commands",
        items: &[
            ("cl", "/clear"),
            ("cm", "/compact"),
            ("rs", "/resume"),
            ("md", "/model"),
        ],
    },
    Group {
        arabic: "برامج متداولة",
        english: "Common programs",
        items: &[("gs", "git status"), ("d", "{date}"), ("t", "{time}")],
    },
];

/// Whether this name can still be added, so that no shortcut is replaced.
pub fn free(doc: &str, name: &str, text: &str) -> bool {
    ShortcutsDoc::parse(doc).add(name, text, None).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_suggestion_can_be_added_beside_all_the_others() {
        let mut doc = ShortcutsDoc::parse("");
        for (name, text) in GROUPS.iter().flat_map(|group| group.items) {
            assert_eq!(doc.add(name, text, None), Ok(()), "{name}");
        }
    }

    #[test]
    fn a_name_in_use_is_not_offered_again() {
        assert!(!free("x, @g = mine\n", "@g", "@gmail.com"));
        assert!(free("x = mine\n", "@g", "@gmail.com"));
    }
}
