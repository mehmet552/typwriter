#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaperFormat {
    A4,    // Real A4 (210mm x 297mm = 794px x 1123px at 96 DPI, 11 pt)
    A5,    // Real A5 (148mm x 210mm = 559px x 794px at 96 DPI, 11 pt)
    Novel, // Standard Novel / Trade Paperback (5.5" x 8.5" = 528px x 816px, 44 chars/line, 36 lines/page)
}

impl PaperFormat {
    pub fn width_pixels(&self) -> i32 {
        match self {
            PaperFormat::A4 => 794,
            PaperFormat::A5 => 559,
            PaperFormat::Novel => 528,
        }
    }

    pub fn min_height_pixels(&self) -> i32 {
        match self {
            PaperFormat::A4 => 1123,
            PaperFormat::A5 => 794,
            PaperFormat::Novel => 816,
        }
    }

    pub fn side_margin_pixels(&self) -> i32 {
        match self {
            PaperFormat::A4 => 55,
            PaperFormat::A5 => 42,
            PaperFormat::Novel => 48,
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
            PaperFormat::Novel => 36,
        }
    }

    #[allow(dead_code)]
    pub fn page_capacity(&self) -> usize {
        self.line_capacity() * self.page_line_capacity()
    }
}

#[cfg(test)]
mod tests {
    use super::PaperFormat;

    #[test]
    fn a4_capacity_matches_real_a4_11pt_page() {
        assert_eq!(PaperFormat::A4.width_pixels(), 794);
        assert_eq!(PaperFormat::A4.min_height_pixels(), 1123);
        assert_eq!(PaperFormat::A4.line_capacity(), 76);
        assert_eq!(PaperFormat::A4.page_line_capacity(), 60);
        assert_eq!(PaperFormat::A4.page_capacity(), 4_560);
    }

    #[test]
    fn a5_and_novel_capacities_are_consistent() {
        assert_eq!(PaperFormat::A5.width_pixels(), 559);
        assert_eq!(PaperFormat::A5.min_height_pixels(), 794);
        assert_eq!(PaperFormat::A5.line_capacity(), 54);
        assert_eq!(PaperFormat::A5.page_line_capacity(), 42);
        assert_eq!(PaperFormat::A5.page_capacity(), 2_268);

        assert_eq!(PaperFormat::Novel.width_pixels(), 528);
        assert_eq!(PaperFormat::Novel.min_height_pixels(), 816);
        assert_eq!(PaperFormat::Novel.line_capacity(), 44);
        assert_eq!(PaperFormat::Novel.page_line_capacity(), 36);
        assert_eq!(PaperFormat::Novel.page_capacity(), 1_584);
    }
}
