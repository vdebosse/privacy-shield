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
    pub fn palette_names(self) -> [&'static str; 6] {
        match self {
            Self::English => ["Black", "Dark Gray", "White", "Navy", "Green", "Red"],
            Self::French => [
                "Noir",
                "Gris foncé",
                "Blanc",
                "Bleu marine",
                "Vert",
                "Rouge",
            ],
        }
    }

    pub fn custom_color_label(self) -> &'static str {
        match self {
            Self::English => "Custom Color...",
            Self::French => "Couleur personnalisée...",
        }
    }

    pub fn close_label(self) -> &'static str {
        match self {
            Self::English => "Close",
            Self::French => "Fermer",
        }
    }

    pub fn export_shortcut_label(self) -> &'static str {
        match self {
            Self::English => "Export Shortcut...",
            Self::French => "Exporter le raccourci...",
        }
    }

    pub fn lock_label(self, locked: bool) -> &'static str {
        match (self, locked) {
            (Self::English, false) => "Lock Position and Size",
            (Self::English, true) => "Unlock Position and Size",
            (Self::French, false) => "Verrouiller la position et la taille",
            (Self::French, true) => "Déverrouiller la position et la taille",
        }
    }

    pub fn about_label(self) -> &'static str {
        match self {
            Self::English => "About...",
            Self::French => "À propos...",
        }
    }

    pub fn about_content(self, version: &str, repository: &str) -> String {
        let author = match self {
            Self::English => "Author",
            Self::French => "Auteur",
        };
        format!(
            "Version: {version}\n{author}: Vincent DEBOSSE\n\n<a href=\"{repository}\">{repository}</a>"
        )
    }

    pub fn about_error(self) -> &'static str {
        match self {
            Self::English => "Could not open the About dialog.",
            Self::French => "Impossible d'ouvrir la boîte de dialogue À propos.",
        }
    }

    pub fn about_link_error(self) -> &'static str {
        match self {
            Self::English => "Could not open the repository link.",
            Self::French => "Impossible d'ouvrir le lien du dépôt.",
        }
    }

    pub fn shortcut_filter(self) -> &'static str {
        match self {
            Self::English => "Windows shortcuts (*.lnk)",
            Self::French => "Raccourcis Windows (*.lnk)",
        }
    }

    pub fn shortcut_error(self) -> &'static str {
        match self {
            Self::English => "Could not export the shortcut.",
            Self::French => "Impossible d'exporter le raccourci.",
        }
    }

    pub fn shortcut_extension_error(self) -> &'static str {
        match self {
            Self::English => "The destination must have a .lnk extension.",
            Self::French => "Le fichier de destination doit avoir l'extension .lnk.",
        }
    }

    pub fn shortcut_path_error(self) -> &'static str {
        match self {
            Self::English => "Could not read the shortcut destination path.",
            Self::French => "Impossible de lire le chemin de destination du raccourci.",
        }
    }

    pub fn menu_error(self) -> &'static str {
        match self {
            Self::English => "Could not open or display the panel menu.",
            Self::French => "Impossible d'ouvrir ou d'afficher le menu du panneau.",
        }
    }

    pub fn custom_color_error(self) -> &'static str {
        match self {
            Self::English => "Could not open the custom color dialog.",
            Self::French => "Impossible d'ouvrir la boîte de dialogue de couleur personnalisée.",
        }
    }

    pub fn close_error(self) -> &'static str {
        match self {
            Self::English => "Could not close the panel.",
            Self::French => "Impossible de fermer le panneau.",
        }
    }

    pub fn window_creation_error(self) -> &'static str {
        match self {
            Self::English => "Could not create the panel.",
            Self::French => "Impossible de créer le panneau.",
        }
    }

    pub fn message_loop_error(self) -> &'static str {
        match self {
            Self::English => "Could not receive window messages.",
            Self::French => "Impossible de recevoir les messages de la fenêtre.",
        }
    }

    pub fn repaint_error(self) -> &'static str {
        match self {
            Self::English => "Could not repaint the panel.",
            Self::French => "Impossible de repeindre le panneau.",
        }
    }

    pub fn control_fade_error(self) -> &'static str {
        match self {
            Self::English => "Could not update the panel controls.",
            Self::French => "Impossible de mettre à jour les commandes du panneau.",
        }
    }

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
  --w, --width VALUE      Width in pixels (enlarged if too small for controls)
  --h, --height VALUE     Height in pixels (enlarged if too small for controls)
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
  --w, --width VALEUR     Largeur en pixels (agrandie si nécessaire)
  --h, --height VALEUR    Hauteur en pixels (agrandie si nécessaire)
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

    #[test]
    fn context_menu_labels_are_localized() {
        assert_eq!(
            Language::English.palette_names(),
            ["Black", "Dark Gray", "White", "Navy", "Green", "Red"]
        );
        assert_eq!(
            Language::French.palette_names(),
            [
                "Noir",
                "Gris foncé",
                "Blanc",
                "Bleu marine",
                "Vert",
                "Rouge"
            ]
        );
        assert_eq!(Language::English.custom_color_label(), "Custom Color...");
        assert_eq!(
            Language::French.custom_color_label(),
            "Couleur personnalisée..."
        );
        assert_eq!(Language::English.close_label(), "Close");
        assert_eq!(Language::French.close_label(), "Fermer");
        assert_eq!(
            Language::English.export_shortcut_label(),
            "Export Shortcut..."
        );
        assert_eq!(
            Language::French.export_shortcut_label(),
            "Exporter le raccourci..."
        );
        assert_eq!(
            Language::English.lock_label(false),
            "Lock Position and Size"
        );
        assert_eq!(
            Language::English.lock_label(true),
            "Unlock Position and Size"
        );
        assert_eq!(
            Language::French.lock_label(false),
            "Verrouiller la position et la taille"
        );
        assert_eq!(
            Language::French.lock_label(true),
            "Déverrouiller la position et la taille"
        );
        assert_eq!(Language::English.about_label(), "About...");
        assert_eq!(Language::French.about_label(), "À propos...");
    }

    #[test]
    fn window_lifecycle_errors_are_localized() {
        assert_eq!(
            Language::English.window_creation_error(),
            "Could not create the panel."
        );
        assert_eq!(
            Language::French.window_creation_error(),
            "Impossible de créer le panneau."
        );
        assert_eq!(
            Language::English.message_loop_error(),
            "Could not receive window messages."
        );
        assert_eq!(
            Language::French.message_loop_error(),
            "Impossible de recevoir les messages de la fenêtre."
        );
    }

    #[test]
    fn about_text_includes_version_author_and_repository_in_both_languages() {
        let url = "https://github.com/vdebosse/privacy-shield";
        for (language, author_label) in
            [(Language::English, "Author"), (Language::French, "Auteur")]
        {
            let content = language.about_content("1.2.34", url);
            assert!(content.contains("Version: 1.2.34"));
            assert!(content.contains(&format!("{author_label}: Vincent DEBOSSE")));
            assert!(content.contains(&format!("<a href=\"{url}\">{url}</a>")));
        }
    }
}
