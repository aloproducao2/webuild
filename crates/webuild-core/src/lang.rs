//! Idiomas suportados e utilitário de tradução inline.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    PtBr,
    En,
    Es,
}

impl Lang {
    pub fn parse(value: &str) -> Lang {
        let value = value.trim().to_lowercase();
        if value.starts_with("en") {
            Lang::En
        } else if value.starts_with("es") {
            Lang::Es
        } else {
            Lang::PtBr
        }
    }

    pub fn from_env() -> Lang {
        std::env::var("WEBUILD_LANG")
            .ok()
            .map(|value| Lang::parse(&value))
            .unwrap_or(Lang::PtBr)
    }

    pub fn code(self) -> &'static str {
        match self {
            Lang::PtBr => "pt-BR",
            Lang::En => "en",
            Lang::Es => "es",
        }
    }

    /// Nome do idioma para instruir a IA.
    pub fn native_name(self) -> &'static str {
        match self {
            Lang::PtBr => "português do Brasil",
            Lang::En => "English",
            Lang::Es => "español",
        }
    }
}

/// Escolhe o texto no idioma pedido.
pub fn tr(lang: Lang, pt: &'static str, en: &'static str, es: &'static str) -> &'static str {
    match lang {
        Lang::PtBr => pt,
        Lang::En => en,
        Lang::Es => es,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parseia_prefixos() {
        assert_eq!(Lang::parse("pt-BR"), Lang::PtBr);
        assert_eq!(Lang::parse("en-US"), Lang::En);
        assert_eq!(Lang::parse("ES"), Lang::Es);
        assert_eq!(Lang::parse(""), Lang::PtBr);
        assert_eq!(tr(Lang::En, "teste", "test", "prueba"), "test");
    }
}
