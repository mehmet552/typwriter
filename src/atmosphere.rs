#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Atmosphere {
    Silent,
    Fireplace,
    Rain,
    Night,
    Jazz,
}

impl Atmosphere {
    pub fn label(&self) -> &str {
        match self {
            Atmosphere::Silent => "Sessiz",
            Atmosphere::Fireplace => "Şömine",
            Atmosphere::Rain => "Yağmur",
            Atmosphere::Night => "Gece",
            Atmosphere::Jazz => "Jazz",
        }
    }

    pub fn label_en(&self) -> &str {
        match self {
            Atmosphere::Silent => "Silent",
            Atmosphere::Fireplace => "Fireplace",
            Atmosphere::Rain => "Rain",
            Atmosphere::Night => "Night",
            Atmosphere::Jazz => "Jazz",
        }
    }

    pub fn label_for(&self, lang: crate::i18n::Language) -> &str {
        match lang {
            crate::i18n::Language::Turkish => self.label(),
            crate::i18n::Language::English => self.label_en(),
        }
    }

    pub fn css_class(&self) -> &str {
        match self {
            Atmosphere::Silent => "atmosphere-silent",
            Atmosphere::Fireplace => "atmosphere-fireplace",
            Atmosphere::Rain => "atmosphere-rain",
            Atmosphere::Night => "atmosphere-night",
            Atmosphere::Jazz => "atmosphere-jazz",
        }
    }

    pub fn icon(&self) -> &str {
        match self {
            Atmosphere::Silent => "🔇",
            Atmosphere::Fireplace => "🔥",
            Atmosphere::Rain => "🌧️",
            Atmosphere::Night => "🌙",
            Atmosphere::Jazz => "🎷",
        }
    }

    pub fn all() -> Vec<Atmosphere> {
        vec![
            Atmosphere::Silent,
            Atmosphere::Fireplace,
            Atmosphere::Rain,
            Atmosphere::Night,
            Atmosphere::Jazz,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::Atmosphere;
    use crate::i18n::Language;

    #[test]
    fn all_atmospheres_have_bilingual_labels_and_css() {
        let all = Atmosphere::all();
        assert_eq!(all.len(), 5);
        for atm in all {
            assert!(!atm.label_for(Language::Turkish).is_empty());
            assert!(!atm.label_for(Language::English).is_empty());
            assert!(atm.css_class().starts_with("atmosphere-"));
            assert!(!atm.icon().is_empty());
        }
    }
}
