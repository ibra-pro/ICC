//! Locale selection and directionality. UI strings will live in separate locale files.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Locale {
    English,
    Arabic,
}

impl Locale {
    pub fn is_rtl(self) -> bool {
        matches!(self, Self::Arabic)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arabic_uses_rtl_and_english_uses_ltr() {
        assert!(Locale::Arabic.is_rtl());
        assert!(!Locale::English.is_rtl());
    }
}
