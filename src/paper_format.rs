#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaperFormat {
    A4,    // A4 standard page
    A5,    // A5 standard page
    Novel, // Roman / Kitap Formatı (Genişlik: 600px, Satır: ~44 karakter)
}

impl PaperFormat {
    #[allow(dead_code)]
    pub fn all() -> Vec<PaperFormat> {
        vec![PaperFormat::A4, PaperFormat::A5, PaperFormat::Novel]
    }

    #[allow(dead_code)]
    pub fn label_tr(&self) -> &'static str {
        match self {
            PaperFormat::A4 => "A4 Sayfa (~76 karakter/satır)",
            PaperFormat::A5 => "A5 Sayfa (~54 karakter/satır)",
            PaperFormat::Novel => "Roman / Kitap (~44 Karakter)",
        }
    }

    #[allow(dead_code)]
    pub fn label_en(&self) -> &'static str {
        match self {
            PaperFormat::A4 => "A4 Page (~76 chars/line)",
            PaperFormat::A5 => "A5 Page (~54 chars/line)",
            PaperFormat::Novel => "Novel / Book (~44 Chars)",
        }
    }

    pub fn width_pixels(&self) -> i32 {
        match self {
            PaperFormat::A4 => 800,
            PaperFormat::A5 => 566,
            PaperFormat::Novel => 600,
        }
    }

    pub fn line_capacity(&self) -> usize {
        match self {
            PaperFormat::A4 => 76,
            PaperFormat::A5 => 54,
            PaperFormat::Novel => 44,
        }
    }

    pub fn page_line_capacity(&self) -> usize {
        match self {
            PaperFormat::A4 => 60,
            PaperFormat::A5 => 42,
            PaperFormat::Novel => 60,
        }
    }

    pub fn page_capacity(&self) -> usize {
        self.line_capacity() * self.page_line_capacity()
    }

    #[allow(dead_code)]
    pub fn bell_trigger_col(&self) -> usize {
        match self {
            PaperFormat::A4 => 70, // Satır sonuna 6 karakter kala daktilo uyarı zili çalar
            PaperFormat::A5 => 48,
            PaperFormat::Novel => 38,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::PaperFormat;

    #[test]
    fn a4_capacity_matches_an_11_point_page() {
        assert_eq!(PaperFormat::A4.line_capacity(), 76);
        assert_eq!(PaperFormat::A4.page_line_capacity(), 60);
        assert_eq!(PaperFormat::A4.page_capacity(), 4_560);
    }

    #[test]
    fn a5_and_novel_capacities_are_consistent() {
        assert_eq!(PaperFormat::A5.line_capacity(), 54);
        assert_eq!(PaperFormat::A5.page_line_capacity(), 42);
        assert_eq!(PaperFormat::A5.page_capacity(), 2_268);

        assert_eq!(PaperFormat::Novel.line_capacity(), 44);
        assert_eq!(PaperFormat::Novel.page_line_capacity(), 60);
        assert_eq!(PaperFormat::Novel.page_capacity(), 2_640);
    }
}
