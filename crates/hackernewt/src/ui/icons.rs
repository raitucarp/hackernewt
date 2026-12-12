//! The bespoke icon set (`assets/icons/*.svg`), drawn in the theme colour.

use gpui_kit::SharedString;
use gpui_kit::component::IconNamed;

macro_rules! app_icons {
    ($($variant:ident => $file:literal,)*) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum AppIcon { $($variant,)* }

        impl AppIcon {
            pub const ALL: &'static [AppIcon] = &[$(AppIcon::$variant,)*];

            pub fn path(self) -> &'static str {
                match self { $(AppIcon::$variant => concat!("hn-icons/", $file, ".svg"),)* }
            }

            /// SVG bytes for an asset path served by [`crate::assets::AppAssets`].
            pub fn embedded(path: &str) -> Option<&'static [u8]> {
                match path {
                    $(concat!("hn-icons/", $file, ".svg") =>
                        Some(include_bytes!(concat!("../../assets/icons/", $file, ".svg"))),)*
                    _ => None,
                }
            }
        }
    };
}

app_icons! {
    WinMinimize => "win-minimize",
    WinMaximize => "win-maximize",
    WinRestore => "win-restore",
    WinClose => "win-close",
    NavTop => "nav-top",
    NavNew => "nav-new",
    NavBest => "nav-best",
    NavAsk => "nav-ask",
    NavShow => "nav-show",
    NavJobs => "nav-jobs",
    Sun => "sun",
    Moon => "moon",
    Search => "search",
    Comment => "comment",
    Upvote => "upvote",
    External => "external",
    Link => "link",
    Bookmark => "bookmark",
    BookmarkFilled => "bookmark-filled",
    Clock => "clock",
    Karma => "karma",
    Calendar => "calendar",
    Back => "back",
    Globe => "globe",
    Send => "send",
    Pin => "pin",
    Thread => "thread",
    Copy => "copy",
    Users => "users",
    Pulse => "pulse",
    Sparkles => "sparkles",
    Settings => "settings",
    Palette => "palette",
    Type => "type",
    Folder => "folder",
    Refresh => "refresh",
    Plus => "plus",
    Minus => "minus",
    Check => "check",
    Heart => "heart",
    Smile => "smile",
    Sync => "sync",
    Keyboard => "keyboard",
    Info => "info",
    Browser => "browser",
    Code => "code",
    User => "user",
    Database => "database",
    Dice => "dice",
    Download => "download",
    Upload => "upload",
    ChevronRight => "chevron-right",
    Snowflake => "snowflake",
    Sprout => "sprout",
    Leaf => "leaf",
    Inbox => "inbox",
    Shield => "shield",
    Medal => "medal",
    Quill => "quill",
    Flame => "flame",
    Rocket => "rocket",
    UserPlus => "user-plus",
    UserCheck => "user-check",
    Trend => "trend",
    Eye => "eye",
    EyeOn => "eye-on",
    Command => "command",
    Offline => "offline",
    Split => "split",
    Close => "close",
    Grip => "grip",
    Briefcase => "briefcase",
    Tag => "tag",
    EyeOff => "eye-off",
    ArrowUp => "arrow-up",
    ArrowDown => "arrow-down",
    Resume => "resume",
    Chart => "chart",
    Volume => "volume",
    Outline => "outline",
    Focus => "focus",
    Bell => "bell",
    BellOff => "bell-off",
    Highlight => "highlight",
    Play => "play",
    NewWindow => "window",
    Funnel => "funnel",
    Later => "later",
    News => "news",
    Pencil => "pencil",
    Swap => "swap",
}

impl IconNamed for AppIcon {
    fn path(self) -> SharedString {
        AppIcon::path(self).into()
    }
}

/// A raw SVG glyph in `color` — cheaper than a component for dense rows.
pub fn glyph(icon: AppIcon, size: f32, color: gpui_kit::Hsla) -> gpui_kit::Svg {
    use gpui_kit::Styled as _;
    gpui_kit::svg().path(icon.path()).size(gpui_kit::px(size)).flex_none().text_color(color)
}
