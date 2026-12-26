use std::ffi::OsString;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Color {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

pub const NAMED_COLORS: [(&str, Color); 6] = [
    (
        "Black",
        Color {
            red: 0,
            green: 0,
            blue: 0,
        },
    ),
    (
        "Dark Gray",
        Color {
            red: 0x40,
            green: 0x40,
            blue: 0x40,
        },
    ),
    (
        "White",
        Color {
            red: 0xff,
            green: 0xff,
            blue: 0xff,
        },
    ),
    (
        "Navy",
        Color {
            red: 0,
            green: 0,
            blue: 0x80,
        },
    ),
    (
        "Green",
        Color {
            red: 0,
            green: 0x80,
            blue: 0,
        },
    ),
    (
        "Red",
        Color {
            red: 0xff,
            green: 0,
            blue: 0,
        },
    ),
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ShieldConfig {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub color: Color,
}

impl Default for ShieldConfig {
    fn default() -> Self {
        Self {
            x: 100,
            y: 100,
            width: 300,
            height: 200,
            color: Color {
                red: 0x1e,
                green: 0x1e,
                blue: 0x1e,
            },
        }
    }
}

#[derive(Debug, Eq, PartialEq)]
pub enum Command {
    Help,
    Run {
        config: ShieldConfig,
        has_errors: bool,
    },
}

#[derive(Clone, Copy)]
enum Field {
    X,
    Y,
    Width,
    Height,
    Color,
}

impl Field {
    fn from_option(option: &str) -> Option<Self> {
        match option {
            "--x" => Some(Self::X),
            "--y" => Some(Self::Y),
            "--w" | "--width" => Some(Self::Width),
            "--h" | "--height" => Some(Self::Height),
            "--color" => Some(Self::Color),
            _ => None,
        }
    }

    fn set(self, config: &mut ShieldConfig, value: Option<&str>) -> bool {
        let defaults = ShieldConfig::default();
        match self {
            Self::X => set_value(&mut config.x, value.and_then(parse_integer), defaults.x),
            Self::Y => set_value(&mut config.y, value.and_then(parse_integer), defaults.y),
            Self::Width => set_value(
                &mut config.width,
                value.and_then(parse_dimension),
                defaults.width,
            ),
            Self::Height => set_value(
                &mut config.height,
                value.and_then(parse_dimension),
                defaults.height,
            ),
            Self::Color => set_value(
                &mut config.color,
                value.and_then(parse_color),
                defaults.color,
            ),
        }
    }
}

fn set_value<T>(field: &mut T, value: Option<T>, default: T) -> bool {
    match value {
        Some(value) => {
            *field = value;
            true
        }
        None => {
            *field = default;
            false
        }
    }
}

fn parse_integer(value: &str) -> Option<i32> {
    value.parse().ok()
}

fn parse_dimension(value: &str) -> Option<i32> {
    parse_integer(value).filter(|dimension| *dimension > 0)
}

fn parse_color(value: &str) -> Option<Color> {
    if let Some((_, color)) = NAMED_COLORS
        .iter()
        .find(|(name, _)| value.eq_ignore_ascii_case(name))
    {
        return Some(*color);
    }

    let bytes = value.as_bytes();
    if bytes.len() != 7 || bytes[0] != b'#' || !bytes[1..].iter().all(u8::is_ascii_hexdigit) {
        return None;
    }
    let rgb = u32::from_str_radix(&value[1..], 16).ok()?;
    Some(Color {
        red: (rgb >> 16) as u8,
        green: (rgb >> 8) as u8,
        blue: rgb as u8,
    })
}

pub fn parse(arguments: impl IntoIterator<Item = OsString>) -> Command {
    let arguments: Vec<OsString> = arguments.into_iter().collect();
    if arguments.iter().any(|arg| arg == "--help") {
        return Command::Help;
    }

    let mut config = ShieldConfig::default();
    let mut has_errors = false;
    let mut arguments = arguments.into_iter().peekable();
    while let Some(argument) = arguments.next() {
        let Some(argument) = argument.to_str() else {
            has_errors = true;
            continue;
        };
        let (option, inline_value) = match argument.split_once('=') {
            Some((option, value)) => (option, Some(value)),
            None => (argument, None),
        };
        let Some(field) = Field::from_option(option) else {
            has_errors = true;
            continue;
        };

        if let Some(value) = inline_value {
            has_errors |= !field.set(&mut config, Some(value));
            continue;
        }

        let next_is_option = arguments
            .peek()
            .and_then(|next| next.to_str())
            .is_some_and(|next| next.starts_with("--"));
        let next = if next_is_option {
            None
        } else {
            arguments.next()
        };
        has_errors |= !field.set(
            &mut config,
            next.as_deref().and_then(|value| value.to_str()),
        );
    }
    Command::Run { config, has_errors }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(args: &[&str]) -> (ShieldConfig, bool) {
        match parse(args.iter().map(OsString::from)) {
            Command::Run { config, has_errors } => (config, has_errors),
            Command::Help => panic!("unexpected help"),
        }
    }

    #[test]
    fn defaults_and_configured_geometry_are_parsed() {
        assert_eq!(run(&[]), (ShieldConfig::default(), false));
        let (small, errors) = run(&["--width=1", "--height=19"]);
        assert!(!errors);
        assert_eq!((small.width, small.height), (1, 19));
        let (config, errors) = run(&[
            "--x",
            "-100",
            "--y=-50",
            "--w",
            "20",
            "--height=400",
            "--color",
            "#123aBc",
        ]);
        assert!(!errors);
        assert_eq!(
            config,
            ShieldConfig {
                x: -100,
                y: -50,
                width: 20,
                height: 400,
                color: Color {
                    red: 0x12,
                    green: 0x3a,
                    blue: 0xbc
                }
            }
        );
    }

    #[test]
    fn aliases_and_named_colors_are_case_insensitive() {
        let (config, errors) = run(&["--width=25", "--h", "30", "--color", "dArK gRaY"]);
        assert!(!errors);
        assert_eq!((config.width, config.height), (25, 30));
        assert_eq!(
            config.color,
            Color {
                red: 64,
                green: 64,
                blue: 64
            }
        );
        for color in ["black", "DARK GRAY", "white", "navy", "green", "red"] {
            assert!(!run(&["--color", color]).1, "{color}");
        }
        for (name, color) in NAMED_COLORS {
            assert_eq!(parse_color(name), Some(color));
        }
    }

    #[test]
    fn invalid_missing_unknown_and_repeated_values_fall_back_per_field() {
        let (config, errors) = run(&[
            "--x",
            "15",
            "--x=no",
            "--y",
            "--width",
            "0",
            "--height=30",
            "--color=#nope00",
            "--unknown",
            "--x=4",
        ]);
        assert!(errors);
        assert_eq!(config.x, 4);
        assert_eq!(config.y, 100);
        assert_eq!(config.width, 300);
        assert_eq!(config.height, 30);
        assert_eq!(config.color, ShieldConfig::default().color);
        assert_eq!(run(&["--x=5", "--x=bad"]).0.x, 100);
        assert!(run(&["--w=2147483648"]).1);
        assert!(run(&["--color=#ééé"]).1);
    }

    #[test]
    fn signed_bounds_and_invalid_unicode_are_handled_without_panicking() {
        use std::os::windows::ffi::OsStringExt;

        assert_eq!(run(&["--x=-2147483648"]).0.x, i32::MIN);
        assert!(run(&["--x=2147483648"]).1);
        let invalid = OsString::from_wide(&[0xd800]);
        let command = parse([OsString::from("--x"), invalid, OsString::from("--y=50")]);
        assert_eq!(
            command,
            Command::Run {
                config: ShieldConfig {
                    y: 50,
                    ..ShieldConfig::default()
                },
                has_errors: true,
            }
        );
    }

    #[test]
    fn help_takes_precedence_over_other_arguments() {
        assert_eq!(
            parse(["--width", "--help"].map(OsString::from)),
            Command::Help
        );
        assert!(run(&["--help=yes"]).1);
    }
}
