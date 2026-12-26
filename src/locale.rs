use windows::Win32::Globalization::GetUserDefaultUILanguage;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Language {
    English,
    French,
}

fn from_language_id(language_id: u16) -> Option<Language> {
    if language_id == 0 {
        None
    } else if language_id & 0x03ff == 0x0c {
        Some(Language::French)
    } else {
        Some(Language::English)
    }
}

pub fn windows_language() -> Option<Language> {
    from_language_id(unsafe { GetUserDefaultUILanguage() })
}

impl Language {
    pub fn invalid_arguments(self) -> &'static str {
        match self {
            Self::English => {
                "Invalid command-line arguments. Affected fields use defaults. See --help."
            }
            Self::French => {
                "Arguments de ligne de commande invalides. Les champs concernés utilisent les valeurs par défaut. Consultez --help."
            }
        }
    }

    pub fn language_error(self) -> &'static str {
        match self {
            Self::English => "Could not determine the Windows display language. Using English.",
            Self::French => {
                "Impossible de déterminer la langue d'affichage de Windows. L'anglais sera utilisé."
            }
        }
    }

    pub fn panel_unavailable(self) -> &'static str {
        match self {
            Self::English => "The panel is not available in this development build.",
            Self::French => "Le panneau n'est pas disponible dans cette version de développement.",
        }
    }

    pub fn help(self) -> &'static str {
        match self {
            Self::English => {
                "\
Privacy Shield

Usage: PrivacyShield.exe [options]

Options:
  --help                  Show this help and exit
  --x VALUE               Horizontal position in pixels
  --y VALUE               Vertical position in pixels
  --w, --width VALUE      Width in pixels (minimum 20)
  --h, --height VALUE     Height in pixels (minimum 20)
  --color VALUE           #RRGGBB or Black, Dark Gray, White, Navy, Green, Red

Values can also be supplied as --option=value.

Examples:
  PrivacyShield.exe
  PrivacyShield.exe --x -100 --y 100 --width 400 --height 250 --color \"#1E1E1E\"
  PrivacyShield.exe --color \"Dark Gray\"
"
            }
            Self::French => {
                "\
Privacy Shield

Utilisation : PrivacyShield.exe [options]

Options :
  --help                  Afficher cette aide et quitter
  --x VALEUR              Position horizontale en pixels
  --y VALEUR              Position verticale en pixels
  --w, --width VALEUR     Largeur en pixels (minimum 20)
  --h, --height VALEUR    Hauteur en pixels (minimum 20)
  --color VALEUR          #RRGGBB ou Black, Dark Gray, White, Navy, Green, Red

Les valeurs peuvent aussi être indiquées avec --option=valeur.

Exemples :
  PrivacyShield.exe
  PrivacyShield.exe --x -100 --y 100 --width 400 --height 250 --color \"#1E1E1E\"
  PrivacyShield.exe --color \"Dark Gray\"
"
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_french_variants_and_falls_back_to_english() {
        assert_eq!(from_language_id(0x040c), Some(Language::French));
        assert_eq!(from_language_id(0x0c0c), Some(Language::French));
        assert_eq!(from_language_id(0x0409), Some(Language::English));
        assert_eq!(from_language_id(0x0407), Some(Language::English));
        assert_eq!(from_language_id(0), None);
    }

    #[test]
    fn help_covers_options_and_examples_in_both_languages() {
        for language in [Language::English, Language::French] {
            let help = language.help();
            for option in [
                "--help", "--x", "--y", "--w", "--width", "--h", "--height", "--color",
            ] {
                assert!(help.contains(option), "{language:?}: {option}");
            }
            assert!(help.contains("PrivacyShield.exe --x -100"));
        }
        assert!(Language::French.help().contains("Exemples"));
        assert!(Language::English.help().contains("Examples"));
    }
}
